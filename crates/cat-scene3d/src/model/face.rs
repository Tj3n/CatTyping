//! Face decals (eyes, lids, blush, spiral, mouth, stripes): discs laid on the head ellipsoid.
use super::*;

impl Cat3d {
    /// Face decals, layered as offsetMaterial(layer) + renderOrder.
    pub(super) fn build_face(&mut self, hg: Option<usize>, fur: DVec3) {
        for i in 0..2 {
            let iris = self.disc(hg, self.eye_color, Side::Double, 1, 3);
            let pupil = self.disc(hg, hex("#0b0b0b"), Side::Double, 2, 4);
            let lid = self.disc(hg, fur, Side::Front, 3, 5);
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
        // The dizzy spiral (its texture comes with P2.3).
        for i in 0..2 {
            let spiral = self.disc(hg, hex("#ffffff"), Side::Double, 2, 4);
            self.nodes[spiral].visible = false;
            self.eyes[i].spiral = spiral;
            self.name(format!("eyes[{i}].spiral"), spiral);
        }
        let mark_y = clamp(EYE_Y + 0.3, 0.34, 0.5);
        for (i, x) in [-0.2, 0.0, 0.2].into_iter().enumerate() {
            let stripe = self.disc(hg, fur, Side::Double, 1, 2);
            self.name(format!("foreheadStripes[{i}].mesh"), stripe);
            self.place_decal(stripe, x * 0.8, mark_y - f64::abs(x) * 0.25, 0.04, 0.09, 0.0, 0.006);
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
        let m = self.mesh(MeshData { positions: vec![[0.0; 3]; 1 + DISC_RINGS * DISC_SEGMENTS], indices: idx.into() });
        let node = self.node(parent, DVec3::ZERO);
        self.parts.push(Part { node, mesh: m, color, side, layer, order });
        node
    }

    /// placeDecal: an ellipse laid on the head ellipsoid, lifted `lift` along its normal.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn place_decal(&mut self, node: usize, cx: f64, cy: f64, rx: f64, ry: f64, rotation: f64, lift: f64) {
        let mesh = self.part_mut(node).mesh;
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
        let pos = &mut Arc::make_mut(&mut self.meshes[mesh]).positions;
        pos[0] = on_head(cx, cy, cz);
        for ring in 1..=DISC_RINGS {
            for seg in 0..DISC_SEGMENTS {
                let ang = seg as f64 / DISC_SEGMENTS as f64 * TAU;
                let ex = ang.cos() * rx * ring as f64 / DISC_RINGS as f64;
                let ey = ang.sin() * ry * ring as f64 / DISC_RINGS as f64;
                let (u, v) = (ex * cos - ey * sin, ex * sin + ey * cos);
                pos[1 + (ring - 1) * DISC_SEGMENTS + seg] = on_head(cx + tu.x * u, cy + tv.x * v, cz + tu.y * u + tv.y * v);
            }
        }
        self.moved(mesh);
    }

    /// The eyes: iris, pupil, spiral, lid (shut or cross), blush.
    pub(super) fn place_eyes(&mut self, pupil_boost: f64, excitement: f64) {
        let eye_x = EYE_SPREAD * 0.37;
        let eye_w = EYE_SIZE * 0.205;
        let base_h = eye_w * 0.74;
        let lid = self.lid;
        let shut = lid > 0.7;
        let spiral_amt = self.dizzy_amt;
        // Boop, or a scene's butterfly on the nose, crosses the pupils.
        let cross_eyes = self.boop_amt.max(self.scene_out.cross_eyes);
        for i in 0..2 {
            let Eye { s, iris, pupil, lid: lid_node, blush, spiral } = self.eyes[i];
            let iris_h = base_h * lerp(1.0, 0.3, smoothstep(0.0, 0.8, lid));
            let iris_y = EYE_Y + (iris_h * 0.7 - base_h) * smoothstep(0.35, 0.7, lid);
            // The shut material: offset layer 1, front side, colour coat.shut || coat.eye.
            let color = if shut { self.shut_color } else { self.eye_color };
            let p = self.part_mut(iris);
            p.side = if shut { Side::Front } else { Side::Double };
            p.color = color;
            self.place_decal(iris, s * eye_x, iris_y, eye_w * if shut { 0.92 } else { 1.0 }, iris_h, s * EYE_TILT, 0.008);
            // Dizzy shrinks the pupils away under the spiral; boop crosses them toward the nose and down.
            let pupil_w = eye_w * 0.3 * pupil_boost * self.pupil * (1.0 - spiral_amt);
            let dx = clamp(lerp(self.gaze.x, -s * 1.6, cross_eyes) * eye_w * 0.42, -(eye_w * 0.9 - pupil_w), eye_w * 0.9 - pupil_w);
            let reach = iris_h * (1.0 - ((dx.abs() + pupil_w * 0.7) / eye_w).powi(2)).max(0.0).sqrt();
            let pupil_h = (eye_w * 0.62).min(reach * 0.68) * (1.0 - spiral_amt);
            let dy = clamp(-lerp(self.gaze.y, 1.0, cross_eyes) * base_h * 0.34, -(reach - pupil_h), reach - pupil_h);
            self.place_decal(pupil, s * eye_x + dx, iris_y + dy, pupil_w, pupil_h, s * EYE_TILT * 0.5, 0.013);
            self.nodes[pupil].visible = lid < 0.45 && spiral_amt < 0.97;
            self.nodes[spiral].visible = spiral_amt > 0.01 && !shut;
            if self.nodes[spiral].visible {
                self.place_decal(spiral, s * eye_x, iris_y, eye_w, iris_h, s * EYE_TILT, 0.011);
            }
            self.nodes[lid_node].visible = shut || excitement > 0.02;
            if shut {
                self.place_decal(lid_node, s * eye_x, iris_y + iris_h * 0.6, eye_w * 1.08, iris_h, s * EYE_TILT, 0.018);
            } else if self.nodes[lid_node].visible {
                // Cross: a wide, shallow lid whose flat lower edge covers the top 0.45 of the eye, slanted down to the nose.
                let cross_lid_h = iris_h * 0.6;
                self.place_decal(lid_node, s * eye_x, iris_y + iris_h * (1.0 - 0.9 * excitement) + cross_lid_h, eye_w * 1.3, cross_lid_h, s * (EYE_TILT + 0.18), 0.018);
            }
            let blush_amount = self.chin_amt;
            self.nodes[blush].visible = blush_amount > 0.02;
            if blush_amount > 0.02 {
                self.place_decal(blush, s * eye_x * 1.42, EYE_Y - eye_w * 1.3, eye_w * 0.46 * blush_amount, eye_w * 0.25 * blush_amount, 0.0, 0.007);
            }
        }
    }
}
