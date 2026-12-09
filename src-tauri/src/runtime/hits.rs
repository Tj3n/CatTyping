//! What other threads may ask about the frame on screen: published by the cat thread after each frame
//! (`arc-swap`), read without a lock by the cursor poll.
use cat_core::keys::vk_for_code;
use cat_scene3d::PickScene;

pub struct HitSnapshot {
    scene: PickScene,
}

impl HitSnapshot {
    pub fn new(scene: PickScene) -> HitSnapshot {
        HitSnapshot { scene }
    }

    /// The virtual key of the 3D key under a window-relative point (0..1), for the hover cursor and key clicks.
    pub fn key_at(&self, rel_x: f64, rel_y: f64) -> Option<u32> {
        self.scene.key_at(rel_x * 2.0 - 1.0, rel_y * 2.0 - 1.0).and_then(vk_for_code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cat_scene3d::Cat3d;

    /// The spike asked the model itself (`Cat3d::key_at` at `rel * 2 - 1`); the snapshot must agree everywhere,
    /// on the three.js fixture points and on a grid over the whole window.
    #[test]
    fn hit_snapshot_key_at_matches_spike() {
        let mut cat = Cat3d::new(420.0, 440.0, 0.0);
        for i in 1..=60 {
            cat.animate(i as f64 * 16.0);
        }
        let hits = HitSnapshot::new(cat.pick_scene());
        let fixtures: serde_json::Value = serde_json::from_str(include_str!("../../../crates/cat-scene3d/tests/fixtures/three-r124.json")).unwrap();
        let mut points: Vec<(f64, f64)> = fixtures["key_at"].as_array().unwrap().iter().map(|p| ((p["ndc"][0].as_f64().unwrap() + 1.0) / 2.0, (p["ndc"][1].as_f64().unwrap() + 1.0) / 2.0)).collect();
        points.extend((0..=40).flat_map(|i| (0..=40).map(move |j| (i as f64 / 40.0, j as f64 / 40.0))));
        let mut keys = 0;
        for (x, y) in points {
            let spike = cat.key_at(x * 2.0 - 1.0, y * 2.0 - 1.0).and_then(vk_for_code);
            keys += spike.is_some() as usize;
            assert_eq!(hits.key_at(x, y), spike, "at ({x}, {y})");
        }
        assert!(keys > 50, "only {keys} points on keys");
    }
}
