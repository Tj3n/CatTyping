//! Frame time statistics: one line every 10 s with the count, mean and 95th percentile of CPU ms per frame.

pub struct FrameStats {
    times: Vec<f64>,
    last_report: f64,
}

impl FrameStats {
    pub fn new(now_ms: f64) -> FrameStats {
        FrameStats { times: Vec::new(), last_report: now_ms }
    }

    /// The CPU time of one drawn frame.
    pub fn push(&mut self, ms: f64) {
        self.times.push(ms);
    }

    /// Every 10 s: "frames=N avg_ms=.. p95_ms=..", then starts over.
    pub fn report(&mut self, now_ms: f64) -> Option<String> {
        if now_ms - self.last_report < 10_000.0 {
            return None;
        }
        self.last_report = now_ms;
        let line = if self.times.is_empty() {
            "frames=0".to_string()
        } else {
            self.times.sort_by(f64::total_cmp);
            let avg = self.times.iter().sum::<f64>() / self.times.len() as f64;
            let p95 = self.times[(self.times.len() * 95 / 100).min(self.times.len() - 1)];
            format!("frames={} avg_ms={avg:.3} p95_ms={p95:.3}", self.times.len())
        };
        self.times.clear();
        Some(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_every_ten_seconds() {
        let mut s = FrameStats::new(0.0);
        for ms in 1..=20 {
            s.push(ms as f64);
        }
        assert_eq!(s.report(9_999.0), None);
        assert_eq!(s.report(10_000.0).as_deref(), Some("frames=20 avg_ms=10.500 p95_ms=20.000"));
        assert_eq!(s.report(20_000.0).as_deref(), Some("frames=0"));
    }
}
