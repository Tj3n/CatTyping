//! K63: accessory modules. Each Blender-made accessory is a folder, `assets/accessories/<id>/`, with a
//! `manifest.json` (what it is, where it hangs, its fit, its colour, the ears it hides, how it moves, its bones) and
//! `model.hat` (the baked mesh and picture, scripts/hats/bake.py). The fit is applied here at load, to the mesh and
//! its bones together, so changing a fit needs no re-bake. A tinted module's picture holds only its light and where
//! it is white, and is painted in the strap's colours. Built in for now; the same folders can be downloaded later.
//!
//! How far it moves: `"sway"` (default 1) sizes its feel, every push and pull and the bend limit, the springs kept, so
//! the feel is the motion's shape and `sway` its size. A debug build also reads `CAT_SWAY="witch=0.5,frog=1.2"` once,
//! multiplying those modules' sway, to try amounts without a rebuild (release builds ignore it; an entry it cannot
//! read, an unknown id or a bad number, is skipped with a log line). `"damping"` and `"stiffness"` (default 1) multiply
//! its feel's damping and spring the same way, with `CAT_DAMPING` and `CAT_STIFFNESS` in a debug build.
use super::*;
use super::hats::model;
use super::sway::{Chain, Feel};
use serde::Deserialize;

/// A module's manifest, format 1. Unknown keys are refused, so a typo fails the load test.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    pub(super) format: u32,
    pub(super) id: String,
    #[serde(rename = "type")]
    pub(super) kind: Kind,
    /// The locale key of its menu name. The menu lists `HAT_IDS` itself today; a menu of downloaded modules reads it.
    #[allow(dead_code)]
    pub(super) name: String,
    /// Hats go by it; neckwear (only the scarf today) always hangs from the body.
    pub(super) anchor: Anchor,
    #[serde(default)]
    pub(super) fit: Fit,
    pub(super) color: Color,
    /// By ear pivot: the screen's left, then its right.
    pub(super) hides_ears: [bool; 2],
    pub(super) feel: FeelName,
    /// How far its parts move: the feel's size (1 as the feel is).
    #[serde(default = "one")]
    pub(super) sway: f64,
    /// Its feel's damping times this (1 as the feel is).
    #[serde(default = "one")]
    pub(super) damping: f64,
    /// Its feel's springs times this (1 as the feel is).
    #[serde(default = "one")]
    pub(super) stiffness: f64,
    pub(super) bones: Vec<ChainDef>,
}

fn one() -> f64 {
    1.0
}

impl Manifest {
    /// Its feel at its sway, damping and stiffness (and `CAT_SWAY`'s, `CAT_DAMPING`'s and `CAT_STIFFNESS`'s in a
    /// debug build).
    pub(super) fn feel(&self) -> Feel {
        let mut feel = self.feel.feel().scaled(self.sway * debug_amount(0, &self.id));
        feel.damping *= self.damping * debug_amount(1, &self.id);
        feel.stiffness *= self.stiffness * debug_amount(2, &self.id);
        feel
    }
}

/// The debug knobs, in `debug_amount`'s order.
#[cfg(debug_assertions)]
const KNOBS: [&str; 3] = ["CAT_SWAY", "CAT_DAMPING", "CAT_STIFFNESS"];

/// Knob `knob`'s (`KNOBS`) amount for module `id` in a debug build, read once; 1 otherwise.
fn debug_amount(knob: usize, id: &str) -> f64 {
    #[cfg(debug_assertions)]
    {
        static AMOUNTS: std::sync::OnceLock<Vec<Vec<(String, f64)>>> = std::sync::OnceLock::new();
        let amounts = AMOUNTS.get_or_init(|| {
            KNOBS.iter().map(|var| {
                let (amounts, skipped) = sway_from(&std::env::var(var).unwrap_or_default());
                for s in skipped {
                    eprintln!("{var}: skipped {s:?}, not <module id>=<amount above 0>");
                }
                amounts
            }).collect()
        });
        if let Some((_, k)) = amounts[knob].iter().find(|(m, _)| m == id) {
            return *k;
        }
    }
    let _ = (knob, id);
    1.0
}

/// `id=amount` entries, comma separated: the ones naming a built-in module with an amount above 0, and the rest.
#[cfg(debug_assertions)]
fn sway_from(spec: &str) -> (Vec<(String, f64)>, Vec<String>) {
    let (mut amounts, mut skipped) = (Vec::new(), Vec::new());
    for entry in spec.split(',').map(str::trim).filter(|e| !e.is_empty()) {
        let read = entry.split_once('=').and_then(|(id, k)| {
            let (id, k) = (id.trim(), k.trim().parse::<f64>().ok()?);
            (MODULES.iter().any(|m| m.0 == id) && k.is_finite() && k > 0.0).then(|| (id.to_string(), k))
        });
        match read {
            Some(a) => amounts.push(a),
            None => skipped.push(entry.to_string()),
        }
    }
    (amounts, skipped)
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kind {
    Hat,
    Neckwear,
}

/// What it hangs from: the head, the neck ring (the collar) or the chest.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub(super) enum Anchor {
    Head,
    Neck,
    Chest,
}

/// Its own colours, or tinted: painted in the strap's two colours through its baked light (`tint`), for neckwear, the
/// collar's alternatives. Hats keep their own colours.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub(super) enum Color {
    Fixed,
    Tinted,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub(super) enum FeelName {
    Felt,
    Knit,
    Ears,
    Bouncy,
    Draped,
    Starched,
}

impl FeelName {
    pub(super) fn feel(self) -> Feel {
        match self {
            FeelName::Felt => sway::FELT,
            FeelName::Knit => sway::KNIT,
            FeelName::Ears => sway::EARS,
            FeelName::Bouncy => sway::BOUNCY,
            FeelName::Draped => sway::DRAPED,
            FeelName::Starched => sway::STARCHED,
        }
    }
}

/// The fit on top of the baked mesh, in the anchor's space: moved by `offset`, turned by `rotate` (degrees about x,
/// then y, then z) and grown by `scale`, both about the baked mesh's bounds centre.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields, default)]
pub(super) struct Fit {
    pub(super) offset: [f64; 3],
    pub(super) rotate: [f64; 3],
    pub(super) scale: [f64; 3],
}

impl Default for Fit {
    fn default() -> Fit {
        Fit { offset: [0.0; 3], rotate: [0.0; 3], scale: [1.0; 3] }
    }
}

impl Fit {
    pub(super) fn matrix(&self, centre: DVec3) -> DMat4 {
        let [x, y, z] = self.rotate.map(f64::to_radians);
        DMat4::from_translation(centre + DVec3::from_array(self.offset))
            * DMat4::from_rotation_z(z) * DMat4::from_rotation_y(y) * DMat4::from_rotation_x(x)
            * DMat4::from_scale(DVec3::from_array(self.scale))
            * DMat4::from_translation(-centre)
    }
}

/// A chain of bones: a polyline in the baked mesh's space, how far from it a vertex may be and still follow, and
/// whether it is a firm part that tilts whole (an eye, an ear, a claw: one bone from where it joins the hat).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ChainDef {
    points: Vec<[f64; 3]>,
    reach: f64,
    #[serde(default)]
    firm: bool,
    /// The part's vertices in `model.hat`, painted by hand (the scarf's end, the frog's eyes, the bear's ears).
    #[serde(default)]
    vertices: Vec<usize>,
}

/// A loaded module: its manifest, and its mesh and bones with the fit applied.
pub(super) struct Module {
    pub(super) manifest: Manifest,
    pub(super) mesh: MeshData,
    /// Its picture, for `hats::picture`.
    pub(super) packed: &'static [u8],
    pub(super) chains: Vec<Chain>,
}

/// Reads a module. Built-ins only, so a bad one panics (the tests load every one).
// shortcut: a bad manifest or model panics, fine for built-ins the tests load; a loader of downloaded modules (K65)
// must return the error instead and skip the module.
pub(super) fn load(manifest: &str, hat: &'static [u8]) -> Module {
    let manifest: Manifest = serde_json::from_str(manifest).unwrap_or_else(|e| panic!("accessory manifest: {e}"));
    assert_eq!(manifest.format, 1, "{}: manifest format", manifest.id);
    for (k, name) in [(manifest.sway, "sway"), (manifest.damping, "damping"), (manifest.stiffness, "stiffness")] {
        assert!(k.is_finite() && k > 0.0, "{}: {name}", manifest.id);
    }
    let (mut mesh, packed) = model(hat);
    let mut chains: Vec<Chain> = manifest.bones.iter().map(|c| Chain {
        points: c.points.iter().map(|p| DVec3::from_array(*p)).collect(),
        reach: c.reach,
        firm: c.firm,
        vertices: c.vertices.clone(),
    }).collect();
    for Chain { points, reach, firm, vertices } in &chains {
        assert!(vertices.iter().all(|&v| v < mesh.positions.len()), "{}: a chain's vertices are the model's", manifest.id);
        // A bone of no length has no direction (0/0 would poison the whole part with NaN).
        assert!(*reach > 0.0 && points.len() >= 2 && points.windows(2).all(|w| w[0].distance(w[1]) > 1e-6), "{}: a chain needs bones of some length and a reach", manifest.id);
        assert!(!firm || points.len() == 2, "{}: a firm part has one bone", manifest.id);
    }
    if manifest.fit != Fit::default() {
        let m = manifest.fit.matrix(bounds(&mesh).0);
        mesh = mesh.transformed(m);
        let grow = DVec3::from_array(manifest.fit.scale).abs().max_element();
        for Chain { points, reach, .. } in &mut chains {
            points.iter_mut().for_each(|p| *p = m.transform_point3(*p));
            *reach *= grow;
        }
    }
    Module { manifest, mesh, packed, chains }
}

macro_rules! module {
    ($id:literal) => {
        ($id, include_str!(concat!("../../assets/accessories/", $id, "/manifest.json")), include_bytes!(concat!("../../assets/accessories/", $id, "/model.hat")) as &[u8])
    };
}

/// The built-in modules: id, manifest, `model.hat`.
pub(super) const MODULES: [(&str, &str, &[u8]); 12] =
    [module!("witch"), module!("bear"), module!("capybara"), module!("frog"), module!("shark"), module!("crab"), module!("bat"), module!("pig"), module!("watermelon"), module!("bow"), module!("bunny"), module!("scarf")];

/// Where a tinted model is white (the scarf's fringe): that white, and how dark its shade side is.
const WHITE: (&str, f64) = ("#f4f1ea", 0.6);

/// A tinted module's baked picture painted in `color` and its shade side's `edge`: red is the light (0 the shade
/// side's colour, 1 the main one), green high where the model is white, which stays white.
pub(super) fn tint(px: &[u8], color: DVec3, edge: DVec3) -> Arc<[u8]> {
    let white = hex(WHITE.0);
    // Both channels are bytes: what each value gives is worked out once, not once a texel (a colour drag repaints).
    let level = |v: usize| v as f64 / 255.0;
    let lit: [(DVec3, DVec3); 256] = std::array::from_fn(|v| (edge.lerp(color, level(v)), (white * WHITE.1).lerp(white, level(v))));
    let fringe: [f64; 256] = std::array::from_fn(|v| smoothstep(0.3, 0.7, level(v)));
    let mut out = px.to_vec();
    for t in out.as_chunks_mut::<4>().0 {
        let (main, white) = lit[t[0] as usize];
        let c = main.lerp(white, fringe[t[1] as usize]);
        let c = (c * 255.0).round().clamp(DVec3::ZERO, DVec3::splat(255.0));
        *t = [c.x as u8, c.y as u8, c.z as u8, 255];
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built_in(id: &str) -> (&'static str, &'static [u8]) {
        let (_, manifest, hat) = MODULES.iter().find(|m| m.0 == id).expect("a built-in module");
        (manifest, hat)
    }

    const IDENTITY_FIT: &str = r#""fit": { "offset": [0, 0, 0], "rotate": [0, 0, 0], "scale": [1, 1, 1] }"#;

    fn dv(p: [f32; 3]) -> DVec3 {
        DVec3::from(p.map(f64::from))
    }

    #[test]
    fn every_built_in_module_loads() {
        let locale: serde_json::Value = serde_json::from_str(include_str!("../../../../locales/en-US.json")).unwrap();
        for (id, manifest, hat) in MODULES {
            let m = load(manifest, hat);
            let f = &m.manifest;
            assert_eq!((f.format, f.id.as_str()), (1, id));
            match id {
                "scarf" => assert!(matches!((f.kind, f.anchor, f.color, f.feel), (Kind::Neckwear, Anchor::Neck, Color::Tinted, FeelName::Draped))),
                _ => assert!(matches!((f.kind, f.anchor, f.color), (Kind::Hat, Anchor::Head, Color::Fixed)), "{id}"),
            }
            assert!(m.chains.is_empty() == matches!(id, "bat" | "watermelon") && m.chains.iter().all(|c| c.points.len() >= 2 && c.reach > 0.0), "{id}");
            let name = f.name.split('.').fold(&locale, |v, k| &v[k]);
            assert!(name.is_string(), "{id}: no locale string {}", f.name);
            assert!(!m.mesh.positions.is_empty() && m.mesh.uvs.len() == m.mesh.positions.len(), "{id}");
            let (px, width, height) = super::super::hats::picture(m.packed);
            assert_eq!((px.len(), width, height), (1024 * 1024 * 4, 1024, 1024), "{id}");
            assert_eq!(m.packed.starts_with(b"\x89PNG"), id == "scarf", "{id}: a PNG only where it is read again and again");
        }
    }

    #[test]
    fn a_manifests_sway_sizes_its_feel() {
        let (manifest, hat) = built_in("scarf");
        let plain = load(manifest, hat).manifest;
        assert_eq!(plain.sway, 1.0, "none given is 1");
        let half = load(&manifest.replace(r#""feel":"#, r#""sway": 0.5, "feel":"#), hat).manifest;
        let (a, b) = (half.feel(), plain.feel.feel().scaled(0.5));
        assert_eq!((a.kick, a.shiver, a.drag, a.gravity, a.max_angle, a.stiffness, a.damping), (b.kick, b.shiver, b.drag, b.gravity, b.max_angle, b.stiffness, b.damping));
    }

    #[test]
    fn cat_sway_multiplies_the_named_modules_and_skips_what_it_cannot_read() {
        let (amounts, skipped) = sway_from("witch=0.5, frog = 1.2,crab=x,nope=2,party,scarf=-1");
        assert_eq!(amounts, vec![("witch".to_string(), 0.5), ("frog".to_string(), 1.2)]);
        assert_eq!(skipped, ["crab=x", "nope=2", "party", "scarf=-1"]);
    }

    #[test]
    fn an_identity_fit_keeps_the_baked_mesh_bit_exact() {
        let (manifest, hat) = built_in("bear");
        assert_eq!(load(manifest, hat).mesh.positions, model(hat).0.positions);
    }

    #[test]
    fn a_fit_moves_the_mesh_and_its_bones_together() {
        let (manifest, hat) = built_in("bear");
        let baked = load(manifest, hat);
        let centre = bounds(&baked.mesh).0;
        let fitted = load(&manifest.replace(IDENTITY_FIT, r#""fit": { "offset": [0.1, 0, 0], "rotate": [0, 30, 0], "scale": [1.2, 1.2, 1.2] }"#), hat);
        let fit = &fitted.manifest.fit;
        assert_eq!((fit.offset, fit.rotate, fit.scale), ([0.1, 0.0, 0.0], [0.0, 30.0, 0.0], [1.2; 3]));
        let m = fit.matrix(centre);
        for (a, b) in baked.mesh.positions.iter().zip(&fitted.mesh.positions) {
            assert!(m.transform_point3(dv(*a)).distance(dv(*b)) < 1e-5);
        }
        for (Chain { points: a, reach: ra, .. }, Chain { points: b, reach: rb, .. }) in baked.chains.iter().zip(&fitted.chains) {
            for (p, q) in a.iter().zip(b) {
                assert!(m.transform_point3(*p).distance(*q) < 1e-9);
            }
            // The reach grows with the mesh, so a scaled part still follows its bones out to its rim.
            assert!((rb - ra * 1.2).abs() < 1e-9, "reach {rb} for {ra} scaled 1.2");
        }
        // A 30° turn about y moves a point off the axis through the centre.
        assert!(dv(fitted.mesh.positions[0]).distance(dv(baked.mesh.positions[0]) + DVec3::new(0.1, 0.0, 0.0)) > 1e-3);
        let moved = load(&manifest.replace(IDENTITY_FIT, r#""fit": { "offset": [0.1, 0, 0] }"#), hat);
        for (a, b) in baked.mesh.positions.iter().zip(&moved.mesh.positions) {
            assert!((dv(*b) - dv(*a) - DVec3::new(0.1, 0.0, 0.0)).length() < 1e-6);
        }
    }

    #[test]
    fn a_bad_manifest_is_refused() {
        let (manifest, hat) = built_in("bear");
        for (from, to) in [(r#""bones""#, r#""bonez""#), (r#""feel": "ears""#, r#""feel": "wobbly""#), (r#""anchor": "head""#, r#""anchor": "tail""#),
            // A bone of no length (its direction is 0/0) and a part that follows no bone.
            ("[0.64, 1.19, -0.635]", "[0.64, 0.91, -0.635]"), (r#""reach": 0.3"#, r#""reach": 0"#)] {
            let bad = manifest.replace(from, to);
            assert_ne!(bad, manifest);
            assert!(std::panic::catch_unwind(|| load(&bad, hat)).is_err(), "{to} was taken");
        }
    }
}
