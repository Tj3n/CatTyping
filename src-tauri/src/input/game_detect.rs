//! Lightweight, anti-cheat-safe automatic game detector for CatTyping's Game Eco Mode.
//!
//! - Read-only foreground window/executable metadata query ONLY (never injects DLLs, never opens
//!   game memory, uses `PROCESS_QUERY_LIMITED_INFORMATION` on Windows).
//! - Runs while the app is not paused (~2s poll interval, ~0% CPU).
//! - Includes an ~8s Alt-Tab grace period so briefly switching to WeChat/browser doesn't flicker
//!   Eco Mode off and back on.

use crate::config::AppSettings;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

static GAME_ACTIVE: AtomicBool = AtomicBool::new(false);
static GPU_ECO_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn is_game_active() -> bool {
    GAME_ACTIVE.load(Ordering::Relaxed)
}

/// Returns `true` when either a PC game OR a heavy DirectX/OpenGL CAD/3D viewport app
/// (e.g. AutoCAD, Revit, SolidWorks, Blender) is active in the foreground so CatTyping
/// throttles mouse IPC to 20Hz and uses 30 FPS GPU/DWM-saving Eco Mode.
pub fn is_heavy_gpu_app_active() -> bool {
    GAME_ACTIVE.load(Ordering::Relaxed) || GPU_ECO_ACTIVE.load(Ordering::Relaxed)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameActivePayload {
    pub active: bool,
    pub game_name: Option<String>,
    pub needs_admin: bool,
    pub gpu_eco: bool,
}

/// Kernel anti-cheat titles where we recommend "Pause & Hide (Anti-Cheat Safe Mode)"
/// rather than prompting the user to elevate CatTyping as Administrator.
#[cfg(any(windows, test))]
const KERNEL_ANTICHEAT_EXES: &[&str] = &[
    "valorant-win64-shipping.exe",
    "deltaforceclient-win64-shipping.exe",
    "df_client.exe",
    "league of legends.exe",
];

/// Pure, unit-testable policy for whether to emit the non-intrusive "elevate as admin" hint.
#[cfg(any(windows, test))]
pub fn should_suggest_admin_elevation(
    exe_path: &str,
    game_detected: bool,
    target_elevated: bool,
    self_elevated: bool,
) -> bool {
    if !game_detected || !target_elevated || self_elevated {
        return false;
    }
    let path_lower = exe_path.trim().replace('/', "\\").to_ascii_lowercase();
    let exe_name = path_lower.rsplit('\\').next().unwrap_or("");
    if exe_name.is_empty() || KERNEL_ANTICHEAT_EXES.contains(&exe_name) {
        return false;
    }
    true
}

/// Known non-game apps (browsers, video players, office, chat, IDEs, streaming tools) that must
/// NEVER count as games even when playing fullscreen video or running hardware acceleration.
#[cfg(any(windows, test))]
const EXCLUDED_EXES: &[&str] = &[
    "cattyping.exe",
    "kurocat.exe",
    "kuro-cat-pet.exe",
    "explorer.exe",
    "searchhost.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "lockapp.exe",
    "applicationframehost.exe",
    "dwm.exe",
    "taskmgr.exe",
    // Browsers
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
    "arc.exe",
    "360chrome.exe",
    "360chromex.exe",
    "qqbrowser.exe",
    "sogouexplorer.exe",
    "quark.exe",
    // Media & video players
    "vlc.exe",
    "potplayermini64.exe",
    "potplayermini.exe",
    "mpv.exe",
    "mpc-hc64.exe",
    "mpc-be64.exe",
    "wmplayer.exe",
    "bilibili.exe",
    "douyin.exe",
    "qiyi.exe",
    "iqiyi.exe",
    "youkumedia.exe",
    "qqlive.exe",
    "cloudmusic.exe",
    "qqmusic.exe",
    "spotify.exe",
    // Office / productivity / chat / streaming
    "powerpnt.exe",
    "winword.exe",
    "excel.exe",
    "wps.exe",
    "wpp.exe",
    "et.exe",
    "acrobat.exe",
    "code.exe",
    "cursor.exe",
    "devenv.exe",
    "idea64.exe",
    "wechat.exe",
    "weixin.exe",
    "qq.exe",
    "tim.exe",
    "dingtalk.exe",
    "feishu.exe",
    "lark.exe",
    "slack.exe",
    "discord.exe",
    "zoom.exe",
    "wemeetapp.exe",
    "obs64.exe",
    "obs32.exe",
    "mstsc.exe",
    "mstscax.exe",
    "windowsterminal.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    // Drawing / 3D / CAD apps (never treat as PC games)
    "photoshop.exe",
    "clipstudiopaint.exe",
    "sai.exe",
    "sai2.exe",
    "krita.exe",
    "medibangpaintpro.exe",
    "firealpaca.exe",
    "illustrator.exe",
    "zbrush.exe",
    "blender.exe",
    "acad.exe",
    "acadlt.exe",
    "zwcad.exe",
    "gcad.exe",
    "revit.exe",
    "sldworks.exe",
    "3dsmax.exe",
    "maya.exe",
    // Game store launchers themselves (should wait until actual game launches)
    "steam.exe",
    "steamwebhelper.exe",
    "epicgameslauncher.exe",
    "wegame.exe",
    "tgp_daemon.exe",
    "riotclientservices.exe",
    "riotclientux.exe",
    "battle.net.exe",
    "hyp.exe",
    "hoyoplay.exe",
    "launcher.exe",
    "upc.exe",
    "eadesktop.exe",
];

/// Popular PC games (MOBA, FPS, Battle Royale, Action/RPG, Gacha, Sandbox, Indie, Rhythm, Party).
#[cfg(any(windows, test))]
const KNOWN_GAME_EXES: &[(&str, &str)] = &[
    // MOBA & Competitive FPS / Battle Royale
    ("league of legends.exe", "League of Legends"),
    ("valorant-win64-shipping.exe", "VALORANT"),
    ("cs2.exe", "Counter-Strike 2"),
    ("csgo.exe", "CS:GO"),
    ("dota2.exe", "Dota 2"),
    ("r5apex.exe", "Apex Legends"),
    ("r5apex_dx12.exe", "Apex Legends"),
    ("tslgame.exe", "PUBG"),
    ("overwatch.exe", "Overwatch"),
    ("narakabladepoint.exe", "Naraka: Bladepoint"),
    ("deltaforceclient-win64-shipping.exe", "Delta Force"),
    ("df_client.exe", "Delta Force"),
    ("crossfire.exe", "CrossFire"),
    ("crossfire_x64.exe", "CrossFire"),
    ("dnf.exe", "DNF"),
    ("rainbowsix.exe", "Rainbow Six Siege"),
    ("rainbowsix_vulkan.exe", "Rainbow Six Siege"),
    ("rainbowsix_be.exe", "Rainbow Six Siege"),
    ("fortniteclient-win64-shipping.exe", "Fortnite"),
    ("cod.exe", "Call of Duty"),
    ("bf2042.exe", "Battlefield 2042"),
    ("deadlock.exe", "Deadlock"),
    ("discovery.exe", "THE FINALS"),
    ("escapefromtarkov.exe", "Escape from Tarkov"),
    ("worldoftanks.exe", "World of Tanks"),
    ("aces.exe", "War Thunder"),
    ("marvel-win64-shipping.exe", "Marvel Rivals"),
    // RPG / Open World / Gacha / Action
    ("genshinimpact.exe", "Genshin Impact"),
    ("yuanshen.exe", "原神"),
    ("starrail.exe", "崩坏：星穹铁道"),
    ("zenlesszonezero.exe", "绝区零"),
    ("honkai3rd.exe", "崩坏3"),
    ("bh3.exe", "崩坏3"),
    ("client-win64-shipping.exe", "鸣潮"),
    ("b1-win64-shipping.exe", "黑神话：悟空"),
    ("eldenring.exe", "Elden Ring"),
    ("sekiro.exe", "Sekiro"),
    ("darksoulsiii.exe", "Dark Souls III"),
    ("cyberpunk2077.exe", "Cyberpunk 2077"),
    ("gta5.exe", "GTA V"),
    ("gta5_enhanced.exe", "GTA V"),
    ("rdr2.exe", "Red Dead Redemption 2"),
    ("witcher3.exe", "The Witcher 3"),
    ("bg3.exe", "Baldur's Gate 3"),
    ("bg3_dx11.exe", "Baldur's Gate 3"),
    ("monsterhunterwilds.exe", "Monster Hunter Wilds"),
    ("monsterhunterworld.exe", "Monster Hunter: World"),
    ("monsterhunterrise.exe", "Monster Hunter Rise"),
    ("palworld-win64-shipping.exe", "Palworld"),
    ("helldivers2.exe", "Helldivers 2"),
    ("wow.exe", "World of Warcraft"),
    ("wowclassic.exe", "WoW Classic"),
    ("ffxiv_dx11.exe", "Final Fantasy XIV"),
    ("diablo iv.exe", "Diablo IV"),
    ("pathofexile.exe", "Path of Exile"),
    ("pathofexile2.exe", "Path of Exile 2"),
    ("pathofexilesteam.exe", "Path of Exile"),
    ("lostark.exe", "Lost Ark"),
    ("jx3client.exe", "剑网3"),
    ("jx3clientx64.exe", "剑网3"),
    ("nsh.exe", "逆水寒"),
    ("hearthstone.exe", "Hearthstone"),
    ("nikke.exe", "NIKKE"),
    ("identityv.exe", "第五人格"),
    ("yys.exe", "阴阳师"),
    // Sandbox / Indie / Rhythm / Strategy / Party
    ("minecraft.windows.exe", "Minecraft"),
    ("robloxplayerbeta.exe", "Roblox"),
    ("osu!.exe", "osu!"),
    ("terraria.exe", "Terraria"),
    ("stardew valley.exe", "Stardew Valley"),
    ("hollow_knight.exe", "Hollow Knight"),
    ("celeste.exe", "Celeste"),
    ("hades.exe", "Hades"),
    ("hades2.exe", "Hades II"),
    ("balatro.exe", "Balatro"),
    ("among us.exe", "Among Us"),
    ("lethal company.exe", "Lethal Company"),
    ("partyanimals.exe", "Party Animals"),
    ("factorio.exe", "Factorio"),
    ("rimworldwin64.exe", "RimWorld"),
    ("civilizationvi.exe", "Civilization VI"),
    ("civilizationvii.exe", "Civilization VII"),
    ("eurotrucks2.exe", "Euro Truck Simulator 2"),
    ("forzahorizon5.exe", "Forza Horizon 5"),
    ("fc24.exe", "EA SPORTS FC 24"),
    ("fc25.exe", "EA SPORTS FC 25"),
    ("nba2k25.exe", "NBA 2K25"),
    ("splitfiction.exe", "Split Fiction"),
    ("ittakestwo.exe", "It Takes Two"),
    ("dontstarve_steam_x64.exe", "Don't Starve Together"),
    ("human.exe", "Human: Fall Flat"),
    ("fallguys_client_game.exe", "Fall Guys"),
    ("rocketleague.exe", "Rocket League"),
    ("deadbydaylight-win64-shipping.exe", "Dead by Daylight"),
    ("phasmophobia.exe", "Phasmophobia"),
    ("rustclient.exe", "Rust"),
    ("valheim.exe", "Valheim"),
    ("subnautica.exe", "Subnautica"),
    ("left4dead2.exe", "Left 4 Dead 2"),
    ("hl2.exe", "Half-Life 2"),
    ("tf_win64.exe", "Team Fortress 2"),
    ("destiny2.exe", "Destiny 2"),
    ("warframe.x64.exe", "Warframe"),
];

#[cfg(any(windows, test))]
const GAME_LIBRARY_PATH_MARKERS: &[&str] = &[
    "\\steamapps\\common\\",
    "\\epic games\\",
    "\\riot games\\",
    "\\wegameapps\\",
    "\\rail_apps\\",
    "\\hoyoplay\\games\\",
    "\\mihoyo\\",
    "\\ubisoft game launcher\\games\\",
    "\\ea games\\",
    "\\xboxgames\\",
    "\\gog galaxy\\games\\",
    "\\blizzard\\",
];

#[cfg(any(windows, test))]
const NON_GAME_HELPER_WORDS: &[&str] = &[
    "launcher",
    "updater",
    "update",
    "crash",
    "reporter",
    "unins",
    "setup",
    "install",
    "redist",
    "vcredist",
    "anticheat",
    "helper",
    "cef",
    "webhelper",
    "config",
    "overlay",
    "patcher",
];

#[cfg(any(windows, test))]
fn clean_display_name(exe_name: &str, window_title: &str) -> String {
    let title = window_title.trim();
    if !title.is_empty() && title.chars().count() <= 48 {
        return title.to_string();
    }
    exe_name
        .trim_end_matches(".exe")
        .trim_end_matches(".EXE")
        .to_string()
}

/// Pure, unit-testable Windows foreground game classifier.
#[cfg(any(windows, test))]
pub fn classify_windows_foreground(
    exe_path: &str,
    window_title: &str,
    is_d3d_fullscreen: bool,
) -> Option<String> {
    let path_lower = exe_path.trim().replace('/', "\\").to_ascii_lowercase();
    let exe_name = path_lower.rsplit('\\').next().unwrap_or("");
    if exe_name.is_empty() {
        return None;
    }

    if EXCLUDED_EXES.contains(&exe_name) || is_heavy_gpu_workstation_exe(exe_name) {
        return None;
    }

    // 1) Exact match against popular PC games
    for &(known_exe, display) in KNOWN_GAME_EXES {
        if exe_name == known_exe {
            return Some(display.to_string());
        }
    }

    // 2) Java Minecraft / modded launchers
    let title_lower = window_title.to_ascii_lowercase();
    if (exe_name == "javaw.exe" || exe_name == "java.exe")
        && (title_lower.contains("minecraft") || title_lower.contains("我的世界"))
    {
        return Some("Minecraft".to_string());
    }

    // 3) Unreal Engine shipping binaries (e.g. `*-Win64-Shipping.exe`, `*-WinGDK-Shipping.exe`)
    if exe_name.ends_with("-win64-shipping.exe")
        || exe_name.ends_with("-wingdk-shipping.exe")
        || exe_name.ends_with("_shipping.exe")
    {
        return Some(clean_display_name(exe_name, window_title));
    }

    // 4) Executable located inside a major game store library directory (excluding helper tools)
    if GAME_LIBRARY_PATH_MARKERS.iter().any(|m| path_lower.contains(m))
        && !NON_GAME_HELPER_WORDS.iter().any(|w| exe_name.contains(w))
    {
        return Some(clean_display_name(exe_name, window_title));
    }

    // 5) DirectX / D3D exclusive fullscreen reported by Windows Shell (excluding browsers/media above)
    if is_d3d_fullscreen && !NON_GAME_HELPER_WORDS.iter().any(|w| exe_name.contains(w)) {
        return Some(clean_display_name(exe_name, window_title));
    }

    None
}

#[cfg(any(target_os = "macos", test))]
pub fn classify_macos_foreground(bundle_id: &str, app_name: &str) -> Option<String> {
    let bid = bundle_id.trim().to_ascii_lowercase();
    let name = app_name.trim();
    let name_lower = name.to_ascii_lowercase();
    if bid.is_empty() && name_lower.is_empty() {
        return None;
    }

    // Exclude drawing apps and heavy CAD/3D tools first (matching Windows & Linux)
    if classify_macos_drawing_app(bundle_id, app_name).is_some()
        || classify_macos_heavy_gpu_app(bundle_id, app_name)
    {
        return None;
    }

    // Exclude system/browsers/media/productivity
    if bid.starts_with("com.apple.")
        || bid.contains("google.chrome")
        || bid.contains("microsoft.edgemac")
        || bid.contains("mozilla.firefox")
        || bid.contains("brave")
        || bid.contains("vscode")
        || bid.contains("wechat")
        || bid.contains("tencent.qq")
        || bid.contains("obsproject")
        || bid.contains("videolan.vlc")
        || bid.contains("iina")
        || bid.contains("com.tienvu.cat")
        || bid.contains("kurocat")
    {
        return None;
    }

    const MAC_GAME_KEYWORDS: &[&str] = &[
        "riotgames",
        "leagueoflegends",
        "blizzard",
        "hearthstone",
        "worldofwarcraft",
        "mihoyo",
        "hoyoverse",
        "genshin",
        "starrail",
        "zenless",
        "wuthering",
        "minecraft",
        "roblox",
        "dota2",
        "csgo",
        "baldursgate3",
        "larian",
        "stardewvalley",
        "hollowknight",
        "hades",
        "balatro",
        "factorio",
        "rimworld",
        "civilization",
        "osu!",
        "cyberpunk",
        "residentevil",
        "deathstranding",
        "nomanssky",
        "liesofp",
        "palworld",
        "valheim",
        "terraria",
        "celeste",
        "slaythespire",
        "deadcells",
        "crossover",
        "whisky",
        "unity.player",
        "unrealengine",
        "valvesoftware.source",
    ];
    if MAC_GAME_KEYWORDS
        .iter()
        .any(|k| bid.contains(k) || name_lower.contains(k))
    {
        return Some(if name.is_empty() { bid } else { name.to_string() });
    }
    None
}

/// Heavy DirectX/OpenGL CAD, BIM, and 3D DCC viewport applications that benefit from CatTyping's
/// automatic 30 FPS GPU/DWM-saving Eco Mode without counting as a game.
#[cfg(any(windows, test))]
const HEAVY_GPU_WORKSTATION_EXES: &[&str] = &[
    "acad.exe",
    "acadlt.exe",
    "acwebbrowser.exe",
    "adcefwebbrowser.exe",
    "zwcad.exe",
    "zwcadm.exe",
    "zw3d.exe",
    "gcad.exe",
    "gstarcad.exe",
    "bricscad.exe",
    "draftsight.exe",
    "nanocad.exe",
    "ncad.exe",
    "caxa.exe",
    "caxacad.exe",
    "caxadraft.exe",
    "cutecad.exe",
    "cutocad.exe",
    "revit.exe",
    "navisworks.exe",
    "archicad.exe",
    "sketchup.exe",
    "civil3d.exe",
    "tarch.exe",
    "sldworks.exe",
    "inventor.exe",
    "ugraf.exe",
    "cnext.exe",
    "xtop.exe",
    "parametric.exe",
    "solidedge.exe",
    "fusion360.exe",
    "rhino.exe",
    "3dsmax.exe",
    "maya.exe",
    "blender.exe",
    "cinema 4d.exe",
    "houdini.exe",
    "houdinifx.exe",
    "zbrush.exe",
    "unrealeditor.exe",
    "ue4editor.exe",
    "unity.exe",
];

/// Distinctive CAD/BIM product family prefixes whose versioned binaries (e.g. `zwcad2024.exe`,
/// `gstarcad2024.exe`, `bricscadv24.exe`, `caxa2024.exe`, `revit2024.exe`) cannot collide with
/// ordinary desktop apps or browsers.
#[cfg(any(windows, test))]
const HEAVY_GPU_WORKSTATION_PREFIXES: &[&str] = &[
    "zwcad",
    "zw3d",
    "gstarcad",
    "bricscad",
    "draftsight",
    "nanocad",
    "caxa",
    "cutecad",
    "cutocad",
    "revit",
    "archicad",
    "sketchup",
    "civil3d",
];

/// Shorter or word-prefix CAD stems that require a version/edition/separator suffix so ordinary
/// apps such as `academy.exe`, `inventory.exe`, `gcadapter.exe`, or `tarchive.exe` never match.
#[cfg(any(windows, test))]
const HEAVY_GPU_VERSIONED_PREFIXES: &[&str] = &[
    "acad",
    "gcad",
    "tarch",
    "inventor",
    "rhino",
];

#[cfg(any(windows, test))]
fn is_cad_version_suffix(rest: &str) -> bool {
    if rest.is_empty() {
        return true;
    }
    let bytes = rest.as_bytes();
    if bytes[0].is_ascii_digit() || matches!(bytes[0], b'_' | b'-' | b' ' | b'.') {
        return true;
    }
    // Version tags such as `v9`, `v24`, `r20`
    if matches!(bytes[0], b'v' | b'r') && bytes.get(1).is_some_and(|b| b.is_ascii_digit()) {
        return true;
    }
    if matches!(rest, "x64" | "x86" | "lt" | "pro" | "3d" | "m" | "view" | "viewer") {
        return true;
    }
    // Edition + version suffixes such as `acadlt2024.exe` or `inventorpro2024.exe`
    for edition in ["lt", "pro"] {
        if let Some(after) = rest.strip_prefix(edition) {
            if !after.is_empty()
                && after
                    .as_bytes()
                    .first()
                    .is_some_and(|b| b.is_ascii_digit() || matches!(b, b'_' | b'-' | b' '))
            {
                return true;
            }
        }
    }
    false
}

#[cfg(any(windows, test))]
pub fn is_heavy_gpu_workstation_exe(exe_name: &str) -> bool {
    let lower = exe_name.trim().to_ascii_lowercase();
    let name = lower.as_str();
    if name.is_empty() {
        return false;
    }
    if HEAVY_GPU_WORKSTATION_EXES.contains(&name) {
        return true;
    }
    let Some(stem) = name.strip_suffix(".exe") else {
        return false;
    };
    if HEAVY_GPU_WORKSTATION_PREFIXES
        .iter()
        .any(|&prefix| stem.starts_with(prefix))
    {
        return true;
    }
    HEAVY_GPU_VERSIONED_PREFIXES.iter().any(|&prefix| {
        stem.strip_prefix(prefix)
            .is_some_and(is_cad_version_suffix)
    })
}

#[cfg(any(windows, test))]
pub fn classify_windows_heavy_gpu_app(exe_path: &str) -> bool {
    let path_lower = exe_path.trim().replace('/', "\\").to_ascii_lowercase();
    let exe_name = path_lower.rsplit('\\').next().unwrap_or("");
    is_heavy_gpu_workstation_exe(exe_name)
}

#[cfg(any(target_os = "macos", test))]
/// Drawing apps never count as games, even fullscreen.
fn classify_macos_drawing_app(bundle_id: &str, app_name: &str) -> Option<&'static str> {
    let bid = bundle_id.trim().to_ascii_lowercase();
    let name = app_name.trim().to_ascii_lowercase();
    const MAC_DRAWING_MARKERS: &[(&str, &str)] = &[
        ("com.adobe.photoshop", "Photoshop"),
        ("jp.co.celsys.clipstudiopaint", "Clip Studio Paint"),
        ("clip studio paint", "Clip Studio Paint"),
        ("org.krita", "Krita"),
        ("com.medibang", "MediBang Paint"),
        ("com.firealpaca", "FireAlpaca"),
        ("com.seriflabs.affinityphoto", "Affinity Photo"),
        ("com.seriflabs.affinitydesigner", "Affinity Designer"),
        ("com.adobe.illustrator", "Illustrator"),
        ("com.pixologic.zbrush", "ZBrush"),
        ("org.blenderfoundation.blender", "Blender"),
        ("live2d", "Live2D Cubism"),
        ("aseprite", "Aseprite"),
        ("sketchbook", "SketchBook"),
    ];
    for &(marker, display) in MAC_DRAWING_MARKERS {
        if bid.contains(marker) || name.contains(marker) {
            return Some(display);
        }
    }
    None
}

#[cfg(any(target_os = "macos", test))]
pub fn classify_macos_heavy_gpu_app(bundle_id: &str, app_name: &str) -> bool {
    let bid = bundle_id.trim().to_ascii_lowercase();
    let name = app_name.trim().to_ascii_lowercase();
    const MAC_HEAVY_GPU_MARKERS: &[&str] = &[
        "org.blenderfoundation.blender",
        "com.autodesk.maya",
        "com.autodesk.autocad",
        "com.autodesk.fusion",
        "com.maxon.cinema4d",
        "com.sidefx.houdini",
        "com.pixologic.zbrush",
        "com.epicgames.unrealeditor",
        "com.unity3d.unityeditor",
        "com.blackmagic-design.davinciresolve",
        "org.godotengine.godot",
        "com.mcneel.rhinoceros",
        "com.sketchup",
        "com.graphisoft.archicad",
        "net.vectorworks",
        "com.shapr3d",
        "com.bambulab.bambu-studio",
        "com.softfever3d.orca-slicer",
        "com.prusa3d.slic3r",
        "org.freecad",
        "org.kicad",
        "com.zwsoft.zwcad",
        "blender",
        "cinema 4d",
        "davinci resolve",
        "rhinoceros",
        "rhino",
        "sketchup",
        "archicad",
        "fusion 360",
        "freecad",
        "kicad",
        "vectorworks",
        "shapr3d",
        "bambu studio",
        "orcaslicer",
        "prusaslicer",
        "zwcad",
        "plasticity",
    ];
    MAC_HEAVY_GPU_MARKERS
        .iter()
        .any(|m| bid.contains(m) || name.contains(m))
}


/// Pure policy for switching Windows global mouse capture to zero-blocking passive Raw Input
/// (`RIDEV_INPUTSINK`) whenever either a PC game OR a heavy DirectX/OpenGL CAD/3D app is active,
/// preventing `WH_MOUSE_LL` from blocking `RawInputThread` on 1000–8000Hz mice.
pub(crate) fn should_use_passive_raw_mouse(game_active: bool, heavy_gpu_active: bool) -> bool {
    game_active || heavy_gpu_active
}

/// Starts a super-lightweight background watcher that detects active PC games for BOTH
/// automatic Game Eco Mode (30 FPS GPU-saving pacing),
/// emitting `kuro-game-active` to the frontend.
pub fn start_game_detection_watcher(
    app: AppHandle,
    _settings: Arc<Mutex<AppSettings>>,
    paused_guard: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        let mut active = false;
        let mut active_name: Option<String> = None;
        let mut active_needs_admin = false;
        let mut clear_streak: u8 = 0;
        let mut gpu_eco = false;
        let mut gpu_eco_clear_streak: u8 = 0;
        let mut last_passive_mouse = false;
        // ~8s Alt-Tab grace window (4 ticks * 2000ms) so quick Alt-Tabs don't flicker Eco Mode
        const CLEAR_GRACE_TICKS: u8 = 4;

        let mut has_scanned_fg = false;
        let mut tick: u32 = 0;

        #[cfg(windows)]
        let mut fg_cache = win_impl::ForegroundCache::default();
        #[cfg(target_os = "macos")]
        let mut last_mac_fg_pid: i32 = 0;

        loop {
            std::thread::sleep(Duration::from_millis(400));
            tick = tick.wrapping_add(1);

            let watcher_enabled = !paused_guard.load(Ordering::Relaxed);

            if !watcher_enabled {
                has_scanned_fg = false;
                if active || gpu_eco {
                    active = false;
                    active_name = None;
                    active_needs_admin = false;
                    clear_streak = 0;
                    gpu_eco = false;
                    gpu_eco_clear_streak = 0;
                    last_passive_mouse = false;
                    GAME_ACTIVE.store(false, Ordering::Relaxed);
                    GPU_ECO_ACTIVE.store(false, Ordering::Relaxed);
                    crate::input::hook::set_passive_raw_input_mode(false);
                    let _ = app.emit(
                        "kuro-game-active",
                        GameActivePayload {
                            active: false,
                            game_name: None,
                            needs_admin: false,
                            gpu_eco: false,
                        },
                    );
                } else if last_passive_mouse {
                    last_passive_mouse = false;
                    crate::input::hook::set_passive_raw_input_mode(false);
                }
                continue;
            }

            // Every 5 ticks (~2000ms) OR immediately on tick 1 / foreground app switch:
            // refresh foreground game + heavy CAD/3D GPU classification.
            let periodic_fg_tick = !has_scanned_fg || tick.is_multiple_of(5);
            #[cfg(windows)]
            let fg_changed = win_impl::foreground_hwnd_changed(&fg_cache);
            #[cfg(target_os = "macos")]
            let fg_changed = mac_impl::foreground_pid_changed(&mut last_mac_fg_pid);
            let run_fg_scan = periodic_fg_tick || fg_changed;
            if run_fg_scan {
                let is_initial_fg_scan = !has_scanned_fg;
                has_scanned_fg = true;
                #[cfg(windows)]
                let (detected, needs_admin, heavy_gpu) =
                    win_impl::detect_foreground_cached(&mut fg_cache);
                #[cfg(target_os = "macos")]
                let (detected, needs_admin, heavy_gpu) = {
                    let (g, h) = mac_impl::detect_foreground();
                    (g, false, h)
                };

                let mut emit_game_update = false;
                if let Some(game_name) = detected {
                    clear_streak = 0;
                    if !active
                        || active_name.as_deref() != Some(game_name.as_str())
                        || active_needs_admin != needs_admin
                    {
                        active = true;
                        active_name = Some(game_name);
                        active_needs_admin = needs_admin;
                        GAME_ACTIVE.store(true, Ordering::Relaxed);
                        emit_game_update = true;
                    }
                } else if active && periodic_fg_tick {
                    clear_streak = clear_streak.saturating_add(1);
                    if clear_streak >= CLEAR_GRACE_TICKS {
                        active = false;
                        active_name = None;
                        active_needs_admin = false;
                        clear_streak = 0;
                        GAME_ACTIVE.store(false, Ordering::Relaxed);
                        emit_game_update = true;
                    }
                }

                if heavy_gpu {
                    gpu_eco_clear_streak = 0;
                    if !gpu_eco {
                        gpu_eco = true;
                        GPU_ECO_ACTIVE.store(true, Ordering::Relaxed);
                        emit_game_update = true;
                    }
                } else if gpu_eco && periodic_fg_tick {
                    gpu_eco_clear_streak = gpu_eco_clear_streak.saturating_add(1);
                    if gpu_eco_clear_streak >= 2 {
                        gpu_eco = false;
                        gpu_eco_clear_streak = 0;
                        GPU_ECO_ACTIVE.store(false, Ordering::Relaxed);
                        emit_game_update = true;
                    }
                }

                let want_passive_mouse = should_use_passive_raw_mouse(active, gpu_eco);
                if is_initial_fg_scan || want_passive_mouse != last_passive_mouse {
                    last_passive_mouse = want_passive_mouse;
                    crate::input::hook::set_passive_raw_input_mode(want_passive_mouse);
                }

                if emit_game_update {
                    let _ = app.emit(
                        "kuro-game-active",
                        GameActivePayload {
                            active,
                            game_name: active_name.clone(),
                            needs_admin: active_needs_admin,
                            gpu_eco: active || gpu_eco,
                        },
                    );
                }
            }

        }
    });
}

#[cfg(windows)]
mod win_impl {
    use super::{
        classify_windows_foreground, classify_windows_heavy_gpu_app,
        should_suggest_admin_elevation,
    };
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{
        BOOL, CloseHandle, ERROR_ACCESS_DENIED, GetLastError, HANDLE,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
    };

    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(
            process_handle: HANDLE,
            desired_access: u32,
            token_handle: *mut HANDLE,
        ) -> BOOL;
        fn GetTokenInformation(
            token_handle: HANDLE,
            token_information_class: u32,
            token_information: *mut c_void,
            token_information_length: u32,
            return_length: *mut u32,
        ) -> BOOL;
    }

    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_ELEVATION_CLASS: u32 = 20;

    #[repr(C)]
    struct TokenElevation {
        token_is_elevated: u32,
    }

    /// Read-only check whether a foreground process runs at a higher privilege level than us.
    /// From a non-elevated (Medium-IL) process, `OpenProcessToken(TOKEN_QUERY)` on a High-IL
    /// (Administrator) process fails with `ERROR_ACCESS_DENIED`, while on a Medium-IL process
    /// it succeeds with `token_is_elevated == 0`.
    unsafe fn is_process_elevated(hproc: HANDLE) -> bool {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(hproc, TOKEN_QUERY, &mut token) == 0 || token.is_null() {
            return GetLastError() == ERROR_ACCESS_DENIED;
        }
        let mut elevation = TokenElevation {
            token_is_elevated: 0,
        };
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TOKEN_ELEVATION_CLASS,
            (&mut elevation as *mut TokenElevation).cast(),
            std::mem::size_of::<TokenElevation>() as u32,
            &mut ret_len,
        );
        let _ = CloseHandle(token);
        ok != 0 && elevation.token_is_elevated != 0
    }

    #[derive(Default)]
    pub struct ForegroundCache {
        last_fg: isize,
        last_d3d_fs: bool,
        last_result: (Option<String>, bool, bool),
    }

    pub fn foreground_hwnd_changed(cache: &ForegroundCache) -> bool {
        let fg = unsafe { GetForegroundWindow() } as isize;
        fg != cache.last_fg
    }

    pub fn detect_foreground_cached(
        cache: &mut ForegroundCache,
    ) -> (Option<String>, bool, bool) {
        unsafe {
            let fg = GetForegroundWindow();
            if fg.is_null() {
                cache.last_fg = 0;
                cache.last_d3d_fs = false;
                cache.last_result = (None, false, false);
                return (None, false, false);
            }

            let mut quns: i32 = 0;
            let is_d3d_fs = SHQueryUserNotificationState(&mut quns) == 0
                && quns == QUNS_RUNNING_D3D_FULL_SCREEN;
            let fg_id = fg as isize;
            if fg_id == cache.last_fg && is_d3d_fs == cache.last_d3d_fs {
                return cache.last_result.clone();
            }

            let mut pid: u32 = 0;
            GetWindowThreadProcessId(fg, &mut pid);
            if pid == 0 {
                cache.last_fg = fg_id;
                cache.last_d3d_fs = is_d3d_fs;
                cache.last_result = (None, false, false);
                return (None, false, false);
            }

            let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if hproc.is_null() {
                cache.last_fg = fg_id;
                cache.last_d3d_fs = is_d3d_fs;
                cache.last_result = (None, false, false);
                return (None, false, false);
            }

            let mut path_buf = [0u16; 512];
            let mut path_len: u32 = path_buf.len() as u32;
            let ok = QueryFullProcessImageNameW(hproc, 0, path_buf.as_mut_ptr(), &mut path_len);
            if ok == 0 || path_len == 0 {
                CloseHandle(hproc);
                cache.last_fg = fg_id;
                cache.last_d3d_fs = is_d3d_fs;
                cache.last_result = (None, false, false);
                return (None, false, false);
            }
            let exe_path = String::from_utf16_lossy(&path_buf[..path_len as usize]);

            let mut title_buf = [0u16; 160];
            let title_len = GetWindowTextW(fg, title_buf.as_mut_ptr(), title_buf.len() as i32);
            let window_title = if title_len > 0 {
                String::from_utf16_lossy(&title_buf[..title_len as usize])
            } else {
                String::new()
            };

            let result = classify_windows_foreground(&exe_path, &window_title, is_d3d_fs);
            let heavy_gpu = classify_windows_heavy_gpu_app(&exe_path);
            let self_elevated = crate::win_is_elevated();
            let target_elevated = if result.is_some() && !self_elevated {
                is_process_elevated(hproc)
            } else {
                false
            };
            CloseHandle(hproc);

            let needs_admin = should_suggest_admin_elevation(
                &exe_path,
                result.is_some(),
                target_elevated,
                self_elevated,
            );

            cache.last_fg = fg_id;
            cache.last_d3d_fs = is_d3d_fs;
            cache.last_result = (result.clone(), needs_admin, heavy_gpu);
            (result, needs_admin, heavy_gpu)
        }
    }
}

#[cfg(target_os = "macos")]
mod mac_impl {
    use super::{classify_macos_foreground, classify_macos_heavy_gpu_app};
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::NSString;
    /// Cheap frontmost PID change probe (~0% CPU) so macOS switches into/out of Game Eco Mode
    /// within ~400ms instead of waiting for the 2000ms periodic scan.
    pub fn foreground_pid_changed(last_pid: &mut i32) -> bool {
        let cur = objc2::rc::autoreleasepool(|_| unsafe {
            let Some(cls) = AnyClass::get(c"NSWorkspace") else {
                return 0;
            };
            let ws: *mut AnyObject = msg_send![cls, sharedWorkspace];
            if ws.is_null() {
                return 0;
            }
            let app: *mut AnyObject = msg_send![ws, frontmostApplication];
            if app.is_null() {
                return 0;
            }
            let pid: i32 = msg_send![app, processIdentifier];
            pid
        });
        if cur != *last_pid {
            *last_pid = cur;
            true
        } else {
            false
        }
    }

    pub fn detect_foreground() -> (Option<String>, bool) {
        objc2::rc::autoreleasepool(|_| unsafe {
            let Some(cls) = AnyClass::get(c"NSWorkspace") else {
                return (None, false);
            };
            let ws: *mut AnyObject = msg_send![cls, sharedWorkspace];
            if ws.is_null() {
                return (None, false);
            }
            let app: *mut AnyObject = msg_send![ws, frontmostApplication];
            if app.is_null() {
                return (None, false);
            }
            let bid_obj: *const NSString = msg_send![app, bundleIdentifier];
            let name_obj: *const NSString = msg_send![app, localizedName];
            let bid = if !bid_obj.is_null() {
                (*bid_obj).to_string()
            } else {
                String::new()
            };
            let name = if !name_obj.is_null() {
                (*name_obj).to_string()
            } else {
                String::new()
            };
            (
                classify_macos_foreground(&bid, &name),
                classify_macos_heavy_gpu_app(&bid, &name),
            )
        })
    }
}


#[cfg(test)]
mod tests {
    use super::{
        classify_macos_drawing_app, classify_macos_foreground, classify_windows_foreground,
        should_suggest_admin_elevation,
    };

    #[test]
    fn recognizes_drawing_apps_and_windows_pen_extra_info() {
        assert_eq!(
            classify_macos_drawing_app("com.adobe.Photoshop", "Adobe Photoshop"),
            Some("Photoshop")
        );
        assert!(classify_macos_foreground("com.adobe.Photoshop", "Adobe Photoshop").is_none());
        // Windows Ink pen signature check (excludes touch bit 0x80 and regular mouse 0)
        assert!(crate::input::hook::is_windows_pen_extra_info(0xFF51_5700));
        assert!(crate::input::hook::is_windows_pen_extra_info(0xFF51_5704));
        assert!(!crate::input::hook::is_windows_pen_extra_info(0xFF51_5780));
        assert!(!crate::input::hook::is_windows_pen_extra_info(0));
    }

    #[test]
    fn suggests_admin_hint_only_for_elevated_non_kernel_anticheat_games() {
        assert!(should_suggest_admin_elevation(
            r"D:\Games\Genshin Impact\YuanShen.exe",
            true,
            true,
            false
        ));
        assert!(!should_suggest_admin_elevation(
            r"D:\Games\Genshin Impact\YuanShen.exe",
            true,
            true,
            true
        ));
        assert!(!should_suggest_admin_elevation(
            r"D:\SteamLibrary\steamapps\common\Hades\Hades.exe",
            true,
            false,
            false
        ));
        assert!(!should_suggest_admin_elevation(
            r"C:\Riot Games\VALORANT\live\ShooterGame\Binaries\Win64\VALORANT-Win64-Shipping.exe",
            true,
            true,
            false
        ));
        assert!(!should_suggest_admin_elevation(
            r"D:\WeGameApps\DeltaForce\DeltaForceClient-Win64-Shipping.exe",
            true,
            true,
            false
        ));
    }

    #[test]
    fn recognizes_known_games_and_engine_paths() {
        assert_eq!(
            classify_windows_foreground(r"C:\Riot Games\VALORANT\live\ShooterGame\Binaries\Win64\VALORANT-Win64-Shipping.exe", "VALORANT  ", false).as_deref(),
            Some("VALORANT")
        );
        assert_eq!(
            classify_windows_foreground(r"D:\Games\Genshin Impact\Genshin Impact Game\YuanShen.exe", "原神", false).as_deref(),
            Some("原神")
        );
        assert_eq!(
            classify_windows_foreground(r"D:\SteamLibrary\steamapps\common\Hollow Knight Silksong\Silksong.exe", "Silksong", false).as_deref(),
            Some("Silksong")
        );
        assert_eq!(
            classify_windows_foreground(r"C:\Program Files\Java\bin\javaw.exe", "Minecraft 1.21.4", false).as_deref(),
            Some("Minecraft")
        );
        assert_eq!(
            classify_windows_foreground(r"D:\Indie\MyCoolGame-Win64-Shipping.exe", "My Cool Game", false).as_deref(),
            Some("My Cool Game")
        );
        // Unknown D3D fullscreen game should be detected
        assert!(
            classify_windows_foreground(r"D:\CustomGames\SpaceRacer.exe", "Space Racer", true).is_some()
        );
    }

    #[test]
    fn rejects_browsers_video_players_office_and_launchers() {
        assert!(classify_windows_foreground(r"C:\Program Files\Google\Chrome\Application\chrome.exe", "YouTube", true).is_none());
        assert!(classify_windows_foreground(r"C:\Program Files\VideoLAN\VLC\vlc.exe", "Movie.mp4", true).is_none());
        assert!(classify_windows_foreground(r"C:\Program Files\Tencent\WeChat\WeChat.exe", "微信", false).is_none());
        assert!(classify_windows_foreground(r"C:\Program Files (x86)\Steam\steam.exe", "Steam", false).is_none());
        assert!(classify_windows_foreground(r"C:\Program Files\Autodesk\AutoCAD 2024\acad.exe", "Drawing1.dwg", true).is_none());
        assert!(super::classify_windows_heavy_gpu_app(r"C:\Program Files\Autodesk\AutoCAD 2024\acad.exe"));
        assert!(super::classify_windows_heavy_gpu_app("ZWCAD.exe"));
        assert!(super::classify_windows_heavy_gpu_app("SLDWORKS.exe"));
        assert!(!super::classify_windows_heavy_gpu_app("chrome.exe"));
        assert!(classify_windows_foreground(r"D:\SteamLibrary\steamapps\common\SomeGame\CrashReporter.exe", "Crash Reporter", false).is_none());
        assert!(classify_windows_foreground(r"C:\Program Files\Java\bin\javaw.exe", "IntelliJ Helper", false).is_none());
        assert!(classify_macos_foreground("com.google.Chrome", "Google Chrome").is_none());
        assert!(classify_macos_foreground("com.riotgames.LeagueOfLegends", "League of Legends").is_some());
        assert!(super::classify_macos_heavy_gpu_app("org.blenderfoundation.blender", "Blender"));
        assert!(!super::classify_macos_heavy_gpu_app("com.google.Chrome", "Google Chrome"));
    }

    #[test]
    fn detects_cad_workstation_exes_and_versioned_families() {
        use super::{classify_windows_heavy_gpu_app, is_heavy_gpu_workstation_exe};

        // Exact CAD / companion binaries
        assert!(is_heavy_gpu_workstation_exe("acwebbrowser.exe"));
        assert!(is_heavy_gpu_workstation_exe("adcefwebbrowser.exe"));
        assert!(is_heavy_gpu_workstation_exe("cutecad.exe"));
        assert!(is_heavy_gpu_workstation_exe("cutocad.exe"));
        assert!(is_heavy_gpu_workstation_exe("caxadraft.exe"));

        // Versioned / family CAD binaries (case-insensitive & full paths)
        assert!(classify_windows_heavy_gpu_app(
            r"C:\Program Files\Autodesk\AutoCAD 2024\acad2024.exe"
        ));
        assert!(classify_windows_heavy_gpu_app("ACADLT2024.EXE"));
        assert!(classify_windows_heavy_gpu_app("zwcad2024.exe"));
        assert!(classify_windows_heavy_gpu_app("gcad2024.exe"));
        assert!(classify_windows_heavy_gpu_app("gcad2025.exe"));
        assert!(classify_windows_heavy_gpu_app("gstarcad2024.exe"));
        assert!(classify_windows_heavy_gpu_app("tarch2014.exe"));
        assert!(classify_windows_heavy_gpu_app("tarch9.exe"));
        assert!(classify_windows_heavy_gpu_app("caxa2024.exe"));
        assert!(classify_windows_heavy_gpu_app("bricscadv24.exe"));
        assert!(classify_windows_heavy_gpu_app("draftsight2024.exe"));
        assert!(classify_windows_heavy_gpu_app("nanocad24.exe"));
        assert!(classify_windows_heavy_gpu_app("revit2024.exe"));
        assert!(classify_windows_heavy_gpu_app("inventor2024.exe"));
        assert!(classify_windows_heavy_gpu_app("inventorview.exe"));

        // Versioned CAD apps must never count as games even in fullscreen
        assert!(
            classify_windows_foreground(r"C:\CAD\acad2024.exe", "Drawing1.dwg", true).is_none()
        );
        assert!(
            classify_windows_foreground(r"C:\CAD\cutecad.exe", "Floorplan.dwg", true).is_none()
        );

        // Negative tests: ordinary apps, browsers, and false-positive word traps
        assert!(!classify_windows_heavy_gpu_app("chrome.exe"));
        assert!(!classify_windows_heavy_gpu_app("notepad.exe"));
        assert!(!classify_windows_heavy_gpu_app("code.exe"));
        assert!(!classify_windows_heavy_gpu_app("msedge.exe"));
        assert!(!classify_windows_heavy_gpu_app("academy.exe"));
        assert!(!classify_windows_heavy_gpu_app("inventory.exe"));
        assert!(!classify_windows_heavy_gpu_app("gcadapter.exe"));
        assert!(!classify_windows_heavy_gpu_app("tarchive.exe"));
        assert!(!classify_windows_heavy_gpu_app("rhinorush.exe"));
        assert!(!classify_windows_heavy_gpu_app(""));
    }


    #[test]
    fn passive_raw_mouse_enables_for_games_and_heavy_gpu_apps() {
        use super::should_use_passive_raw_mouse;

        // Neither game nor heavy CAD/3D app -> normal WH_MOUSE_LL
        assert!(!should_use_passive_raw_mouse(false, false));
        // Active PC game -> zero-blocking passive Raw Input for 1000-8000Hz mice
        assert!(should_use_passive_raw_mouse(true, false));
        // Heavy CAD/3D app only -> passive Raw Input
        assert!(should_use_passive_raw_mouse(false, true));
        // Both active simultaneously (e.g. during Alt-Tab grace window) -> stay passive
        assert!(should_use_passive_raw_mouse(true, true));
    }
}
