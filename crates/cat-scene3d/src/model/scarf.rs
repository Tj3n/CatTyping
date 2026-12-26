//! The scarf (K62): the collar's alternative, worn in the collar colour. The user's model, a module since K63
//! (assets/accessories/scarf/: manifest.json and model.hat, baked by scripts/hats/bake.py with "shade"): a thick wrap
//! round the neck on the collar's ring and one end over its front, hanging down the chest left of the middle with a
//! white fringe. It is tinted: its picture holds only the light and where the model is white, and the strap's two
//! colours are painted through it when the strap changes (`accessory::tint`), so it keeps its shadows in every colour
//! and the fringe stays white. It lives in the body group, as the collar's strap does, so it breathes and leans with
//! the body.
//! The whole end, from its top edge over the wrap down to the fringe, is skinned to the manifest's chain of bones on the
//! shared sway rig (K63, `sway/`, the "draped" feel), the wrap itself rigid: each bone lags the one above, so a swing
//! starts at the top and runs down to the fringe, which comes last and overshoots most. Each landing paw kicks it and
//! makes it shiver, it swings toward plumb as the body leans, and the head's turn pushes it; it keeps the part over the
//! wrap on the wrap's front and tips forward over the arms. Asleep the wrap flattens onto the neck under the head and
//! the end draws up into it.
//!
//! Baked from the user's scarf.glb, its shape as the user made it, in two steps: scripts/hats/scarf-crease.py darkens a
//! crease down the end's right edge over the wrap, with `'{"x":[0.06,0.1],"y":-0.25,"z":[0.3,0.56],"k":0.55}'`, then
//! bake.py fits it under the head, level and on the collar's line, with
//! `'{"s":[1.8,1.95,2.35],"rot":[8,2.5,0],"anchor":[0,0.03,0.4575],"target":[0,1.943,0.1],"tris":30000,"shade":true,"ambient":0.4,"sun":2.0}'`.
//! The manifest's fit turns it 26 degrees about the neck's axis (tilted as the bake tilts it), so the end hangs left of
//! the middle as in the user's picture. The end's vertices in the manifest are the user's selection on an earlier bake,
//! carried to this one (each baked vertex moves if its nearest selected-bake vertex, or a selected one within 0.015,
//! was selected).
use super::*;

/// A landing paw's kick and shiver fade in over this gap since the last one (s), full from 5 keys a second down. The gap
/// restarts at every landing, so above about 7 keys a second the paws stop kicking the end: it sways with the body and
/// the head alone instead of buzzing.
const KEY_GAP: (f64, f64) = (0.13, 0.175);
/// How hard the head's turn swings the end the other way (rad/s per radian it turns).
const TURN_DRIVE: f64 = 20.0;
/// The wrap's front as a height field, for the part of the end lying on it: cell size and search radius.
const FRONT: (f64, f64) = (0.025, 0.04);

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
    packed: &'static [u8],
    tinted: bool,
    /// Per vertex, body-local: sitting and sleeping.
    pub(super) sit: Vec<DVec3>,
    sleep: Vec<DVec3>,
    /// The end's chain on the shared rig, in the cat group's space, sitting (`None` until built), and the end bent by
    /// it in that space.
    pub(super) rig: Option<sway::SwayRig>,
    bent: Vec<[f32; 3]>,
    /// The loaf the mesh was last built at (none: rebuild it all), whether the rig moved then and its bones' angles,
    /// and the most the end is turned from its top (rad).
    loaf: Option<f64>,
    moving: bool,
    drawn: Vec<DVec2>,
    pub(super) most: f64,
    /// Seconds since a paw last kicked it.
    kicked: f64,
    /// Per vertex: how far down the end it is (0 on the wrap and the end's top strip, 1 at the fringe's tips).
    #[cfg(all(test, feature = "plus"))]
    pub(super) along: Vec<f64>,
    /// The vertices the bones move (along above 0): every one of the end.
    pub(super) end: Vec<usize>,
    /// The cat group's space, sitting: the end's top, the y it leaves the wrap at, the hanging part's middle x, its
    /// lowest y, half its width, and its back face's z down its length (BACK steps).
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
    /// The head's turn it last saw.
    turned: Option<f64>,
    /// The strap colours it is painted in now.
    color: Option<(String, String)>,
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
#[cfg(all(test, feature = "plus"))]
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

fn dv(p: [f32; 3]) -> DVec3 {
    DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)
}

impl Cat3d {
    /// The scarf, hidden; a build without CatTyping+ has none (`rig` stays None). Built last so the other nodes keep the JS's order.
    pub(super) fn build_scarf(&mut self) {
        let Some((manifest, hat)) = accessory::module("scarf") else { return };
        let accessory::Module { manifest, mesh, packed, chains } = accessory::load(manifest, hat);
        assert!(manifest.kind == accessory::Kind::Neckwear && chains.len() == 1, "the scarf: neckwear, one chain down its end");
        let cat: Vec<DVec3> = mesh.positions.iter().map(|p| dv(*p)).collect();
        // The end: the vertices its chain names (painted by hand, from where it hooks over the wrap's top down to the
        // fringe's tips).
        let mut of_end = vec![false; cat.len()];
        chains[0].vertices.iter().for_each(|&i| of_end[i] = true);
        assert!(of_end.contains(&true), "the scarf: its end's vertices");
        // It leaves the wrap at the wrap's lowest point, in front on the screen's right half, away from the end (the
        // wrap dips toward the front, the end hangs on the left).
        let free = (0..cat.len()).filter(|&i| !of_end[i] && cat[i].z > 0.0 && cat[i].x > 0.0).map(|i| cat[i].y).fold(f64::MAX, f64::min);
        let low = cat.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        let top = (0..cat.len()).filter(|&i| of_end[i]).map(|i| cat[i].y).fold(f64::MIN, f64::max);
        // Above 0 on all of it, its top edge too: only the wrap is weighted by nothing.
        let along: Vec<f64> = (0..cat.len()).map(|i| if of_end[i] { clamp((top - cat[i].y) / (top - low), 1e-3, 1.0) } else { 0.0 }).collect();
        let end: Vec<usize> = (0..cat.len()).filter(|&i| along[i] > 0.0).collect();
        // The rig: each vertex of the end weighted by the point at its height on the chain (it runs down the end's
        // middle, top to tip), so the bones turn the end's rows across its whole width and the fringe; its top edge,
        // over the wrap, a little way down the first bone so it follows a little; the wrap is weighted by nothing.
        let chain = &chains[0].points;
        let on_chain = |y: f64| {
            let y = y.min(chain[0].y - 0.01);
            let k = chain.windows(2).position(|w| y >= w[1].y).unwrap_or(chain.len() - 2);
            let (a, b) = (chain[k], chain[k + 1]);
            a.lerp(b, clamp((a.y - y) / (a.y - b.y), 0.0, 1.0))
        };
        let proxy: Vec<DVec3> = (0..cat.len()).map(|i| if along[i] > 0.0 { on_chain(cat[i].y) } else { DVec3::splat(1e6) }).collect();
        let rest = Arc::new(MeshData { positions: mesh.positions.clone(), ..MeshData::default() });
        let rig = sway::SwayRig::new_along(&chains, manifest.feel(), rest, Some(&proxy));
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
        let (l, r) = end.iter().fold((f64::MAX, f64::MIN), |(l, r), &i| (l.min(cat[i].x), r.max(cat[i].x)));
        let front_at = (l - 0.4, free - 0.1);
        let (front_w, front_h) = (((r - l + 0.8) / FRONT.0) as usize + 1, ((top - free + 0.2) / FRONT.0) as usize + 1);
        let mut front = vec![f64::NAN; front_w * front_h];
        // Each vertex into the cells it reaches: every cell over every vertex took 20 ms of the app's start.
        let cells = |v: f64, from: f64, n: usize| {
            let at = |v: f64| ((v - from) / FRONT.0).max(0.0) as usize;
            at(v - FRONT.1)..(at(v + FRONT.1) + 2).min(n)
        };
        for p in (0..cat.len()).filter(|&i| !of_end[i] && cat[i].z > 0.0).map(|i| cat[i]) {
            for row in cells(p.y, front_at.1, front_h) {
                for col in cells(p.x, front_at.0, front_w) {
                    let (x, y) = (front_at.0 + col as f64 * FRONT.0, front_at.1 + row as f64 * FRONT.0);
                    if (p.x - x).hypot(p.y - y) < FRONT.1 {
                        let f = &mut front[row * front_w + col];
                        *f = f.max(p.z);
                    }
                }
            }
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
        let (tinted, bent) = (manifest.color == accessory::Color::Tinted, rig.rest().positions.clone());
        self.scarf = Scarf { node, mesh, part, packed, tinted, sit, sleep, rig: Some(rig), bent, loaf: Some(0.0), kicked: f64::INFINITY, #[cfg(all(test, feature = "plus"))] along, end, top, free, x, low, half, back, front, front_at, front_w, ..Default::default() };
    }

    /// setNameTag's scarf half: shown in the strap's colours while the config asks for it, the fringe white. Its
    /// texture is made when it is first worn (after the key letters have taken theirs), and its pixels are let go
    /// while it is off, as a modelled hat's are.
    pub(super) fn set_scarf(&mut self, tag: &cat_core::looks::NameTagConfig) {
        if self.scarf.rig.is_none() {
            return;
        }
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
        if self.scarf.color.as_ref() == Some(&pair) {
            return;
        }
        let (px, width, height) = hats::picture(self.scarf.packed);
        let t = tex.unwrap_or_else(|| {
            self.tex.list.push(CanvasTexture { width, height, ops: Vec::new(), version: 0, premultiplied: false, image: None, repeat: false });
            (self.tex.list.len() - 1) as u16
        });
        self.parts[part].texture = Some(t);
        let canvas = &mut self.tex.list[t as usize];
        canvas.image = Some(if self.scarf.tinted { accessory::tint(&px, hex(&pair.0), hex(&pair.1)) } else { px });
        canvas.version += 1;
        self.scarf.color = Some(pair);
    }

    /// A landing paw (`side` -1 or 1) kicks the end away from that side, and it shivers, less when it lands soon after
    /// the last one (`KEY_GAP`).
    pub(super) fn nudge_scarf(&mut self, side: f64) {
        if self.scarf.rig.is_some() && self.nodes[self.scarf.node].visible && !self.reduced_motion {
            let s = &mut self.scarf;
            let k = smoothstep(KEY_GAP.0, KEY_GAP.1, s.kicked);
            s.kicked = 0.0;
            s.rig.as_mut().unwrap().kick(-side * k);
        }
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

    /// Each frame the scarf shows: the end's rig steps on, and the mesh is rebuilt when the loaf, the rig or the tip
    /// forward over the arms has moved. Asleep the rig rests; under reduced motion it hangs where it would settle,
    /// plumb as the body leans, and never swings.
    pub(super) fn pose_scarf(&mut self, st: &Step) {
        let Step { loaf, dt, .. } = *st;
        let Some(rig) = &mut self.scarf.rig else { return };
        if !self.nodes[self.scarf.node].visible {
            rig.reset();
            (self.scarf.loaf, self.scarf.turned) = (None, None);
            return;
        }
        // Tipped forward at once when an arm or paw comes under it, back again slowly.
        let (need, push) = if loaf < 1.0 { self.scarf_clearance() } else { (0.0, 0.0) };
        // The rig in the cat group's space; it keeps clear of the head and chest (the arms tip it forward below).
        let anchor = self.world_now(self.scarf.node) * DMat4::from_scale(1.0 / SIT_BODY);
        let colliders = sway::CatColliders {
            head: self.world_now(self.head) * DMat4::from_scale(DVec3::from_array(HEAD_RADII)),
            chest: self.world_now(self.body) * self.chest_fit,
        };
        let (still_motion, head_turn) = (self.reduced_motion, self.turn);
        let s = &mut self.scarf;
        s.kicked += dt;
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
        let turning = s.turned.map_or(0.0, |t| head_turn - t);
        s.turned = Some(head_turn);
        let rig = s.rig.as_mut().unwrap();
        let moving = if loaf > 0.0 {
            rig.reset();
            false
        } else if still_motion {
            rig.hold(anchor);
            false
        } else {
            if turning.abs() > 1e-4 {
                rig.push(-turning * TURN_DRIVE);
            }
            rig.step(dt, anchor, &colliders)
        };
        let angles: Vec<DVec2> = rig.bones.iter().map(|b| b.angle).collect();
        let held = angles.len() == s.drawn.len() && angles.iter().zip(&s.drawn).all(|(a, b)| a.distance(*b) < 1e-4);
        let still = !moving && !s.moving && held && (tilt.0 - s.tilted.0).abs() < 1e-4 && (tilt.1 - s.tilted.1).abs() < 1e-4;
        if still && s.loaf.is_some_and(|l| (l - loaf).abs() < 1e-3 && (loaf != 0.0 || l == 0.0)) {
            return;
        }
        let wrap_moved = s.loaf != Some(loaf);
        (s.loaf, s.moving, s.tilted, s.drawn) = (Some(loaf), moving, tilt, angles);
        // The most the end is turned from its top, at any bone.
        s.most = rig.bones.iter().scan(Vec::new(), |sum: &mut Vec<f64>, b| {
            let a = b.parent.map_or(0.0, |p| sum[p]) + b.angle.x;
            sum.push(a);
            Some(a.abs())
        }).fold(0.0, f64::max);
        rig.skin(&mut s.bent);
        let rest = rig.rest().clone();
        let positions = &mut Arc::make_mut(&mut self.meshes[s.mesh]).positions;
        if wrap_moved {
            for (p, (a, b)) in positions.iter_mut().zip(s.sit.iter().zip(&s.sleep)) {
                *p = f3(a.lerp(*b, loaf));
            }
        }
        let (free, lift) = (s.free, tilt.0.tan());
        for &i in &s.end {
            // Tipped forward below the wrap by sliding each row out (a shear, so the face never folds over itself
            // where it leaves the wrap), no further than the arms need, so it doesn't reach for the keys.
            let mut q = s.sit[i].lerp(s.sleep[i], loaf) * SIT_BODY;
            q.z += ((free - q.y).max(0.0) * lift).min(tilt.1);
            // Bent by the rig (at rest asleep).
            let mut p = q + dv(s.bent[i]) - dv(rest.positions[i]);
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
