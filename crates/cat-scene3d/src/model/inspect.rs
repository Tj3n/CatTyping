//! What the parity tests read of the model: its named objects' matrices, materials, vertices, vertex colours and uvs.
use super::*;

/// A named part's material, as the parity traces sample three's.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedMaterial {
    /// three's getHex of material.color.
    pub color: u32,
    /// The map's role (`texture_role`), if any.
    pub texture: Option<String>,
    pub vertex_colors: bool,
    pub opacity: f64,
    pub blend: Blend,
    pub depth_test: bool,
    pub depth_write: bool,
}

impl Cat3d {
    /// The keys down or still glowing: code, cap height, glow.
    pub fn lit_keys(&self) -> Vec<(&'static str, f64, f64)> {
        self.keys.iter().filter(|k| k.down || k.glow > 0.0).map(|k| (k.code, k.y, k.glow)).collect()
    }

    /// Whether the shut eyes take the happy arch (K57), a shape the JS model never had: the parity tests skip the eyes then.
    pub fn happy_eyes(&self) -> bool {
        self.happy_eyes
    }

    /// Every named node: its name, world matrix and own visibility (the parity tests compare them with the JS).
    pub fn named_nodes(&self) -> Vec<(&str, DMat4, bool)> {
        // A hidden subtree's matrices are not kept up to date each frame (update_world_matrices).
        let world = |i: usize| if shown(&self.nodes, i) { self.world[i] } else { self.world_now(i) };
        self.names.iter().map(|(n, i)| (n.as_str(), world(*i), self.nodes[*i].visible)).collect()
    }

    fn named_parts(&self) -> impl Iterator<Item = (&str, &Part)> {
        self.names.iter().filter_map(|(n, i)| Some((n.as_str(), self.parts.iter().find(|p| p.node == *i)?)))
    }

    /// Each named part's material.
    pub fn named_materials(&self) -> Vec<(&str, NamedMaterial)> {
        self.named_parts().map(|(n, p)| (n, NamedMaterial {
            color: coats::color_hex(p.color.to_array()),
            texture: p.texture.map(|t| self.texture_role(t)),
            vertex_colors: p.vcol,
            opacity: p.opacity,
            blend: p.blend,
            depth_test: p.depth_test,
            depth_write: p.depth_write,
        })).collect()
    }

    /// Every `step`-th vertex of each named part's mesh, as the parity traces sample them.
    pub fn named_vertices(&self, step: usize) -> Vec<(&str, Vec<[f32; 3]>)> {
        self.named_parts().map(|(n, p)| (n, self.meshes[p.mesh].positions.iter().step_by(step).copied().collect())).collect()
    }

    /// Every `step`-th vertex colour of each named part's mesh that has them.
    pub fn named_vertex_colors(&self, step: usize) -> Vec<(&str, Vec<[f32; 3]>)> {
        self.named_parts().filter(|(_, p)| !self.meshes[p.mesh].colors.is_empty())
            .map(|(n, p)| (n, self.meshes[p.mesh].colors.iter().step_by(step).copied().collect())).collect()
    }

    /// Every `step`-th uv of each named part's mesh that has them.
    pub fn named_uvs(&self, step: usize) -> Vec<(&str, Vec<[f32; 2]>)> {
        self.named_parts().filter(|(_, p)| !self.meshes[p.mesh].uvs.is_empty())
            .map(|(n, p)| (n, self.meshes[p.mesh].uvs.iter().step_by(step).copied().collect())).collect()
    }

    /// The head centre in model NDC (y down), for tests.
    #[cfg(test)]
    pub fn head_ndc(&self) -> DVec2 {
        let p = self.camera().project_point3(self.world[self.head].w_axis.truncate());
        DVec2::new(p.x, -p.y)
    }

    #[cfg(test)]
    pub(super) fn key(&self, code: &str) -> (f64, f64) {
        let k = &self.keys[self.key_index(code).unwrap()];
        (k.y, k.glow)
    }

    #[cfg(test)]
    pub(super) fn turn(&self) -> f64 {
        self.turn
    }

    #[cfg(test)]
    pub(super) fn paw_pos(&self, side: usize) -> DVec3 {
        self.legs[side].pos
    }
}
