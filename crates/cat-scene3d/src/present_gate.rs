//! K102: a frame the eye could not tell from the one on screen is not presented. Every drawn vertex within `px` device
//! pixels of where it shows, every colour within half a step of 255, the same draws, textures, rim and outline: the
//! frame is still computed (the model, hits and overlays keep the full rate), but its GPU work and its present, which
//! costs macOS's compositor more than the whole frame costs the app, wait until the changes add up. A frame that
//! changes only what is drawn over the scene (key chips, the Zzz, the marks) draws those over the scene the renderer kept.
use crate::{CanvasTexture, DrawItem, DrawList, MarkDraw, MeshData, ZzzDraw};
use glam::{Mat4, Vec3, Vec4};
use std::cell::OnceCell;
use std::sync::Arc;

/// Half a step of an 8-bit channel: a colour change below it shows as the same pixel.
const COLOR_STEP: f32 = 0.5 / 255.0;

/// What a frame changes on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Nothing the eye could tell: the frame is not presented.
    None,
    /// Only the chips, the Zzz or the marks: drawn over the scene last presented.
    Overlays,
    Scene,
}

pub struct PresentGate {
    /// Device pixels a vertex may move before the frame is presented.
    px: f32,
    shown: Option<Shown>,
}

/// What the screen shows: the last presented frame's list, meshes (shared, so a held mesh costs nothing until the
/// model moves it) and texture versions.
struct Shown {
    list: DrawList,
    meshes: Vec<Arc<MeshData>>,
    /// Each mesh's bounding box, measured when it is first asked for (a mesh that is new every frame never is) and kept
    /// as long as the model keeps the mesh.
    boxes: Vec<OnceCell<[Vec3; 2]>>,
    textures: Vec<u64>,
    /// Target size and pixel ratio.
    target: (u32, u32, f32),
}

impl PresentGate {
    pub fn new(px: f32) -> PresentGate {
        PresentGate { px, shown: None }
    }

    /// What the frame changes against the one on screen. `target`: the surface's size in device pixels and the pixel
    /// ratio the frame draws at.
    pub fn change(&self, list: &DrawList, meshes: &[Arc<MeshData>], textures: &[CanvasTexture], target: (u32, u32, f32)) -> Change {
        let Some(s) = &self.shown else { return Change::Scene };
        if self.scene_changed(s, list, meshes, textures, target) {
            Change::Scene
        } else if self.overlays_changed(s, list, target) {
            Change::Overlays
        } else {
            Change::None
        }
    }

    fn scene_changed(&self, s: &Shown, list: &DrawList, meshes: &[Arc<MeshData>], textures: &[CanvasTexture], target: (u32, u32, f32)) -> bool {
        if s.target != target
            || s.list.rim != list.rim
            || s.list.outline_px != list.outline_px
            || s.list.fx != list.fx
            || s.list.items.len() != list.items.len()
            || s.list.caps.len() != list.caps.len()
            || s.meshes.len() != meshes.len()
            || s.textures.len() != textures.len()
            || s.textures.iter().zip(textures).any(|(v, t)| *v != t.version)
        {
            return true;
        }
        let px2 = self.px * self.px;
        let (w, h) = (target.0 as f32 / 2.0, target.1 as f32 / 2.0);
        // The largest move of any vertex, as `to` sees it against `from`, past the limit. A mesh only carried by
        // another matrix (the breathing body) is first bounded from its box's corners: in the idle cat's held frames
        // that settles three quarters of the vertices without projecting one.
        let moved = |from: Mat4, to: Mat4, k: usize, old: &Arc<MeshData>, new: &Arc<MeshData>| {
            if Arc::ptr_eq(old, new) && (from == to || moves_less(from, to, s.boxes[k].get_or_init(|| bounds(old)), w, h, px2)) {
                return false;
            }
            old.positions.len() != new.positions.len()
                || old.positions.iter().zip(&new.positions).any(|(a, b)| {
                    let (a, b) = (from.project_point3(Vec3::from(*a)), to.project_point3(Vec3::from(*b)));
                    let (dx, dy) = ((a.x - b.x) * w, (a.y - b.y) * h);
                    dx * dx + dy * dy >= px2
                })
        };
        for (a, b) in s.list.items.iter().zip(&list.items) {
            if !same_draw(a, b) || moved(s.list.view_proj * a.world, list.view_proj * b.world, a.mesh, &s.meshes[a.mesh], &meshes[b.mesh]) {
                return true;
            }
        }
        for (a, b) in s.list.caps.iter().zip(&list.caps) {
            if a.mesh != b.mesh || a.instances.len() != b.instances.len() {
                return true;
            }
            for (i, j) in a.instances.iter().zip(&b.instances) {
                let from = s.list.view_proj * a.world * Mat4::from_translation(i.offset.into());
                let to = list.view_proj * b.world * Mat4::from_translation(j.offset.into());
                if !close(&i.color, &j.color) || moved(from, to, a.mesh, &s.meshes[a.mesh], &meshes[b.mesh]) {
                    return true;
                }
            }
        }
        false
    }

    /// The chips, the Zzz and the marks: the same tags, letters and marks, as opaque, at the same places (each point as
    /// its frame projects it, less its lift) and sizes.
    fn overlays_changed(&self, s: &Shown, list: &DrawList, target: (u32, u32, f32)) -> bool {
        let px2 = self.px * self.px;
        let (w, h) = (target.0 as f32 / 2.0, target.1 as f32 / 2.0);
        let moved = |a: [f32; 3], b: [f32; 3], lift: f32| {
            let (pa, pb) = (s.list.view_proj.project_point3(a.into()), list.view_proj.project_point3(b.into()));
            let (dx, dy) = ((pa.x - pb.x) * w, (pb.y - pa.y) * h - lift * target.2);
            dx * dx + dy * dy >= px2
        };
        if s.list.chips.len() != list.chips.len() {
            return true;
        }
        for (a, b) in s.list.chips.iter().zip(&list.chips) {
            if a.label != b.label || a.colors != b.colors || (a.opacity - b.opacity).abs() >= COLOR_STEP || moved(a.at, b.at, a.lift - b.lift) {
                return true;
            }
        }
        if s.list.marks.len() != list.marks.len() || s.list.marks.iter().zip(&list.marks).any(|(a, b)| mark_moved(a, &s.list, b, list, target, self.px)) {
            return true;
        }
        match (&s.list.zzz, &list.zzz) {
            (None, None) => false,
            (Some(a), Some(b)) => a.font_px != b.font_px || a.turn != b.turn || moved(a.at, b.at, 0.0) || (0..3).any(|i| letter_moved(a, b, i, target.2, self.px)),
            _ => true,
        }
    }

    /// The frame was presented: it is what the screen shows now. Overlays only: the scene shown stays the last one.
    pub fn presented(&mut self, list: DrawList, meshes: &[Arc<MeshData>], textures: &[CanvasTexture], target: (u32, u32, f32), change: Change) {
        if let (Change::Overlays, Some(s)) = (change, &mut self.shown) {
            (s.list.chips, s.list.zzz, s.list.marks) = (list.chips, list.zzz, list.marks);
            return;
        }
        let old = self.shown.take();
        let boxes = meshes.iter().enumerate().map(|(k, m)| match &old {
            Some(s) if s.meshes.get(k).is_some_and(|o| Arc::ptr_eq(o, m)) => s.boxes[k].clone(),
            _ => OnceCell::new(),
        });
        let boxes = boxes.collect();
        self.shown = Some(Shown { list, meshes: meshes.to_vec(), boxes, textures: textures.iter().map(|t| t.version).collect(), target });
    }

    /// The screen's picture is not known (a frame not drawn, the window hidden): the next frame presents.
    pub fn forget(&mut self) {
        self.shown = None;
    }
}

/// The box around a mesh's vertices (a point at the origin for none: nothing to move).
fn bounds(m: &MeshData) -> [Vec3; 2] {
    let mut it = m.positions.iter().map(|p| Vec3::from(*p));
    let first = it.next().unwrap_or(Vec3::ZERO);
    it.fold([first, first], |[lo, hi], p| [lo.min(p), hi.max(p)])
}

/// Whether every point of the box `[lo, hi]` moves less than sqrt(`px2`) device pixels (`w`, `h`: half the target)
/// from `from` to `to`. With c = from·p and d = (to - from)·p, the move in NDC is (d.xy·c.w - c.xy·d.w) / (c.w·(c.w +
/// d.w)): each part is affine in p, so its largest size (and the least w) over the box is at a corner. A bound, never
/// less than the true move; false when the box reaches behind the camera.
fn moves_less(from: Mat4, to: Mat4, [lo, hi]: &[Vec3; 2], w: f32, h: f32, px2: f32) -> bool {
    let delta = to - from;
    let (mut dx, mut dy, mut dw, mut cx, mut cy, mut cw) = (0f32, 0f32, 0f32, 0f32, 0f32, 0f32);
    let (mut w1, mut w2) = (f32::MAX, f32::MAX);
    for i in 0..8 {
        let p = Vec4::new([lo.x, hi.x][i & 1], [lo.y, hi.y][i >> 1 & 1], [lo.z, hi.z][i >> 2], 1.0);
        let (c, d) = (from * p, delta * p);
        (dx, dy, dw) = (dx.max(d.x.abs()), dy.max(d.y.abs()), dw.max(d.w.abs()));
        (cx, cy, cw) = (cx.max(c.x.abs()), cy.max(c.y.abs()), cw.max(c.w));
        (w1, w2) = (w1.min(c.w), w2.min(c.w + d.w));
    }
    if w1 <= 0.0 || w2 <= 0.0 {
        return false;
    }
    let (x, y) = ((dx * cw + cx * dw) * w, (dy * cw + cy * dw) * h);
    x * x + y * y < px2 * (w1 * w2) * (w1 * w2)
}

/// Whether Zzz letter `i` rose or faded enough to show: a quarter pixel, half a step of 255.
fn letter_moved(a: &ZzzDraw, b: &ZzzDraw, i: usize, scale: f32, px: f32) -> bool {
    let ((la, oa), (lb, ob)) = (a.bob(i), b.bob(i));
    ((la - lb) * scale).abs() >= px || (oa - ob).abs() >= COLOR_STEP
}

/// Whether mark `a` of frame `la` and `b` of `lb` would differ on screen: another drawing or turn, half a step of
/// opacity, its centre or its edge a quarter pixel away.
fn mark_moved(a: &MarkDraw, la: &DrawList, b: &MarkDraw, lb: &DrawList, (w, h, scale): (u32, u32, f32), px: f32) -> bool {
    a.kind != b.kind
        || a.size_px != b.size_px
        || a.turn != b.turn
        || a.mirror != b.mirror
        || (a.opacity - b.opacity).abs() >= COLOR_STEP
        || ((a.scale - b.scale) * a.size_px * scale).abs() >= px
        || a.centre(la.view_proj, (w, h, scale)).distance_squared(b.centre(lb.view_proj, (w, h, scale))) >= px * px
}

/// The same draw call but for the vertices' positions: mesh, material and state.
fn same_draw(a: &DrawItem, b: &DrawItem) -> bool {
    a.mesh == b.mesh
        && a.texture == b.texture
        && a.side == b.side
        && a.layer == b.layer
        && a.order == b.order
        && a.vertex_colors == b.vertex_colors
        && a.blend == b.blend
        && a.depth_test == b.depth_test
        && a.depth_write == b.depth_write
        && close(&a.color, &b.color)
        && (a.opacity - b.opacity).abs() < COLOR_STEP
}

fn close(a: &[f32; 3], b: &[f32; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < COLOR_STEP)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cat3d;

    #[test]
    fn holds_frames_the_eye_cannot_tell_apart() {
        let cat = Cat3d::new(420.0, 440.0, 0.0);
        let list = cat.draw_list();
        let target = (420, 440, 1.0);
        let mut gate = PresentGate::new(0.25);
        let change = |g: &PresentGate, l: &DrawList| g.change(l, cat.meshes(), cat.textures(), target);
        let needs = |g: &PresentGate, l: &DrawList| change(g, l) != Change::None;
        assert_eq!(change(&gate, &list), Change::Scene, "nothing on screen yet");
        gate.presented(list.clone(), cat.meshes(), cat.textures(), target, Change::Scene);
        assert!(!needs(&gate, &list));
        // The whole picture moved right by `px` device pixels (a clip-space shift of 2 px / width).
        let shifted = |px: f32| {
            let mut l = list.clone();
            l.view_proj = Mat4::from_translation(Vec3::new(2.0 * px / 420.0, 0.0, 0.0)) * l.view_proj;
            l
        };
        assert!(!needs(&gate, &shifted(0.1)));
        assert!(needs(&gate, &shifted(0.3)));
        let tinted = |step: f32| {
            let mut l = list.clone();
            l.items[0].color[0] = (l.items[0].color[0] + step / 255.0).min(1.0) - if l.items[0].color[0] > 0.5 { 2.0 * step / 255.0 } else { 0.0 };
            l
        };
        assert!(!needs(&gate, &tinted(0.2)));
        assert!(needs(&gate, &tinted(1.0)));
        // A key chip shows, rises past a quarter pixel: presented over the scene; the same chip, or one risen less,
        // holds.
        let mut chip = list.clone();
        chip.chips.push(crate::ChipDraw { label: "F".into(), colors: None, at: [0.0, 0.75, 0.5], lift: 0.0, opacity: 1.0 });
        assert_eq!(change(&gate, &chip), Change::Overlays);
        gate.presented(chip.clone(), cat.meshes(), cat.textures(), target, Change::Overlays);
        assert!(!needs(&gate, &chip));
        chip.chips[0].lift = 0.1;
        assert!(!needs(&gate, &chip));
        chip.chips[0].lift = 0.5;
        assert_eq!(change(&gate, &chip), Change::Overlays);
        // K103: a mark shows; it pulses or fades less than shows (holds), or more (presented over the scene).
        let mut mark = list.clone();
        mark.marks.push(crate::MarkDraw::new(crate::MarkKind::Vein, crate::MarkAt::World([0.0, 1.6, 0.0]), 26.46));
        assert_eq!(change(&gate, &mark), Change::Overlays);
        gate.presented(mark.clone(), cat.meshes(), cat.textures(), target, Change::Overlays);
        mark.marks[0].scale = 1.005;
        mark.marks[0].opacity = 0.999;
        assert!(!needs(&gate, &mark));
        mark.marks[0].scale = 1.02;
        assert_eq!(change(&gate, &mark), Change::Overlays);
        mark.marks[0].scale = 1.0;
        mark.marks[0].offset = [0.3, 0.0];
        assert_eq!(change(&gate, &mark), Change::Overlays, "moved a third of a pixel");
        assert_eq!(gate.change(&list, cat.meshes(), cat.textures(), (840, 880, 2.0)), Change::Scene, "another size");
        gate.forget();
        assert_eq!(change(&gate, &list), Change::Scene, "screen unknown");
    }

    #[test]
    fn the_zzz_presents_over_the_kept_scene_and_small_moves_add_up() {
        let cat = Cat3d::new(420.0, 440.0, 0.0);
        let target = (420, 440, 1.0);
        let mut gate = PresentGate::new(0.25);
        let mut list = cat.draw_list();
        list.zzz = Some(ZzzDraw { at: [0.5, 1.6, 0.0], font_px: 26.46, seconds: 0.0, still: false, turn: 0.0 });
        let change = |g: &PresentGate, l: &DrawList| g.change(l, cat.meshes(), cat.textures(), target);
        gate.presented(list.clone(), cat.meshes(), cat.textures(), target, Change::Scene);
        let at = |seconds: f64| {
            let mut l = list.clone();
            l.zzz.as_mut().unwrap().seconds = seconds;
            l
        };
        assert_eq!(change(&gate, &at(0.0)), Change::None);
        // The first letter eases in: a frame into its rise it has not faded enough to show; 0.1 s in it has.
        assert_eq!(change(&gate, &at(0.033)), Change::None);
        assert_eq!(change(&gate, &at(0.1)), Change::Overlays);
        gate.presented(at(0.1), cat.meshes(), cat.textures(), target, Change::Overlays);
        assert_eq!(change(&gate, &at(0.102)), Change::None);
        // The scene moved a fifth of a pixel at each of two overlay presents: still compared with the one on screen,
        // so the second move shows.
        let nudge = |l: &mut DrawList, px: f32| l.view_proj = Mat4::from_translation(Vec3::new(2.0 * px / 420.0, 0.0, 0.0)) * l.view_proj;
        let mut next = at(0.2);
        nudge(&mut next, 0.2);
        assert_eq!(change(&gate, &next), Change::Overlays);
        gate.presented(next.clone(), cat.meshes(), cat.textures(), target, Change::Overlays);
        nudge(&mut next, 0.2);
        assert_eq!(change(&gate, &next), Change::Scene);
        let mut gone = list.clone();
        gone.zzz = None;
        assert_eq!(change(&gate, &gone), Change::Overlays, "woke up");
    }

    /// K104: effects that show, change or clear redraw the scene (the toon ones draw in it): input mid-beam clears
    /// them all on the next frame.
    #[test]
    fn fx_appearing_or_clearing_is_a_scene_change() {
        let mut cat = Cat3d::new(420.0, 440.0, 0.0);
        for i in 1..=30 {
            cat.animate(i as f64 * 16.0);
        }
        let list = cat.draw_list();
        let target = (420, 440, 1.0);
        let mut gate = PresentGate::new(0.25);
        let change = |g: &PresentGate, l: &DrawList| g.change(l, cat.meshes(), cat.textures(), target);
        gate.presented(list.clone(), cat.meshes(), cat.textures(), target, Change::Scene);
        assert_eq!(change(&gate, &list), Change::None);
        let mut lit = list.clone();
        let glow = crate::FxDraw { kind: crate::FxKind::Glow, ramp: crate::FxRamp::Atomic, at: [0.0, 1.6, 0.5], to: [0.0; 3], size: 0.3, spin: 0.0, age: 0.0, alpha: 1.0, seed: 0.0 };
        lit.fx.push(glow);
        assert_eq!(change(&gate, &lit), Change::Scene, "an effect shows");
        gate.presented(lit.clone(), cat.meshes(), cat.textures(), target, Change::Scene);
        assert_eq!(change(&gate, &lit), Change::None);
        lit.fx[0].age = 0.01;
        assert_eq!(change(&gate, &lit), Change::Scene, "it aged");
        assert_eq!(change(&gate, &list), Change::Scene, "every effect cleared");
    }

    #[test]
    fn the_box_bound_never_clears_a_move_a_vertex_shows() {
        let cat = Cat3d::new(420.0, 440.0, 0.0);
        let list = cat.draw_list();
        let (w, h, px) = (210.0, 220.0, 0.25f32);
        let mut cleared = 0;
        for item in &list.items {
            let mesh = &cat.meshes()[item.mesh];
            let (from, b) = (list.view_proj * item.world, bounds(mesh));
            for k in 1..=30 {
                let s = k as f32 * 1e-4;
                let nudge = Mat4::from_scale_rotation_translation(Vec3::splat(1.0 + s), glam::Quat::from_rotation_y(s), Vec3::new(s, -s, s));
                for to in [list.view_proj * item.world * nudge, list.view_proj * nudge * item.world] {
                    let exact = mesh.positions.iter().map(|p| {
                        let (a, b) = (from.project_point3(Vec3::from(*p)), to.project_point3(Vec3::from(*p)));
                        ((a.x - b.x) * w).hypot((a.y - b.y) * h)
                    });
                    let exact = exact.fold(0.0, f32::max);
                    if moves_less(from, to, &b, w, h, px * px) {
                        assert!(exact < px, "mesh {} moved {exact} px", item.mesh);
                        cleared += 1;
                    }
                }
            }
        }
        assert!(cleared > list.items.len(), "the bound clears small moves ({cleared})");
    }
}
