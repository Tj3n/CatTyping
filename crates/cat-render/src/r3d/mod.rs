//! The 3D pass: meshes (colour, vertex colours, canvas textures, three's blending and depth flags) and instanced
//! key caps, 4x MSAA into a scene texture, then the outline pass onto the target, as the model does with
//! sceneTarget + outlineScene.
mod chips;
mod fx;
mod marks;
#[cfg(all(test, feature = "gpu-tests"))]
mod coat_switch;
pub(crate) mod textures;
pub(crate) mod zzz;

use crate::outline::Outline;
use crate::{bytes, Gpu, FORMAT};
use cat_scene3d::{Blend, CanvasTexture, DrawItem, DrawList, MeshData, Side};
use std::sync::Arc;
use textures::GpuTexture;
use wgpu::*;

const DEPTH: TextureFormat = TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;
const SLOT: u64 = 256;
const SLOTS: u64 = 512;
/// Keys per cap group (one key size): the 108 board has 84 one-unit keys.
const CAP_INSTANCES: usize = 128;
const LAYERS: usize = 4;

struct GpuMesh {
    vertices: Buffer,
    /// None: the shared plain buffers (uv 0, colour white), so most draws keep slots 1 and 2 bound.
    uvs: Option<Buffer>,
    colors: Option<Buffer>,
    indices: Buffer,
    count: u32,
}

/// What a mesh pipeline varies on: side, polygonOffset layer, blending, depthTest, depthWrite.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    side: usize,
    layer: usize,
    blend: u8,
    depth_test: bool,
    depth_write: bool,
    /// No map and no vertex colours: positions only and a flat colour, as most of the cat draws.
    plain: bool,
}

struct Targets {
    msaa: TextureView,
    depth: TextureView,
    scene: TextureView,
    outline_group: BindGroup,
    size: (u32, u32),
    /// `scene` holds the last frame's scene.
    drawn: bool,
}

pub struct Renderer3d {
    shader: ShaderModule,
    mesh_layout: PipelineLayout,
    plain_layout: PipelineLayout,
    /// Made on first use.
    /// A handful (side x layer x blend x depth flags in use): a linear search beats hashing.
    pipelines: Vec<(Key, RenderPipeline)>,
    cap_pipeline: RenderPipeline,
    texture_layout: BindGroupLayout,
    sampler: Sampler,
    /// The same for a texture that repeats.
    tiles: Sampler,
    white: BindGroup,
    /// By CanvasTexture index; made when a draw first uses one.
    textures: Vec<Option<GpuTexture>>,
    plain_uvs: Buffer,
    plain_colors: Buffer,
    /// The vertex count the plain buffers cover.
    plain_len: usize,
    fonts: cat_text::Fonts,
    outline: Outline,
    chips: chips::Chips,
    fx: fx::Fx,
    globals: Buffer,
    globals_group: BindGroup,
    draws: Buffer,
    draw_group: BindGroup,
    meshes: Vec<GpuMesh>,
    instances: Vec<Buffer>,
    targets: Targets,
    /// The frame's writes (vertices, globals, draw slots, instances) go through reused staging chunks into the
    /// frame's own encoder: `queue.write_buffer` makes and frees a Metal buffer per call and adds a command buffer.
    belt: util::StagingBelt,
    /// The frame's encoder, opened by its first write.
    frame: Option<CommandEncoder>,
    /// Frames submitted, drawn or skipped.
    submits: u64,
    /// What the globals and each cap group's instance buffer hold: unchanged data is not copied again (a copy costs
    /// wgpu-core and Metal a blit each frame; the caps change only when a key moves or lights).
    sent_globals: Vec<f32>,
    sent_instances: Vec<Vec<f32>>,
    /// The draws, recorded once and replayed while the sequence (pipelines, meshes, textures, instance counts) and
    /// the buffers stay the same: wgpu-core checks a recorded bundle once, not every command every frame.
    bundle: Option<(Vec<u64>, RenderBundle)>,
    /// Bumped when a buffer or texture group a bundle may hold is replaced.
    generation: u64,
}

/// The staging belt's chunk size; bigger writes get a chunk of their own.
const BELT_CHUNK: u64 = 256 << 10;

fn side_index(side: Side) -> usize {
    match side {
        Side::Front => 0,
        Side::Back => 1,
        Side::Double => 2,
    }
}

/// Copies `data` into `target` (from offset 0) at the start of the frame's encoder.
fn stage(belt: &mut util::StagingBelt, frame: &mut Option<CommandEncoder>, device: &Device, target: &Buffer, data: &[u8]) {
    let Some(size) = BufferSize::new(data.len() as u64) else { return };
    let encoder = frame.get_or_insert_with(|| device.create_command_encoder(&CommandEncoderDescriptor { label: Some("r3d frame") }));
    belt.write_buffer(encoder, target, 0, size).copy_from_slice(data);
}

/// A vertex buffer holding `data`.
fn vertex_buffer(device: &Device, queue: &Queue, data: &[u8]) -> Buffer {
    let b = device.create_buffer(&BufferDescriptor { label: None, size: data.len().max(4) as u64, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false });
    queue.write_buffer(&b, 0, data);
    b
}

/// A mesh's buffers, uploaded.
fn gpu_mesh(device: &Device, queue: &Queue, m: &MeshData) -> GpuMesh {
    let n = m.positions.len();
    let buffer = |size: usize, usage| device.create_buffer(&BufferDescriptor { label: None, size: size.max(4) as u64, usage: usage | BufferUsages::COPY_DST, mapped_at_creation: false });
    let vertices = buffer(n * 12, BufferUsages::VERTEX);
    let indices = buffer(m.indices.len() * 4, BufferUsages::INDEX);
    queue.write_buffer(&vertices, 0, bytes(&m.positions));
    queue.write_buffer(&indices, 0, bytes(&m.indices));
    let uvs = (m.uvs.len() == n).then(|| vertex_buffer(device, queue, bytes(&m.uvs)));
    let colors = (m.colors.len() == n).then(|| vertex_buffer(device, queue, bytes(&m.colors)));
    GpuMesh { vertices, uvs, colors, indices, count: m.indices.len() as u32 }
}

/// One cap group's instances: offset and colour, 24 bytes each.
fn instance_buffer(device: &Device) -> Buffer {
    device.create_buffer(&BufferDescriptor { label: None, size: 24 * CAP_INSTANCES as u64, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false })
}

fn key_of(item: &DrawItem, has_map: bool) -> Key {
    Key {
        side: side_index(item.side),
        layer: (item.layer as usize).min(LAYERS - 1),
        blend: match item.blend {
            Blend::Opaque => 0,
            Blend::Normal => 1,
            Blend::Premultiplied => 2,
        },
        depth_test: item.depth_test,
        depth_write: item.depth_write,
        plain: !has_map && !item.vertex_colors,
    }
}

/// Size of one draw's uniforms: world, colour + opacity, flags.
const DRAW_BYTES: u64 = 96;

fn pipeline(device: &Device, shader: &ShaderModule, layout: &PipelineLayout, key: Key, cap: bool) -> RenderPipeline {
    let mesh_buffers = [
        Some(VertexBufferLayout { array_stride: 12, step_mode: VertexStepMode::Vertex, attributes: &vertex_attr_array![0 => Float32x3] }),
        Some(VertexBufferLayout { array_stride: 8, step_mode: VertexStepMode::Vertex, attributes: &vertex_attr_array![1 => Float32x2] }),
        Some(VertexBufferLayout { array_stride: 12, step_mode: VertexStepMode::Vertex, attributes: &vertex_attr_array![2 => Float32x3] }),
    ];
    let cap_buffers = [
        mesh_buffers[0].clone(),
        Some(VertexBufferLayout { array_stride: 24, step_mode: VertexStepMode::Instance, attributes: &vertex_attr_array![1 => Float32x3, 2 => Float32x3] }),
    ];
    let over = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add };
    let blend = match key.blend {
        // three's NormalBlending without premultipliedAlpha: blendFuncSeparate(SRC_ALPHA, ONE_MINUS_SRC_ALPHA, ONE, ONE_MINUS_SRC_ALPHA).
        1 => Some(BlendState { color: BlendComponent { src_factor: BlendFactor::SrcAlpha, ..over }, alpha: over }),
        // CustomBlending One, OneMinusSrcAlpha (both channels).
        2 => Some(BlendState { color: over, alpha: over }),
        _ => None,
    };
    let (vs, fs, buffers): (_, _, &[Option<VertexBufferLayout>]) = match (cap, key.plain) {
        (true, _) => ("vs_cap", "fs_cap", &cap_buffers),
        (false, true) => ("vs_plain", "fs_plain", &mesh_buffers[..1]),
        (false, false) => ("vs_mesh", "fs_mesh", &mesh_buffers),
    };
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: Some(layout),
        vertex: VertexState { module: shader, entry_point: Some(vs), compilation_options: Default::default(), buffers },
        primitive: PrimitiveState {
            front_face: FrontFace::Ccw,
            cull_mode: match key.side {
                0 => Some(Face::Back),
                1 => Some(Face::Front),
                _ => None,
            },
            ..Default::default()
        },
        // polygonOffset(-4L, -4L): with Depth32Float near z = 1 one unit is 2^-24, as with GL's 24-bit depth.
        depth_stencil: Some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(key.depth_write),
            depth_compare: Some(if key.depth_test { CompareFunction::LessEqual } else { CompareFunction::Always }),
            stencil: Default::default(),
            bias: DepthBiasState { constant: -4 * key.layer as i32, slope_scale: -4.0 * key.layer as f32, clamp: 0.0 },
        }),
        multisample: MultisampleState { count: SAMPLES, ..Default::default() },
        fragment: Some(FragmentState { module: shader, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(ColorTargetState { format: FORMAT, blend, write_mask: ColorWrites::ALL })] }),
        multiview_mask: None,
        cache: None,
    })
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
        let texture_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture { sample_type: TextureSampleType::Float { filterable: true }, view_dimension: TextureViewDimension::D2, multisampled: false },
                    count: None,
                },
                BindGroupLayoutEntry { binding: 1, visibility: ShaderStages::FRAGMENT, ty: BindingType::Sampler(SamplerBindingType::Filtering), count: None },
            ],
        });
        let mesh_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&globals_layout), Some(&draw_layout), Some(&texture_layout)],
            immediate_size: 0,
        });
        // Plain draws and the caps bind no texture: a layout without group 2 spares wgpu its checks on every draw.
        let plain_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&globals_layout), Some(&draw_layout)],
            immediate_size: 0,
        });
        let cap_key = Key { side: 0, layer: 0, blend: 0, depth_test: true, depth_write: true, plain: true };
        let cap_pipeline = pipeline(device, &shader, &plain_layout, cap_key, true);
        // three's texture defaults: linear, LinearMipmapLinear, clamp to edge.
        // Anisotropic since K77: the arm squeezes its texture sideways, and a mip picked for that blurs the marking lengthwise.
        let [sampler, tiles] = [AddressMode::ClampToEdge, AddressMode::Repeat].map(|edge| device.create_sampler(&SamplerDescriptor {
            address_mode_u: edge,
            address_mode_v: edge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        }));
        let white = textures::white(gpu, &texture_layout, &sampler);
        let outline = Outline::new(device);
        let chips = chips::Chips::new(device, &texture_layout);
        let fx = fx::Fx::new(device);

        let globals = device.create_buffer(&BufferDescriptor { label: None, size: 96, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let draws = device.create_buffer(&BufferDescriptor { label: None, size: SLOT * SLOTS, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let draw_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &draw_layout,
            entries: &[BindGroupEntry { binding: 0, resource: BindingResource::Buffer(BufferBinding { buffer: &draws, offset: 0, size: BufferSize::new(DRAW_BYTES) }) }],
        });
        let globals_group = device.create_bind_group(&BindGroupDescriptor { label: None, layout: &globals_layout, entries: &[BindGroupEntry { binding: 0, resource: globals.as_entire_binding() }] });
        // A mesh without uvs or colours samples texel (0, 0) of the white texture and multiplies by white.
        let most = meshes.iter().map(|m| m.positions.len()).max().unwrap_or(1);
        let plain_uvs = vertex_buffer(device, queue, bytes(&vec![[0f32; 2]; most]));
        let plain_colors = vertex_buffer(device, queue, bytes(&vec![[1f32; 3]; most]));
        let meshes = meshes.iter().map(|m| gpu_mesh(device, queue, m)).collect();
        let instances = (0..caps).map(|_| instance_buffer(device)).collect();
        let targets = Self::targets(device, &outline, &globals, width, height);
        Renderer3d {
            shader,
            mesh_layout,
            plain_layout,
            pipelines: Vec::new(),
            cap_pipeline,
            texture_layout,
            sampler,
            tiles,
            white,
            textures: Vec::new(),
            plain_uvs,
            plain_colors,
            plain_len: most,
            fonts: cat_text::Fonts::new(),
            outline,
            chips,
            fx,
            globals,
            globals_group,
            draws,
            draw_group,
            meshes,
            instances,
            targets,
            // A frame writes some tens of KiB: one chunk per frame in flight.
            belt: util::StagingBelt::new(device.clone(), BELT_CHUNK),
            frame: None,
            submits: 0,
            sent_globals: Vec::new(),
            sent_instances: Vec::new(),
            bundle: None,
            generation: 0,
        }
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
        // Cleared and discarded within the pass: memoryless on Apple GPUs (tile memory only, ~6 MB less at 1x).
        let transient = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TRANSIENT_ATTACHMENT;
        let msaa = texture(SAMPLES, FORMAT, transient);
        let depth = texture(SAMPLES, DEPTH, transient);
        let scene = texture(1, FORMAT, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING);
        let outline_group = outline.bind_group(device, globals, &scene);
        Targets { msaa, depth, scene, outline_group, size: (width, height), drawn: false }
    }

    /// The size of the target `draw` will be given, in device pixels.
    pub fn resize(&mut self, gpu: &Gpu, width: u32, height: u32) {
        if (width.max(1), height.max(1)) != self.targets.size {
            self.targets = Self::targets(&gpu.device, &self.outline, &self.globals, width, height);
        }
    }

    /// Meshes and cap groups the model made after `new` (a keyboard layout built on first use).
    pub fn add_meshes(&mut self, gpu: &Gpu, meshes: &[Arc<MeshData>], caps: usize) {
        let (device, queue) = (&gpu.device, &gpu.queue);
        self.generation += 1;
        let added = meshes.get(self.meshes.len()..).unwrap_or_default();
        // The plain uv and colour buffers cover every mesh's vertex count.
        if added.iter().any(|m| m.positions.len() > self.plain_len) {
            self.plain_len = meshes.iter().map(|m| m.positions.len()).max().unwrap_or(1);
            self.plain_uvs = vertex_buffer(device, queue, bytes(&vec![[0f32; 2]; self.plain_len]));
            self.plain_colors = vertex_buffer(device, queue, bytes(&vec![[1f32; 3]; self.plain_len]));
        }
        for m in added {
            self.meshes.push(gpu_mesh(device, queue, m));
        }
        while self.instances.len() < caps {
            self.instances.push(instance_buffer(device));
        }
    }

    /// New vertices for one mesh (same vertex count as at start).
    pub fn upload(&mut self, gpu: &Gpu, mesh: usize, data: &MeshData) {
        stage(&mut self.belt, &mut self.frame, &gpu.device, &self.meshes[mesh].vertices, bytes(&data.positions));
    }

    /// New vertex colours and uvs for one mesh (`Cat3d::take_restyled`: a coat switch, the spiral turning).
    pub fn restyle(&mut self, gpu: &Gpu, mesh: usize, data: &MeshData) {
        let m = &mut self.meshes[mesh];
        let n = data.positions.len();
        for (slot, new) in [(&mut m.colors, (data.colors.len() == n).then(|| bytes(&data.colors))), (&mut m.uvs, (data.uvs.len() == n).then(|| bytes(&data.uvs)))] {
            match (slot.as_ref(), new) {
                (Some(b), Some(new)) => stage(&mut self.belt, &mut self.frame, &gpu.device, b, new),
                (None, Some(new)) => {
                    *slot = Some(vertex_buffer(&gpu.device, &gpu.queue, new));
                    self.generation += 1;
                }
                (Some(_), None) => {
                    *slot = None;
                    self.generation += 1;
                }
                (None, None) => {}
            }
        }
    }

    /// Brings the textures the list draws up to date with the model's (rasterised again when their version changed).
    pub fn sync_textures(&mut self, gpu: &Gpu, list: &DrawList, textures: &[CanvasTexture]) {
        if self.textures.len() < textures.len() {
            self.textures.resize_with(textures.len(), || None);
        }
        for i in list.items.iter().filter_map(|i| i.texture) {
            if let Some(t) = textures.get(i as usize) {
                let sampler = if t.repeat { &self.tiles } else { &self.sampler };
                if textures::sync(gpu, &mut self.textures[i as usize], t, &self.texture_layout, sampler, &self.fonts) {
                    self.generation += 1;
                }
            }
        }
        // A hat or scarf taken off lets its picture go: its texture (5.6 MB with the mips) goes too. Not one in the
        // list, which would be made again every frame.
        for (i, (slot, t)) in self.textures.iter_mut().zip(textures).enumerate() {
            if slot.is_some() && t.image.is_none() && t.ops.is_empty() && !list.items.iter().any(|d| d.texture == Some(i as u16)) {
                *slot = None;
                self.generation += 1;
            }
        }
    }

    /// Draws one frame into `target` (a view of the size given to `new` / `resize`) and submits it. `pixel_ratio`:
    /// device pixels per CSS pixel; the outline caps it at 2, as the JS model capped three's pixel ratio. `scene`
    /// false: only the chips, the Zzz or the marks changed since the frame drawn last, and they go over its scene, kept at this
    /// size (K102): no scene pass, nothing staged for it.
    pub fn draw(&mut self, gpu: &Gpu, target: &TextureView, list: &DrawList, pixel_ratio: f32, scene: bool) {
        let scene = scene || !self.targets.drawn;
        if scene {
            self.prepare_scene(gpu, list, pixel_ratio);
            self.fx.prepare(gpu, &mut self.belt, &mut self.frame, list, self.targets.size, pixel_ratio);
        }
        self.chips.prepare(gpu, &mut self.belt, &mut self.frame, list, (self.targets.size.0, self.targets.size.1, pixel_ratio), &self.fonts);
        let mut encoder = self.frame.take().unwrap_or_else(|| gpu.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("r3d frame") }));
        if scene {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment { view: &self.targets.msaa, depth_slice: None, resolve_target: Some(&self.targets.scene), ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Discard } })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment { view: &self.targets.depth, depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Discard }), stencil_ops: None }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some((_, bundle)) = &self.bundle {
                pass.execute_bundles([bundle]);
            }
            self.fx.draw_toon(&mut pass);
        }
        let mut pass = self.outline.encode(&mut encoder, target, &self.targets.outline_group);
        self.fx.draw_glow(&mut pass);
        self.chips.draw(&mut pass);
        drop(pass);
        self.submit(gpu, encoder);
        self.targets.drawn = true;
    }

    /// The frame's uniforms, draw slots and cap instances staged; the scene's draws recorded again when they changed.
    fn prepare_scene(&mut self, gpu: &Gpu, list: &DrawList, pixel_ratio: f32) {
        let (width, height) = self.targets.size;
        let radius = list.outline_px * pixel_ratio.min(2.0);
        let mut globals: Vec<f32> = list.view_proj.to_cols_array().to_vec();
        globals.extend([radius / width as f32, radius / height as f32, 1.0, 0.0]);
        globals.extend([list.rim[0], list.rim[1], list.rim[2], 1.0]);
        if globals != self.sent_globals {
            stage(&mut self.belt, &mut self.frame, &gpu.device, &self.globals, bytes(&globals));
            self.sent_globals = globals;
        }
        // One 256-byte slot per draw: world matrix, colour + opacity, flags. Caps first (renderOrder 0, all opaque).
        let caps = list.caps.iter().map(|c| (c.world, [1.0; 4], [0.0; 4]));
        let has_map = |i: &DrawItem| i.texture.is_some_and(|t| self.textures.get(t as usize).is_some_and(Option::is_some));
        let items = list.items.iter().map(|i| {
            let has_map = has_map(i);
            (i.world, [i.color[0], i.color[1], i.color[2], i.opacity], [has_map as u8 as f32, i.vertex_colors as u8 as f32, 0.0, 0.0])
        });
        let draws: Vec<_> = caps.chain(items).take(SLOTS as usize).collect();
        let mut slots = vec![0f32; draws.len() * (SLOT as usize / 4)];
        for (n, (world, color, flags)) in draws.iter().enumerate() {
            let at = n * SLOT as usize / 4;
            slots[at..at + 16].copy_from_slice(&world.to_cols_array());
            slots[at + 16..at + 20].copy_from_slice(color);
            slots[at + 20..at + 24].copy_from_slice(flags);
        }
        // Each draw's pipeline index, made on first use.
        let mut last: Option<(Key, usize)> = None;
        let mut use_of = Vec::with_capacity(list.items.len());
        for item in &list.items {
            let key = key_of(item, has_map(item));
            let at = match last {
                Some((k, at)) if k == key => at,
                _ => match self.pipelines.iter().position(|(k, _)| *k == key) {
                    Some(at) => at,
                    None => {
                        self.pipelines.push((key, pipeline(&gpu.device, &self.shader, if key.plain { &self.plain_layout } else { &self.mesh_layout }, key, false)));
                        self.pipelines.len() - 1
                    }
                },
            };
            last = Some((key, at));
            use_of.push(at);
        }
        stage(&mut self.belt, &mut self.frame, &gpu.device, &self.draws, bytes(&slots));
        self.sent_instances.resize(self.instances.len(), Vec::new());
        for ((group, buffer), sent) in list.caps.iter().zip(&self.instances).zip(&mut self.sent_instances) {
            let data: Vec<f32> = group.instances.iter().take(CAP_INSTANCES).flat_map(|i| i.offset.into_iter().chain(i.color)).collect();
            if data != *sent {
                stage(&mut self.belt, &mut self.frame, &gpu.device, buffer, bytes(&data));
                *sent = data;
            }
        }

        // What the recorded draws depend on besides the uniforms and buffer contents.
        let mut sequence = Vec::with_capacity(2 + list.caps.len() * 2 + list.items.len() * 3);
        sequence.push(self.generation);
        sequence.push(draws.len() as u64);
        for group in &list.caps {
            sequence.extend([group.mesh as u64, group.instances.len().min(CAP_INSTANCES) as u64]);
        }
        for (item, &at) in list.items.iter().zip(&use_of) {
            let texture = item.texture.filter(|&t| self.textures.get(t as usize).is_some_and(Option::is_some));
            sequence.extend([at as u64, item.mesh as u64, texture.map_or(u64::MAX, u64::from)]);
        }
        if self.bundle.as_ref().is_none_or(|(k, _)| *k != sequence) {
            let mut pass = gpu.device.create_render_bundle_encoder(&RenderBundleEncoderDescriptor {
                label: Some("r3d draws"),
                color_formats: &[Some(FORMAT)],
                depth_stencil: Some(RenderBundleDepthStencil { format: DEPTH, depth_read_only: false, stencil_read_only: true }),
                sample_count: SAMPLES,
                multiview: None,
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
                pass.draw_indexed(0..mesh.count, 0, 0..group.instances.len().min(CAP_INSTANCES) as u32);
                slot += 1;
            }
            // State already bound is not set again: most draws share the pipeline, the white map and the plain
            // uv and colour buffers (None = the plain ones).
            let (mut key, mut map, mut uvs, mut colors) = (None, None, None, None);
            for (item, &at) in list.items.iter().zip(&use_of) {
                if slot as usize >= draws.len() {
                    break;
                }
                let mesh = &self.meshes[item.mesh];
                if key != Some(at) {
                    key = Some(at);
                    pass.set_pipeline(&self.pipelines[at].1);
                    if self.pipelines[at].0.plain {
                        // The textured state is set again after a plain pipeline (another layout).
                        (map, uvs, colors) = (None, None, None);
                    }
                }
                pass.set_bind_group(1, &self.draw_group, &[slot * SLOT as u32]);
                if self.pipelines[at].0.plain {
                    pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                    pass.set_index_buffer(mesh.indices.slice(..), IndexFormat::Uint32);
                    pass.draw_indexed(0..mesh.count, 0, 0..1);
                    slot += 1;
                    continue;
                }
                let texture = item.texture.filter(|&t| self.textures.get(t as usize).is_some_and(Option::is_some));
                if map != Some(texture) {
                    map = Some(texture);
                    pass.set_bind_group(2, texture.map_or(&self.white, |t| &self.textures[t as usize].as_ref().unwrap().group), &[]);
                }
                let own_uvs = mesh.uvs.as_ref().map(|_| item.mesh);
                if uvs != Some(own_uvs) {
                    uvs = Some(own_uvs);
                    pass.set_vertex_buffer(1, mesh.uvs.as_ref().unwrap_or(&self.plain_uvs).slice(..));
                }
                let own_colors = mesh.colors.as_ref().map(|_| item.mesh);
                if colors != Some(own_colors) {
                    colors = Some(own_colors);
                    pass.set_vertex_buffer(2, mesh.colors.as_ref().unwrap_or(&self.plain_colors).slice(..));
                }
                pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                pass.set_index_buffer(mesh.indices.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..mesh.count, 0, 0..1);
                slot += 1;
            }
            self.bundle = Some((sequence, pass.finish(&RenderBundleDescriptor { label: None })));
        }
    }

    /// A frame that is not drawn (no drawable: window occluded, display asleep): its staged writes are submitted
    /// anyway, so the belt gets its chunks back instead of filling new ones into an encoder that is never sent.
    pub fn skip(&mut self, gpu: &Gpu) {
        if let Some(encoder) = self.frame.take() {
            self.submit(gpu, encoder);
        }
    }

    fn submit(&mut self, gpu: &Gpu, encoder: CommandEncoder) {
        self.belt.finish_and_recall_on_submit(&encoder);
        gpu.queue.submit([encoder.finish()]);
        // A new belt every 600 submits (10 s at 60 fps) frees what a spike of big writes left in the old one;
        // `discard_free_chunks` only drops chunks while the belt keeps growing. In-flight chunks free themselves.
        self.submits += 1;
        if self.submits.is_multiple_of(600) {
            self.belt = util::StagingBelt::new(gpu.device.clone(), BELT_CHUNK);
        }
    }
}

#[cfg(all(test, feature = "gpu-tests"))]
mod tests {
    use super::*;
    use cat_scene3d::Cat3d;

    /// The belt's chunks (active + closed + free, from its Debug output). A small write first pulls in the chunks
    /// the GPU gave back; that frame is then submitted.
    fn chunks(r: &mut Renderer3d, gpu: &Gpu) -> usize {
        stage(&mut r.belt, &mut r.frame, &gpu.device, &r.globals, &[0u8; 4]);
        let d = format!("{:?}", r.belt);
        let n = ["active_chunks: ", "closed_chunks: ", "free_chunks: "]
            .iter()
            .map(|k| d.split(k).nth(1).and_then(|t| t.split(|c: char| !c.is_ascii_digit()).next()).unwrap().parse::<usize>().unwrap())
            .sum();
        r.skip(gpu);
        gpu.device.poll(PollType::wait_indefinitely()).unwrap();
        n
    }

    /// Frames with no drawable still upload the moved meshes; those writes must not pile up in an encoder that is
    /// never submitted, with new staging chunks every frame (13 GB of 256 KiB chunks after 4 h occluded).
    #[test]
    fn skipped_frames_do_not_pile_up_staging_chunks() {
        let cat = Cat3d::new(630.0, 660.0, 0.0);
        let gpu = Gpu::new().expect("a GPU adapter");
        let mut r = Renderer3d::new(&gpu, cat.meshes(), cat.draw_list().caps.len(), 64, 64).unwrap();
        for _ in 0..100 {
            for (i, mesh) in cat.meshes().iter().enumerate() {
                r.upload(&gpu, i, mesh);
            }
            r.skip(&gpu);
            gpu.device.poll(PollType::wait_indefinitely()).unwrap();
        }
        assert!(r.frame.is_none(), "the skipped frames' encoder was never submitted");
        let n = chunks(&mut r, &gpu);
        assert!(n <= 8, "{n} staging chunks after 100 skipped frames");
    }

    /// A burst of big writes (one 256 KiB chunk each) is freed by the belt swap, not kept for the app's life.
    #[test]
    fn chunks_of_a_burst_are_freed_by_the_belt_swap() {
        let cat = Cat3d::new(630.0, 660.0, 0.0);
        let gpu = Gpu::new().expect("a GPU adapter");
        let mut r = Renderer3d::new(&gpu, cat.meshes(), cat.draw_list().caps.len(), 64, 64).unwrap();
        let big = gpu.device.create_buffer(&BufferDescriptor { label: None, size: 200 << 10, usage: BufferUsages::COPY_DST, mapped_at_creation: false });
        for _ in 0..40 {
            stage(&mut r.belt, &mut r.frame, &gpu.device, &big, &[0u8; 200 << 10]);
        }
        r.skip(&gpu);
        gpu.device.poll(PollType::wait_indefinitely()).unwrap();
        let n = chunks(&mut r, &gpu);
        assert!(n >= 40, "{n} chunks after the burst");
        for _ in 0..600 {
            for (i, mesh) in cat.meshes().iter().enumerate() {
                r.upload(&gpu, i, mesh);
            }
            r.skip(&gpu);
            gpu.device.poll(PollType::wait_indefinitely()).unwrap();
        }
        let n = chunks(&mut r, &gpu);
        assert!(n <= 8, "{n} staging chunks 600 frames after the burst");
    }
}
