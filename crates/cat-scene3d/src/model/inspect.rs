//! What the tests read of the model.
use super::*;

impl Cat3d {
    /// Every named node: its name, world matrix and own visibility.
    pub fn named_nodes(&self) -> Vec<(&str, DMat4, bool)> {
        // A hidden subtree's matrices are not kept up to date each frame (update_world_matrices).
        let world = |i: usize| if shown(&self.nodes, i) { self.world[i] } else { self.world_now(i) };
        self.names.iter().map(|(n, i)| (n.as_str(), world(*i), self.nodes[*i].visible)).collect()
    }

    /// The head centre in model NDC (y down), for tests.
    #[cfg(test)]
    pub fn head_ndc(&self) -> DVec2 {
        let p = self.camera().project_point3(self.world[self.head].w_axis.truncate());
        DVec2::new(p.x, -p.y)
    }

    #[cfg(test)]
    pub(super) fn key(&self, code: &str) -> (f64, f64) {
        let k = &self.keys[self.key_index(code).unwrap()];
        (k.y, k.glow)
    }

    #[cfg(test)]
    pub(super) fn turn(&self) -> f64 {
        self.turn
    }

    #[cfg(test)]
    pub(super) fn paw_pos(&self, side: usize) -> DVec3 {
        self.legs[side].pos
    }
}
