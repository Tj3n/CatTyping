//! The keyboard push scene's beats (cat2dScenes.ts pushBeats), shared by the 3D model and, later, the 2D one.

/// Push scenes this long first push the keyboard partly out and pull it back, then push it out until it falls.
pub const PUSH_PULL_MIN_MS: f64 = 25_000.0;
/// What a long scene leaves for the slide, tip and fall after the hard push.
pub const PUSH_FALL_MS: f64 = 4500.0;

/// One paw stroke of a long scene's partial push and pull back: it lands 350 ms before `at`, slides the keyboard from
/// `from` to `to` (fractions of the partial push's distance) in `ms`, and lifts off in the next 400 ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PushStroke {
    pub at: f64,
    pub ms: f64,
    pub from: f64,
    pub to: f64,
}

/// Beats of a push scene: `nudges` (the last one is the hard push) with a stare of `pause_ms` between them, the first
/// starting `first_at` ms in, after the long scenes' `strokes` (else none).
#[derive(Clone, Debug, PartialEq)]
pub struct PushBeats {
    pub nudges: usize,
    pub pause_ms: f64,
    pub first_at: f64,
    pub strokes: Vec<PushStroke>,
}

/// pushBeats for a scene `len_ms` long.
pub fn push_beats(len_ms: f64) -> PushBeats {
    if len_ms < PUSH_PULL_MIN_MS {
        let nudges = if len_ms < 20_000.0 { 3 } else { 4 };
        let pause_ms = 3000f64.min(1000f64.max((len_ms - 7200.0 - 1400.0 * nudges as f64 - 1000.0) / (nudges as f64 - 1.0)));
        return PushBeats { nudges, pause_ms, first_at: 3000.0, strokes: Vec::new() };
    }
    // Look at the keyboard and the viewer 3 s; two nudges push it partly out; a 1.8 s stare; two slow 1.4 s pulls
    // 0.5 s apart drag it back near home; a 1.2 s stare; then the nudges and the hard push, the fall, the peer and
    // the look back. What is left goes to the stares between nudges.
    let free = len_ms - 3000.0 - 2.0 * 1400.0 - 1800.0 - 2.0 * 1800.0 - 500.0 - 1200.0 - 700.0 - PUSH_FALL_MS - 3200.0;
    let nudges = if free >= 2.0 * 1400.0 + 3.0 * 1000.0 { 3 } else { 2 };
    let pause_ms = 3000f64.min((free - 1400.0 * (nudges as f64 - 1.0)) / nudges as f64);
    let out2 = 3000.0 + 1400.0 + pause_ms;
    let pull1 = out2 + 1400.0 + 1800.0;
    let pull2 = pull1 + 1800.0 + 500.0;
    let strokes = vec![
        PushStroke { at: 3000.0, ms: 1000.0, from: 0.0, to: 0.5 },
        PushStroke { at: out2, ms: 1000.0, from: 0.5, to: 1.0 },
        PushStroke { at: pull1, ms: 1400.0, from: 1.0, to: 0.55 },
        PushStroke { at: pull2, ms: 1400.0, from: 0.55, to: 0.1 },
    ];
    PushBeats { nudges, pause_ms, first_at: pull2 + 1800.0 + 1200.0, strokes }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_and_long_scenes_get_the_js_beats() {
        // Values from cat2dScenes.ts pushBeats.
        assert_eq!(push_beats(18_000.0), PushBeats { nudges: 3, pause_ms: 2800.0, first_at: 3000.0, strokes: vec![] });
        assert_eq!(push_beats(22_000.0).nudges, 4);
        let long = push_beats(30_000.0);
        assert_eq!((long.nudges, long.strokes.len()), (3, 4));
        assert_eq!(long.strokes[1].at, 3000.0 + 1400.0 + long.pause_ms);
    }
}
