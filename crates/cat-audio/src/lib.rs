//! K54 P4: the cat's sounds in Rust, replacing `audio.ts`'s Web Audio graph. Typing and mouse clicks are mp3
//! samples; the cat's effects are synthesised (`synth.rs`). One thread owns the output stream: it opens on the first
//! sound, follows a change of the default device, and closes after a quiet spell so an idle cat costs nothing.

mod synth;

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime};

use rodio::buffer::SamplesBuffer;
use rodio::source::ChannelVolume;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Source};

pub use synth::{Effect, Notice};
use synth::Rng;

/// What the app asks for; the JSON shape the `play_sound` command takes.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Sound {
    /// `pan` in [-1, 1] from the key's place on the board.
    KeyDown { vk: u32, #[serde(default)] pan: f32 },
    KeyUp { vk: u32, #[serde(default)] pan: f32 },
    /// `alt`: the right or middle button.
    MouseDown { #[serde(default)] alt: bool },
    MouseUp,
    Boop,
    Dizzy,
    Land,
    Notice { notice: Notice },
    /// K59: a reminder is due; the recorded meow `MEOWS[n]`. cat-core picks `n` and keeps the mouth open as long.
    Meow { #[serde(default)] n: usize },
}

impl Sound {
    fn is_typing(self) -> bool {
        matches!(self, Sound::KeyDown { .. } | Sound::KeyUp { .. } | Sound::MouseDown { .. } | Sound::MouseUp)
    }
}

/// Settings changes; fields left out keep their value.
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioPatch {
    pub volume: Option<f32>,
    pub muted: Option<bool>,
    /// The cat's own sounds (setting `soundEnabled`).
    pub enabled: Option<bool>,
    /// Typing and mouse clicks (setting `typingSoundEnabled`).
    pub typing: Option<bool>,
}

/// Closes the output after this much silence; the next sound opens it again (on the device of the moment).
/// An open one costs coreaudiod about 3 % of a core.
const IDLE_CLOSE: Duration = Duration::from_secs(10);
/// How often a playing stream checks that the default output device is still the one it opened.
const DEVICE_CHECK: Duration = Duration::from_secs(2);

pub struct AudioEngine {
    tx: Sender<(Sound, f32)>,
    volume: AtomicU32,
    muted: AtomicBool,
    enabled: AtomicBool,
    typing: AtomicBool,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioEngine {
    /// Starts the audio thread; nothing touches the device until the first sound.
    pub fn new() -> AudioEngine {
        let (tx, rx) = channel::<(Sound, f32)>();
        let _ = std::thread::Builder::new().name("cat-audio".into()).spawn(move || {
            let seed = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            let mut voices = Voices::new(seed);
            let mut out: Option<Output> = None;
            loop {
                let msg = match &out {
                    Some(_) => rx.recv_timeout(IDLE_CLOSE),
                    None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
                };
                match msg {
                    Ok((sound, volume)) => {
                        let source = voices.source(sound, volume);
                        play(&mut out, source);
                    }
                    Err(RecvTimeoutError::Timeout) => out = None,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });
        AudioEngine {
            tx,
            volume: AtomicU32::new(1f32.to_bits()),
            muted: AtomicBool::new(false),
            enabled: AtomicBool::new(true),
            typing: AtomicBool::new(false),
        }
    }

    pub fn set(&self, p: AudioPatch) {
        if let Some(v) = p.volume.filter(|v| v.is_finite()) {
            self.volume.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }
        if let Some(m) = p.muted {
            self.muted.store(m, Ordering::Relaxed);
        }
        if let Some(e) = p.enabled {
            self.enabled.store(e, Ordering::Relaxed);
        }
        if let Some(t) = p.typing {
            self.typing.store(t, Ordering::Relaxed);
        }
    }

    /// Plays `sound` unless muted or switched off; never blocks, never fails.
    pub fn play(&self, sound: Sound) {
        if let Some(volume) = self.volume_for(sound) {
            let _ = self.tx.send((sound, volume));
        }
    }

    /// The volume `sound` plays at, or None when muted or switched off.
    fn volume_for(&self, sound: Sound) -> Option<f32> {
        let volume = f32::from_bits(self.volume.load(Ordering::Relaxed));
        let on = match sound {
            // K59: the meow has its own setting (`reminderMeow`), which the app checks before it asks for one.
            Sound::Meow { .. } => true,
            s if s.is_typing() => self.typing.load(Ordering::Relaxed),
            _ => self.enabled.load(Ordering::Relaxed),
        };
        (on && !self.muted.load(Ordering::Relaxed) && volume > 0.001).then_some(volume)
    }
}

struct Output {
    _stream: OutputStream,
    handle: OutputStreamHandle,
    device: Option<String>,
    checked: Instant,
}

/// macOS keeps the computer awake while a process has an output stream open, and ours stays open for a while after the
/// last sound. The cat's sounds are no reason to: CoreAudio takes this process's word for that.
#[cfg(target_os = "macos")]
mod sleep {
    use std::ffi::c_void;

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[link(name = "CoreAudio", kind = "framework")]
    extern "C" {
        fn AudioObjectSetPropertyData(id: u32, addr: *const Address, qual_size: u32, qual: *const c_void, size: u32, data: *const c_void) -> i32;
        #[cfg(test)]
        fn AudioObjectGetPropertyData(id: u32, addr: *const Address, qual_size: u32, qual: *const c_void, size: *mut u32, data: *mut c_void) -> i32;
    }

    /// kAudioObjectSystemObject.
    const SYSTEM: u32 = 1;
    /// kAudioHardwarePropertySleepingIsAllowed, for this process only.
    const ADDR: Address = Address { selector: u32::from_be_bytes(*b"slep"), scope: u32::from_be_bytes(*b"glob"), element: 0 };

    /// If it fails, the computer stays awake a little longer, as before.
    pub fn allow() {
        let on = 1u32;
        // SAFETY: a u32 property from a u32.
        unsafe { AudioObjectSetPropertyData(SYSTEM, &ADDR, 0, std::ptr::null(), 4, (&on as *const u32).cast()) };
    }

    #[cfg(test)]
    #[test]
    fn the_sounds_let_the_computer_sleep() {
        allow();
        let (mut on, mut size) = (0u32, 4u32);
        // SAFETY: a u32 property into a u32.
        let st = unsafe { AudioObjectGetPropertyData(SYSTEM, &ADDR, 0, std::ptr::null(), &mut size, (&mut on as *mut u32).cast()) };
        assert_eq!((st, on), (0, 1));
    }
}

fn default_device() -> Option<String> {
    use rodio::cpal::traits::HostTrait;
    use rodio::DeviceTrait;
    rodio::cpal::default_host().default_output_device().and_then(|d| d.name().ok())
}

fn open() -> Option<Output> {
    #[cfg(target_os = "macos")]
    sleep::allow();
    let (stream, handle) = OutputStream::try_default().ok()?;
    Some(Output { _stream: stream, handle, device: default_device(), checked: Instant::now() })
}

/// Plays on the open stream, reopening it when the default device changed or playing failed. No device: silent.
fn play(out: &mut Option<Output>, source: Option<Box<dyn Source<Item = f32> + Send>>) {
    let Some(source) = source else { return };
    if let Some(o) = out.as_mut() {
        if o.checked.elapsed() >= DEVICE_CHECK {
            o.checked = Instant::now();
            if default_device() != o.device {
                *out = None;
            }
        }
    }
    if out.is_none() {
        *out = open();
    }
    if let Some(o) = out.as_ref() {
        if o.handle.play_raw(source).is_err() {
            *out = None;
        }
    }
}

/// The mp3 samples, by the slot names `audio.ts` used, then K59's meows (sources in `assets/SOURCES.md`).
const SAMPLES: [(&str, &[u8]); 26] = [
    ("k0", include_bytes!("../assets/k0.mp3")),
    ("k1", include_bytes!("../assets/k1.mp3")),
    ("k2", include_bytes!("../assets/k2.mp3")),
    ("k3", include_bytes!("../assets/k3.mp3")),
    ("k4", include_bytes!("../assets/k4.mp3")),
    ("k5", include_bytes!("../assets/k5.mp3")),
    ("k6", include_bytes!("../assets/k6.mp3")),
    ("k7", include_bytes!("../assets/k7.mp3")),
    ("up0", include_bytes!("../assets/up0.mp3")),
    ("up1", include_bytes!("../assets/up1.mp3")),
    ("up2", include_bytes!("../assets/up2.mp3")),
    ("up3", include_bytes!("../assets/up3.mp3")),
    ("space0", include_bytes!("../assets/space0.mp3")),
    ("space1", include_bytes!("../assets/space1.mp3")),
    ("space_up", include_bytes!("../assets/space_up.mp3")),
    ("enter", include_bytes!("../assets/enter.mp3")),
    ("enter_up", include_bytes!("../assets/enter_up.mp3")),
    ("backspace", include_bytes!("../assets/backspace.mp3")),
    ("mouse_down0", include_bytes!("../assets/mouse_down0.mp3")),
    ("mouse_down1", include_bytes!("../assets/mouse_down1.mp3")),
    ("mouse_up0", include_bytes!("../assets/mouse_up0.mp3")),
    ("meow0", include_bytes!("../assets/meow0.mp3")),
    ("meow1", include_bytes!("../assets/meow1.mp3")),
    ("meow2", include_bytes!("../assets/meow2.mp3")),
    ("meow3", include_bytes!("../assets/meow3.mp3")),
    ("meow4", include_bytes!("../assets/meow4.mp3")),
];

const KEY_DOWN: [&str; 8] = ["k0", "k1", "k2", "k3", "k4", "k5", "k6", "k7"];
const KEY_UP: [&str; 4] = ["up0", "up1", "up2", "up3"];
/// In the order of cat-core's `MEOW_MS`, which holds their lengths.
const MEOWS: [&str; 5] = ["meow0", "meow1", "meow2", "meow3", "meow4"];
/// The meows are levelled to about -20 dB; this sits them a little above the typing clicks.
const MEOW_GAIN: f64 = 0.8;

/// A sample's first channel, from its first sound on.
struct Clip {
    rate: u32,
    data: Vec<f32>,
}

fn decode(bytes: &'static [u8]) -> Option<Clip> {
    let d = Decoder::new(Cursor::new(bytes)).ok()?;
    let (ch, rate) = (d.channels().max(1) as usize, d.sample_rate());
    let data: Vec<f32> = d.convert_samples::<f32>().step_by(ch).collect();
    let start = lead_in(&data, rate);
    Some(Clip { rate, data: data[start..].to_vec() })
}

/// Where the sound starts: skips up to 60 ms under 0.008, keeping 2 samples before (audio.ts trimLeadingSilence).
fn lead_in(raw: &[f32], rate: u32) -> usize {
    let max_skip = raw.len().saturating_sub(64).min((rate as f64 * 0.06) as usize);
    let mut start = 0;
    while start < max_skip && raw[start].abs() < 0.008 {
        start += 1;
    }
    let start = start.saturating_sub(2);
    if start <= 4 || raw.len() - start < 64 {
        0
    } else {
        start
    }
}

/// Web Audio's StereoPannerNode on a mono input; a centred sound skips the panner, as in audio.ts.
fn pan_gains(pan: f32) -> Option<[f32; 2]> {
    let pan = pan.clamp(-0.38, 0.38);
    if pan.abs() <= 0.001 {
        return None;
    }
    let x = (pan as f64 + 1.0) / 2.0 * std::f64::consts::FRAC_PI_2;
    Some([x.cos() as f32, x.sin() as f32])
}

/// The audio thread's state: decoded samples, the round-robin counters, the random gain and rate.
struct Voices {
    clips: Option<HashMap<&'static str, Clip>>,
    rng: Rng,
    key_down: usize,
    key_up: usize,
    space: usize,
}

impl Voices {
    fn new(seed: u64) -> Voices {
        Voices { clips: None, rng: Rng::new(seed), key_down: 0, key_up: 0, space: 0 }
    }

    /// The sample slot, gain, playback rate and pan of a typing sound (audio.ts playKeyDown and friends).
    fn typing(&mut self, sound: Sound) -> (&'static str, f64, f64, f32) {
        let jitter = |r: &mut Rng| r.range(0.985, 1.015);
        match sound {
            Sound::KeyDown { vk, pan } => {
                let slot = match vk {
                    0x20 => {
                        self.space += 1;
                        if self.space % 2 == 1 { "space0" } else { "space1" }
                    }
                    0x0d | 0x10d => "enter",
                    0x08 => "backspace",
                    _ => {
                        self.key_down += 1;
                        KEY_DOWN[(self.key_down - 1) % KEY_DOWN.len()]
                    }
                };
                (slot, 0.58 * self.rng.range(0.93, 1.05), jitter(&mut self.rng), pan)
            }
            Sound::KeyUp { vk, pan } => {
                let slot = match vk {
                    0x20 => "space_up",
                    0x0d | 0x10d => "enter_up",
                    _ => {
                        self.key_up += 1;
                        KEY_UP[(self.key_up - 1) % KEY_UP.len()]
                    }
                };
                (slot, 0.52 * self.rng.range(0.93, 1.05), jitter(&mut self.rng), pan)
            }
            Sound::MouseDown { alt } => {
                let rate = if alt { self.rng.range(0.96, 0.99) } else { jitter(&mut self.rng) };
                let slot = if alt { "mouse_down1" } else { "mouse_down0" };
                (slot, 0.44 * self.rng.range(0.94, 1.04), rate, 0.24)
            }
            _ => ("mouse_up0", 0.48 * self.rng.range(0.94, 1.04), jitter(&mut self.rng), 0.24),
        }
    }

    fn source(&mut self, sound: Sound, volume: f32) -> Option<Box<dyn Source<Item = f32> + Send>> {
        let effect = match sound {
            Sound::Boop => Some(Effect::Boop),
            Sound::Dizzy => Some(Effect::Dizzy),
            Sound::Land => Some(Effect::Land),
            Sound::Notice { notice } => Some(Effect::Notice(notice)),
            _ => None,
        };
        if let Some(e) = effect {
            let data = synth::render(e, &mut self.rng);
            return Some(Box::new(SamplesBuffer::new(1, synth::SAMPLE_RATE, data).amplify(volume)));
        }
        let (slot, gain, rate, pan) = match sound {
            Sound::Meow { n } => (MEOWS[n % MEOWS.len()], MEOW_GAIN, 1.0, 0.0),
            _ => self.typing(sound),
        };
        let clips = self
            .clips
            .get_or_insert_with(|| SAMPLES.iter().filter_map(|&(n, b)| Some((n, decode(b)?))).collect());
        let clip = clips.get(slot)?;
        let src = SamplesBuffer::new(1, clip.rate, clip.data.clone()).speed(rate as f32).amplify(gain as f32 * volume);
        Some(match pan_gains(pan) {
            Some(g) => Box::new(ChannelVolume::new(src, g.to_vec())),
            None => Box::new(src),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sample_decodes_and_starts_at_its_sound() {
        for (name, bytes) in SAMPLES {
            let c = decode(bytes).unwrap_or_else(|| panic!("{name} does not decode"));
            assert!(c.data.len() > 200, "{name}: {} samples", c.data.len());
            assert!(c.data[..8].iter().any(|s| s.abs() >= 0.004) || lead_in(&c.data, c.rate) == 0, "{name}");
        }
    }

    #[test]
    fn lead_in_skips_quiet_samples_but_keeps_two() {
        let mut raw = vec![0.0; 100];
        raw.extend(vec![0.5; 200]);
        assert_eq!(lead_in(&raw, 48_000), 98);
        assert_eq!(lead_in(&[0.0; 50], 48_000), 0);
        let mut short = vec![0.0; 3];
        short.extend(vec![0.5; 200]);
        assert_eq!(lead_in(&short, 48_000), 0);
    }

    #[test]
    fn slots_follow_audio_ts() {
        let mut v = Voices::new(1);
        let down = |v: &mut Voices, vk| v.typing(Sound::KeyDown { vk, pan: 0.0 }).0;
        assert_eq!([down(&mut v, 0x41), down(&mut v, 0x42), down(&mut v, 0x20), down(&mut v, 0x20)], ["k0", "k1", "space0", "space1"]);
        assert_eq!([down(&mut v, 0x0d), down(&mut v, 0x10d), down(&mut v, 0x08), down(&mut v, 0x43)], ["enter", "enter", "backspace", "k2"]);
        let up = |v: &mut Voices, vk| v.typing(Sound::KeyUp { vk, pan: 0.0 }).0;
        assert_eq!([up(&mut v, 0x41), up(&mut v, 0x20), up(&mut v, 0x0d), up(&mut v, 0x41)], ["up0", "space_up", "enter_up", "up1"]);
        let (slot, gain, rate, pan) = v.typing(Sound::MouseDown { alt: true });
        assert_eq!((slot, pan), ("mouse_down1", 0.24));
        assert!((0.44 * 0.94..=0.44 * 1.04).contains(&gain) && (0.96..=0.99).contains(&rate));
        assert_eq!(v.typing(Sound::MouseUp).0, "mouse_up0");
    }

    #[test]
    fn pan_is_equal_power_and_clamped() {
        assert_eq!(pan_gains(0.0), None);
        let [l, r] = pan_gains(1.0).unwrap();
        assert_eq!([l, r], pan_gains(0.38).unwrap());
        assert!(r > l && ((l * l + r * r) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn sound_json_matches_the_webview() {
        let s: Sound = serde_json::from_str(r#"{"kind":"keyDown","vk":65,"pan":-0.2}"#).unwrap();
        assert_eq!(s, Sound::KeyDown { vk: 65, pan: -0.2 });
        let s: Sound = serde_json::from_str(r#"{"kind":"notice","notice":"waiting"}"#).unwrap();
        assert_eq!(s, Sound::Notice { notice: Notice::Waiting });
        let s: Sound = serde_json::from_str(r#"{"kind":"mouseDown"}"#).unwrap();
        assert_eq!(s, Sound::MouseDown { alt: false });
        assert_eq!(serde_json::from_str::<Sound>(r#"{"kind":"meow"}"#).unwrap(), Sound::Meow { n: 0 });
        assert_eq!(serde_json::from_str::<Sound>(r#"{"kind":"meow","n":3}"#).unwrap(), Sound::Meow { n: 3 });
        let p: AudioPatch = serde_json::from_str(r#"{"volume":0.5,"typing":true}"#).unwrap();
        assert_eq!((p.volume, p.typing, p.muted), (Some(0.5), Some(true), None));
    }

    #[test]
    fn muted_or_off_sends_nothing_and_no_device_never_panics() {
        let e = AudioEngine::new();
        e.play(Sound::KeyDown { vk: 65, pan: 0.0 }); // typing off by default
        e.set(AudioPatch { volume: Some(f32::NAN), muted: Some(true), ..Default::default() });
        e.play(Sound::Boop);
        assert_eq!(f32::from_bits(e.volume.load(Ordering::Relaxed)), 1.0);
        let mut v = Voices::new(2);
        assert!(v.source(Sound::Land, 0.5).is_some());
        assert!(v.source(Sound::KeyDown { vk: 65, pan: 0.3 }, 0.5).is_some());
    }

    #[test]
    fn the_meow_ignores_the_cat_sound_switch_but_not_mute() {
        let e = AudioEngine::new();
        e.set(AudioPatch { enabled: Some(false), volume: Some(0.4), ..Default::default() });
        assert_eq!(e.volume_for(Sound::Boop), None);
        assert_eq!(e.volume_for(Sound::Meow { n: 2 }), Some(0.4));
        e.set(AudioPatch { muted: Some(true), ..Default::default() });
        assert_eq!(e.volume_for(Sound::Meow { n: 2 }), None);
    }

    #[test]
    fn each_meow_lasts_as_long_as_cat_core_keeps_the_mouth_open() {
        let mut v = Voices::new(3);
        assert_eq!(MEOWS.len(), cat_core::behaviour::MEOW_MS.len());
        for (n, ms) in cat_core::behaviour::MEOW_MS.into_iter().enumerate() {
            let d = v.source(Sound::Meow { n }, 0.5).and_then(|s| s.total_duration()).expect("decodes").as_secs_f64() * 1000.0;
            assert!((d - ms).abs() < 80.0, "meow{n}: {d:.0} ms, MEOW_MS says {ms}");
        }
    }
}
