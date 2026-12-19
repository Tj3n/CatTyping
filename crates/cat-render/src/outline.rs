//! The outline pass: copies the resolved scene onto the target and adds the rim (the model's outline shader).
use crate::FORMAT;
use wgpu::*;

pub(crate) struct Outline {
    pipeline: RenderPipeline,
    layout: BindGroupLayout,
    sampler: Sampler,
}

impl Outline {
    pub fn new(device: &Device) -> Outline {
        let shader = device.create_shader_module(ShaderModuleDescriptor { label: Some("outline"), source: ShaderSource::Wgsl(include_str!("outline.wgsl").into()) });
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("outline"),
            entries: &[
                BindGroupLayoutEntry { binding: 0, visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT, ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
                BindGroupLayoutEntry { binding: 1, visibility: ShaderStages::FRAGMENT, ty: BindingType::Texture { sample_type: TextureSampleType::Float { filterable: true }, view_dimension: TextureViewDimension::D2, multisampled: false }, count: None },
                BindGroupLayoutEntry { binding: 2, visibility: ShaderStages::FRAGMENT, ty: BindingType::Sampler(SamplerBindingType::Filtering), count: None },
            ],
        });
        let full_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: Some("outline"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let color_target = [Some(ColorTargetState { format: FORMAT, blend: None, write_mask: ColorWrites::ALL })];
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("outline"),
            layout: Some(&full_layout),
            vertex: VertexState { module: &shader, entry_point: Some("vs_full"), compilation_options: Default::default(), buffers: &[] },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState { module: &shader, entry_point: Some("fs_outline"), compilation_options: Default::default(), targets: &color_target }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&SamplerDescriptor { label: Some("outline"), mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
        Outline { pipeline, layout, sampler }
    }

    /// The pass's inputs: the globals (outline radius, rim colour) and the resolved scene.
    pub fn bind_group(&self, device: &Device, globals: &Buffer, scene: &TextureView) -> BindGroup {
        device.create_bind_group(&BindGroupDescriptor {
            label: Some("outline"),
            layout: &self.layout,
            entries: &[
                BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(scene) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.sampler) },
            ],
        })
    }

    /// Begins the pass on `target` and draws the outlined scene: the caller may draw over it before the pass ends.
    pub fn encode<'e>(&self, encoder: &'e mut CommandEncoder, target: &TextureView, group: &BindGroup) -> RenderPass<'e> {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("outline"),
            color_attachments: &[Some(RenderPassColorAttachment { view: target, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Store } })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
        pass
    }
}
