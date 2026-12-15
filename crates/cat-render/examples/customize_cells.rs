//! K71: renders the pictures for the Customize tab's cells, one PNG per choice, all on one neutral coat.
//! `scripts/customize-cells.sh` runs it and puts them together as `src/menu/customize-cells.webp`.
use cat_core::behaviour::{ModelCall, Opt};
use cat_core::looks::{CoatLayers, CoatStyle};
use cat_core::skins::Coat3dColors;
use cat_render::{offscreen::render_png, Gpu};
use cat_scene3d::Cat3d;

const SIZE: u32 = 1260;

fn main() {
    let dir = std::env::args().nth(1).expect("usage: customize_cells <output folder>");
    let gpu = Gpu::new().expect("a GPU adapter");
    let cells = CoatLayers::MARKINGS.iter().map(|m| ("marking", *m))
        .chain(CoatLayers::CHESTS.iter().map(|c| ("chest", *c)))
        .chain(CoatLayers::FACES.iter().map(|f| ("face", *f)));
    for (i, (layer, shape)) in cells.enumerate() {
        let mut layers = CoatLayers::default();
        match layer {
            "marking" => layers.marking = Some(shape.into()),
            "chest" => layers.chest = Some(shape.into()),
            _ => layers.face = Some(shape.into()),
        }
        // The patches need a darker coat to show on.
        let body = if layer == "marking" { "#c9ab84" } else { "#8a7058" };
        let colors = Coat3dColors { body_color: Some(body.into()), ..Default::default() };
        let mut cat = Cat3d::new(SIZE as f64, SIZE as f64 * 22.0 / 21.0, 0.0);
        cat.set_text_measure(Box::new(cat_text::Fonts::new()));
        cat.call(&ModelCall::SetOptions(vec![Opt::Style(Box::new(CoatStyle { layers, colors })), Opt::Coat("white".into())]), 16.0);
        for frame in 1..=60 {
            cat.animate(frame as f64 * 16.0);
        }
        let png = render_png(&gpu, cat.meshes(), cat.textures(), &cat.draw_list(), SIZE, SIZE * 22 / 21, 1.0).expect("a picture");
        std::fs::write(format!("{dir}/{i:02}-{layer}-{shape}.png"), png).expect("the output folder");
    }
}
