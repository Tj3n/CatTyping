//! Face decals (eyes, lids, blush, spiral, mouth, stripes): discs laid on the head ellipsoid.
use super::*;

/// How one eye is drawn this frame under a mood of the eyes alone (K114).
#[derive(Clone, Copy, Debug)]
pub(super) struct EyeMood {
    /// The iris's width and height, of its own.
    pub(super) iris: (f64, f64),
    /// The corners swollen toward a rounded box, and how far the eye turns from its own tilt to `droop`.
    pub(super) square: f64,
    pub(super) level: f64,
    pub(super) droop: f64,
    /// How far the pupil is gone (0..1), and how far it goes to the size `pupil`, in the iris's width and height.
    pub(super) away: f64,
    pub(super) wide: f64,
    pub(super) pupil: (f64, f64),
}

impl EyeMood {
    pub(super) const PLAIN: EyeMood = EyeMood { iris: (1.0, 1.0), square: 0.0, level: 0.0, droop: 0.0, away: 0.0, wide: 0.0, pupil: (0.3, 0.6) };
}

impl Cat3d {
    /// Face decals, layered as offsetMaterial(layer) + renderOrder.
    pub(super) fn build_face(&mut self, hg: Option<usize>, fur: DVec3) {
        for i in 0..2 {
            // White and vertex-coloured (paintIris) while open; place_eyes swaps in the shut colour.
            let iris = self.disc(hg, DVec3::ONE, Side::Double, 1, 3);
            self.part_mut(iris).vcol = true;
            let pupil = self.disc(hg, hex("#0b0b0b"), Side::Double, 2, 4);
            let lid = self.disc(hg, fur, Side::Front, 3, 5);
            self.part_mut(lid).mat = looks::Mat::Lid;
            let mesh = self.part_mut(lid).mesh;
            Arc::make_mut(&mut self.meshes[mesh]).uvs = vec![[0.0; 2]; 1 + DISC_RINGS * DISC_SEGMENTS];
            self.eyes[i].iris = iris;
            self.eyes[i].pupil = pupil;
            let blush = self.disc(hg, hex("#f08f9c"), Side::Front, 0, 2);
            self.eyes[i].lid = lid;
            self.eyes[i].blush = blush;
            for (part, node) in [("iris", iris), ("pupil", pupil), ("lid", lid), ("blush", blush)] {
                self.name(format!("eyes[{i}].{part}"), node);
            }
        }
        self.mouth = self.disc(hg, hex("#d8667c"), Side::Front, 2, 4);
        self.nodes[self.mouth].visible = false;
        self.name("mouthMesh", self.mouth);
        // The dizzy spiral: a transparent disc mapped with the spiral canvas, mirrored on the left eye.
        for i in 0..2 {
            let spiral = self.disc(hg, hex("#ffffff"), Side::Double, 2, 4);
            let p = self.part_mut(spiral);
            *p = p.decal(textures::TEX_SPIRAL);
            p.depth_write = true;
            let mesh = p.mesh;
            Arc::make_mut(&mut self.meshes[mesh]).uvs = uv::spiral_uvs(self.eyes[i].s, 0.0);
            self.nodes[spiral].visible = false;
            self.eyes[i].spiral = spiral;
            self.name(format!("eyes[{i}].spiral"), spiral);
        }
        // apply_coat places the forehead stripes (placeForeheadStripes).
        for i in 0..3 {
            let stripe = self.disc(hg, fur, Side::Double, 1, 2);
            self.part_mut(stripe).mat = looks::Mat::Stripe;
            self.name(format!("foreheadStripes[{i}].mesh"), stripe);
            self.looks.stripes[i] = stripe;
        }
    }

    /// makeFaceDisc: a disc of DISC_RINGS x DISC_SEGMENTS under the head, placed by place_decal.
    pub(super) fn disc(&mut self, parent: Option<usize>, color: DVec3, side: Side, layer: u8, order: i32) -> usize {
        let mut idx = Vec::new();
        let seg = DISC_SEGMENTS as u32;
        for i in 0..seg {
            idx.extend([0, 1 + i, 1 + (i + 1) % seg]);
        }
        for j in 0..DISC_RINGS as u32 - 1 {
            for k in 0..seg {
                let cur = 1 + j * seg + k;
                let next = 1 + j * seg + (k + 1) % seg;
                idx.extend([cur, cur + seg, next, next, cur + seg, next + seg]);
            }
        }
        let m = self.mesh(MeshData { positions: vec![[0.0; 3]; 1 + DISC_RINGS * DISC_SEGMENTS], indices: idx.into(), colors: Vec::new(), uvs: Vec::new() });
        let node = self.node(parent, DVec3::ZERO);
        self.parts.push(Part { layer, order, ..Part::new(node, m, color, side) });
        node
    }

    /// placeDecal: an ellipse laid on the head ellipsoid, lifted `lift` along its normal.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn place_decal(&mut self, node: usize, cx: f64, cy: f64, rx: f64, ry: f64, rotation: f64, lift: f64) {
        self.place_decal_shaped(node, [cx, cy, rx, ry, rotation, lift], 0.0);
    }

    /// `square` above 0 swells the ellipse's corners, toward a rounded box; that shape is placed anew every frame.
    pub(super) fn place_decal_shaped(&mut self, node: usize, shape: [f64; 6], square: f64) {
        let [cx, cy, rx, ry, rotation, lift] = shape;
        let mesh = self.part_mut(node).mesh;
        let at = (square == 0.0).then_some(shape);
        if at.is_some() && self.decal_at[mesh] == at {
            return;
        }
        self.decal_at[mesh] = at;
        let [a, b, c] = HEAD_RADII;
        let (cx, cy) = (clamp(cx, -0.78, 0.78), clamp(cy, -0.58, 0.58));
        let cz = c * (1.0 - (cx / a).powi(2) - (cy / b).powi(2)).max(0.03).sqrt();
        let tu = DVec2::new(1.0, -(cx / (a * a)) / (cz / (c * c))).normalize();
        let tv = DVec2::new(1.0, -(cy / (b * b)) / (cz / (c * c))).normalize();
        let on_head = |x: f64, y: f64, z: f64| -> [f32; 3] {
            let fit = 1.0 / ((x / a).powi(2) + (y / b).powi(2) + (z / c).powi(2)).sqrt();
            let p = DVec3::new(x, y, z) * fit;
            let n = DVec3::new(p.x / (a * a), p.y / (b * b), p.z / (c * c)).normalize();
            f3(p + n * lift)
        };
        let (cos, sin) = (rotation.cos(), rotation.sin());
        // The segment angles' cosines and sines, once per disc instead of once per ring (the same values).
        let circle: [(f64, f64); DISC_SEGMENTS] = std::array::from_fn(|seg| {
            let ang = seg as f64 / DISC_SEGMENTS as f64 * TAU;
            let corner = |v: f64| if square > 0.0 { v.signum() * v.abs().powf(1.0 - square) } else { v };
            (corner(ang.cos()), corner(ang.sin()))
        });
        let pos = &mut Arc::make_mut(&mut self.meshes[mesh]).positions;
        pos[0] = on_head(cx, cy, cz);
        for ring in 1..=DISC_RINGS {
            for (seg, &(ca, sa)) in circle.iter().enumerate() {
                let ex = ca * rx * ring as f64 / DISC_RINGS as f64;
                let ey = sa * ry * ring as f64 / DISC_RINGS as f64;
                let (u, v) = (ex * cos - ey * sin, ex * sin + ey * cos);
                pos[1 + (ring - 1) * DISC_SEGMENTS + seg] = on_head(cx + tu.x * u, cy + tv.x * v, cz + tu.y * u + tv.y * v);
            }
        }
        self.moved(mesh);
    }

    /// A lid, with the head canvas's uvs under it: on a patterned coat it wears the patches it lies on.
    fn place_lid(&mut self, node: usize, shape: [f64; 6]) {
        let mesh = self.part_mut(node).mesh;
        if self.decal_at[mesh] == Some(shape) {
            return;
        }
        self.place_decal_shaped(node, shape, 0.0);
        let mesh_data = Arc::make_mut(&mut self.meshes[mesh]);
        mesh_data.uvs = mesh_data.positions.iter().map(|p| uv::head_uv(DVec3::from(p.map(f64::from)) / DVec3::from(HEAD_RADII))).collect();
        self.restyle(mesh);
    }

    /// The eyes: iris, pupil, spiral, lid (shut or cross), blush.
    pub(super) fn place_eyes(&mut self, pupil_boost: f64, excitement: f64) {
        let eye_x = EYE_SPREAD * 0.37;
        let eye_w = EYE_SIZE * 0.205;
        let base_h = eye_w * 0.74;
        let lid = self.lid;
        let shut = lid > 0.7;
        let happy = self.happy_eyes;
        let spiral_amt = self.dizzy_amt;
        let mood = self.eye_mood_eye(shut);
        // Boop, or a scene's butterfly on the nose, crosses the pupils.
        let cross_eyes = self.boop_amt.max(self.scene_out.cross_eyes);
        for i in 0..2 {
            let Eye { s, iris, pupil, lid: lid_node, blush, spiral } = self.eyes[i];
            // Happy: a taller arc that stays near the eye's middle, its lid below it (^ ^); else the low sleepy curve.
            let iris_h = base_h * lerp(1.0, if happy { 0.62 } else { 0.3 }, smoothstep(0.0, 0.8, lid));
            let iris_y = EYE_Y + (if happy { -0.1 * base_h } else { iris_h * 0.7 - base_h }) * smoothstep(0.35, 0.7, lid);
            // The shut material: offset layer 1, front side, flat coat.shut || coat.eye; open: white, vertex coloured.
            let color = if shut { self.looks.shut[i] } else { DVec3::ONE };
            let p = self.part_mut(iris);
            p.side = if shut { Side::Front } else { Side::Double };
            p.color = color;
            p.vcol = !shut;
            let tilt = s * lerp(EYE_TILT, -mood.droop, mood.level);
            let eye_w0 = eye_w;
            // The shut eye takes none of an eye mood (K114): its sizes are 1 then.
            let (eye_w, iris_h) = (eye_w * mood.iris.0, iris_h * mood.iris.1);
            self.nodes[iris].visible = eye_w.min(iris_h) > 0.002;
            let iris_w = eye_w * if !shut { 1.0 } else if happy { 0.7 } else { 0.92 };
            self.place_decal_shaped(iris, [s * eye_x, iris_y, iris_w, iris_h, tilt, 0.008], mood.square);
            let power = smoothstep(0.35, 0.85, self.scene_out.eye_glow);
            self.place_eye_power(i, if shut { 0.0 } else { power }, [s * eye_x, iris_y, eye_w, iris_h, tilt]);
            // Dizzy shrinks the pupils away under the spiral, the robot scene's power under its disc; boop crosses them
            // toward the nose and down.
            let away = spiral_amt.max(power).max(mood.away);
            let pupil_w = eye_w * lerp(0.3 * pupil_boost * self.pupil, mood.pupil.0, mood.wide) * (1.0 - away);
            let dx = clamp(lerp(self.gaze.x, -s * 1.6, cross_eyes) * eye_w * 0.42, -(eye_w * 0.9 - pupil_w), eye_w * 0.9 - pupil_w);
            let reach = iris_h * (1.0 - ((dx.abs() + pupil_w * 0.7) / eye_w.max(1e-6)).powi(2)).max(0.0).sqrt();
            let pupil_h = lerp((eye_w * 0.62).min(reach * 0.68), (iris_h * mood.pupil.1).min(reach * 0.96), mood.wide) * (1.0 - away);
            let dy = clamp(-lerp(self.gaze.y, 1.0, cross_eyes) * base_h * 0.34, -(reach - pupil_h), reach - pupil_h);
            self.place_decal(pupil, s * eye_x + dx, iris_y + dy, pupil_w, pupil_h, s * EYE_TILT * 0.5, 0.013);
            self.nodes[pupil].visible = lid < 0.45 && away < 0.97;
            self.nodes[spiral].visible = spiral_amt > 0.01 && !shut;
            if self.nodes[spiral].visible {
                self.show_eye_picture(spiral, textures::TEX_SPIRAL, spiral_amt);
                self.place_decal(spiral, s * eye_x, iris_y, eye_w, iris_h, s * EYE_TILT, 0.011);
                // The texture's rotation (three's uvTransform), baked into the disc's uvs.
                let mesh = self.part_mut(spiral).mesh;
                Arc::make_mut(&mut self.meshes[mesh]).uvs = uv::spiral_uvs(s, self.dizzy_phase);
                self.restyle(mesh);
            }
            self.place_eye_mood(i, shut, [s * eye_x, iris_y, eye_w0, iris_h]);
            self.nodes[lid_node].visible = shut || excitement > 0.02;
            if shut {
                let lid_dy = iris_h * if happy { -0.6 } else { 0.6 };
                self.place_lid(lid_node, [s * eye_x, iris_y + lid_dy, eye_w * if happy { 0.86 } else { 1.08 }, iris_h, s * EYE_TILT, 0.018]);
            } else if self.nodes[lid_node].visible {
                // Cross: a wide, shallow lid whose flat lower edge covers the top 0.45 of the eye, slanted down to the nose.
                let cross_lid_h = iris_h * 0.6;
                self.place_lid(lid_node, [s * eye_x, iris_y + iris_h * (1.0 - 0.9 * excitement) + cross_lid_h, eye_w * 1.3, cross_lid_h, s * (EYE_TILT + 0.18), 0.018]);
            }
            let blush_amount = self.chin_amt;
            self.nodes[blush].visible = blush_amount > 0.02;
            if blush_amount > 0.02 {
                self.place_decal(blush, s * eye_x * 1.42, EYE_Y - eye_w * 1.3, eye_w * 0.46 * blush_amount, eye_w * 0.25 * blush_amount, 0.0, 0.007);
            }
        }
    }

    /// The disc over an eye shows this texture.
    pub(super) fn show_eye_picture(&mut self, node: usize, texture: u16, opacity: f64) {
        self.nodes[node].visible = true;
        let p = self.part_mut(node);
        (p.texture, p.opacity) = (Some(texture), opacity);
    }

    /// The mouth, after the frame's render (as the yawn's was): a yawn's or a meow's oval, or the robot scene's roar.
    pub(super) fn place_mouth(&mut self, yawn: f64, roar: f64, glow: f64) {
        let roaring = roar > yawn && roar > 0.04;
        self.nodes[self.mouth].visible = !roaring && yawn > 0.04;
        if self.nodes[self.mouth].visible {
            self.place_decal(self.mouth, 0.0, -0.29 - yawn * 0.05, 0.03 + yawn * 0.085, 0.01 + yawn * 0.14, 0.0, 0.012);
        }
        if roaring {
            self.place_roar(roar, glow);
        } else {
            self.hide_roar();
        }
    }

    /// The middle of eye `i`'s iris, world.
    #[cfg(any(test, feature = "plus"))]
    pub(super) fn eye_point(&self, i: usize) -> DVec3 {
        let iris = self.eyes[i].iris;
        let mesh = self.parts.iter().find(|p| p.node == iris).map_or(0, |p| p.mesh);
        self.world_now(iris).transform_point3(DVec3::from(self.meshes[mesh].positions[0].map(f64::from)))
    }
}
