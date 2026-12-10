//! Coats and colour tweaks: applyCoat, paintIris, applyLegColors, placeForeheadStripes, applyColorOverrides and
//! setOptions' coat options (catModel3d.js). The JS shares one material between many meshes; here each part keeps
//! its own colour and a `Mat` tag naming the JS material it stands for, and set_mat recolours every part so tagged.
use super::coats::{build_custom_coat, color_hex, find_coat_index, preset_coats};
use super::*;
use crate::paint::Coat;
use cat_core::looks::ColorKey;

/// The JS's shared materials a coat recolours (Own: the part's own material).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mat {
    Own,
    Patch,
    Paw,
    Line,
    Whisker,
    WhiskerOut,
    Stripe,
    Inner,
    Ear,
    Lid,
    LegTop,
}

/// The model's coat state.
pub(super) struct Looks {
    pub coats: Vec<Coat>,
    /// coatIndex.
    pub index: usize,
    /// paintedCoat: the coat the textures were last painted with, so a collar change can repaint it.
    pub painted: Option<Coat>,
    /// The colour tweaks; a missing key is the JS's "".
    pub overrides: HashMap<ColorKey, String>,
    /// The outline pass's rim colour and outlineScale.
    pub rim: DVec3,
    pub outline_scale: f64,
    /// glassArmLine: the rim colour as it was when the last glass run started.
    pub glass_line: DVec3,
    /// materials.line, which the legs' rims take back when they leave the glass.
    pub line: DVec3,
    /// materials.shut and shut2: the irises while the lids are shut.
    pub shut: [DVec3; 2],
    pub body_mesh: usize,
    pub skull: usize,
    pub stripes: [usize; 3],
    /// chestPatch and chinPatch, which applyCoat hides.
    pub patches: [usize; 2],
}

impl Default for Looks {
    fn default() -> Looks {
        Looks {
            coats: preset_coats(),
            index: 0,
            painted: None,
            overrides: HashMap::new(),
            rim: hex("#f1eee2"),
            outline_scale: 1.0,
            glass_line: hex("#f1eee2"),
            line: hex("#8b8f86"),
            shut: [hex("#8b8f86"); 2],
            body_mesh: 0,
            skull: 0,
            stripes: [0; 3],
            patches: [0; 2],
        }
    }
}

impl Part {
    pub(super) fn new(node: usize, mesh: usize, color: DVec3, side: Side) -> Part {
        Part { node, mesh, color, side, layer: 0, order: 0, mat: Mat::Own, map: None, vcol: false, opacity: 1.0 }
    }
}

/// three's Color.lerp, which the vertex colours are blended with (glam's lerp rounds differently).
fn mix(a: DVec3, b: DVec3, t: f64) -> [f32; 3] {
    f3(a + (b - a) * t)
}

impl Cat3d {
    fn set_mat(&mut self, mat: Mat, color: DVec3) {
        self.parts.iter_mut().filter(|p| p.mat == mat).for_each(|p| p.color = color);
    }

    fn mat_color(&self, mat: Mat) -> DVec3 {
        self.parts.iter().find(|p| p.mat == mat).map_or(DVec3::ZERO, |p| p.color)
    }

    /// setOptions' coat, customCoat, colour tweak, capLetters and mouseBodyColor options, in the JS's order: the
    /// tweaks, the custom coat, the coat, one repaint, then the rest.
    pub(super) fn set_looks(&mut self, opts: &[Opt]) {
        let mut recolor = false;
        for opt in opts {
            match opt {
                Opt::Color(key, c) => {
                    self.looks.overrides.insert(*key, c.clone());
                    recolor = true;
                }
                Opt::CustomCoat(c) => {
                    let custom = find_coat_index(&self.looks.coats, "custom");
                    self.looks.coats[custom] = build_custom_coat(c);
                    recolor |= self.looks.coats[self.looks.index].id == "custom";
                }
                Opt::Coat(id) => {
                    self.looks.index = find_coat_index(&self.looks.coats, id);
                    recolor = true;
                }
                _ => {}
            }
        }
        if recolor {
            self.apply_coat();
            self.apply_color_overrides();
        }
        for opt in opts {
            match opt {
                Opt::CapLetters(on) => {
                    for k in 0..self.keys.len() {
                        self.nodes[self.keys[k].label].visible = *on;
                    }
                }
                Opt::MouseBodyColor(c) => self.mouse_body_color = hex(if c.is_empty() { "#fbfbf3" } else { c }),
                _ => {}
            }
        }
    }

    /// applyCoat: every colour of the current coat, and the parts it shows or hides.
    pub(super) fn apply_coat(&mut self) {
        let coat = self.looks.coats[self.looks.index].clone();
        let fur = hex(&coat.fur);
        for (mat, c) in [(Mat::Patch, &coat.patch), (Mat::Line, &coat.line), (Mat::Whisker, &coat.whisker), (Mat::Stripe, &coat.stripe), (Mat::Inner, &coat.inner)] {
            self.set_mat(mat, hex(c));
        }
        self.looks.line = hex(&coat.line);
        self.set_mat(Mat::Paw, hex(coat.paw.as_ref().unwrap_or(&coat.patch)));
        // The body and head draw their painted textures over a white material.
        for node in [self.looks.body_mesh, self.looks.skull] {
            let p = self.part_mut(node);
            p.color = DVec3::ONE;
            p.map = Some(fur);
        }
        self.set_mat(Mat::Ear, hex(coat.ear.as_ref().unwrap_or(&coat.fur)));
        let eye2 = coat.eye2.as_ref().unwrap_or(&coat.eye);
        self.paint_iris(0, &coat.eye, coat.eye_bottom.as_ref().unwrap_or(&coat.eye));
        self.paint_iris(1, eye2, coat.eye2_bottom.as_ref().or(coat.eye_bottom.as_ref()).unwrap_or(eye2));
        let pupil = coat.pupil.as_deref().unwrap_or("#0b0b0b");
        let pupil2 = coat.pupil2.as_deref().unwrap_or(pupil);
        for (i, c) in [pupil, pupil2].into_iter().enumerate() {
            let node = self.eyes[i].pupil;
            self.part_mut(node).color = hex(c);
        }
        // shortcut: paintCoat comes with the texture wiring (crate::paint::coat::paint_coat paints the canvases);
        // until then only its tail material and paintedCoat are kept.
        let tail = hex(coat.tail.as_ref().unwrap_or(&coat.fur));
        let ringed = coat.ring.is_some();
        let p = self.part_mut(self.tail);
        (p.color, p.map) = if ringed { (DVec3::ONE, Some(tail)) } else { (tail, None) };
        self.looks.painted = Some(coat.clone());
        self.place_forehead_stripes();
        self.set_mat(Mat::Lid, hex(coat.lid.as_ref().unwrap_or(&coat.fur)));
        self.apply_leg_colors(&coat);
        let pale = coat.pale || coat.fur == "#f8f6ef";
        self.looks.rim = hex(if pale { "#b5b1a2" } else { "#f1eee2" });
        self.looks.outline_scale = if pale { 0.7 } else { 1.0 };
        self.looks.shut = [hex(coat.shut.as_ref().unwrap_or(&coat.eye)), hex(coat.shut.as_ref().unwrap_or(eye2))];
        self.set_mat(Mat::WhiskerOut, hex(coat.whisker_out.as_ref().unwrap_or(&coat.line)));
        for node in self.looks.patches {
            self.nodes[node].visible = false;
        }
        self.key_glow = hex(&coat.eye);
    }

    /// applyColorOverrides, after applyCoat (which restored every part a cleared tweak gives back).
    fn apply_color_overrides(&mut self) {
        let get = |k: ColorKey| self.looks.overrides.get(&k).filter(|c| !c.is_empty()).cloned();
        let [eye, key, mouse, arm, paw, eye_right, ear, inner, accent] = ColorKey::ALL.map(get);
        if let Some(c) = &eye {
            self.paint_iris(0, c, c);
            self.paint_iris(1, c, c);
            self.looks.shut = [hex(c); 2];
            self.key_glow = hex(c);
        }
        if let Some(c) = &eye_right {
            self.paint_iris(1, c, c);
            self.looks.shut[1] = hex(c);
        }
        if let Some(c) = arm {
            let coat = Coat { leg: Some(c), leg_fade: Some([0.38, 0.62]), ..self.looks.coats[self.looks.index].clone() };
            self.apply_leg_colors(&coat);
        }
        for (mat, c) in [(Mat::Paw, paw), (Mat::Ear, ear), (Mat::Inner, inner)] {
            if let Some(c) = c {
                self.set_mat(mat, hex(&c));
            }
        }
        // No coat has an accent: unset, the accent keys and the mouse are orange and the glow keeps the eye colour.
        let accent_color = hex(accent.as_deref().unwrap_or("#f2b25c"));
        for k in &mut self.keys {
            if k.code == "Enter" || k.code == "Backquote" {
                k.base = accent_color;
            }
        }
        if let Some(c) = key.as_ref().or(accent.as_ref()) {
            self.key_glow = hex(c);
        }
        // The wheel's material is the button covers' too.
        self.wheel_color = hex(mouse.as_deref().or(accent.as_deref()).unwrap_or("#f2b25c"));
        for node in [self.mouse_wheel, self.covers[0], self.covers[1]] {
            self.part_mut(node).color = self.wheel_color;
        }
    }

    /// paintIris: the iris disc's vertex colours, `top` at the top edge to `bottom` at the bottom.
    fn paint_iris(&mut self, i: usize, top: &str, bottom: &str) {
        let (top, bottom) = (hex(top), hex(bottom));
        let mesh = self.part_mut(self.eyes[i].iris).mesh;
        let colors = &mut Arc::make_mut(&mut self.meshes[mesh]).colors;
        colors.resize(1 + DISC_RINGS * DISC_SEGMENTS, [0.0; 3]);
        colors[0] = mix(top, bottom, 0.5);
        for ring in 1..=DISC_RINGS {
            for seg in 0..DISC_SEGMENTS {
                // Positive sine is the top of the disc (see place_decal).
                let t = (1.0 - (seg as f64 / DISC_SEGMENTS as f64 * PI * 2.0).sin() * ring as f64 / DISC_RINGS as f64) / 2.0;
                colors[1 + (ring - 1) * DISC_SEGMENTS + seg] = mix(top, bottom, t);
            }
        }
        self.dirty[mesh] = true;
    }

    /// applyLegColors: the arm's vertex colours, legTop at the shoulder fading to leg toward the paw.
    fn apply_leg_colors(&mut self, coat: &Coat) {
        let top = hex(coat.leg_top.as_ref().unwrap_or(&coat.fur));
        let bottom = hex(coat.leg.as_ref().unwrap_or(&coat.fur));
        let [from, to] = coat.leg_fade.unwrap_or([0.5, 0.5]);
        self.set_mat(Mat::LegTop, top);
        for side in [L, R] {
            let mesh = self.part_mut(self.legs[side].core).mesh;
            let colors = &mut Arc::make_mut(&mut self.meshes[mesh]).colors;
            colors.clear();
            for row in 0..TUBE_ROWS {
                let along = if row <= TUBE_STEPS { row as f64 / TUBE_STEPS as f64 } else { 1.0 };
                let blend = if from == to { if along < from { 0.0 } else { 1.0 } } else { smoothstep(from, to, along) };
                colors.extend([mix(top, bottom, blend); TUBE_SIDES]);
            }
            self.dirty[mesh] = true;
        }
    }

    /// placeForeheadStripes: a coat with `brow` draws the three marks as long stripes running up over the crown.
    fn place_forehead_stripes(&mut self) {
        let brow = self.looks.coats[self.looks.index].brow;
        let mark_y = clamp(EYE_Y + 0.3, 0.34, 0.5);
        for (i, x) in [-0.2, 0.0, 0.2].into_iter().enumerate() {
            let node = self.looks.stripes[i];
            if brow {
                self.place_decal(node, x * 0.6, mark_y + 0.06 - f64::abs(x) * 0.1, 0.035, 0.16, -x * 0.6, 0.006);
            } else {
                self.place_decal(node, x * 0.8, mark_y - f64::abs(x) * 0.25, 0.04, 0.09, 0.0, 0.006);
            }
        }
    }

    /// Every `step`-th vertex colour of each named part's mesh that has them.
    pub fn named_vertex_colors(&self, step: usize) -> Vec<(&str, Vec<[f32; 3]>)> {
        self.names.iter().filter_map(|(n, i)| {
            let p = self.parts.iter().find(|p| p.node == *i)?;
            let colors = &self.meshes[p.mesh].colors;
            (!colors.is_empty()).then(|| (n.as_str(), colors.iter().step_by(step).copied().collect()))
        }).collect()
    }

    /// peekColors: the paw and outline colours ("#rrggbb"), for the edge-peek paws the adapter draws.
    pub fn peek_colors(&self) -> (String, String) {
        let rgb = |c: DVec3| format!("#{:06x}", color_hex(c.to_array()));
        (rgb(self.mat_color(Mat::Paw)), rgb(self.mat_color(Mat::Line)))
    }

    /// A butterfly scene starts: the wings take the colour farthest from the fur (the JS builds one mesh per colour
    /// on first use), and the butterfly shows.
    pub(super) fn show_butterfly(&mut self) {
        self.nodes[self.bf_mesh.group].visible = true;
        let fur = hex(&self.looks.coats[self.looks.index].fur);
        let color = ["#ff9f1c", "#4cc9f0", "#ffd23f", "#f15bb5"].into_iter().map(hex)
            .fold((DVec3::ZERO, -1.0), |best, c| {
                let d = (c - fur).length_squared();
                if d > best.1 { (c, d) } else { best }
            }).0;
        for i in 0..4 {
            let (edge, fill) = (self.bf_mesh.edges[i], self.bf_mesh.fills[i]);
            self.part_mut(edge).color = color * 0.5;
            self.part_mut(fill).color = color;
        }
    }
}
