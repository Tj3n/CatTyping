//! The adapter's setTimeouts: fired in (due, seq) order, so two timers due at the same ms keep the order they were
//! armed in.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Timer {
    Yawn,
    Scene,
    SmallAct,
    Annoy,
    /// K133: the slack-off scene is over.
    Slack,
}

#[derive(Default)]
pub(super) struct Timers {
    seq: u64,
    queue: Vec<(f64, u64, Timer)>,
}

impl Timers {
    /// Arms `timer` `delay_ms` after `now` (negative delays fire at once, as setTimeout's); returns its id.
    pub fn arm(&mut self, now: f64, delay_ms: f64, timer: Timer) -> u64 {
        self.seq += 1;
        self.queue.push((now + delay_ms.max(0.0), self.seq, timer));
        self.seq
    }

    /// Clearing a timer that fired or was cleared does nothing.
    pub fn clear(&mut self, id: u64) {
        self.queue.retain(|q| q.1 != id);
    }

    pub fn next_due(&self) -> Option<f64> {
        self.earliest().map(|i| self.queue[i].0)
    }

    /// Removes and returns the earliest timer due by `t`.
    pub fn pop_due(&mut self, t: f64) -> Option<(f64, Timer)> {
        let i = self.earliest().filter(|&i| self.queue[i].0 <= t)?;
        let (due, _, timer) = self.queue.remove(i);
        Some((due, timer))
    }

    fn earliest(&self) -> Option<usize> {
        (0..self.queue.len()).min_by(|&a, &b| {
            let (x, y) = (&self.queue[a], &self.queue[b]);
            x.0.total_cmp(&y.0).then(x.1.cmp(&y.1))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_due_fires_in_arm_order_and_cleared_ones_never() {
        let mut t = Timers::default();
        let a = t.arm(0.0, 100.0, Timer::Scene);
        t.arm(50.0, 50.0, Timer::Yawn);
        t.arm(0.0, -5.0, Timer::Annoy);
        t.clear(a);
        t.clear(a);
        assert_eq!(t.next_due(), Some(0.0));
        assert_eq!(t.pop_due(10.0), Some((0.0, Timer::Annoy)));
        assert_eq!(t.pop_due(99.0), None);
        assert_eq!(t.pop_due(100.0), Some((100.0, Timer::Yawn)));
        assert_eq!(t.next_due(), None);
    }
}
