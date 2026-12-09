//! The 3D pass: flat-colour meshes and instanced key caps, 4x MSAA into a scene texture, then the outline pass
//! onto the target, as the model does with sceneTarget + outlineScene.
use crate::outline::Outline;
use crate::{bytes, Gpu, FORMAT};
use cat_scene3d::{DrawList, MeshData, Side};
use std::sync::Arc;
use wgpu::*;

const DEPTH: TextureFormat = TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;
const SLOT: u64 = 256;
const SLOTS: u64 = 512;
const LAYERS: usize = 4;

struct GpuMesh {
    vertices: Buffer,
    indices: Buffer,
    count: u32,
}

struct Targets {
    msaa: TextureView,
    depth: TextureView,
    scene: TextureView,
    outline_group: BindGroup,
    size: (u32, u32),
}

pub struct Renderer3d {
    /// [side][layer]: Front, Back, Double x polygonOffset layer.
    pipelines: Vec<Vec<RenderPipeline>>,
    cap_pipeline: RenderPipeline,
    outline: Outline,
    globals: Buffer,
    globals_group: BindGroup,
    draws: Buffer,
    draw_group: BindGroup,
    meshes: Vec<GpuMesh>,
    instances: Vec<Buffer>,
    targets: Targets,
}

fn side_index(side: Side) -> usize {
    match side {
        Side::Front => 0,
        Side::Back => 1,
        Side::Double => 2,
    }
}

impl Renderer3d {
    /// Pipelines and buffers for these meshes (uploaded now) and `caps` instanced cap groups, drawing at this size.
    /// Err when the device rejects any of it (validation or out of memory).
    pub fn new(gpu: &Gpu, meshes: &[Arc<MeshData>], caps: usize, width: u32, height: u32) -> Result<Renderer3d, String> {
        let oom = gpu.device.push_error_scope(ErrorFilter::OutOfMemory);
        let validation = gpu.device.push_error_scope(ErrorFilter::Validation);
        let renderer = Self::build(gpu, meshes, caps, width, height);
        let errors = [pollster::block_on(validation.pop()), pollster::block_on(oom.pop())];
        match errors.into_iter().flatten().next() {
            Some(e) => Err(e.to_string()),
            None => Ok(renderer),
        }
    }

    fn build(gpu: &Gpu, meshes: &[Arc<MeshData>], caps: usize, width: u32, height: u32) -> Renderer3d {
        let (device, queue) = (&gpu.device, &gpu.queue);
        let shader = device.create_shader_module(ShaderModuleDescriptor { label: Some("r3d"), source: ShaderSource::Wgsl(include_str!("shader.wgsl").into()) });
        let uniform = |binding, dynamic| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT,
            ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: dynamic, min_binding_size: None },
            count: None,
        };
        let globals_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[uniform(0, false)] });
        let draw_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[uniform(0, true)] });
        let mesh_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&globals_layout), Some(&draw_layout)], immediate_size: 0 });

        let position = [Some(VertexBufferLayout { array_stride: 12, step_mode: VertexStepMode::Vertex, attributes: &vertex_attr_array![0 => Float32x3] })];
        let instanced = [
            position[0].clone(),
            Some(VertexBufferLayout { array_stride: 24, step_mode: VertexStepMode::Instance, attributes: &vertex_attr_array![1 => Float32x3, 2 => Float32x3] }),
        ];
        let color_target = [Some(ColorTargetState { format: FORMAT, blend: None, write_mask: ColorWrites::ALL })];
        let scene_pipeline = |vs: &str, fs: &str, buffers: &[Option<VertexBufferLayout>], side: Side, layer: usize| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: Some(&mesh_layout),
                vertex: VertexState { module: &shader, entry_point: Some(vs), compilation_options: Default::default(), buffers },
                primitive: PrimitiveState {
                    front_face: FrontFace::Ccw,
                    cull_mode: match side {
                        Side::Front => Some(Face::Back),
                        Side::Back => Some(Face::Front),
                        Side::Double => None,
                    },
                    ..Default::default()
                },
                // polygonOffset(-4L, -4L): with Depth32Float near z = 1 one unit is 2^-24, as with GL's 24-bit depth.
                depth_stencil: Some(DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: DepthBiasState { constant: -4 * layer as i32, slope_scale: -4.0 * layer as f32, clamp: 0.0 },
                }),
                multisample: MultisampleState { count: SAMPLES, ..Default::default() },
                fragment: Some(FragmentState { module: &shader, entry_point: Some(fs), compilation_options: Default::default(), targets: &color_target }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipelines = [Side::Front, Side::Back, Side::Double]
            .iter()
            .map(|&side| (0..LAYERS).map(|layer| scene_pipeline("vs_mesh", "fs_mesh", &position, side, layer)).collect())
            .collect();
        let cap_pipeline = scene_pipeline("vs_cap", "fs_cap", &instanced, Side::Front, 0);
        let outline = Outline::new(device);

        let globals = device.create_buffer(&BufferDescriptor { label: None, size: 96, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let draws = device.create_buffer(&BufferDescriptor { label: None, size: SLOT * SLOTS, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let draw_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &draw_layout,
            entries: &[BindGroupEntry { binding: 0, resource: BindingResource::Buffer(BufferBinding { buffer: &draws, offset: 0, size: BufferSize::new(80) }) }],
        });
        let globals_group = device.create_bind_group(&BindGroupDescriptor { label: None, layout: &globals_layout, entries: &[BindGroupEntry { binding: 0, resource: globals.as_entire_binding() }] });
        let meshes = meshes
            .iter()
            .map(|m| {
                let vertices = device.create_buffer(&BufferDescriptor { label: None, size: (m.positions.len() * 12) as u64, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false });
                let indices = device.create_buffer(&BufferDescriptor { label: None, size: (m.indices.len() * 4) as u64, usage: BufferUsages::INDEX | BufferUsages::COPY_DST, mapped_at_creation: false });
                queue.write_buffer(&vertices, 0, bytes(&m.positions));
                queue.write_buffer(&indices, 0, bytes(&m.indices));
                GpuMesh { vertices, indices, count: m.indices.len() as u32 }
            })
            .collect();
        let instances = (0..caps)
            .map(|_| device.create_buffer(&BufferDescriptor { label: None, size: 24 * 64, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false }))
            .collect();
        let targets = Self::targets(device, &outline, &globals, width, height);
        Renderer3d { pipelines, cap_pipeline, outline, globals, globals_group, draws, draw_group, meshes, instances, targets }
    }

    fn targets(device: &Device, outline: &Outline, globals: &Buffer, width: u32, height: u32) -> Targets {
        let (width, height) = (width.max(1), height.max(1));
        let texture = |samples, format, usage| {
            device
                .create_texture(&TextureDescriptor {
                    label: Some("r3d target"),
                    size: Extent3d { width, height, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
                .create_view(&Default::default())
        };
        let msaa = texture(SAMPLES, FORMAT, TextureUsages::RENDER_ATTACHMENT);
        let depth = texture(SAMPLES, DEPTH, TextureUsages::RENDER_ATTACHMENT);
        let scene = texture(1, FORMAT, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING);
        let outline_group = outline.bind_group(device, globals, &scene);
        Targets { msaa, depth, scene, outline_group, size: (width, height) }
    }

    /// The size of the target `draw` will be given, in device pixels.
    pub fn resize(&mut self, gpu: &Gpu, width: u32, height: u32) {
        if (width.max(1), height.max(1)) != self.targets.size {
            self.targets = Self::targets(&gpu.device, &self.outline, &self.globals, width, height);
        }
    }

    /// New vertices for one mesh (same vertex count as at start).
    pub fn upload(&self, gpu: &Gpu, mesh: usize, data: &MeshData) {
        gpu.queue.write_buffer(&self.meshes[mesh].vertices, 0, bytes(&data.positions));
    }

    /// Draws one frame into `target` (a view of the size given to `new` / `resize`) and submits it.
    pub fn draw(&mut self, gpu: &Gpu, target: &TextureView, list: &DrawList, pixel_ratio: f32) {
        let (width, height) = self.targets.size;
        let radius = list.outline_px * pixel_ratio;
        let mut globals: Vec<f32> = list.view_proj.to_cols_array().to_vec();
        globals.extend([radius / width as f32, radius / height as f32, 1.0, 0.0]);
        globals.extend([list.rim[0], list.rim[1], list.rim[2], 1.0]);
        gpu.queue.write_buffer(&self.globals, 0, bytes(&globals));
        // One 256-byte slot per draw: world matrix and colour. Caps first (renderOrder 0, all opaque).
        let draws: Vec<(_, [f32; 3])> = list.caps.iter().map(|c| (c.world, [1.0; 3])).chain(list.items.iter().map(|i| (i.world, i.color))).take(SLOTS as usize).collect();
        let mut slots = vec![0f32; draws.len() * (SLOT as usize / 4)];
        for (n, (world, color)) in draws.iter().enumerate() {
            let at = n * SLOT as usize / 4;
            slots[at..at + 16].copy_from_slice(&world.to_cols_array());
            slots[at + 16..at + 19].copy_from_slice(color);
        }
        gpu.queue.write_buffer(&self.draws, 0, bytes(&slots));
        for (group, buffer) in list.caps.iter().zip(&self.instances) {
            let data: Vec<f32> = group.instances.iter().take(64).flat_map(|i| i.offset.into_iter().chain(i.color)).collect();
            gpu.queue.write_buffer(buffer, 0, bytes(&data));
        }

        let mut encoder = gpu.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("r3d frame") });
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment { view: &self.targets.msaa, depth_slice: None, resolve_target: Some(&self.targets.scene), ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Discard } })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment { view: &self.targets.depth, depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Discard }), stencil_ops: None }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.globals_group, &[]);
            let mut slot = 0u32;
            pass.set_pipeline(&self.cap_pipeline);
            for (group, buffer) in list.caps.iter().zip(&self.instances) {
                let mesh = &self.meshes[group.mesh];
                pass.set_bind_group(1, &self.draw_group, &[slot * SLOT as u32]);
                pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                pass.set_vertex_buffer(1, buffer.slice(..));
                pass.set_index_buffer(mesh.indices.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..mesh.count, 0, 0..group.instances.len().min(64) as u32);
                slot += 1;
            }
            for item in &list.items {
                if slot as usize >= draws.len() {
                    break;
                }
                let mesh = &self.meshes[item.mesh];
                pass.set_pipeline(&self.pipelines[side_index(item.side)][(item.layer as usize).min(LAYERS - 1)]);
                pass.set_bind_group(1, &self.draw_group, &[slot * SLOT as u32]);
                pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                pass.set_index_buffer(mesh.indices.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..mesh.count, 0, 0..1);
                slot += 1;
            }
        }
        self.outline.encode(&mut encoder, target, &self.targets.outline_group);
        gpu.queue.submit([encoder.finish()]);
    }
}
