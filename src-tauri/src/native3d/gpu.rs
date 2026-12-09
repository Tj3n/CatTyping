//! wgpu (Metal) side: one MSAA scene pass into a texture, then the outline pass onto the window's layer, as the
//! model does with sceneTarget + outlineScene.
use super::cat::DrawList;
use super::pick::Side;
use super::geom::MeshData;
use wgpu::*;

const FORMAT: TextureFormat = TextureFormat::Bgra8Unorm;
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
}

pub struct Gpu {
    device: Device,
    queue: Queue,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    /// [side][layer]: Front, Back, Double x polygonOffset layer.
    pipelines: Vec<Vec<RenderPipeline>>,
    cap_pipeline: RenderPipeline,
    outline_pipeline: RenderPipeline,
    outline_layout: BindGroupLayout,
    globals: Buffer,
    globals_group: BindGroup,
    draws: Buffer,
    draw_group: BindGroup,
    sampler: Sampler,
    meshes: Vec<GpuMesh>,
    instances: Vec<Buffer>,
    targets: Targets,
}

/// Plain-old-data as bytes (f32 and u32 arrays only).
fn bytes<T: Copy>(v: &[T]) -> &[u8] {
    // SAFETY: only called with arrays of f32/u32, which have no padding.
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

fn side_index(side: Side) -> usize {
    match side {
        Side::Front => 0,
        Side::Back => 1,
        Side::Double => 2,
    }
}

impl Gpu {
    pub fn new(instance: &Instance, surface: Surface<'static>, width: u32, height: u32, meshes: &[MeshData], caps: usize) -> Result<Gpu, String> {
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor::default())).map_err(|e| e.to_string())?;
        let caps_info = surface.get_capabilities(&adapter);
        // Tag the layer sRGB like WebKit's canvas; Auto lets wgpu pick when sRGB is not offered.
        let color_space = if caps_info.color_spaces(FORMAT).contains(SurfaceColorSpaces::SRGB) { SurfaceColorSpace::Srgb } else { SurfaceColorSpace::Auto };
        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: FORMAT,
            color_space,
            width: width.max(1),
            height: height.max(1),
            present_mode: PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: CompositeAlphaMode::PreMultiplied,
            view_formats: vec![],
        };
        surface.configure(&device, &config);

        let shader = device.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl(include_str!("shader.wgsl").into()) });
        let uniform = |binding, dynamic| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT,
            ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: dynamic, min_binding_size: None },
            count: None,
        };
        let globals_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[uniform(0, false)] });
        let draw_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[uniform(0, true)] });
        let outline_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                uniform(0, false),
                BindGroupLayoutEntry { binding: 1, visibility: ShaderStages::FRAGMENT, ty: BindingType::Texture { sample_type: TextureSampleType::Float { filterable: true }, view_dimension: TextureViewDimension::D2, multisampled: false }, count: None },
                BindGroupLayoutEntry { binding: 2, visibility: ShaderStages::FRAGMENT, ty: BindingType::Sampler(SamplerBindingType::Filtering), count: None },
            ],
        });
        let mesh_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&globals_layout), Some(&draw_layout)], immediate_size: 0 });
        let full_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&outline_layout)], immediate_size: 0 });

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
        let outline_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: Some(&full_layout),
            vertex: VertexState { module: &shader, entry_point: Some("vs_full"), compilation_options: Default::default(), buffers: &[] },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState { module: &shader, entry_point: Some("fs_outline"), compilation_options: Default::default(), targets: &color_target }),
            multiview_mask: None,
            cache: None,
        });

        let globals = device.create_buffer(&BufferDescriptor { label: None, size: 96, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let draws = device.create_buffer(&BufferDescriptor { label: None, size: SLOT * SLOTS, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let draw_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &draw_layout,
            entries: &[BindGroupEntry { binding: 0, resource: BindingResource::Buffer(BufferBinding { buffer: &draws, offset: 0, size: BufferSize::new(80) }) }],
        });
        let globals_group = device.create_bind_group(&BindGroupDescriptor { label: None, layout: &globals_layout, entries: &[BindGroupEntry { binding: 0, resource: globals.as_entire_binding() }] });
        let sampler = device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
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
        let targets = Self::targets(&device, &outline_layout, &globals, &sampler, config.width, config.height);
        Ok(Gpu { device, queue, surface, config, pipelines, cap_pipeline, outline_pipeline, outline_layout, globals, globals_group, draws, draw_group, sampler, meshes, instances, targets })
    }

    fn targets(device: &Device, layout: &BindGroupLayout, globals: &Buffer, sampler: &Sampler, width: u32, height: u32) -> Targets {
        let texture = |samples, format, usage| {
            device
                .create_texture(&TextureDescriptor {
                    label: None,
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
        let outline_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout,
            entries: &[
                BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&scene) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(sampler) },
            ],
        });
        Targets { msaa, depth, scene, outline_group }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if (width, height) == (self.config.width, self.config.height) {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.targets = Self::targets(&self.device, &self.outline_layout, &self.globals, &self.sampler, width, height);
    }

    /// New vertices for one mesh (same vertex count as at start).
    pub fn upload(&self, mesh: usize, data: &MeshData) {
        self.queue.write_buffer(&self.meshes[mesh].vertices, 0, bytes(&data.positions));
    }

    /// Draws one frame; false when the layer had no drawable to give (skipped, try next frame).
    pub fn render(&mut self, list: &DrawList, pixel_ratio: f32) -> bool {
        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(f) | CurrentSurfaceTexture::Suboptimal(f) => f,
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return false;
            }
            _ => return false,
        };
        let radius = list.outline_px * pixel_ratio;
        let mut globals: Vec<f32> = list.view_proj.to_cols_array().to_vec();
        globals.extend([radius / self.config.width as f32, radius / self.config.height as f32, 1.0, 0.0]);
        globals.extend([list.rim[0], list.rim[1], list.rim[2], 1.0]);
        self.queue.write_buffer(&self.globals, 0, bytes(&globals));
        // One 256-byte slot per draw: world matrix and colour. Caps first (renderOrder 0, all opaque).
        let draws: Vec<(_, [f32; 3])> = list.caps.iter().map(|c| (c.world, [1.0; 3])).chain(list.items.iter().map(|i| (i.world, i.color))).take(SLOTS as usize).collect();
        let mut slots = vec![0f32; draws.len() * (SLOT as usize / 4)];
        for (n, (world, color)) in draws.iter().enumerate() {
            let at = n * SLOT as usize / 4;
            slots[at..at + 16].copy_from_slice(&world.to_cols_array());
            slots[at + 16..at + 19].copy_from_slice(color);
        }
        self.queue.write_buffer(&self.draws, 0, bytes(&slots));
        for (group, buffer) in list.caps.iter().zip(&self.instances) {
            let data: Vec<f32> = group.instances.iter().take(64).flat_map(|i| i.offset.into_iter().chain(i.color)).collect();
            self.queue.write_buffer(buffer, 0, bytes(&data));
        }

        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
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
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Store } })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.outline_pipeline);
            pass.set_bind_group(0, &self.targets.outline_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
        true
    }
}
