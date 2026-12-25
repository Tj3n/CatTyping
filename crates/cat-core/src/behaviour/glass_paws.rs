//! Scrolling behind the cat: the paw away from the mouse presses the glass and slides in the scroll direction, lifts
//! back and presses again (src/cat/glassPaws.ts; the 3D model in P2.2 and the 2D engine use it).

pub const GLASS_HOLD_MS: f64 = 250.0;
/// After a run ends the swiping paw rests in front of the chest this long, then lowers.
pub const GLASS_SETTLE_MS: f64 = 700.0;
pub const GLASS_PERIOD_MS: f64 = 1000.0;
pub const GLASS_PRESS: f64 = 0.6;

/// Start with `GlassPaw::default()`: u -1, dir -1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassPaw {
    pub u: f64,
    pub dir: i8,
}

impl Default for GlassPaw {
    fn default() -> Self {
        GlassPaw { u: -1.0, dir: -1 }
    }
}

/// Moves the paw to `t` ms into the glass run: (pressed, s). Pressed: sliding along the glass, s 0..1. Lifted:
/// returning, s 0..1. The paw takes `dir` only when a new press starts.
pub fn step(st: &mut GlassPaw, t: f64, dir: i8, reduced_motion: bool) -> (bool, f64) {
    let u = if reduced_motion { 0.3 } else { (t / GLASS_PERIOD_MS) % 1.0 };
    // u falling back means the cycle wrapped: a new press, so a mid-stroke direction flip waits for it.
    if st.u < 0.0 || u < st.u {
        st.dir = dir;
    }
    st.u = u;
    if u < GLASS_PRESS {
        (true, u / GLASS_PRESS)
    } else {
        (false, (u - GLASS_PRESS) / (1.0 - GLASS_PRESS))
    }
}
