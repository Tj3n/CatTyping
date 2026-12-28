//! The frame as the renderer and the picking see it: the draw list (every shown part as three r124 renders the JS
//! model's scene) and the pick scene.
use super::*;
use crate::draw_list::{CapGroup, CapInstance, DrawItem, DrawList};
use crate::pick::AlphaMask;

/// A draw item and its view depth, for three's render list sorts.
type Sorted = (f64, DrawItem);

impl Cat3d {
    pub fn meshes(&self) -> &[Arc<MeshData>] {
        &self.meshes
    }

    /// Meshes whose vertex colours or uvs changed since the last call (also in take_dirty).
    pub fn take_restyled(&mut self) -> Vec<usize> {
        let out: Vec<usize> = (0..self.restyled.len()).filter(|&i| self.restyled[i]).collect();
        self.restyled.iter_mut().for_each(|d| *d = false);
        out
    }

    /// Whether a mesh's vertex colours or uvs changed since `take_restyled` last ran (it keeps them pending).
    pub fn restyle_pending(&self) -> bool {
        self.restyled.contains(&true)
    }

    /// Meshes whose vertices changed since the last call (legs, eye decals).
    pub fn take_dirty(&mut self) -> Vec<usize> {
        let out: Vec<usize> = (0..self.dirty.len()).filter(|&i| self.dirty[i]).collect();
        self.dirty.iter_mut().for_each(|d| *d = false);
        out
    }

    pub fn draw_list(&self) -> DrawList {
        let cam = self.camera();
        let view = look_at(CAMERA_EYE, CAMERA_TARGET, DVec3::Y);
        let sprites = [self.legs[L].glass_sprite, self.legs[R].glass_sprite];
        let (mut opaque, mut transparent): (Vec<Sorted>, Vec<Sorted>) = self.parts.iter()
            .filter(|p| shown(&self.nodes, p.node))
            .map(|p| {
                let w = self.world[p.node];
                let depth = -(view * w.w_axis).z;
                let world = match sprites.iter().position(|s| *s == p.node) {
                    Some(side) => glass_sprite_world(view, w, side),
                    None => w,
                };
                (depth, DrawItem {
                    mesh: p.mesh,
                    world: world.as_mat4(),
                    color: f3(p.color),
                    side: p.side,
                    layer: p.layer,
                    order: p.order,
                    texture: p.texture,
                    vertex_colors: p.vcol,
                    opacity: p.opacity as f32,
                    blend: p.blend,
                    depth_test: p.depth_test,
                    depth_write: p.depth_write,
                })
            })
            .partition(|(_, i)| i.blend == Blend::Opaque);
        // three's opaque list: renderOrder, then nearest first; then the transparent list: renderOrder, then farthest
        // first.
        opaque.sort_by(|a, b| a.1.order.cmp(&b.1.order).then(a.0.total_cmp(&b.0)));
        transparent.sort_by(|a, b| a.1.order.cmp(&b.1.order).then(b.0.total_cmp(&a.0)));
        let kb = self.world[self.keyboard].as_mat4();
        // The caps are instanced meshes under the keyboard group: hidden with it.
        let board_shown = shown(&self.nodes, self.keyboard);
        let caps = self.cap_meshes.iter().enumerate().filter(|_| board_shown).map(|(g, &mesh)| CapGroup {
            mesh,
            world: kb,
            instances: self.keys.iter().filter(|k| k.group == g).map(|k| CapInstance { offset: f3(DVec3::new(k.x, k.y, k.z)), color: f3(k.tint) }).collect(),
        }).collect();
        let mut items = opaque.into_iter().chain(transparent).map(|(_, i)| i).collect();
        self.swing_collar(&mut items);
        // The robot scene shakes the frame (K104): the drawn camera only.
        let shake = glam::Mat4::from_translation(glam::Vec3::new(self.cam_shake.x as f32, self.cam_shake.y as f32, 0.0));
        // The music box's notes (K132) are the farthest: under the rest.
        let fx = [self.music_notes(), &self.fx.draws(CAMERA_EYE.as_vec3(), &self.fx_occluders())].concat();
        DrawList { view_proj: shake * cam.as_mat4(), rim: f3(self.looks.rim), outline_px: self.looks.outline_scale as f32, items, caps, chips: self.chip_draws(), zzz: self.zzz_draw(), marks: self.mark_draws(), fx, screen: self.fx.screen.clone() }
    }

    /// What hides a glow effect (K104), each the unit sphere under its matrix: the skull at 0.9 of its size (so the
    /// eyes' glow, on its surface, shows), and the body's chest and hips at 0.9.
    fn fx_occluders(&self) -> [glam::Mat4; 3] {
        let shrunk = |m: DMat4| (m * DMat4::from_scale(DVec3::splat(0.9))).as_mat4();
        let body = self.world[self.body];
        [shrunk(self.world[self.looks.skull]), shrunk(body * self.chest_fit), shrunk(body * self.hips_fit)]
    }

    /// keyAt: the code of the key under a model NDC point (y down), when nothing shown is in front of it.
    pub fn key_at(&mut self, x: f64, y: f64) -> Option<&'static str> {
        self.pick_scene().key_at(x, y)
    }

    /// This frame's picking data, detached from the model (meshes shared, not copied, until they next move).
    pub fn pick_scene(&mut self) -> PickScene {
        for (m, s) in self.spheres.iter_mut().enumerate() {
            if s.is_none() && !std::mem::take(&mut self.moved_since_pick[m]) {
                *s = Some(bounds(&self.meshes[m]));
            }
        }
        let board_node = Some(self.keyboard_base);
        let kb = self.world[self.keyboard];
        let view = look_at(CAMERA_EYE, CAMERA_TARGET, DVec3::Y);
        let sprites = [self.legs[L].glass_sprite, self.legs[R].glass_sprite];
        let pick_part = |p: &Part, world: DMat4| PickPart {
            mesh: p.mesh,
            world,
            side: p.side,
            board: Some(p.node) == board_node,
            body: under(&self.nodes, p.node, self.body),
        };
        PickScene {
            view_proj: self.camera(),
            eye: CAMERA_EYE,
            meshes: self.meshes.clone(),
            spheres: self.spheres.clone(),
            parts: self.parts.iter().filter(|p| p.raycast && shown(&self.nodes, p.node))
                .map(|p| match sprites.iter().position(|s| *s == p.node) {
                    // three's Sprite.raycast: the camera-facing quad, turned by the material's rotation, both sides.
                    Some(side) => PickPart {
                        side: Side::Double,
                        ..pick_part(p, glass_sprite_world(view, self.world[p.node], side))
                    },
                    None => pick_part(p, self.world[p.node]),
                })
                .collect(),
            keys: self.keys.iter().filter(|_| shown(&self.nodes, self.keyboard)).map(|k| PickKey {
                code: k.code,
                mesh: self.cap_meshes[k.group],
                world: kb * DMat4::from_translation(DVec3::new(k.x, k.y, k.z)),
                x: k.x,
                z: k.z,
                w: k.w,
            }).collect(),
            unit: UNIT,
            // Hidden nodes keep stale world matrices (update_world_matrices skips them); three updates them all.
            // Hats (K61, no JS twin) count only while worn.
            head: self.parts.iter().enumerate()
                .filter(|(i, p)| p.raycast && under(&self.nodes, p.node, self.head) && (*i < self.hats.first_part || shown(&self.nodes, p.node)))
                .map(|(_, p)| p)
                .map(|p| pick_part(p, if shown(&self.nodes, p.node) { self.world[p.node] } else { self.world_now(p.node) }))
                .collect(),
            collar: self.parts.iter().find(|p| p.node == self.collar && self.nodes[p.node].visible).map(|p| pick_part(p, self.world[p.node])),
            collar_mask: self.collar_mask.clone(),
        }
    }

    /// The collar's mask for over_collar: the alpha of its painted canvas (`collar_texture`), rasterised by the app.
    pub fn set_collar_mask(&mut self, mask: Option<Arc<AlphaMask>>) {
        self.collar_mask = mask;
    }

    /// The collar's canvas texture while a collar is on: the app rasterises it for `set_collar_mask` when its
    /// version changes.
    pub fn collar_texture(&self) -> Option<&CanvasTexture> {
        self.nodes[self.collar].visible.then(|| &self.textures()[textures::TEX_COLLAR as usize])
    }
}

/// three's glassSprite material.rotation (GLASS_PAW_TILT), + for the left paw.
const GLASS_PAW_TILT: f64 = 0.15;

/// `i` is `ancestor` or under it.
fn under(nodes: &[Node], mut i: usize, ancestor: usize) -> bool {
    loop {
        if i == ancestor {
            return true;
        }
        match nodes[i].parent {
            Some(p) => i = p,
            None => return false,
        }
    }
}

/// A glass paw's sprite: `sprite_world` turned by its material rotation (three's sprite shader rotates the scaled
/// corner; the glass scale is uniform, so turning first is the same).
fn glass_sprite_world(view: DMat4, world: DMat4, side: usize) -> DMat4 {
    sprite_world(view, world) * DMat4::from_rotation_z(if side == L { GLASS_PAW_TILT } else { -GLASS_PAW_TILT })
}

/// A three r124 Sprite (sizeAttenuation on, center 0.5, rotation 0) as a mesh's world matrix: the unit quad at the
/// sprite's view-space position, facing the camera, scaled by the lengths of its world matrix's x and y columns.
pub(super) fn sprite_world(view: DMat4, world: DMat4) -> DMat4 {
    let at = view.transform_point3(world.w_axis.truncate());
    let scale = DVec3::new(world.x_axis.truncate().length(), world.y_axis.truncate().length(), 1.0);
    view.inverse() * DMat4::from_translation(at) * DMat4::from_scale(scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// three's sprite vertex shader: the corner (0.5, 0.5) sits at the centre's view position plus half the scale.
    #[test]
    fn sprite_faces_the_camera() {
        let view = look_at(CAMERA_EYE, CAMERA_TARGET, DVec3::Y);
        let at = DVec3::new(0.3, -0.2, 0.5);
        let world = DMat4::from_translation(at) * DMat4::from_rotation_y(0.7) * DMat4::from_scale(DVec3::new(2.0, 3.0, 1.0));
        let corner = view.transform_point3(sprite_world(view, world).transform_point3(DVec3::new(0.5, 0.5, 0.0)));
        let want = view.transform_point3(at) + DVec3::new(1.0, 1.5, 0.0);
        assert!((corner - want).length() < 1e-9, "{corner} vs {want}");
    }
}
