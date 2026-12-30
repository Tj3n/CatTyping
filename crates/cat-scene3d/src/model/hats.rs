//! Hats (K61): sixteen hats in the head's space, each hidden until the `Hat` option picks it. The hoods (capybara, shark,
//! crab, bunny), the bear, the frog, the witch, the bat mask, the pig, the watermelon, the bow, the dino, the fish and the chef hat are generated models, each a module (`accessory.rs`). The others are built
//! here: unlike the flat-coloured cat, they carry a soft light in their vertex colours (from the top left, a sheen on felt),
//! and a faint shadow lies on the head along their edge. The Christmas hat is built round a ring
//! where it meets the head (a plane tipped back: just over the eyes in front, low on the skull behind), so it sits
//! down over the head as a real hat does.
use super::*;
use super::sway::{CatColliders, SwayRig, KNIT, FELT};
use glam::DQuat;
use std::io::Read;

/// The ids the menu sends; "" or any other id is no hat.
pub const HAT_IDS: [&str; 16] = ["xmas", "witch", "bear", "capybara", "frog", "shark", "crab", "bat", "pig", "watermelon", "bow", "bunny", "dino", "fish", "chef", "party"];

/// K112: the hats every build has; the others are CatTyping+'s.
pub const FREE_HATS: [&str; 2] = ["xmas", "party"];

/// Per HAT_IDS entry: the colour the neckwear takes when it follows the hat (K99). Measured from each baked picture
/// (the most common hue by area, lit side), then picked by eye: the bunny takes its ears' pink, not its white; the party hat its yellow cone; the white chef hat goes with a cook's red neckerchief.
pub const HAT_COLORS: [&str; 16] =
    ["#d63a35", "#5b3a8a", "#8a5a3a", "#9a6b42", "#6aa843", "#5f95c4", "#c8261e", "black", "#e8939a", "#d9443c", "#e4898f", "#e8a7ad", "#4ca45f", "#eeb04e", "#c8322e", "#f7cf4a"];

#[derive(Default)]
pub(super) struct Hats {
    /// The hats built, in HAT_IDS' order: a build without CatTyping+ has only `FREE_HATS`.
    ids: Vec<&'static str>,
    /// Per `ids` entry: its root nodes (a group under the head, ears under the ear pivots) and which of the cat's
    /// ears it covers, by ear pivot (0 is the screen's left).
    sets: Vec<(Vec<usize>, [bool; 2])>,
    /// The cat's ears, outer and inner, by ear pivot.
    pub(super) ears: [Vec<usize>; 2],
    /// The chef hat's mouse.
    #[cfg_attr(not(feature = "plus"), allow(dead_code))]
    pub(super) mouse: chef_mouse::ChefMouse,
    /// The first hat part: hats are built last, so every part from here on is a hat's.
    pub(super) first_part: usize,
    /// The modelled hats.
    models: Vec<Model>,
    /// Per `ids` entry: how far it rises above the cat's ears, world units at rest (0 when it does not).
    lifts: Vec<f64>,
    /// The worn hat's lift: the bubbles over the head move up by it.
    pub(super) lift: f64,
    /// K63, per `ids` entry: the node it hangs from, its mesh and its rig.
    pub(super) rigs: Vec<(usize, usize, SwayRig)>,
    /// The worn hat, by `ids` entry.
    pub(super) worn: Option<usize>,
}

/// A hat modelled from a generated model (scripts/hats/bake.py): its part and its baked picture, still packed.
struct Model {
    id: &'static str,
    part: usize,
    packed: &'static [u8],
}

/// How far the hats built here sway, as a module's `sway` would say.
pub(super) const SWAY: f64 = 0.6;

/// A .hat file (scripts/hats/bake.py): the mesh in head space, and the picture (`picture` unpacks it) of its colour
/// with a soft light baked in.
pub(super) fn model(bytes: &'static [u8]) -> (MeshData, &'static [u8]) {
    assert_eq!(&bytes[..4], b"HAT2", "not a hat model");
    let [verts, count, size] = [4, 8, 12].map(|i| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize);
    let (packed, picture) = bytes[16..].split_at(size);
    let mut raw = Vec::with_capacity(verts * 20 + count * 4);
    flate2::read::ZlibDecoder::new(packed).read_to_end(&mut raw).expect("a hat mesh");
    assert_eq!(raw.len(), verts * 20 + count * 4, "hat mesh size");
    let word = |i: usize| u32::from_le_bytes(raw[i..i + 4].try_into().unwrap());
    let float = |i: usize| f32::from_bits(word(i));
    let (uv_at, index_at) = (verts * 12, verts * 20);
    let mesh = MeshData {
        positions: (0..verts).map(|k| [0, 4, 8].map(|o| float(k * 12 + o))).collect(),
        indices: (0..count).map(|k| word(index_at + k * 4)).collect(),
        colors: Vec::new(),
        uvs: (0..verts).map(|k| [0, 4].map(|o| float(uv_at + k * 8 + o))).collect(),
    };
    (mesh, picture)
}

/// A hat picture as RGBA pixels, and its size. WebP takes about 15 ms once, when the hat is put on; the scarf's is a
/// PNG, 3 ms, because every step of a colour drag reads it again.
pub(super) fn picture(packed: &[u8]) -> (Arc<[u8]>, u32, u32) {
    let rgba = |rgb: Vec<u8>| rgb.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect();
    if packed.starts_with(b"RIFF") {
        let mut webp = image_webp::WebPDecoder::new(std::io::Cursor::new(packed)).expect("a hat picture");
        assert!(!webp.has_alpha(), "hat picture with alpha");
        let mut buf = vec![0; webp.output_buffer_size().expect("a hat picture's size")];
        webp.read_image(&mut buf).expect("a hat picture");
        let (width, height) = webp.dimensions();
        return (rgba(buf), width, height);
    }
    let mut reader = png::Decoder::new(std::io::Cursor::new(packed)).read_info().expect("a hat picture");
    let mut buf = vec![0; reader.output_buffer_size().expect("a hat picture's size")];
    let info = reader.next_frame(&mut buf).expect("a hat picture");
    assert_eq!(info.bit_depth, png::BitDepth::Eight, "hat picture depth");
    buf.truncate(info.buffer_size());
    let px = match info.color_type {
        png::ColorType::Rgba => buf.into(),
        png::ColorType::Rgb => rgba(buf),
        other => panic!("hat picture in {other:?}"),
    };
    (px, info.width, info.height)
}

const CREAM: &str = "#f6f3ec";
/// The shadow a hat casts on the head.
const SHADE: &str = "#2a1f2e";

/// How a piece takes the light.
#[derive(Clone, Copy, PartialEq)]
enum Finish {
    /// Felt and cloth: soft shade, a faint sheen.
    Soft,
    /// Fur and pompoms: shallow shade, no sheen.
    Fluff,
    /// A brim's underside or a hood's lining: as Soft, facing in.
    Under,
    /// Highlights: their own colour.
    Flat,
}

/// A hat's pieces in its parent's space, each shaded on its own and all drawn as one part: colour, finish, a point
/// inside the piece its normals face away from (None: a little below its middle, so a brim faces up), mesh.
#[derive(Default)]
struct Kit(Vec<(&'static str, Finish, Option<DVec3>, MeshData)>);

impl Kit {
    fn add(&mut self, color: &'static str, finish: Finish, mesh: MeshData) {
        self.0.push((color, finish, None, mesh));
    }
}

fn dv(p: [f32; 3]) -> DVec3 {
    DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)
}

/// Smooth normals (vertices at one spot, as along a seam, share theirs), facing away from `inside`; `turn` flips them.
fn normals(m: &MeshData, inside: Option<DVec3>, turn: bool) -> Vec<DVec3> {
    let p: Vec<DVec3> = m.positions.iter().map(|q| dv(*q)).collect();
    let key = |q: DVec3| [(q.x * 4096.0).round() as i64, (q.y * 4096.0).round() as i64, (q.z * 4096.0).round() as i64];
    let mut sum: HashMap<[i64; 3], DVec3> = HashMap::new();
    for t in m.indices.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|k| p[t[k] as usize]);
        let n = (b - a).cross(c - a);
        for &i in t {
            *sum.entry(key(p[i as usize])).or_insert(DVec3::ZERO) += n;
        }
    }
    let mut n: Vec<DVec3> = p.iter().map(|q| sum.get(&key(*q)).map_or(DVec3::ZERO, |s| s.normalize_or_zero())).collect();
    let inside = inside.unwrap_or_else(|| {
        let (lo, hi) = p.iter().fold((DVec3::MAX, DVec3::MIN), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
        (lo + hi) / 2.0 - DVec3::Y * 0.25 * (hi - lo).length()
    });
    let out: f64 = p.iter().zip(&n).map(|(q, n)| n.dot(*q - inside)).sum();
    if (out < 0.0) != turn {
        n.iter_mut().for_each(|v| *v = -*v);
    }
    n
}

/// The piece's colours under a soft light from the top left, in front, as the camera sees it.
fn shade(m: &MeshData, color: DVec3, finish: Finish, inside: Option<DVec3>) -> Vec<[f32; 3]> {
    if finish == Finish::Flat {
        return vec![f3(color); m.positions.len()];
    }
    let light = DVec3::new(-0.45, 0.8, 0.5).normalize();
    let eye = DVec3::new(0.0, 0.3, 0.95).normalize();
    let half = (light + eye).normalize();
    // The shade side's tint (cool), the lit side, the sheen and how tight it is.
    let (dark, lit, sheen, tight) = match finish {
        Finish::Fluff => (DVec3::new(0.8, 0.78, 0.86), 1.03, 0.0, 1.0),
        _ => (DVec3::new(0.62, 0.6, 0.72), 1.05, 0.06, 10.0),
    };
    normals(m, inside, finish == Finish::Under).iter().map(|n| {
        let d = smoothstep(-0.6, 0.9, n.dot(light));
        let edge = 1.0 - 0.2 * (1.0 - n.dot(eye).max(0.0)).powi(3);
        let c = color * dark.lerp(DVec3::splat(lit), d) * edge + DVec3::splat(sheen * n.dot(half).max(0.0).powf(tight));
        f3(c.clamp(DVec3::ZERO, DVec3::ONE))
    }).collect()
}

/// Lumps along the normals, `amp` high, about `f` to a unit: fur, a pompom.
fn fuzz(mut m: MeshData, amp: f64, f: f64) -> MeshData {
    let n = normals(&m, None, false);
    for (p, n) in m.positions.iter_mut().zip(n) {
        let q = dv(*p);
        let k = (q.x * f + 1.3).sin() * (q.y * f * 1.13 + 0.4).sin() * (q.z * f * 0.87 + 2.2).sin()
            + 0.5 * ((q.x + q.y) * f * 2.1).sin() * ((q.z - q.y) * f * 1.9 + 1.0).sin();
        *p = f3(q + n * amp * k);
    }
    m
}

fn merge(parts: Vec<MeshData>) -> MeshData {
    let mut out = MeshData::default();
    let mut idx = Vec::new();
    for m in parts {
        let base = out.positions.len() as u32;
        idx.extend(m.indices.iter().map(|i| i + base));
        out.positions.extend(m.positions);
        out.colors.extend(m.colors);
    }
    out.indices = idx.into();
    out
}

/// `p` moved along its line from the head's middle onto the head, then `lift` out along its normal (as the face
/// decals are).
fn on_head(p: DVec3, lift: f64) -> DVec3 {
    let r = DVec3::from_array(HEAD_RADII);
    let q = p / (p / r).length();
    q + (q / (r * r)).normalize() * lift
}

/// A tube along `points`, `radius` along it (0..1), rounded at the end; `up` must not run along it.
fn swept(points: Vec<DVec3>, radius: &dyn Fn(f64) -> f64, up: DVec3) -> MeshData {
    let mut m = tube_mesh();
    let spine = CatmullRom { points, kind: CrKind::Centripetal, tension: 0.5 };
    update_tube(&mut m.positions, &spine, radius, up);
    m
}

/// A closed tube round `path` (once round as u goes 0 to 1), `r(u, around)` thick; `up` must not run along it.
fn hoop(path: &dyn Fn(f64) -> DVec3, up: DVec3, r: &dyn Fn(f64, f64) -> f64, segs: u32) -> MeshData {
    parametric(|u, v| {
        let t = (path(u + 1e-3) - path(u - 1e-3)).normalize();
        let n = (up - t * up.dot(t)).normalize();
        let a = v * TAU;
        path(u) + (n * a.cos() + t.cross(n) * a.sin()) * r(u, a)
    }, segs, 12)
}

/// An ellipsoid placed on something, and points on it.
#[derive(Clone, Copy)]
struct Blob {
    at: DVec3,
    size: DVec3,
    rot: DQuat,
}

impl Blob {
    /// Half-sizes `size`, its z along `face`.
    fn new(at: DVec3, size: DVec3, face: DVec3) -> Blob {
        Blob { at, size, rot: DQuat::from_rotation_arc(DVec3::Z, face.normalize()) }
    }

    fn mesh(&self) -> MeshData {
        // Small ones (dots, pompoms, eyes) need fewer sides.
        let (w, h) = if self.size.max_element() < 0.08 { (12, 8) } else { (20, 14) };
        sphere(1.0, w, h, 0.0, TAU, 0.0, PI).transformed(DMat4::from_scale_rotation_translation(self.size, self.rot, self.at))
    }
}

fn ball(at: DVec3, r: f64) -> MeshData {
    Blob::new(at, DVec3::splat(r), DVec3::Z).mesh()
}

/// Where a hat meets the head: a plane through the head's front at `front_y` and its back at `back_y`, and the
/// head's section in it. Crowns rise from it along `up`, a little back from straight up.
struct Ring {
    c: DVec3,
    /// Turns +y to the plane's normal and z to the front.
    rot: DQuat,
    up: DVec3,
}

impl Ring {
    /// `roll` turns it about the head's z: negative leans the hat over to the screen's right.
    fn new(front_y: f64, back_y: f64, roll: f64) -> Ring {
        let [_, b, c] = HEAD_RADII;
        let zf = c * (1.0 - (front_y / b).powi(2)).max(0.0).sqrt();
        let zb = -c * (1.0 - (back_y / b).powi(2)).max(0.0).sqrt();
        let tilt = ((front_y - back_y) / (zf - zb)).atan();
        let n = DVec3::new(0.0, tilt.cos(), -tilt.sin());
        let roll = DQuat::from_rotation_z(roll);
        Ring {
            c: roll * (n * n.dot(DVec3::new(0.0, front_y, zf))),
            rot: roll * DQuat::from_rotation_x(-tilt),
            up: roll * DVec3::new(0.0, 0.96, -0.28).normalize(),
        }
    }

    fn n(&self) -> DVec3 {
        self.rot * DVec3::Y
    }

    /// In the ring's plane: 0 is the cat's left (screen right), a quarter turn the front.
    fn dir(&self, th: f64) -> DVec3 {
        self.rot * DVec3::new(th.cos(), 0.0, th.sin())
    }

    /// From the centre out to the head's surface along `dir(th)`.
    fn rho(&self, th: f64) -> f64 {
        self.rho_at(th, 0.0)
    }

    /// From `h` up the crown out to the head's surface along `dir(th)`: wider than `rho` where the head is.
    fn rho_at(&self, th: f64, h: f64) -> f64 {
        let r = DVec3::from_array(HEAD_RADII);
        let (u, c) = (self.dir(th) / r, (self.c + self.up * h) / r);
        let (qa, qb, qc) = (u.dot(u), u.dot(c), c.dot(c) - 1.0);
        (-qb + (qb * qb - qa * qc).max(0.0).sqrt()) / qa
    }

    /// A point of a hat: `h` up its crown, `s` times the head's radius out.
    fn at(&self, th: f64, h: f64, s: f64) -> DVec3 {
        self.c + self.up * h + self.dir(th) * self.rho(th) * s
    }

    /// A frame on the ring at `at`, its y along `up`, x toward the cat's left.
    fn frame(&self, at: DVec3, up: DVec3) -> DMat4 {
        DMat4::from_rotation_translation(DQuat::from_rotation_arc(self.n(), up) * self.rot, at)
    }

    /// A rope all the way round at (h(th), s), `r(th, around)` thick.
    fn rope(&self, h: &dyn Fn(f64) -> f64, s: f64, r: &dyn Fn(f64, f64) -> f64) -> MeshData {
        hoop(&|u| self.at(u * TAU, h(u * TAU), s), self.n(), &|u, a| r(u * TAU, a), 96)
    }

    /// The head's surface under the ring, from `h` below it to `w` further down.
    fn band(&self, h: f64, w: f64) -> MeshData {
        parametric(|a, v| {
            let th = a * TAU;
            on_head(self.c - self.n() * (h + v * w) + self.dir(th) * self.rho(th), 0.01)
        }, 96, 1)
    }
}

impl Hats {
    /// Whether hat `id` is on.
    #[cfg_attr(not(feature = "plus"), allow(dead_code))]
    pub(super) fn wears(&self, id: &str) -> bool {
        self.worn.is_some_and(|i| self.ids[i] == id)
    }
}

impl Cat3d {
    fn group(&mut self) -> usize {
        self.node(Some(self.head), DVec3::ZERO)
    }

    /// A kit as one shaded part under `parent`; returns its mesh.
    fn put(&mut self, parent: usize, kit: Kit) -> usize {
        let mesh = merge(kit.0.into_iter().map(|(color, finish, inside, m)| MeshData { colors: shade(&m, hex(color), finish, inside), ..m }).collect());
        let mesh = self.mesh(mesh);
        let n = self.part(Some(parent), mesh, DVec3::ONE, Side::Double);
        self.part_mut(n).vcol = true;
        mesh
    }

    /// K63: a hat's rig: `chains` in `node`'s space bend its `mesh`.
    fn rig(&mut self, node: usize, mesh: usize, chains: &[sway::Chain], feel: sway::Feel) {
        let rig = SwayRig::new(chains, feel, self.meshes[mesh].clone());
        self.hats.rigs.push((node, mesh, rig));
    }

    /// A faint shadow on the head along the hat's edge: `band(w)` is the strip of the head out to `w` from the edge.
    /// Six strips, each wider, fade it out.
    fn cast(&mut self, parent: usize, band: &dyn Fn(f64) -> MeshData) {
        for i in 1..=6 {
            let w = i as f64 / 6.0;
            let m = self.mesh(band(w));
            let n = self.part(Some(parent), m, hex(SHADE), Side::Double);
            let p = self.part_mut(n);
            p.blend = Blend::Normal;
            p.opacity = 0.045;
            p.depth_write = false;
            p.raycast = false;
        }
    }

    /// Every hat, hidden. Built last so the other nodes keep the JS's order.
    pub(super) fn build_hats(&mut self) {
        for p in &self.parts {
            if let Some(side) = self.ear_pivots.iter().position(|&v| self.nodes[p.node].parent == Some(v)) {
                self.hats.ears[side].push(p.node);
            }
        }
        self.hats.first_part = self.parts.len();
        let ears = self.top_of(&self.ear_pivots);
        let mut sets = Vec::new();
        for id in HAT_IDS {
            let set = match id {
                "xmas" => Some(self.build_xmas()),
                "party" => Some(self.build_party()),
                _ => self.build_module(id),
            };
            if let Some(set) = set {
                self.hats.ids.push(id);
                sets.push(set);
            }
        }
        for (roots, _) in &sets {
            for &n in roots {
                self.nodes[n].visible = false;
            }
        }
        self.hats.lifts = sets.iter().map(|(roots, _)| (self.top_of(roots) - ears).max(0.0)).collect();
        self.hats.sets = sets;
    }

    /// The highest point of the parts on or under `roots`, world y at the current poses.
    fn top_of(&self, roots: &[usize]) -> f64 {
        let under = |mut n: usize| loop {
            if roots.contains(&n) {
                break true;
            }
            match self.nodes[n].parent {
                Some(p) => n = p,
                None => break false,
            }
        };
        self.parts.iter().filter(|p| under(p.node)).flat_map(|p| {
            let m = self.world_now(p.node);
            self.meshes[p.mesh].positions.iter().map(move |v| m.transform_point3(DVec3::from(v.map(f64::from))).y)
        }).fold(f64::MIN, f64::max)
    }

    /// Christmas: a red hat pulled over to the right (the left ear stays out), a fat fur brim across the forehead,
    /// the tip flopping over with its pompom hanging beside the head.
    fn build_xmas(&mut self) -> (Vec<usize>, [bool; 2]) {
        let mut ring = Ring::new(0.58, 0.04, -0.3);
        ring.c += ring.dir(0.0) * 0.06;
        let g = self.group();
        // The brim is a mesh of its own: the floppy end passes close to it but never drags it along.
        let mut brim = Kit::default();
        let fur = ring.rope(&|_| 0.04, 1.05, &|th, a| 0.13 + 0.012 * (5.0 * th).sin() * (2.0 * a).cos());
        brim.add(CREAM, Finish::Fluff, fuzz(fur, 0.02, 26.0));
        self.put(g, brim);
        let mut kit = Kit::default();
        // Its base in the ring's plane, under the brim; the cone leans forward again from there.
        let frame = ring.frame(ring.c + ring.n() * 0.06, ring.n()) * DMat4::from_scale(DVec3::new(1.0, 1.0, 0.82));
        let spine = [DVec3::new(0.0, 0.0, 0.0), DVec3::new(0.0, 0.25, 0.0), DVec3::new(0.08, 0.55, 0.12), DVec3::new(0.42, 0.76, 0.16), DVec3::new(0.6, 0.6, 0.3), DVec3::new(0.68, 0.26, 0.4)];
        kit.add("#d63a35", Finish::Soft, swept(spine.to_vec(), &|t| 0.67 * (1.0 - t).powf(0.8) + 0.07, DVec3::Z).transformed(frame));
        let pompom = frame.transform_point3(DVec3::new(0.66, 0.18, 0.42));
        kit.add(CREAM, Finish::Fluff, fuzz(ball(pompom, 0.2), 0.03, 30.0));
        let mesh = self.put(g, kit);
        // The floppy end, from where it starts to lean over to the pompom. It folds down beside the cone's body, so
        // the cone is weighted by its rings' places on the spine and the pompom by its centre.
        let curve = CatmullRom { points: spine.to_vec(), kind: CrKind::Centripetal, tension: 0.5 };
        let cone = TUBE_ROWS * TUBE_SIDES;
        let along: Vec<DVec3> = (0..self.meshes[mesh].positions.len()).map(|v| match v < cone {
            true => frame.transform_point3(curve.point(((v / TUBE_SIDES) as f64 / TUBE_STEPS as f64).min(1.0))),
            false => pompom,
        }).collect();
        let chain = spine[2..=5].iter().map(|p| frame.transform_point3(*p)).collect();
        let rig = SwayRig::new_along(&[sway::Chain::soft(chain, 0.6)], KNIT.scaled(SWAY), self.meshes[mesh].clone(), Some(&along));
        self.hats.rigs.push((g, mesh, rig));
        self.cast(g, &|w| ring.band(0.04, 0.24 * w));
        (vec![g], [false, true])
    }

    /// A modelled hat from its module (`accessory.rs`): witch (a crooked cone, narrowed so the ear tips poke out beside
    /// it), bear (a beanie with round ears), capybara (a hood with a mandarin on top), frog (a bucket hat with big
    /// eyes), shark (a hood with a fin), crab (a hood with raised claws), bunny (a hood with upright ears), bat (a stiff mask
    /// with eye holes, no bones), pig (a cap with ear flaps and pompoms on strings), watermelon (a slice with a hole for
    /// the face, no bones), dino (a cardboard box, the face in its mouth, no bones), fish (a plush fish worn sideways, the face in its flank), chef (a tall white hat between the ears, a mouse's shadow on it: `chef_mouse`) and bow (a ribbon on top, aslant over one ear). One textured part under its anchor; the
    /// texture is made and the picture decoded when it is first worn (after the key letters have taken theirs), and
    /// the pixels are let go when it comes off.
    fn build_module(&mut self, id: &'static str) -> Option<(Vec<usize>, [bool; 2])> {
        let (manifest, hat) = accessory::module(id)?;
        let m = accessory::load(manifest, hat);
        let f = &m.manifest;
        assert!(f.id == id && f.kind == accessory::Kind::Hat && f.color == accessory::Color::Fixed, "{id}: not a hat's module");
        let anchor = match f.anchor {
            accessory::Anchor::Head => self.head,
            accessory::Anchor::Neck => self.collar,
            accessory::Anchor::Chest => self.body,
        };
        let hide_ears = f.hides_ears;
        let g = self.node(Some(anchor), DVec3::ZERO);
        let mesh = self.mesh(m.mesh);
        let part = self.parts.len();
        self.part(Some(g), mesh, DVec3::ONE, Side::Front);
        self.hats.models.push(Model { id, part, packed: m.packed });
        self.rig(g, mesh, &m.chains, f.feel());
        if id == "chef" {
            self.build_chef_mouse(g);
        }
        Some((vec![g], hide_ears))
    }

    /// Party: a yellow cone on top between the ears with big pastel dots, two rows of pompoms round its base and a
    /// burst of tassels on its tip.
    fn build_party(&mut self) -> (Vec<usize>, [bool; 2]) {
        let pastel = ["#f6a5c0", "#9fd3f0", "#fde38a", "#b5e3a6", "#cdb0f2", "#f9bf8f"];
        let bright = ["#f05a7e", "#4fb3e8", "#f7c531", "#6cc77f", "#a77be0", "#f58a42"];
        let (r, h) = (0.34, 1.0);
        let frame = DMat4::from_translation(DVec3::new(-0.05, 0.55, -0.05)) * DMat4::from_rotation_z(-0.18) * DMat4::from_rotation_x(-0.1);
        let g = self.group();
        let mut kit = Kit::default();
        kit.add("#f7cf4a", Finish::Soft, lathe(&[DVec2::new(r, 0.0), DVec2::new(0.0, h)], 64).transformed(frame));
        let dots = [(0.15, -0.6, 0.07), (0.18, 0.5, 0.065), (0.38, 0.05, 0.06), (0.55, -0.45, 0.045), (0.6, 0.4, 0.045), (0.12, 1.4, 0.06), (0.14, -1.5, 0.06), (0.76, 0.0, 0.03), (0.4, 1.1, 0.05), (0.4, -1.05, 0.05), (0.3, 2.4, 0.06), (0.3, -2.5, 0.06)];
        for (i, (k, phi, size)) in dots.into_iter().enumerate() {
            let rr = r * (1.0 - k);
            let n = DVec3::new(f64::sin(phi), r / h, f64::cos(phi)).normalize();
            let at = DVec3::new(f64::sin(phi) * rr, k * h, f64::cos(phi) * rr);
            kit.add(bright[i % 6], Finish::Soft, Blob::new(at, DVec3::new(size * 1.3, size * 1.3, 0.012), n).mesh().transformed(frame));
        }
        for (row, (count, radius, y, size)) in [(22, r + 0.01, 0.02, 0.065), (18, r - 0.04, 0.1, 0.055)].into_iter().enumerate() {
            for i in 0..count {
                let a = (i as f64 + row as f64 * 0.5) / count as f64 * TAU;
                let at = frame.transform_point3(DVec3::new(a.sin() * radius, y, a.cos() * radius));
                kit.add(pastel[(i + row * 3) % 6], Finish::Fluff, fuzz(ball(at, size), 0.008, 90.0));
            }
        }
        let tip = DVec3::new(0.0, h + 0.03, 0.0);
        kit.add(bright[0], Finish::Fluff, ball(frame.transform_point3(tip), 0.06));
        for i in 0..24 {
            // Tassels out all round (a Fibonacci sphere).
            let y = 1.0 - (i as f64 + 0.5) / 12.0;
            let a = i as f64 * 2.4;
            let d = DVec3::new(a.cos() * (1.0 - y * y).sqrt(), y, a.sin() * (1.0 - y * y).sqrt());
            kit.add(bright[i % 6], Finish::Fluff, Blob::new(tip + d * 0.08, DVec3::new(0.026, 0.026, 0.07), d).mesh().transformed(frame));
        }
        let mesh = self.put(g, kit);
        // Only the pompom and its tassels, tilting whole where they sit on the tip; the cone and its pompoms stay put.
        let chain = [DVec3::new(0.0, h - 0.08, 0.0), DVec3::new(0.0, h + 0.2, 0.0)];
        self.rig(g, mesh, &[sway::Chain { points: chain.iter().map(|p| frame.transform_point3(*p)).collect(), reach: 0.2, firm: true, vertices: Vec::new() }], FELT.scaled(SWAY));
        (vec![g], [false, false])
    }

    /// The Hat option: shows that hat (none for "", an unknown id or one this build does not have) and hides the cat's ears under it.
    pub(super) fn set_hat(&mut self, id: &str) {
        let on = self.hats.ids.iter().position(|h| *h == id);
        if on != self.hats.worn {
            // The old hat goes back to rest; the new one starts still, so putting it on is no jolt.
            for i in [self.hats.worn, on].into_iter().flatten() {
                self.rest_hat(i);
            }
            self.hats.worn = on;
        }
        for (i, (roots, _)) in self.hats.sets.iter().enumerate() {
            for &n in roots {
                self.nodes[n].visible = on == Some(i);
            }
        }
        self.wear_chef_mouse();
        self.hats.lift = on.map_or(0.0, |i| self.hats.lifts[i]);
        let hide = on.map_or([false; 2], |i| self.hats.sets[i].1);
        for (side, ears) in self.hats.ears.iter().enumerate() {
            for &n in ears {
                self.nodes[n].visible = !hide[side];
            }
        }
        for k in 0..self.hats.models.len() {
            let Model { id: model, part, packed } = self.hats.models[k];
            let tex = self.parts[part].texture;
            if model != id {
                if let Some(t) = tex {
                    self.tex.list[t as usize].image = None;
                }
                continue;
            }
            if tex.is_some_and(|t| self.tex.list[t as usize].image.is_some()) {
                continue;
            }
            let (px, width, height) = picture(packed);
            let t = tex.unwrap_or_else(|| {
                self.tex.list.push(CanvasTexture { width, height, ops: Vec::new(), version: 0, premultiplied: false, image: None, repeat: false });
                (self.tex.list.len() - 1) as u16
            });
            self.parts[part].texture = Some(t);
            let canvas = &mut self.tex.list[t as usize];
            canvas.image = Some(px);
            canvas.version += 1;
        }
    }

    /// K63: hat `i`'s rig still, and its mesh the rest shape again if it had moved.
    fn rest_hat(&mut self, i: usize) {
        let (_, mesh, rig) = &mut self.hats.rigs[i];
        rig.reset();
        if !Arc::ptr_eq(&self.meshes[*mesh], rig.rest()) {
            self.meshes[*mesh] = rig.rest().clone();
            let mesh = *mesh;
            self.moved(mesh);
        }
    }

    /// K63: a key pressed at `key_x` (world x) swings the worn hat toward that side.
    pub(super) fn kick_hat(&mut self, key_x: f64) {
        if let (false, Some(i)) = (self.reduced_motion, self.hats.worn) {
            self.hats.rigs[i].2.kick(key_x.signum());
            self.tug_chef_mouse(key_x);
        }
    }

    /// K63, each frame after the world matrices: the worn hat's rig steps, keeping clear of the head, and bends its
    /// mesh. A still rig uploads nothing; when it settles its mesh is the rest shape again, shared.
    pub(super) fn step_sway(&mut self, st: &Step) {
        let Some(i) = self.hats.worn else { return };
        if self.reduced_motion {
            self.rest_hat(i);
            return;
        }
        let (node, mesh, rig) = &mut self.hats.rigs[i];
        let was = !rig.is_still();
        // A hat's parts sit on the head and keep out of it; the chest is for what hangs from the neck.
        let head = CatColliders { head: self.world[self.head] * DMat4::from_scale(DVec3::from_array(HEAD_RADII)), ..CatColliders::default() };
        let moving = rig.step(st.dt, self.world[*node], &head);
        let mesh = *mesh;
        if moving {
            rig.skin(&mut Arc::make_mut(&mut self.meshes[mesh]).positions);
            self.moved(mesh);
        } else if was {
            self.meshes[mesh] = rig.rest().clone();
            self.moved(mesh);
        }
    }
}
