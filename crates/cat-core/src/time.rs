//! Seeded randomness; time itself is always passed in as `now_ms`.

/// xorshift64: small, fast, the same sequence on every platform.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    /// Any seed works: it is mixed with the golden ratio, so 0 does not get stuck.
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9e37_79b9_7f4a_7c15)
    }

    /// A value in `lo..hi`.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (self.0 >> 11) as f64 / (1u64 << 53) as f64 * (hi - lo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_deterministic() {
        let (mut a, mut b) = (Rng::new(7), Rng::new(7));
        for _ in 0..100 {
            let v = a.range(2.0, 5.0);
            assert_eq!(v, b.range(2.0, 5.0));
            assert!((2.0..5.0).contains(&v), "{v}");
        }
    }

    #[test]
    fn rng_seed_zero_moves() {
        let mut r = Rng::new(0);
        assert_ne!(r.range(0.0, 1.0), r.range(0.0, 1.0));
    }

    #[test]
    fn rng_matches_spike_sequence() {
        // The K53 spike's inline xorshift for a model created at now = 0.
        let mut s: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut r = Rng::new(0);
        for _ in 0..3 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            assert_eq!(r.range(-1.0, 3.0), -1.0 + (s >> 11) as f64 / (1u64 << 53) as f64 * 4.0);
        }
    }
}
