//! What other threads may ask about the frame on screen: published by the cat thread after each frame
//! (`arc-swap`), read without a lock by the cursor poll and the webview's commands.
use super::stage::Stage;
use cat_core::behaviour::PeekPose;
use cat_core::keys::vk_for_code;
use cat_scene3d::PickScene;

pub struct HitSnapshot {
    scene: PickScene,
    stage: Stage,
    peek: Option<PeekPose>,
}

impl HitSnapshot {
    pub fn new(scene: PickScene, stage: Stage, peek: Option<PeekPose>) -> HitSnapshot {
        HitSnapshot { scene, stage, peek }
    }

    pub fn scene(&self) -> &PickScene {
        &self.scene
    }

    /// A window-relative point as a stage-relative one.
    pub fn to_stage(&self, rel_x: f64, rel_y: f64) -> (f64, f64) {
        self.stage.to_stage(rel_x, rel_y)
    }

    /// A stage-relative point (0..1) in the model's NDC (y down), the peek turn undone as cat3dEngine.unpeek.
    fn model_point(&self, rel_x: f64, rel_y: f64) -> (f64, f64) {
        let (x, y) = self.peek.map_or((rel_x, rel_y), |p| p.unpeek(rel_x, rel_y, self.stage.w, self.stage.h));
        (x * 2.0 - 1.0, y * 2.0 - 1.0)
    }

    /// The virtual key of the 3D key under a window-relative point (0..1), for the hover cursor and key clicks.
    pub fn key_at(&self, rel_x: f64, rel_y: f64) -> Option<u32> {
        let (sx, sy) = self.stage.to_stage(rel_x, rel_y);
        let (x, y) = self.model_point(sx, sy);
        self.scene.key_at(x, y).and_then(vk_for_code)
    }

    /// overBody at a stage-relative point (the webview's double click).
    pub fn body_at(&self, rel_x: f64, rel_y: f64) -> bool {
        let (x, y) = self.model_point(rel_x, rel_y);
        self.scene.over_body(x, y)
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
        let hits = HitSnapshot::new(cat.pick_scene(), Stage::window(420.0, 440.0), None);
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
