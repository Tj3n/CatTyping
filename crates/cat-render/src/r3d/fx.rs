//! K104: the effects (cat_scene3d::fx), one instanced quad each that fx.wgsl shapes. The toon kinds draw in the scene
//! pass after the scene's draws (4x MSAA, depth tested at their front, not written); the glow kinds in the outline pass
//! before the chips, and the ones behind the cat (K126) before them, under what that pass has drawn. Their instances are staged on frames that draw the scene; a frame that only redraws the chips
//! draws the same effects again.
use super::{stage, DEPTH, SAMPLES};
use crate::{bytes, Gpu, FORMAT};
use cat_scene3d::fx::{SCREEN_H, SCREEN_W};
use cat_scene3d::{DrawList, FxDraw};
use wgpu::*;

/// Effects drawn at once; past it, the list's last ones are not drawn.
const MAX: usize = 1024;
/// Per effect: at and size, to and spin, age, alpha, seed and kind x 8 + ramp (their declaration order, as fx.wgsl's
/// constants).
const FLOATS: usize = 12;
const STRIDE: u64 = (FLOATS * 4) as u64;

pub(crate) struct Fx {
    toon: RenderPipeline,
    glow: RenderPipeline,
    behind: RenderPipeline,
    cam: Buffer,
    instances: Buffer,
    screen: Buffer,
    group: BindGroup,
    /// What `cam` holds: unchanged, it is not copied again.
    sent: Vec<f32>,
    /// This frame's toon effects, first in `instances`, then the ones behind the cat, then its glow ones.
    toon_n: u32,
    behind_n: u32,
    glow_n: u32,
}

fn instance(f: &FxDraw) -> [f32; FLOATS] {
    let code = f.kind as u32 * 8 + f.ramp as u32;
    [f.at[0], f.at[1], f.at[2], f.size, f.to[0], f.to[1], f.to[2], f.spin, f.age, f.alpha, f.seed, code as f32]
}

/// fx.wgsl's `Cam`: the view-projection; the eye; the camera's right and up (the first two rows of `view_proj`,
/// normalised, each with its length: clip units per world unit); the ink's width in device pixels (the outline's
/// radius, as `prepare_scene` works it out), NDC units per device pixel and the target's size in device pixels.
fn camera(list: &DrawList, (width, height): (u32, u32), pixel_ratio: f32) -> Vec<f32> {
    let vp = list.view_proj;
    // The eye projects to clip (0, 0, z, 0).
    let eye = vp.inverse().col(2);
    let (right, up) = (vp.row(0).truncate(), vp.row(1).truncate());
    let mut cam = vp.to_cols_array().to_vec();
    cam.extend([eye.x / eye.w, eye.y / eye.w, eye.z / eye.w, 1.0]);
    cam.extend(right.normalize_or_zero().extend(right.length()).to_array());
    cam.extend(up.normalize_or_zero().extend(up.length()).to_array());
    cam.extend([list.outline_px * pixel_ratio.min(2.0), 2.0 / height.max(1) as f32, width as f32, height as f32]);
    cam
}

impl Fx {
    pub fn new(device: &Device) -> Fx {
        let shader = device.create_shader_module(ShaderModuleDescriptor { label: Some("fx"), source: ShaderSource::Wgsl(include_str!("fx.wgsl").into()) });
        let uniform = |binding| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT,
            ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("fx"), entries: &[uniform(0), uniform(1)] });
        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: Some("fx"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let over = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add };
        // Under what is there already (premultiplied).
        let under = BlendComponent { src_factor: BlendFactor::OneMinusDstAlpha, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
        let attributes = vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
        let pipeline = |(vs, fs): (&str, &str), depth_stencil: Option<DepthStencilState>, count: u32, blend: BlendComponent| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(&pipeline_layout),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: &[Some(VertexBufferLayout { array_stride: STRIDE, step_mode: VertexStepMode::Instance, attributes: &attributes })],
                },
                primitive: PrimitiveState::default(),
                depth_stencil,
                multisample: MultisampleState { count, ..Default::default() },
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState { format: FORMAT, blend: Some(BlendState { color: blend, alpha: blend }), write_mask: ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let tested = DepthStencilState { format: DEPTH, depth_write_enabled: Some(false), depth_compare: Some(CompareFunction::LessEqual), stencil: Default::default(), bias: Default::default() };
        let toon = pipeline(("vs_toon", "fs_toon"), Some(tested), SAMPLES, over);
        let glow = pipeline(("vs_glow", "fs_glow"), None, 1, over);
        let behind = pipeline(("vs_glow", "fs_glow"), None, 1, under);
        let buffer = |label, size, usage| device.create_buffer(&BufferDescriptor { label: Some(label), size, usage: usage | BufferUsages::COPY_DST, mapped_at_creation: false });
        let cam = buffer("fx camera", 128, BufferUsages::UNIFORM);
        let instances = buffer("fx", MAX as u64 * STRIDE, BufferUsages::VERTEX);
        let screen = buffer("fx screen", (SCREEN_W * SCREEN_H) as u64, BufferUsages::UNIFORM);
        let group = device.create_bind_group(&BindGroupDescriptor { label: Some("fx"), layout: &layout, entries: &[BindGroupEntry { binding: 0, resource: cam.as_entire_binding() }, BindGroupEntry { binding: 1, resource: screen.as_entire_binding() }] });
        Fx { toon, glow, behind, cam, instances, screen, group, sent: Vec::new(), toon_n: 0, behind_n: 0, glow_n: 0 }
    }

    /// Stages the list's effects, the toon ones first, then those behind the cat (each kind in the list's order), and the camera they are drawn
    /// with, for a target `size` device pixels.
    pub fn prepare(&mut self, gpu: &Gpu, belt: &mut util::StagingBelt, frame: &mut Option<CommandEncoder>, list: &DrawList, size: (u32, u32), pixel_ratio: f32) {
        let toon = list.fx.iter().filter(|f| f.kind.toon());
        let behind = list.fx.iter().filter(|f| f.kind.behind());
        let glow = list.fx.iter().filter(|f| !f.kind.toon() && !f.kind.behind());
        let drawn: Vec<&FxDraw> = toon.chain(behind).chain(glow).take(MAX).collect();
        self.toon_n = drawn.iter().filter(|f| f.kind.toon()).count() as u32;
        self.behind_n = drawn.iter().filter(|f| f.kind.behind()).count() as u32;
        self.glow_n = drawn.len() as u32 - self.toon_n - self.behind_n;
        if drawn.is_empty() {
            return;
        }
        let data: Vec<f32> = drawn.iter().flat_map(|f| instance(f)).collect();
        stage(belt, frame, &gpu.device, &self.instances, bytes(&data));
        if list.screen.len() == SCREEN_W * SCREEN_H {
            stage(belt, frame, &gpu.device, &self.screen, &list.screen);
        }
        let cam = camera(list, size, pixel_ratio);
        if cam != self.sent {
            stage(belt, frame, &gpu.device, &self.cam, bytes(&cam));
            self.sent = cam;
        }
    }

    /// The toon effects, into the scene pass.
    pub fn draw_toon(&self, pass: &mut RenderPass) {
        self.draw(pass, &self.toon, 0, self.toon_n);
    }

    /// The effects behind the cat, then the glow ones over it, into the outline pass.
    pub fn draw_glow(&self, pass: &mut RenderPass) {
        self.draw(pass, &self.behind, self.toon_n, self.behind_n);
        self.draw(pass, &self.glow, self.toon_n + self.behind_n, self.glow_n);
    }

    fn draw(&self, pass: &mut RenderPass, pipeline: &RenderPipeline, first: u32, n: u32) {
        if n == 0 {
            return;
        }
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, self.instances.slice(first as u64 * STRIDE..));
        pass.draw(0..6, 0..n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cat_scene3d::{Cat3d, CAMERA_EYE, CAMERA_TARGET};

    /// The eye comes back out of the view-projection; the camera's right and up are unit and square to each other and
    /// to the line of sight; the ink is the outline's radius, the pixel ratio capped at 2; the target's size follows.
    #[test]
    fn the_camera_comes_out_of_the_view_projection() {
        let list = Cat3d::new(630.0, 660.0, 0.0).draw_list();
        let cam = camera(&list, (630, 660), 3.0);
        let v = |at: usize| [cam[at], cam[at + 1], cam[at + 2]];
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        assert!(CAMERA_EYE.as_vec3().distance(v(16).into()) < 1e-3, "{:?}", v(16));
        let sight = (CAMERA_TARGET - CAMERA_EYE).as_vec3().normalize().to_array();
        let (right, up) = (v(20), v(24));
        assert!((dot(right, right) - 1.0).abs() < 1e-5 && (dot(up, up) - 1.0).abs() < 1e-5 && dot(right, up).abs() < 1e-5);
        assert!(dot(right, sight).abs() < 1e-5 && dot(up, sight).abs() < 1e-5);
        assert_eq!(cam[28], list.outline_px * 2.0);
        assert_eq!([cam[30], cam[31]], [630.0, 660.0]);
    }
}
