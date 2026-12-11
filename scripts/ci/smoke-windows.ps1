# Launches the release build on a Windows CI runner the way a user would and records what happened: screenshots of
# the desktop, the app's memory and CPU, its stderr, and its settings folder. Fails when the app exits on its own or
# the native renderer (wgpu on DX12, WARP on the runner) did not start and draw.
param(
  [int]$Seconds = 90,
  [string]$Exe = 'target/release/CatTyping.exe',
  [string]$Out = 'smoke'
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Out | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
# Real mouse input (the low-level mouse hook never sees SetCursorPos moves).
Add-Type -Namespace Smoke -Name Mouse -MemberDefinition '[DllImport("user32.dll")] public static extern void mouse_event(uint flags, int dx, int dy, uint data, System.UIntPtr extra);'
function Send-Mouse([uint32]$Flags, [int]$X, [int]$Y) {
  $s = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  # MOUSEEVENTF_ABSOLUTE (0x8000): 0..65535 across the primary screen.
  [Smoke.Mouse]::mouse_event($Flags -bor 0x8000, [int]($X * 65535 / $s.Width), [int]($Y * 65535 / $s.Height), 0, [UIntPtr]::Zero)
}

function Save-Screen([string]$Name) {
  $b = [System.Windows.Forms.SystemInformation]::VirtualScreen
  $bmp = [System.Drawing.Bitmap]::new($b.Width, $b.Height)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  try {
    $g.CopyFromScreen($b.Left, $b.Top, 0, 0, $bmp.Size)
    $bmp.Save((Join-Path $Out "$Name.png"))
  } catch {
    Write-Warning "screenshot $Name failed: $_"
  } finally {
    $g.Dispose()
    $bmp.Dispose()
  }
}

$lines = [System.Collections.Generic.List[string]]::new()
function Add-Sample([string]$Label) {
  $p.Refresh()
  $web = @(Get-Process msedgewebview2 -ErrorAction SilentlyContinue)
  $webMb = ($web | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
  $line = '{0,-8} CatTyping private {1,7:N1} MB, working set {2,7:N1} MB, cpu {3,7:N2} s; msedgewebview2 x{4} private {5,7:N1} MB' -f `
    $Label, ($p.PrivateMemorySize64 / 1MB), ($p.WorkingSet64 / 1MB), $p.TotalProcessorTime.TotalSeconds, $web.Count, $webMb
  $lines.Add($line)
  Write-Host $line
}

function Wait-Until([double]$At) {
  while (((Get-Date) - $start).TotalSeconds -lt $At -and -not $p.HasExited) { Start-Sleep -Milliseconds 250 }
}

$p = Start-Process -FilePath (Resolve-Path $Exe) -PassThru `
  -RedirectStandardOutput (Join-Path $Out 'stdout.log') -RedirectStandardError (Join-Path $Out 'stderr.log')
$null = $p.Handle # keeps the handle, so ExitCode is readable after the process exits
$start = Get-Date

foreach ($t in 5, 15, 30) {
  Wait-Until $t
  if ($p.HasExited) { break }
  Add-Sample "${t}s"
  Save-Screen "t$t"
}

if (-not $p.HasExited) {
  # The keyboard hook sees SendKeys input as it sees real keys; the cat should type along.
  # One key at a time, as a person types; the screenshot lands mid-word (the stats line counts keys=).
  $n = 0
  foreach ($c in 'hello cat'.ToCharArray()) {
    try { [System.Windows.Forms.SendKeys]::SendWait([string]$c) } catch { Write-Warning "SendKeys: $_" }
    Start-Sleep -Milliseconds 120
    if (++$n -eq 4) { Save-Screen 'typing' }
  }
  # A circle with the pointer over the middle of the screen (MOUSEEVENTF_MOVE), a shot halfway, then a left click.
  $c = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  for ($i = 0; $i -le 60; $i++) {
    $a = $i / 60 * 2 * [Math]::PI
    Send-Mouse 0x0001 ($c.Width / 2 + 200 * [Math]::Cos($a)) ($c.Height / 2 + 200 * [Math]::Sin($a))
    Start-Sleep -Milliseconds 50
    if ($i -eq 30) { Save-Screen 'mouse-move' }
  }
  Send-Mouse 0x0002 ($c.Width / 2) ($c.Height / 2)
  Save-Screen 'mouse-down'
  Start-Sleep -Milliseconds 150
  Send-Mouse 0x0004 ($c.Width / 2) ($c.Height / 2)
  Start-Sleep -Milliseconds 500
  Save-Screen 'mouse'
  Add-Sample 'input'
}

foreach ($t in 60, $Seconds) {
  Wait-Until $t
  if ($p.HasExited) { break }
  Add-Sample "${t}s"
  Save-Screen "t$t"
}

$alive = -not $p.HasExited
$lines | Set-Content (Join-Path $Out 'memory.txt')
$data = Join-Path $env:APPDATA 'com.tienvu.cat'
if (Test-Path $data) { Copy-Item -Recurse -Force $data (Join-Path $Out 'appdata') }
if ($alive) { Stop-Process -Id $p.Id -Force }
Write-Host '--- stderr'
Get-Content (Join-Path $Out 'stderr.log') -ErrorAction SilentlyContinue | Select-Object -Last 80
if (-not $alive) {
  Write-Error "CatTyping exited by itself after $([int]((Get-Date) - $start).TotalSeconds) s, code $($p.ExitCode)"
  exit 1
}
$err = Get-Content (Join-Path $Out 'stderr.log') -Raw -ErrorAction SilentlyContinue
# Gpu::new logs the adapter; the cat thread logs a stats line while it draws.
if ($err -notmatch 'native3d: Dx12' -or $err -notmatch 'native3d: frames=[1-9]') {
  Write-Error 'the native renderer did not start or draw (the app fell back to the JS renderer)'
  exit 1
}
Write-Host "CatTyping still running after $Seconds s"
