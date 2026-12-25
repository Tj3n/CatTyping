//! The synthesised effects, rendered offline to mono buffers: ports of `audio.ts`'s Web Audio graphs
//! (oscillators, gains with automation, one band-pass biquad). Times are seconds from the sound's start.

use std::f64::consts::PI;

pub const SAMPLE_RATE: u32 = 48_000;

/// Which chime an agent event plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Notice {
    Done,
    Waiting,
    Error,
}

/// The effects the cat makes; the typing sounds are samples (see `lib.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Nose boop: a rising squeak, then a small filtered sneeze.
    Boop,
    /// Shaken dizzy: a falling chime with vibrato.
    Dizzy,
    /// Soft thump when the cat lands back from a peek.
    Land,
    Notice(Notice),
}

#[derive(Clone, Copy)]
enum Ev {
    Set(f64, f64),
    Lin(f64, f64),
    Exp(f64, f64),
}

/// An AudioParam's automation: setValueAtTime, linearRampToValueAtTime, exponentialRampToValueAtTime.
struct Param {
    init: f64,
    evs: Vec<Ev>,
}

impl Param {
    fn new(init: f64, evs: &[Ev]) -> Param {
        Param { init, evs: evs.to_vec() }
    }

    fn at(&self, t: f64) -> f64 {
        let (mut t0, mut v0) = (0.0, self.init);
        for &e in &self.evs {
            let (et, ev) = match e {
                Ev::Set(et, ev) | Ev::Lin(et, ev) | Ev::Exp(et, ev) => (et, ev),
            };
            if t < et {
                let k = ((t - t0) / (et - t0)).clamp(0.0, 1.0);
                return match e {
                    Ev::Set(..) => v0,
                    Ev::Lin(..) => v0 + (ev - v0) * k,
                    Ev::Exp(..) => v0 * (ev / v0).powf(k),
                };
            }
            (t0, v0) = (et, ev);
        }
        v0
    }
}

fn len(secs: f64) -> usize {
    (secs * SAMPLE_RATE as f64).round() as usize
}

/// Adds `amp(t) * wave(phase)` to `out` from `start` to `stop`; the phase follows `freq(t)`.
fn osc(out: &mut [f32], start: f64, stop: f64, wave: fn(f64) -> f64, freq: impl Fn(f64) -> f64, amp: &Param) {
    let dt = 1.0 / SAMPLE_RATE as f64;
    let mut phase = 0.0;
    for i in len(start)..len(stop).min(out.len()) {
        let t = i as f64 * dt;
        out[i] += (amp.at(t) * wave(phase)) as f32;
        phase += 2.0 * PI * freq(t) * dt;
    }
}

fn sine(p: f64) -> f64 {
    p.sin()
}

fn triangle(p: f64) -> f64 {
    (2.0 / PI) * p.sin().asin()
}

/// xorshift64*, enough for the sneeze's noise.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }

    /// Uniform in [0, 1).
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn range(&mut self, min: f64, max: f64) -> f64 {
        min + self.next() * (max - min)
    }
}

pub fn render(effect: Effect, rng: &mut Rng) -> Vec<f32> {
    match effect {
        Effect::Boop => boop(rng),
        Effect::Dizzy => dizzy(),
        Effect::Land => land(),
        Effect::Notice(n) => notice(n),
    }
}

fn boop(rng: &mut Rng) -> Vec<f32> {
    let mut out = vec![0.0; len(0.44)];
    let freq = Param::new(520.0, &[Ev::Set(0.0, 520.0), Ev::Exp(0.045, 780.0), Ev::Exp(0.11, 420.0)]);
    let amp = Param::new(1.0, &[Ev::Set(0.0, 0.0001), Ev::Lin(0.014, 0.075), Ev::Exp(0.12, 0.0001)]);
    osc(&mut out, 0.0, 0.14, sine, |t| freq.at(t), &amp);

    // The sneeze: decaying noise through a band-pass sweeping 2400 -> 1100 Hz, Q 1.4, from 0.30 s.
    let s0 = len(0.30);
    let n = len(0.14);
    let bp = Param::new(2400.0, &[Ev::Set(0.0, 2400.0), Ev::Exp(0.11, 1100.0)]);
    let gain = Param::new(1.0, &[Ev::Set(0.0, 0.0001), Ev::Lin(0.015, 0.085), Ev::Exp(0.12, 0.0001)]);
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    for i in 0..n.min(out.len() - s0) {
        let t = i as f64 / SAMPLE_RATE as f64;
        let x = (rng.next() * 2.0 - 1.0) * (-(i as f64) / (n as f64 * 0.45)).exp();
        let w0 = 2.0 * PI * bp.at(t) / SAMPLE_RATE as f64;
        let alpha = w0.sin() / (2.0 * 1.4);
        let a0 = 1.0 + alpha;
        let y = (alpha * x - alpha * x2 + 2.0 * w0.cos() * y1 - (1.0 - alpha) * y2) / a0;
        (x2, x1, y2, y1) = (x1, x, y1, y);
        out[s0 + i] += (y * gain.at(t)) as f32;
    }
    out
}

fn dizzy() -> Vec<f32> {
    let dur = 0.48;
    let mut out = vec![0.0; len(dur + 0.02)];
    let freq = Param::new(
        610.0,
        &[Ev::Set(0.0, 610.0), Ev::Exp(0.16, 410.0), Ev::Exp(0.28, 490.0), Ev::Exp(dur, 320.0)],
    );
    let depth = Param::new(34.0, &[Ev::Set(0.0, 34.0), Ev::Exp(dur, 14.0)]);
    let amp = Param::new(
        1.0,
        &[Ev::Set(0.0, 0.0001), Ev::Lin(0.035, 0.052), Ev::Set(0.26, 0.044), Ev::Exp(dur, 0.0001)],
    );
    // A 12.5 Hz sine LFO added to the frequency, its depth falling 34 -> 14 Hz.
    osc(&mut out, 0.0, dur + 0.02, sine, |t| freq.at(t) + (2.0 * PI * 12.5 * t).sin() * depth.at(t), &amp);
    out
}

fn land() -> Vec<f32> {
    let mut out = vec![0.0; len(0.125)];
    let freq = Param::new(165.0, &[Ev::Set(0.0, 165.0), Ev::Exp(0.095, 88.0)]);
    let amp = Param::new(1.0, &[Ev::Set(0.0, 0.0001), Ev::Lin(0.012, 0.08), Ev::Exp(0.11, 0.0001)]);
    osc(&mut out, 0.0, 0.125, sine, |t| freq.at(t), &amp);
    out
}

fn notice(kind: Notice) -> Vec<f32> {
    // (frequency, delay, duration, gain)
    let notes: &[(f64, f64, f64, f64)] = match kind {
        Notice::Done => &[(587.33, 0.0, 0.16, 0.085), (880.0, 0.095, 0.24, 0.095)],
        Notice::Waiting => &[(659.25, 0.0, 0.22, 0.075)],
        Notice::Error => &[(311.13, 0.0, 0.14, 0.075), (246.94, 0.11, 0.20, 0.075)],
    };
    let wave = if kind == Notice::Error { triangle } else { sine };
    let end = notes.iter().map(|n| n.1 + n.2 + 0.02).fold(0.0, f64::max);
    let mut out = vec![0.0; len(end)];
    for &(f, d, dur, g) in notes {
        let amp = Param::new(1.0, &[Ev::Set(d, 0.0001), Ev::Lin(d + 0.018, g), Ev::Exp(d + dur, 0.0001)]);
        osc(&mut out, d, d + dur + 0.02, wave, |_| f, &amp);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(b: &[f32]) -> f32 {
        b.iter().fold(0.0, |m, s| m.max(s.abs()))
    }

    #[test]
    fn param_follows_web_audio_automation() {
        let p = Param::new(1.0, &[Ev::Set(0.0, 0.0001), Ev::Lin(0.1, 0.5), Ev::Set(0.2, 0.4), Ev::Exp(0.3, 0.004)]);
        assert!((p.at(0.05) - 0.25005).abs() < 1e-9);
        assert_eq!(p.at(0.15), 0.5);
        assert_eq!(p.at(0.2), 0.4);
        assert!((p.at(0.25) - 0.04).abs() < 1e-9);
        assert_eq!(p.at(1.0), 0.004);
    }

    #[test]
    fn effects_have_the_lengths_and_levels_of_the_web_audio_graphs() {
        let all = [
            (Effect::Boop, 0.44, 0.075),
            (Effect::Dizzy, 0.50, 0.052),
            (Effect::Land, 0.125, 0.08),
            (Effect::Notice(Notice::Done), 0.355, 0.095),
            (Effect::Notice(Notice::Waiting), 0.24, 0.075),
            (Effect::Notice(Notice::Error), 0.33, 0.075),
        ];
        for (e, secs, gain) in all {
            let b = render(e, &mut Rng::new(7));
            assert_eq!(b.len(), len(secs), "{e:?}");
            assert!(b.iter().all(|s| s.is_finite()), "{e:?}");
            let p = peak(&b);
            assert!(p > gain as f32 * 0.8 && p <= gain as f32 * 1.02, "{e:?} peak {p}");
            assert!(peak(&b[b.len() - 50..]) < 0.002, "{e:?} ends silent");
        }
    }

    #[test]
    fn boop_sneeze_is_heard_and_deterministic() {
        let a = render(Effect::Boop, &mut Rng::new(3));
        assert_eq!(a, render(Effect::Boop, &mut Rng::new(3)));
        let sneeze = peak(&a[len(0.30)..]);
        assert!(sneeze > 0.005 && sneeze < 0.085, "sneeze peak {sneeze}");
    }
}
