//! The Magic Trackpad in the mouse's place: shown while a pad source is set; contacts, the click mark, and the toy
//! mouse (the paw's target) following the finger.
use super::*;

// A 160 x 114.9 footprint, narrowed from 0.9 so it clears the keyboard base.
const PAD_WIDTH: f64 = 0.64;
const PAD_DEPTH: f64 = PAD_WIDTH * 114.9 / 160.0;
pub(super) const PAD_TOP_Y: f64 = 0.034;
// Moved out from the mouse spot: the keyboard base is taller and hides the pad's inner edge in perspective.
const PAD_OUTSET: f64 = 0.1;

/// A point on the pad as fractions from the user's top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadPoint {
    pub x: f64,
    pub y: f64,
}

/// The click mark: where, its scale and opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadClick {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    pub opacity: f64,
}

/// One trackpad frame (the adapter's padSource()): the pointer finger, pressed, up to five contacts, the click mark.
#[derive(Clone, Debug, PartialEq)]
pub struct PadFrame {
    pub x: f64,
    pub y: f64,
    pub pressed: bool,
    pub contacts: Vec<PadPoint>,
    pub click: Option<PadClick>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Pad {
    group: usize,
    glass: usize,
    dots: [usize; 5],
    click_mark: usize,
}

/// setPadPoint: the user's left edge is the KeyQ side (+x), the top edge the Digit1 row (+z).
fn pad_point(x: f64, y: f64, height: f64) -> DVec3 {
    DVec3::new((0.5 - clamp(x, 0.0, 1.0)) * PAD_WIDTH, height, (0.5 - clamp(y, 0.0, 1.0)) * PAD_DEPTH)
}

impl Cat3d {
    /// buildPad, at creation (the renderer takes its meshes then), hidden until a pad source is set.
    pub(super) fn build_pad(&mut self) {
        let group = self.node(None, DVec3::ZERO);
        self.nodes[group].visible = false;
        let g = Some(group);
        let edge_mesh = self.mesh(rounded_slab(PAD_WIDTH, PAD_DEPTH, 0.04, 0.03));
        self.part(g, edge_mesh, hex("#b2b7bc"), Side::Front);
        let glass_mesh = self.mesh(rounded_slab(PAD_WIDTH - 0.024, PAD_DEPTH - 0.024, 0.03, PAD_TOP_Y - 0.03));
        let glass = self.part(g, glass_mesh, hex("#e9ecee"), Side::Front);
        self.nodes[glass].pos.y = 0.03;
        let flat = DMat4::from_rotation_x(-PI / 2.0);
        let dot_mesh = self.mesh(circle(0.03, 16).transformed(flat));
        let dots = [(); 5].map(|_| self.part(g, dot_mesh, hex("#9aa0a6"), Side::Front));
        // The 2D click mark: a #1555bd ring with white edges, transparent (the click's opacity), no depth write.
        let click_mark = self.node(g, DVec3::ZERO);
        let white_mesh = self.mesh(ring(0.0345, 0.058, 32).transformed(flat));
        let white = self.part(Some(click_mark), white_mesh, hex("#ffffff"), Side::Front);
        self.part_mut(white).order = 3;
        let blue_mesh = self.mesh(ring(0.0396, 0.0528, 32).transformed(flat));
        let blue = self.part(Some(click_mark), blue_mesh, hex("#1555bd"), Side::Front);
        self.part_mut(blue).order = 4;
        for ring in [white, blue] {
            let p = self.part_mut(ring);
            (p.blend, p.depth_write) = (Blend::Normal, false);
        }
        self.nodes[blue].pos.y = 0.001;
        self.name("pad.group", group);
        self.name("pad.glass", glass);
        for (i, d) in dots.iter().enumerate() {
            self.name(format!("pad.dots[{i}]"), *d);
        }
        self.name("pad.clickMark", click_mark);
        self.pad = Pad { group, glass, dots, click_mark };
    }

    /// setPadSource: the pad replaces the toy mouse (whose group stays visible: it gates mouseInUse).
    pub fn set_pad_source(&mut self, on: bool, now: f64) {
        self.catch_up(now);
        self.pad_on = on;
        // The robot (or its lump) stands in for both; its end puts back whichever `pad_on` says then (K104).
        if !self.robot_out() {
            self.show_mouse_or_pad(true);
        }
    }

    /// The pad (`pad_on`) or the toy mouse's parts shown, or (`on` false) both hidden. The mouse's group itself
    /// is left alone: its visibility is "Show mouse". The button covers stay hidden for `animate_mouse` to show:
    /// a scene can end after it in a frame.
    pub(super) fn show_mouse_or_pad(&mut self, on: bool) {
        self.nodes[self.pad.group].visible = on && self.pad_on;
        for i in 0..self.nodes.len() {
            if self.nodes[i].parent == Some(self.mouse_group) {
                self.nodes[i].visible = on && !self.pad_on && !self.covers.contains(&i);
            }
        }
    }

    /// The pad's middle on the desk.
    pub(super) fn pad_middle(&self) -> DVec3 {
        DVec3::new(self.mouse_rest.x + self.mouse_rest.x.signum() * PAD_OUTSET, 0.0, self.mouse_rest.z)
    }

    /// What padSource() returns from now on (None: no frame).
    pub fn set_pad_frame(&mut self, frame: Option<PadFrame>, now: f64) {
        self.catch_up(now);
        self.pad_frame = frame;
    }

    /// updatePad, each frame while a pad source is set.
    pub(super) fn update_pad(&mut self) {
        let Pad { group, glass, dots, click_mark } = self.pad;
        let at = self.pad_middle();
        self.nodes[group].pos = at;
        let frame = self.pad_frame.clone();
        let pressed = frame.as_ref().is_some_and(|f| f.pressed);
        self.part_mut(glass).color = hex(if pressed { "#dfe3e5" } else { "#e9ecee" });
        for (i, dot) in dots.into_iter().enumerate() {
            let contact = frame.as_ref().and_then(|f| f.contacts.get(i));
            self.nodes[dot].visible = contact.is_some();
            if let Some(c) = contact {
                self.nodes[dot].pos = pad_point(c.x, c.y, PAD_TOP_Y + 0.002);
            }
        }
        let click = frame.as_ref().and_then(|f| f.click);
        self.nodes[click_mark].visible = click.is_some();
        if let Some(c) = click {
            self.nodes[click_mark].pos = pad_point(c.x, c.y, PAD_TOP_Y + 0.003);
            self.nodes[click_mark].scale = DVec3::splat(c.scale);
            for p in self.parts.iter_mut().filter(|p| self.nodes[p.node].parent == Some(click_mark)) {
                p.opacity = c.opacity;
            }
        }
        if let Some(f) = &frame {
            self.nodes[self.mouse_group].pos = pad_point(f.x, f.y, 0.0) + at;
        }
    }
}
