//! How each kind of accessory moves: `Feel` and the named feels.
/// How an accessory moves: a spring per bone (`stiffness`, `damping`), the push of a key (`kick`, rad/s), the shiver's
/// size (rad), how much the anchor's acceleration drags it, how much of a tilt of the anchor it follows down toward
/// the ground (`gravity`, 0 to 1), its largest bend per direction (rad), and how much each bone keeps its own
/// momentum as the bone above swings (`follow`, 0 to 1: 0 every bone springs on its own, 1 cloth that lags down the
/// chain, so a swing runs from the top to the tip), and whether it lies against the body (`flat`: it swings only
/// sideways, about the anchor's z, never toward or away from the body). `stiffen`: each bone down a chain is this
/// many times as stiff as the one above (as damped), so the lower part catches up sooner and bends less.
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct Feel {
    pub(in crate::model) stiffness: f64,
    pub(in crate::model) damping: f64,
    pub(in crate::model) kick: f64,
    pub(in crate::model) shiver: f64,
    pub(in crate::model) drag: f64,
    pub(in crate::model) gravity: f64,
    pub(in crate::model) max_angle: f64,
    pub(in crate::model) follow: f64,
    pub(in crate::model) stiffen: f64,
    pub(in crate::model) flat: bool,
}

impl Feel {
    /// The same motion `k` times as far: every push and pull on the bones and their limit scaled, the springs kept.
    pub(in crate::model) fn scaled(self, k: f64) -> Feel {
        Feel { kick: self.kick * k, shiver: self.shiver * k, drag: self.drag * k, gravity: self.gravity * k, max_angle: self.max_angle * k, ..self }
    }
}

/// Stiff felt: small, slow swing.
pub(in crate::model) const FELT: Feel = Feel { stiffness: 252.0, damping: 16.6, kick: 1.4, shiver: 0.03, drag: 0.06, gravity: 0.15, max_angle: 0.35, follow: 0.0, stiffen: 1.0, flat: false };
/// Starched felt (the witch hat's long cone and curled tail): stiffer than felt, each bone keeping its momentum as the
/// one above moves and looser down the chain, so a swing runs up the cone and the curl flicks last.
pub(in crate::model) const STARCHED: Feel = Feel { stiffness: 630.0, damping: 33.1, kick: 1.0, shiver: 0.03, drag: 0.032, gravity: 0.15, max_angle: 0.31, follow: 0.6, stiffen: 0.8, flat: false };
/// Soft knit: the loosest.
pub(in crate::model) const KNIT: Feel = Feel { stiffness: 154.0, damping: 16.6, kick: 2.6, shiver: 0.04, drag: 0.11, gravity: 0.7, max_angle: 0.6, follow: 0.0, stiffen: 1.0, flat: false };
/// Ears: a small quick wiggle.
pub(in crate::model) const EARS: Feel = Feel { stiffness: 392.0, damping: 19.9, kick: 2.6, shiver: 0.05, drag: 0.06, gravity: 0.2, max_angle: 0.45, follow: 0.0, stiffen: 1.0, flat: false };
/// Bouncy: quick and springy.
pub(in crate::model) const BOUNCY: Feel = Feel { stiffness: 420.0, damping: 13.3, kick: 2.6, shiver: 0.06, drag: 0.07, gravity: 0.3, max_angle: 0.5, follow: 0.0, stiffen: 1.0, flat: false };

/// Draped cloth (a scarf's end), lying on the body: each bone lags the one above and is stiffer, so a swing runs from
/// the top down to the tip, which overshoots most; it hangs toward plumb as the body leans, and only the lean drags
/// it. Tuned to K62's own scarf spring (its end's swing within 12% at a key, a reach and a head turn).
pub(in crate::model) const DRAPED: Feel =
    Feel { stiffness: 80.0, damping: 11.0, kick: 4.1, shiver: 0.07, drag: 0.0, gravity: 0.35, max_angle: 0.35, follow: 1.0, stiffen: 2.0, flat: true };
