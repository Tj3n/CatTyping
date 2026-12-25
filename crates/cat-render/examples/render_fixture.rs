//! Renders a scene dump to PNG, without the app: `cargo run -p cat-render --example render_fixture -- <dump.json> <out.png>`.
//! A dump comes from the app with CATTYPING_DUMP=scene. A right PNG puts a wrong-looking frame in the surface or
//! compositing; a wrong PNG puts it in cat-render (plus/docs/wgpu-port.md §8).
use cat_render::{offscreen::render_png, Gpu};
use cat_scene3d::SceneDump;
use std::sync::Arc;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let [_, input, output] = &args[..] else {
        return Err("usage: render_fixture <dump.json> <out.png>".into());
    };
    let text = std::fs::read_to_string(input).map_err(|e| format!("{input}: {e}"))?;
    let dump: SceneDump = serde_json::from_str(&text).map_err(|e| format!("{input}: {e}"))?;
    let gpu = Gpu::new()?;
    let meshes: Vec<_> = dump.meshes.into_iter().map(Arc::new).collect();
    let png = render_png(&gpu, &meshes, &dump.textures, &dump.list, dump.width_px, dump.height_px, dump.pixel_ratio)?;
    std::fs::write(output, png).map_err(|e| format!("{output}: {e}"))
}
