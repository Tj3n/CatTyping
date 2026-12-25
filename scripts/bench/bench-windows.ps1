# Measures CatTyping on a Windows PC: CPU, GPU and memory while typing, under the pointer, idle and asleep.
#   powershell -ExecutionPolicy Bypass -File bench-windows.ps1
# About 6 minutes, hands off the mouse and keyboard. It types into a window of its own and stops when that loses the
# focus. The numbers go to bench-windows.txt beside this script, without the computer's name or model.
# CPU is % of one core, for the app plus its WebView2 processes, as in bench3.py on macOS.
param([string]$Exe = "$env:LOCALAPPDATA\CatTyping\CatTyping.exe")
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Bench -Name Win -MemberDefinition @'
[DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, System.UIntPtr extra);
[DllImport("user32.dll")] public static extern void mouse_event(uint flags, int dx, int dy, uint data, System.UIntPtr extra);
[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern bool GetLastInputInfo(ref LASTINPUTINFO info);
[StructLayout(LayoutKind.Sequential)] public struct LASTINPUTINFO { public uint cbSize; public uint dwTime; }
public static double IdleSeconds() {
  LASTINPUTINFO i = new LASTINPUTINFO(); i.cbSize = 8; GetLastInputInfo(ref i);
  return unchecked((uint)System.Environment.TickCount - i.dwTime) / 1000.0;
}
'@

$app = Get-Process CatTyping -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $app) {
  if (-not (Test-Path $Exe)) { throw "CatTyping is not running and not at $Exe. Start it, then run this again." }
  $app = Start-Process $Exe -PassThru
}

# The app and every process below it (its WebView2).
function Get-Tree {
  $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId
  $ids = @($app.Id)
  do {
    $more = @($all | Where-Object { $ids -contains $_.ParentProcessId -and $ids -notcontains $_.ProcessId } | ForEach-Object { [int]$_.ProcessId })
    $ids += $more
  } while ($more.Count)
  $ids
}
function Get-Cpu($Ids) {
  $sum = 0.0
  foreach ($p in Get-Process -Id $Ids -ErrorAction SilentlyContinue) { $sum += $p.TotalProcessorTime.TotalSeconds }
  $sum
}
# % of the busiest engine of each process, added up. Counter names are English only on an English Windows.
function Get-Gpu($Ids) {
  try {
    $s = (Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction Stop).CounterSamples
    $sum = 0.0
    foreach ($id in $Ids) {
      $m = $s | Where-Object { $_.InstanceName -like "pid_${id}_*" } | Measure-Object CookedValue -Maximum
      if ($m.Count) { $sum += $m.Maximum }
    }
    $sum
  } catch { $null }
}

$lines = New-Object System.Collections.Generic.List[string]
# Runs $Step until $Seconds are over; the GPU is read in a second pass, so reading it costs the CPU number nothing.
function Measure-State([string]$Name, [int]$Seconds, [scriptblock]$Step) {
  Write-Host "$Name..."
  $ids = Get-Tree
  $clock = [Diagnostics.Stopwatch]::StartNew()
  $cpu = Get-Cpu $ids
  while ($clock.Elapsed.TotalSeconds -lt $Seconds) { & $Step }
  $cpu = ((Get-Cpu $ids) - $cpu) / $clock.Elapsed.TotalSeconds * 100
  $mb = (Get-Process -Id $ids -ErrorAction SilentlyContinue | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
  $lines.Add(('{0,-14} CPU {1,5:N1} % of one core   memory {2,6:N1} MB   {3} processes' -f $Name, $cpu, $mb, $ids.Count))
  Write-Host $lines[$lines.Count - 1]
}

$form = New-Object System.Windows.Forms.Form
$form.Text = 'CatTyping bench: hands off, please'
$form.Size = New-Object System.Drawing.Size(700, 300)
$form.StartPosition = 'CenterScreen'
$box = New-Object System.Windows.Forms.TextBox
$box.Multiline = $true
$box.Dock = 'Fill'
$form.Controls.Add($box)
$form.Show()
$form.Activate()
$null = $box.Focus()

function Wait-Quiet([double]$Seconds) {
  $c = [Diagnostics.Stopwatch]::StartNew()
  while ($c.Elapsed.TotalSeconds -lt $Seconds) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 200 }
}
$text = 'the quick brown fox jumps over the lazy dog '
$script:n = 0
# 10 keys a second, as on macOS; only while the window above has the focus.
$type = {
  if ([Bench.Win]::GetForegroundWindow() -ne $form.Handle) { throw 'The bench window lost the focus: run it again, hands off.' }
  $c = $text[$script:n++ % $text.Length]
  $vk = [byte][char]([string]$c).ToUpper()
  [Bench.Win]::keybd_event($vk, 0, 0, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 45
  [Bench.Win]::keybd_event($vk, 0, 2, [UIntPtr]::Zero)
  [System.Windows.Forms.Application]::DoEvents()
  Start-Sleep -Milliseconds 40
}
$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$round = [Diagnostics.Stopwatch]::StartNew()
# A circle of 150 pixels in the middle of the screen, one turn in 2.5 s.
$circle = {
  $a = $round.Elapsed.TotalSeconds / 2.5 * 2 * [Math]::PI
  $x = $screen.Width / 2 + 150 * [Math]::Cos($a)
  $y = $screen.Height / 2 + 150 * [Math]::Sin($a)
  [Bench.Win]::mouse_event(0x8001, [int]($x * 65535 / $screen.Width), [int]($y * 65535 / $screen.Height), 0, [UIntPtr]::Zero)
  [System.Windows.Forms.Application]::DoEvents()
  Start-Sleep -Milliseconds 15
}
$rest = { Start-Sleep -Milliseconds 200 }
function Add-Gpu([string]$Name, [scriptblock]$Step) {
  # Get-Counter blocks for a second, so the input goes on before each sample; three samples.
  $ids = Get-Tree
  $v = @()
  foreach ($i in 1..3) {
    $c = [Diagnostics.Stopwatch]::StartNew()
    while ($c.Elapsed.TotalSeconds -lt 1) { & $Step }
    $g = Get-Gpu $ids
    if ($null -ne $g) { $v += $g }
  }
  $lines.Add($(if ($v.Count) { '{0,-14} GPU {1,5:N1} %' -f $Name, ($v | Measure-Object -Average).Average } else { "$Name GPU not readable" }))
}

try {
  Write-Host 'Hands off the mouse and keyboard for about 6 minutes.'
  Wait-Quiet 20
  Measure-State 'Typing' 30 $type
  Add-Gpu 'Typing' $type
  Measure-State 'Pointer' 30 $circle
  Add-Gpu 'Pointer' $circle
  Wait-Quiet 5
  Measure-State 'Idle, awake' 30 $rest
  Add-Gpu 'Idle, awake' $rest
  Write-Host 'Waiting for the cat to fall asleep...'
  while ([Bench.Win]::IdleSeconds() -lt 175) { Wait-Quiet 1 }
  Measure-State 'Asleep' 30 $rest
  Add-Gpu 'Asleep' $rest
  if ([Bench.Win]::IdleSeconds() -lt 200) { $lines.Add('Asleep: NOT VALID, something was touched') }
} finally {
  $form.Close()
  $out = Join-Path $PSScriptRoot 'bench-windows.txt'
  $head = "CatTyping $($app.MainModule.FileVersionInfo.ProductVersion), $([Environment]::ProcessorCount) logical cores, screen $($screen.Width)x$($screen.Height)"
  @($head) + $lines | Set-Content -Encoding UTF8 $out
  Write-Host "Saved to $out"
}
