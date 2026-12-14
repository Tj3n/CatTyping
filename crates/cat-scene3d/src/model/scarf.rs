//! The scarf (K62): the collar's alternative, worn in the collar colour. The user's model, baked by scripts/hats/bake.py
//! with "shade" (assets/scarf.hat): a thick wrap round the neck on the collar's ring and one end over its front,
//! hanging down the chest left of the middle with a white fringe. Its picture holds only the light and where the model
//! is white: the strap's two colours are painted through it when the strap changes, so it keeps its shadows in every
//! colour and the fringe stays white. It lives in the body group, as the collar's strap does, so it breathes and leans
//! with the body.
//! The whole end, from its top edge over the wrap down to the fringe, is skinned to a chain of bones, the wrap itself
//! rigid: each bone follows the one above on its own spring, so a swing starts at the top and runs down to the fringe,
//! which comes last and overshoots most. The top bone is nudged by each landing paw, the body's lean and the head's
//! turn; the chain shivers at each key, keeps the part over the wrap on the wrap's front and tips forward over the
//! arms. Asleep the wrap flattens onto the neck under the head and the end draws up into it.
//!
//! Baked from the user's scarf.glb in two steps: scripts/hats/scarf-turn.py turns it so the end hangs left of the
//! middle facing the viewer, as in the user's picture (and thins and shortens the fringe strands and darkens a crease
//! down the end's right edge over the wrap), with
//! `'{"axis":[0,0.03],"turn":-21,"face":[0.2,0.33],"shift":0.03,"fringe":{"x":[-0.0985,-0.051,0,0.051,0.0985],"y":-0.49,"hem":0.11,"tip":0.025,"w":0.65,"l":0.45},"crease":{"x":[0.06,0.1],"y":-0.25,"z":[0.3,0.56],"k":0.55},"narrow":{"z":[0.11,0.32],"k":0.75}}'`,
//! then bake.py fits it under the head, level and on the collar's line, with
//! `'{"s":[1.8,1.95,2.35],"rot":[8,2.5,0],"squash":[[0.09,0.34,0.45]],"anchor":[0,0.03,0.32],"target":[0,1.943,0.1],"tris":12000,"shade":true,"ambient":0.4,"sun":2.0}'`.
use super::*;

/// The fringe's colour, whatever the scarf's, and how dark its shade side is.
const FRINGE: (&str, f64) = ("#f4f1ea", 0.6);
/// The end's bones: where each starts down the end (0 at its top edge over the wrap, 1 at the fringe's tips), the
/// frequency (Hz) and damping ratio of its spring after the bone above, its share of the shiver, and its share of
/// the turn that keeps the end plumb as the body leans (all of it where the end leaves the wrap, at about 0.55: above
/// that it lies on the wrap and leans with it). Each lags the one above, less damped down the chain, so the fringe
/// overshoots most.
pub(super) const BONES: [(f64, f64, f64, f64, f64); 4] =
    [(0.0, 1.4, 0.65, 0.4, 0.0), (0.3, 2.1, 0.6, 0.3, 0.0), (0.55, 3.0, 0.55, 0.2, 1.0), (0.8, 2.8, 0.55, 0.1, 0.0)];
/// How far down the end its top strip stays with the wrap while the first bone takes it over, and the blend either
/// side of the other joints.
const JOINT: (f64, f64) = (0.15, 0.08);
/// A landing paw's nudge on the top bone (rad/s), and the most each bone turns from hanging plumb (the top one) or
/// from the bone above (rad, well short of flipping over the wrap).
const SWING: (f64, f64) = (3.8, 0.35);
/// How hard a change of the body's lean and of the head's turn swing the end the other way (rad/s per unit).
const DRIVE: (f64, f64) = (3.0, 18.0);
/// The wrap's front as a height field, for the part of the end lying on it: cell size and search radius.
const FRONT: (f64, f64) = (0.025, 0.04);
/// Each landing paw's shiver on top of the swing, as the keyboard dips: angle (rad), decay (ms), frequency (Hz).
const SHIVER: (f64, f64, f64) = (0.25, 120.0, 8.0);

/// The sitting body group's scale: the scarf is built round the sitting cat, then kept in body-local space.
const SIT_BODY: DVec3 = DVec3::new(BODY_W, BODY_H, 1.0);

/// Asleep: the wrap's middle's height on the neck, and how much of its own height it keeps.
const SLEEP: (f64, f64) = (1.69, 0.5);
/// The end's back face is kept in this many steps down its length.
const BACK: usize = 16;

#[derive(Default)]
pub(super) struct Scarf {
    pub(super) node: usize,
    mesh: usize,
    part: usize,
    png: &'static [u8],
    /// Per vertex, body-local: sitting and sleeping.
    pub(super) sit: Vec<DVec3>,
    sleep: Vec<DVec3>,
    /// The loaf and each bone's turn from its rest (shiver included) the mesh was last built at, and the most any
    /// bone is turned.
    loaf: Option<f64>,
    pub(super) drawn: [f64; BONES.len()],
    pub(super) most: f64,
    /// Per vertex: how far down the end it is (0 on the wrap and the end's top strip, 1 at the fringe's tips).
    pub(super) along: Vec<f64>,
    /// The vertices the bones move (along above 0).
    pub(super) end: Vec<usize>,
    /// The cat group's space, sitting: the bones' joints (on the end's middle line), the end's top, the y it leaves the
    /// wrap at, the hanging part's middle x, its lowest y, half its width, and its back face's z down its length (BACK
    /// steps).
    pub(super) joints: [DVec3; BONES.len()],
    pub(super) top: f64,
    pub(super) free: f64,
    x: f64,
    low: f64,
    half: f64,
    back: Vec<f64>,
    /// How far it is tipped forward below the wrap to stay in front of the arms and paws (the slope, and the most any
    /// row moves out), and as drawn.
    pub(super) tilt: f64,
    push: f64,
    tilted: (f64, f64),
    /// The wrap's front z over the end's part of it (FRONT cells from `front_at`, `front_w` wide).
    front: Vec<f64>,
    front_at: (f64, f64),
    front_w: usize,
    /// Each bone's angle (about the view axis, in the body group) and speed, and the body shear and head turn it last
    /// saw.
    pub(super) swing: [(f64, f64); BONES.len()],
    pub(super) shear: Option<f64>,
    turned: Option<f64>,
    /// The strap colours it is painted in now.
    color: Option<(&'static str, &'static str)>,
}

impl Scarf {
    /// The wrap's front z at (x, y) in the cat group's space, sitting, between its cells (NaN off the wrap's sides).
    pub(super) fn front(&self, x: f64, y: f64) -> f64 {
        let (u, v) = ((x - self.front_at.0) / FRONT.0, (y - self.front_at.1) / FRONT.0);
        let h = self.front.len() / self.front_w;
        let (i, j) = ((u.floor().max(0.0) as usize).min(self.front_w - 2), (v.floor().max(0.0) as usize).min(h - 2));
        let (fu, fv) = ((u - i as f64).clamp(0.0, 1.0), (v - j as f64).clamp(0.0, 1.0));
        let at = |i: usize, j: usize| self.front[j * self.front_w + i];
        lerp(lerp(at(i, j), at(i + 1, j), fu), lerp(at(i, j + 1), at(i + 1, j + 1), fu), fv)
    }
}

/// The sitting body's surface at height `y`: `a` 0.25 is the front.
pub(super) fn body_at(a: f64, y: f64) -> DVec3 {
    static SHAPE: std::sync::OnceLock<BodyShape> = std::sync::OnceLock::new();
    let shape = SHAPE.get_or_init(|| BodyShape::new(NECK_W, SHOULDER_W));
    shape.surface(a, y / SIT_BODY.y / BODY_HEIGHT) * SIT_BODY
}

/// How far forward the sitting body is at (x, y).
#[cfg(test)]
pub(super) fn chest_z(x: f64, y: f64) -> f64 {
    let half = body_at(0.0, y).x;
    body_at((x / half).clamp(-1.0, 1.0).acos() / TAU, y).z
}

/// Where `p` goes asleep: onto the neck under the sinking head, the wrap (its middle at `mid`) pressed flatter and
/// the end, below `free`, drawn up into it.
fn asleep(p: DVec3, mid: f64, free: f64) -> DVec3 {
    let y = SLEEP.0 + (p.y.max(free) - mid) * SLEEP.1;
    let c = (body_at(0.25, y).z + body_at(0.75, y).z) / 2.0;
    let s = body_at(((p.z - c).atan2(p.x) / TAU).rem_euclid(1.0), y);
    s + (s - DVec3::new(0.0, y, c)).normalize() * 0.01
}

/// The step of the end's back face `along` is in.
fn step(along: f64) -> usize {
    ((along * BACK as f64) as usize).min(BACK - 1)
}

/// The baked picture painted in the scarf's colour and its shade side's: red is the light (0 the shade side's
/// colour, 1 the scarf's), green high where the model is white, which stays white.
fn paint(px: &[u8], color: DVec3, edge: DVec3) -> Arc<[u8]> {
    let white = hex(FRINGE.0);
    px.chunks(4).flat_map(|t| {
        let light = t[0] as f64 / 255.0;
        let fringe = smoothstep(0.3, 0.7, t[1] as f64 / 255.0);
        let c = edge.lerp(color, light).lerp((white * FRINGE.1).lerp(white, light), fringe);
        let c = (c * 255.0).round().clamp(DVec3::ZERO, DVec3::splat(255.0));
        [c.x as u8, c.y as u8, c.z as u8, 255]
    }).collect()
}

/// The swing angle at which the end hangs plumb in the body leaning by `shear_x` (x' = x + shear_x * y): the shear
/// tips it one way, the swing turns it back.
pub(super) fn plumb(shear_x: f64) -> f64 {
    shear_x.atan()
}

/// `p` turned about the view axis by the angle whose sine and cosine are `(s, c)`.
fn turn(p: DVec3, (s, c): (f64, f64)) -> DVec3 {
    DVec3::new(p.x * c - p.y * s, p.x * s + p.y * c, p.z)
}

fn dv(p: [f32; 3]) -> DVec3 {
    DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)
}

impl Cat3d {
    /// The scarf, hidden. Built last so the other nodes keep the JS's order.
    pub(super) fn build_scarf(&mut self) {
        let (mesh, png) = hats::model(include_bytes!("../../assets/scarf.hat"));
        let cat: Vec<DVec3> = mesh.positions.iter().map(|p| dv(*p)).collect();
        // The end leaves the wrap at the wrap's lowest point, in front on the screen's right half, away from the end
        // (the wrap dips toward the front, the end hangs on the left).
        let free = cat.iter().filter(|p| p.z > 0.0 && p.x > 0.0).map(|p| p.y).fold(f64::MAX, f64::min);
        let low = cat.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        // The end: the pieces that reach below the wrap (the bake splits the mesh along its texture's seams, and the
        // end's pieces are apart from the wrap's), and every vertex on the same spot as one of theirs.
        let mut root: Vec<usize> = (0..cat.len()).collect();
        fn find(root: &mut [usize], mut i: usize) -> usize {
            while root[i] != i {
                root[i] = root[root[i]];
                i = root[i];
            }
            i
        }
        for t in mesh.indices.chunks(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2])] {
                let (a, b) = (find(&mut root, a as usize), find(&mut root, b as usize));
                root[a] = b;
            }
        }
        let mut lowest = vec![f64::MAX; cat.len()];
        for (i, p) in cat.iter().enumerate() {
            let r = find(&mut root, i);
            lowest[r] = lowest[r].min(p.y);
        }
        let hangs: Vec<bool> = (0..cat.len()).map(|i| lowest[find(&mut root, i)] < free - 0.01).collect();
        let spot = |i: usize| mesh.positions[i].map(f32::to_bits);
        let spots: std::collections::HashSet<_> = (0..cat.len()).filter(|&i| hangs[i]).map(spot).collect();
        let of_end: Vec<bool> = (0..cat.len()).map(|i| hangs[i] || spots.contains(&spot(i))).collect();
        // Its top: where its pieces meet the wrap's, along its top edge.
        let mut seam: Vec<f64> = (0..cat.len()).filter(|&i| of_end[i] && !hangs[i]).map(|i| cat[i].y).collect();
        seam.sort_by(f64::total_cmp);
        let top = seam[seam.len() / 2];
        let along: Vec<f64> = (0..cat.len()).map(|i| if of_end[i] { clamp((top - cat[i].y) / (top - low), 0.0, 1.0) } else { 0.0 }).collect();
        let end: Vec<usize> = (0..cat.len()).filter(|&i| along[i] > 0.0).collect();
        let joints = BONES.map(|(at, ..)| {
            let (l, r) = end.iter().filter(|&&i| (along[i] - at).abs() < 0.04).fold((f64::MAX, f64::MIN), |(l, r), &i| (l.min(cat[i].x), r.max(cat[i].x)));
            DVec3::new((l + r) / 2.0, lerp(top, low, at), 0.0)
        });
        // Its middle and width where it hangs clear of the wrap (the wrap's front just under `free` comes in at its top).
        let hang = |i: usize| clamp((free - cat[i].y) / (free - low), 0.0, 1.0);
        let hanging = || end.iter().filter(|&&i| hang(i) > 0.1).map(|&i| cat[i].x);
        let x = hanging().sum::<f64>() / hanging().count() as f64;
        let half = hanging().map(|v| (v - x).abs()).fold(0.0, f64::max);
        // Its back face from where it hangs clear too: the wrap's inside is no back face. The top steps take the
        // first clear one's.
        let mut back = vec![f64::MAX; BACK];
        for &i in end.iter().filter(|&&i| hang(i) > 0.1) {
            let b = &mut back[step(hang(i))];
            *b = b.min(cat[i].z);
        }
        let first = back.iter().copied().find(|b| *b < f64::MAX).unwrap();
        for k in 0..BACK {
            back[k] = if back[k] < f64::MAX { back[k] } else if k == 0 { first } else { back[k - 1] };
        }
        // The wrap's front where the end can swing over it: the frontmost wrap vertex near each cell, a cell with none
        // taking the one above's (under the wrap) or below's (over it).
        let wrap_front: Vec<&DVec3> = (0..cat.len()).filter(|&i| !of_end[i] && cat[i].z > 0.0).map(|i| &cat[i]).collect();
        let (l, r) = end.iter().fold((f64::MAX, f64::MIN), |(l, r), &i| (l.min(cat[i].x), r.max(cat[i].x)));
        let front_at = (l - 0.4, free - 0.1);
        let (front_w, front_h) = (((r - l + 0.8) / FRONT.0) as usize + 1, ((top - free + 0.2) / FRONT.0) as usize + 1);
        let mut front = vec![f64::NAN; front_w * front_h];
        for (k, f) in front.iter_mut().enumerate() {
            let c = DVec3::new(front_at.0 + (k % front_w) as f64 * FRONT.0, front_at.1 + (k / front_w) as f64 * FRONT.0, 0.0);
            *f = wrap_front.iter().filter(|p| (p.x - c.x).hypot(p.y - c.y) < FRONT.1).map(|p| p.z).fold(f64::NAN, f64::max);
        }
        for col in 0..front_w {
            for row in (0..front_h - 1).rev() {
                if front[row * front_w + col].is_nan() {
                    front[row * front_w + col] = front[(row + 1) * front_w + col];
                }
            }
            for row in 1..front_h {
                if front[row * front_w + col].is_nan() {
                    front[row * front_w + col] = front[(row - 1) * front_w + col];
                }
            }
        }
        let wrap = cat.iter().zip(&along).filter(|(_, a)| **a == 0.0).fold((f64::MAX, f64::MIN), |(l, h), (p, _)| (l.min(p.y), h.max(p.y)));
        let mid = (wrap.0 + wrap.1) / 2.0;
        let sit: Vec<DVec3> = cat.iter().map(|p| *p / SIT_BODY).collect();
        let sleep: Vec<DVec3> = cat.iter().map(|p| asleep(*p, mid, free) / SIT_BODY).collect();
        // Body-local from the start: the awake cat's loaf is exactly 0, so pose_scarf may never write them.
        let mesh = self.mesh(MeshData { positions: sit.iter().map(|p| f3(*p)).collect(), ..mesh });
        let part = self.parts.len();
        let node = self.part(Some(self.body), mesh, DVec3::ONE, Side::Front);
        self.nodes[node].visible = false;
        self.scarf = Scarf { node, mesh, part, png, sit, sleep, loaf: Some(0.0), along, end, joints, top, free, x, low, half, back, front, front_at, front_w, ..Default::default() };
    }

    /// setNameTag's scarf half: shown in the strap's colours while the config asks for it, the fringe white. Its
    /// texture is made when it is first worn (after the key letters have taken theirs), and its pixels are let go
    /// while it is off, as a modelled hat's are.
    pub(super) fn set_scarf(&mut self, tag: &cat_core::looks::NameTagConfig) {
        let (node, part) = (self.scarf.node, self.scarf.part);
        self.nodes[node].visible = tag.scarf;
        let tex = self.parts[part].texture;
        if !tag.scarf {
            if let Some(t) = tex {
                self.tex.list[t as usize].image = None;
            }
            self.scarf.color = None;
            return;
        }
        let pair = tag.strap_colors();
        if self.scarf.color == Some(pair) {
            return;
        }
        self.scarf.color = Some(pair);
        let (px, width, height) = hats::picture(self.scarf.png);
        let t = tex.unwrap_or_else(|| {
            self.tex.list.push(CanvasTexture { width, height, ops: Vec::new(), version: 0, premultiplied: false, image: None });
            (self.tex.list.len() - 1) as u16
        });
        self.parts[part].texture = Some(t);
        let canvas = &mut self.tex.list[t as usize];
        canvas.image = Some(paint(&px, hex(pair.0), hex(pair.1)));
        canvas.version += 1;
    }

    /// A landing paw (`side` -1 or 1) nudges the end, less the further it already swings: the way the lift's lean and
    /// the head's turn toward the key already swung it, so the two add up.
    pub(super) fn nudge_scarf(&mut self, side: f64) {
        let s = &mut self.scarf;
        if !self.nodes[s.node].visible || self.reduced_motion {
            return;
        }
        let plumb = plumb(s.shear.unwrap_or(0.0)) * BONES[0].4;
        let (a, v) = &mut s.swing[0];
        *v -= side * SWING.0 * (1.0 - (*a - plumb).abs() / SWING.1).max(0.0);
    }

    /// How far the end must tip forward below the wrap's front, and the most it must move out, so that no point of
    /// an arm or paw under it (seen from the front, across its whole width, the fringe included) is in front of its
    /// back face at that height.
    fn scarf_clearance(&self) -> (f64, f64) {
        let s = &self.scarf;
        let to_scarf = self.world_now(s.node).inverse();
        let (mut need, mut push) = (0.0f64, 0.0f64);
        for leg in &self.legs {
            for node in [leg.rim, leg.foot_outline] {
                let p = self.parts.iter().find(|p| p.node == node).unwrap();
                if !shown(&self.nodes, node) {
                    continue;
                }
                let m = to_scarf * self.world_now(p.node);
                for v in &self.meshes[p.mesh].positions {
                    let q = m.transform_point3(dv(*v)) * SIT_BODY;
                    let hang = s.free - q.y;
                    // Wider by as far as the swing can have carried the end sideways at that height.
                    let half = s.half + 0.02 + (s.top - q.y) * s.most;
                    if hang <= 0.0 || q.y < s.low - 0.02 || (q.x - s.x).abs() > half {
                        continue;
                    }
                    let back = s.back[step(hang / (s.free - s.low))];
                    if q.z + 0.015 > back {
                        need = need.max((q.z + 0.015 - back).atan2(hang));
                        push = push.max(q.z + 0.015 - back);
                    }
                }
            }
        }
        (need.min(1.5), push)
    }

    /// Each frame the scarf shows: the end's spring steps on (it hangs plumb as the body leans, and a change of lean
    /// swings it), and the mesh is rebuilt when the loaf or the swing has moved.
    pub(super) fn pose_scarf(&mut self, st: &Step) {
        let Step { now, loaf, dt, shear_x, .. } = *st;
        if !self.nodes[self.scarf.node].visible {
            (self.scarf.swing, self.scarf.shear, self.scarf.turned) = (Default::default(), None, None);
            return;
        }
        // Tipped forward at once when an arm or paw comes under it, back again slowly.
        let (need, push) = if loaf < 1.0 { self.scarf_clearance() } else { (0.0, 0.0) };
        let (still_motion, head_turn) = (self.reduced_motion, self.turn);
        let s = &mut self.scarf;
        // A little past what is needed, and held within that margin, so the breathing body doesn't rebuild it each frame.
        let ease = |cur: &mut f64, need: f64, margin: f64| {
            if need > *cur {
                *cur = need + margin;
            } else if need < *cur - 2.0 * margin {
                *cur += (need + margin - *cur) * (1.0 - (-3.0 * dt).exp());
            }
        };
        ease(&mut s.tilt, need, 0.01);
        ease(&mut s.push, push, 0.005);
        let tilt = (s.tilt * (1.0 - loaf), s.push * (1.0 - loaf));
        let lean = s.shear.map_or(0.0, |l| shear_x - l);
        let turning = s.turned.map_or(0.0, |t| head_turn - t);
        (s.shear, s.turned) = (Some(shear_x), Some(head_turn));
        // Each bone after the one above and its share of hanging plumb, on its own spring.
        let (plumb, mut after) = (plumb(shear_x), 0.0);
        for (k, (a, v)) in s.swing.iter_mut().enumerate() {
            after += plumb * BONES[k].4;
            if still_motion {
                // Reduced motion: it hangs plumb and never swings or shivers.
                (*a, *v) = (after, 0.0);
                continue;
            }
            let (w, damp) = (TAU * BONES[k].1, BONES[k].2);
            if k == 0 {
                *v -= lean * DRIVE.0 + turning * DRIVE.1;
            }
            *v += (w * w * (after - *a) - 2.0 * damp * w * *v) * dt;
            *a = (*a + *v * dt).clamp(after - SWING.1, after + SWING.1);
            after = *a;
        }
        // A quick shake that dies out fast after each landing paw, the way the keyboard dips: bounded by SHIVER.0
        // however fast the keys come, as each landing restarts it.
        let since = now - self.jolt;
        let shiver = if still_motion { 0.0 } else { SHIVER.0 * self.thump_side * (-since / SHIVER.1).exp() * (since / 1000.0 * TAU * SHIVER.2).sin() };
        // Each bone's turn at its joint from the one above, the shiver's share on top.
        let mut above = 0.0;
        let turns: [f64; BONES.len()] = std::array::from_fn(|k| {
            let t = (s.swing[k].0 - above + shiver * BONES[k].3) * (1.0 - loaf);
            above = s.swing[k].0;
            t
        });
        let still = turns.iter().zip(&s.drawn).all(|(a, b)| (a - b).abs() < 1e-4) && (tilt.0 - s.tilted.0).abs() < 1e-4 && (tilt.1 - s.tilted.1).abs() < 1e-4;
        if still && s.loaf.is_some_and(|l| (l - loaf).abs() < 1e-3 && (loaf != 0.0 || l == 0.0)) {
            return;
        }
        let wrap_moved = s.loaf != Some(loaf);
        (s.loaf, s.drawn, s.tilted) = (Some(loaf), turns, tilt);
        s.most = turns.iter().scan(0.0, |sum, t| {
            *sum += t;
            Some(f64::abs(*sum))
        }).fold(0.0, f64::max);
        let positions = &mut Arc::make_mut(&mut self.meshes[s.mesh]).positions;
        if wrap_moved {
            for (p, (a, b)) in positions.iter_mut().zip(s.sit.iter().zip(&s.sleep)) {
                *p = f3(a.lerp(*b, loaf));
            }
        }
        let (free, lift, sc) = (s.free, tilt.0.tan(), turns.map(f64::sin_cos));
        for &i in &s.end {
            // Tipped forward below the wrap by sliding each row out (a shear, so the face never folds over itself
            // where it leaves the wrap), no further than the arms need, so it doesn't reach for the keys.
            let mut q = s.sit[i].lerp(s.sleep[i], loaf) * SIT_BODY;
            q.z += ((free - q.y).max(0.0) * lift).min(tilt.1);
            // Each bone turns at its joint and carries the bones below it; a vertex follows its bone, blended across
            // each joint, and comes in from the wrap over its top strip so the face doesn't kink there.
            let f = s.along[i];
            let mut p = q;
            for (k, &(at, ..)) in BONES.iter().enumerate() {
                let w = if k == 0 { smoothstep(0.0, JOINT.0, f) } else { smoothstep(at - JOINT.1, at + JOINT.1, f) };
                if w > 0.0 {
                    let bone = s.joints[..=k].iter().zip(&sc).rev().fold(q, |p, (j, a)| *j + turn(p - *j, *a));
                    p = p.lerp(bone, w);
                }
            }
            // Where it lies on the wrap it keeps to the wrap's front as it swings across it.
            let on = smoothstep(free - 0.08, free + 0.02, q.y) * (1.0 - loaf);
            if on > 0.0 {
                let dz = s.front(p.x, p.y) - s.front(q.x, q.y);
                if dz.is_finite() {
                    p.z += dz * on;
                }
            }
            positions[i] = f3(p / SIT_BODY);
        }
        let mesh = s.mesh;
        self.moved(mesh);
    }
}
