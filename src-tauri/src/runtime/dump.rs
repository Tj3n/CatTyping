//! CATTYPING_DUMP=scene: the latest frame as a SceneDump in $TMPDIR/cattyping-scene.json, at most once a second,
//! for `cargo run -p cat-render --example render_fixture` (plus/docs/wgpu-port.md §8).
use cat_scene3d::{Cat3d, DrawList, SceneDump};
use std::path::PathBuf;

pub struct SceneDumper {
    path: PathBuf,
    last: f64,
}

impl SceneDumper {
    /// Some when CATTYPING_DUMP is `scene`.
    pub fn from_env() -> Option<SceneDumper> {
        if std::env::var("CATTYPING_DUMP").ok()? != "scene" {
            return None;
        }
        let path = std::env::temp_dir().join("cattyping-scene.json");
        eprintln!("native3d: dumping scenes to {}", path.display());
        Some(SceneDumper { path, last: f64::NEG_INFINITY })
    }

    /// Writes this frame when a second has passed since the last write (to a temp file, then renamed).
    pub fn frame(&mut self, now_ms: f64, cat: &Cat3d, list: &DrawList, size_px: (u32, u32), pixel_ratio: f32) {
        if now_ms - self.last < 1000.0 {
            return;
        }
        self.last = now_ms;
        let tmp = self.path.with_extension("json.tmp");
        if let Err(e) = std::fs::write(&tmp, scene_json(cat, list, size_px, pixel_ratio)).and_then(|_| std::fs::rename(&tmp, &self.path)) {
            eprintln!("native3d: dump: {e}");
        }
    }
}

/// One frame as SceneDump JSON.
pub fn scene_json(cat: &Cat3d, list: &DrawList, (width_px, height_px): (u32, u32), pixel_ratio: f32) -> String {
    let meshes = cat.meshes().iter().map(|m| (**m).clone()).collect();
    serde_json::to_string(&SceneDump { width_px, height_px, pixel_ratio, meshes, textures: cat.textures().to_vec(), list: list.clone() }).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dump_scene_parses() {
        let mut cat = Cat3d::new(630.0, 660.0, 0.0);
        cat.animate(16.0);
        let list = cat.draw_list();
        let dump: SceneDump = serde_json::from_str(&scene_json(&cat, &list, (630, 660), 1.0)).unwrap();
        assert_eq!((dump.width_px, dump.height_px, dump.pixel_ratio), (630, 660, 1.0));
        assert_eq!(dump.meshes.len(), cat.meshes().len());
        assert_eq!(dump.meshes[3], *cat.meshes()[3]);
        assert_eq!(dump.list.items.len(), list.items.len());
        assert_eq!(dump.list.items[5].world, list.items[5].world);
    }
}
