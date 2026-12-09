//! Scroll state for the glass paws: how long the pointer has been still, whether the recent
//! scroll is nearly vertical, and a short cache of the "window behind the cat" lookup.

use std::time::{Duration, Instant};

/// How long the pointer must rest before a scroll can show glass paws.
pub(crate) const GLASS_STILL: Duration = Duration::from_millis(1000);
const DEAD_ZONE_PX: i64 = 4;
const CACHE_TTL: Duration = Duration::from_millis(500);
const AXIS_DECAY_MS: f64 = 150.0;

/// Pointer stillness. Moves within the dead zone of the last counted point don't count, so
/// sensor jitter and slow drift under it keep the pointer "still".
pub(crate) struct ScrollStill {
    anchor: Option<(i32, i32)>,
    since: Instant,
}

impl Default for ScrollStill {
    fn default() -> Self {
        Self {
            anchor: None,
            since: Instant::now(),
        }
    }
}

impl ScrollStill {
    /// Returns true when the move counts (left the dead zone, or is the first one seen).
    pub fn on_move(&mut self, p: (i32, i32), now: Instant) -> bool {
        if let Some((ax, ay)) = self.anchor {
            let (dx, dy) = (i64::from(p.0) - i64::from(ax), i64::from(p.1) - i64::from(ay));
            if dx * dx + dy * dy <= DEAD_ZONE_PX * DEAD_ZONE_PX {
                return false;
            }
        }
        self.anchor = Some(p);
        self.since = now;
        true
    }

    pub fn still_for(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.since)
    }
}

/// Recent scroll travel per axis, decaying over time, plus the last vertical direction.
pub(crate) struct ScrollAxes {
    sum_dx: f64,
    sum_dy: f64,
    last: Option<Instant>,
    dir: i8,
}

impl Default for ScrollAxes {
    fn default() -> Self {
        Self {
            sum_dx: 0.0,
            sum_dy: 0.0,
            last: None,
            dir: -1,
        }
    }
}

impl ScrollAxes {
    pub fn on_scroll(&mut self, dx: i32, dy: i32, now: Instant) {
        if let Some(last) = self.last {
            let elapsed_ms = now.saturating_duration_since(last).as_secs_f64() * 1000.0;
            let k = (-elapsed_ms / AXIS_DECAY_MS).exp();
            self.sum_dx *= k;
            self.sum_dy *= k;
        }
        self.sum_dx += f64::from(dx.unsigned_abs());
        self.sum_dy += f64::from(dy.unsigned_abs());
        self.last = Some(now);
        if dy != 0 {
            self.dir = dy.signum() as i8;
        }
    }

    pub fn vertical(&self) -> bool {
        self.sum_dy > 0.0 && self.sum_dy >= 2.0 * self.sum_dx
    }

    /// 1 = scroll up, -1 = scroll down (same sign as the wheel delta).
    pub fn dir(&self) -> i8 {
        self.dir
    }
}

/// Keeps the window-lookup answer for a short while so a scroll burst runs it at most every
/// 500 ms on the hook thread.
#[derive(Default)]
pub(crate) struct GlassCache {
    at: Option<Instant>,
    value: bool,
}

impl GlassCache {
    pub fn get(&mut self, now: Instant, compute: impl FnOnce() -> bool) -> bool {
        if self
            .at
            .is_some_and(|t| now.saturating_duration_since(t) < CACHE_TTL)
        {
            return self.value;
        }
        self.value = compute();
        self.at = Some(now);
        self.value
    }

    pub fn clear(&mut self) {
        self.at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: fn(u64) -> Duration = Duration::from_millis;

    #[test]
    fn still_counts_only_moves_past_dead_zone() {
        let t0 = Instant::now();
        let mut s = ScrollStill::default();
        s.on_move((0, 0), t0);
        assert!(!s.on_move((3, 0), t0 + MS(1500)));
        assert!(s.still_for(t0 + MS(1500)) >= MS(1500));
        assert!(s.on_move((5, 0), t0 + MS(1500)));
        assert_eq!(s.still_for(t0 + MS(1500)), Duration::ZERO);
    }

    #[test]
    fn still_starts_as_just_moved() {
        let s = ScrollStill::default();
        assert!(s.still_for(Instant::now()) < Duration::from_secs(1));
    }

    #[test]
    fn axes_vertical_diagonal_sideways() {
        let t0 = Instant::now();
        let mut a = ScrollAxes::default();
        a.on_scroll(0, -10, t0);
        assert!(a.vertical());
        assert_eq!(a.dir(), -1);

        let mut a = ScrollAxes::default();
        a.on_scroll(10, 10, t0);
        assert!(!a.vertical());

        let mut a = ScrollAxes::default();
        a.on_scroll(10, 0, t0);
        assert!(!a.vertical());

        let mut a = ScrollAxes::default();
        a.on_scroll(3, 10, t0);
        assert!(a.vertical());
    }

    #[test]
    fn axes_decay() {
        let t0 = Instant::now();
        let mut a = ScrollAxes::default();
        a.on_scroll(10, 0, t0);
        a.on_scroll(0, 10, t0 + MS(1000));
        assert!(a.vertical());
    }

    #[test]
    fn axes_dir_survives_zero_dy() {
        let t0 = Instant::now();
        let mut a = ScrollAxes::default();
        a.on_scroll(0, 5, t0);
        assert_eq!(a.dir(), 1);
        a.on_scroll(2, 0, t0 + MS(10));
        assert_eq!(a.dir(), 1);
    }

    #[test]
    fn cache_reuses_then_expires_then_clears() {
        let t0 = Instant::now();
        let mut c = GlassCache::default();
        let calls = std::cell::Cell::new(0);
        let get = |c: &mut GlassCache, t| {
            c.get(t, || {
                calls.set(calls.get() + 1);
                true
            })
        };
        assert!(get(&mut c, t0));
        assert!(get(&mut c, t0 + MS(400)));
        assert_eq!(calls.get(), 1);
        get(&mut c, t0 + MS(600));
        assert_eq!(calls.get(), 2);
        c.clear();
        get(&mut c, t0 + MS(600));
        assert_eq!(calls.get(), 3);
    }
}
