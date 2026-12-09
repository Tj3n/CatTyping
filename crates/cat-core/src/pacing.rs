//! Frame pacing: how long to wait for the next frame (cat3dMap.ts `frameGap3dMs`).

/// cat3dMap.ts `frameGap3dMs`: the wait after a frame, from the active frame time and what the cat is doing.
pub fn frame_gap_ms(active_ms: f64, scene: bool, quiet: bool, asleep_for_ms: Option<f64>, pointer_only: bool) -> f64 {
    if scene {
        return active_ms.max(33.0);
    }
    if quiet {
        return match asleep_for_ms {
            None => 66.0,
            Some(ms) if ms < 3000.0 => 125.0,
            Some(_) => 250.0,
        };
    }
    if pointer_only { active_ms.max(33.0) } else { active_ms }
}

/// The active frame time for the fps cap setting (0 = uncapped), never under 16 ms.
pub fn active_ms_for_cap(cap: u32) -> f64 {
    if cap > 0 { (1000.0 / cap as f64).max(16.0) } else { 16.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_gap_matches_ts() {
        assert_eq!(frame_gap_ms(16.0, false, false, None, true), 33.0);
        assert_eq!(frame_gap_ms(16.0, false, false, None, false), 16.0);
        assert_eq!(frame_gap_ms(33.0, false, false, None, false), 33.0);
        assert_eq!(frame_gap_ms(16.0, false, true, None, false), 66.0);
        assert_eq!(frame_gap_ms(16.0, true, false, None, false), 33.0);
        assert_eq!(frame_gap_ms(16.0, false, true, Some(1000.0), false), 125.0);
        assert_eq!(frame_gap_ms(16.0, false, true, Some(5000.0), false), 250.0);
    }

    #[test]
    fn active_ms_follows_the_cap() {
        assert_eq!(active_ms_for_cap(0), 16.0);
        assert_eq!(active_ms_for_cap(30), 1000.0 / 30.0);
        assert_eq!(active_ms_for_cap(120), 16.0);
    }
}
