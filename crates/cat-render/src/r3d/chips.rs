//! K102: the key and mouse chips, the label tags over pressed keys, drawn over the finished frame as the DOM tags they
//! replace were laid over it (`.cat3d-chip`, pet.css before K102). Each tag is painted once per label, colours and
//! scale (cat-raster: the box, its border and shadow, the label), then copied texel for texel onto the target at whole
//! device pixels, so typing costs the webview nothing. The sleeping cat's Zzz (zzz.rs) and the marks (marks.rs: vein,
//! stars, hearts, peek paws) go through the same pass, under the chips.
use super::{marks, stage, zzz};
use crate::{bytes, Gpu, FORMAT};
use cat_canvas::{Canvas2d, Style};
use cat_scene3d::{DrawList, MarkKind};
use wgpu::*;

/// pet.css's `.cat3d-chip`, in CSS pixels.
const FONT: &str = "600 11px ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
const LINE: f64 = 11.0 * 1.3;
/// Border (1 px, 2 px at the bottom) plus padding (1px 7px 2px).
const INSET: (f64, f64, f64) = (8.0, 2.0, 4.0);
const RADIUS: f64 = 6.0;
const BG: &str = "#f4f6f8";
const FG: &str = "#14161a";
const EDGE: &str = "rgba(20, 22, 28, 0.35)";
const SHADOW: &str = "rgba(0, 0, 0, 0.28)";
const SHADOW_Y: f64 = 2.0;
const SHADOW_BLUR: f64 = 6.0;
/// Room around the box for its shadow.
const MARGIN: f64 = 10.0;
/// Chips drawn at once: keys held or fading, two mouse chips.
const MAX: usize = 32;
/// Then the Zzz's letters.
const LETTERS: usize = 3;
/// Marks drawn at once: the vein, an orbit and three stars, a few hearts, two paws.
const MARKS: usize = 16;
/// Painted marks kept while unused (paw colours, sizes).
const KEEP_MARKS: usize = 12;
/// Painted tags kept while unused: about every key a person types, so typing does not repaint them (a one-letter tag is
/// ~7 KB of texture at 1x).
const KEEP: usize = 64;
/// x, y (clip space), u, v, opacity.
const VERTEX: usize = 5;

/// A painted tag: the texture and where its box sits in it.
struct Tag {
    label: String,
    colors: Option<(String, String)>,
    scale: f32,
    group: BindGroup,
    /// Texture size, device pixels.
    size: (u32, u32),
    /// The box's size; it sits `margin` in from the texture's top left.
    boxed: (u32, u32),
    margin: u32,
    /// The frame that last drew it.
    last: u64,
}

/// A painted mark.
struct Mark {
    kind: MarkKind,
    size_px: f32,
    scale: f32,
    group: BindGroup,
    size: (u32, u32),
    last: u64,
}

/// The Zzz's letter, painted for one size and scale.
struct Letter {
    font_px: f32,
    scale: f32,
    group: BindGroup,
    size: (u32, u32),
    /// From one letter to the next, CSS pixels.
    step: f32,
}

pub(crate) struct Chips {
    pipeline: RenderPipeline,
    layout: BindGroupLayout,
    sampler: Sampler,
    /// The Zzz bobs and turns between pixels: sampled linearly.
    smooth: Sampler,
    vertices: Buffer,
    tags: Vec<Tag>,
    letter: Option<Letter>,
    marks: Vec<Mark>,
    /// This frame's marks: the painted mark each draws, first in `vertices`.
    mark_frame: Vec<usize>,
    /// This frame's Zzz letters (0 or 3), after the marks.
    letters: u32,
    /// This frame's chips: the tag each draws, in `vertices` order after the letters.
    frame: Vec<usize>,
    frames: u64,
}

/// `px` (premultiplied RGBA, `size` pixels) as a texture bound with `sampler`.
fn upload(gpu: &Gpu, layout: &BindGroupLayout, sampler: &Sampler, label: &str, px: &[u8], size: (u32, u32)) -> BindGroup {
    let texture = gpu.device.create_texture(&TextureDescriptor {
        label: Some(label),
        size: Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    gpu.queue.write_texture(
        TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
        px,
        TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size.0 * 4), rows_per_image: Some(size.1) },
        Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
    );
    let view = texture.create_view(&Default::default());
    gpu.device.create_bind_group(&BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&view) }, BindGroupEntry { binding: 1, resource: BindingResource::Sampler(sampler) }],
    })
}

/// A rounded rectangle with its top corners' radii and its bottom corners' (CSS's border radii, elliptical inside).
fn rounded(c: &mut cat_raster::Raster, (x, y, w, h): (f64, f64, f64, f64), top: (f64, f64), bottom: (f64, f64)) {
    use std::f64::consts::{FRAC_PI_2, PI};
    c.move_to(x + top.0, y);
    c.line_to(x + w - top.0, y);
    c.ellipse(x + w - top.0, y + top.1, top.0, top.1, 0.0, -FRAC_PI_2, 0.0, false);
    c.line_to(x + w, y + h - bottom.1);
    c.ellipse(x + w - bottom.0, y + h - bottom.1, bottom.0, bottom.1, 0.0, 0.0, FRAC_PI_2, false);
    c.line_to(x + bottom.0, y + h);
    c.ellipse(x + bottom.0, y + h - bottom.1, bottom.0, bottom.1, 0.0, FRAC_PI_2, PI, false);
    c.line_to(x, y + top.1);
    c.ellipse(x + top.0, y + top.1, top.0, top.1, 0.0, PI, 1.5 * PI, false);
    c.close_path();
}

/// The tag as pet.css drew it, at `scale`: premultiplied RGBA, its size, the box's size and its margin (device
/// pixels). The box is a whole number of device pixels and the baseline sits on a pixel row, so the label is sharp.
fn paint(label: &str, colors: Option<&(String, String)>, scale: f64, fonts: &cat_text::Fonts) -> (Vec<u8>, (u32, u32), (u32, u32), u32) {
    let text = fonts.line(FONT, label);
    let (bw, bh) = (((text.width + 2.0 * INSET.0) * scale).round(), ((LINE + INSET.1 + INSET.2) * scale).round());
    let m = (MARGIN * scale).ceil();
    let (w, h) = ((bw + 2.0 * m) as u32, (bh + 2.0 * m) as u32);
    let mut c = cat_raster::Raster::new(w as usize, h as usize, fonts);
    let (bg, fg) = colors.map_or((BG, FG), |(bg, fg)| (bg.as_str(), fg.as_str()));
    // The shadow, under the box (CSS keeps it outside; the box is opaque).
    c.set_shadow_color(SHADOW);
    c.set_shadow_blur(SHADOW_BLUR * scale);
    c.set_shadow_offset_y(SHADOW_Y * scale);
    c.set_fill_style(Style::color(bg));
    c.translate(m, m);
    c.scale(scale, scale);
    let outer = (0.0, 0.0, bw / scale, bh / scale);
    c.begin_path();
    rounded(&mut c, outer, (RADIUS, RADIUS), (RADIUS, RADIUS));
    c.fill();
    c.set_shadow_color("transparent");
    // The border over the background's edge: the box less its padding box, whose corners are the radius less the
    // border's width (1 px, 2 px at the bottom).
    c.set_fill_style(Style::color(EDGE));
    c.begin_path();
    rounded(&mut c, outer, (RADIUS, RADIUS), (RADIUS, RADIUS));
    rounded(&mut c, (1.0, 1.0, outer.2 - 2.0, outer.3 - 3.0), (RADIUS - 1.0, RADIUS - 1.0), (RADIUS - 1.0, RADIUS - 2.0));
    c.fill_with("evenodd");
    // The label: centred, its baseline where the line box puts it (half the leading above the ascent).
    let baseline = ((INSET.1 + (LINE - text.ascent - text.descent) / 2.0 + text.ascent) * scale).round() / scale;
    c.set_fill_style(Style::color(fg));
    c.set_font(FONT);
    c.fill_text(label, (outer.2 - text.width) / 2.0, baseline, None);
    (c.premultiplied().to_vec(), (w, h), (bw as u32, bh as u32), m as u32)
}

impl Chips {
    pub fn new(device: &Device, layout: &BindGroupLayout) -> Chips {
        let shader = device.create_shader_module(ShaderModuleDescriptor { label: Some("chips"), source: ShaderSource::Wgsl(include_str!("chips.wgsl").into()) });
        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: Some("chips"), bind_group_layouts: &[Some(layout)], immediate_size: 0 });
        let over = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add };
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("chips"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_chip"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout { array_stride: (VERTEX * 4) as u64, step_mode: VertexStepMode::Vertex, attributes: &vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32] })],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_chip"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format: FORMAT, blend: Some(BlendState { color: over, alpha: over }), write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        // Texel for texel: the quads sit on whole pixels.
        let sampler = device.create_sampler(&SamplerDescriptor { label: Some("chips"), ..Default::default() });
        let smooth = device.create_sampler(&SamplerDescriptor { label: Some("zzz"), mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
        let size = ((MARKS + LETTERS + MAX) * 6 * VERTEX * 4) as u64;
        let vertices = device.create_buffer(&BufferDescriptor { label: Some("chips"), size, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false });
        Chips { pipeline, layout: layout.clone(), sampler, smooth, vertices, tags: Vec::new(), letter: None, marks: Vec::new(), mark_frame: Vec::new(), letters: 0, frame: Vec::new(), frames: 0 }
    }

    /// The tag for a label and colours at `scale`, painted on first use.
    fn tag(&mut self, gpu: &Gpu, label: &str, colors: &Option<(String, String)>, scale: f32, fonts: &cat_text::Fonts) -> usize {
        if let Some(at) = self.tags.iter().position(|t| t.label == label && t.colors == *colors && t.scale == scale) {
            return at;
        }
        let (px, size, boxed, margin) = paint(label, colors.as_ref(), scale as f64, fonts);
        let group = upload(gpu, &self.layout, &self.sampler, "chip", &px, size);
        self.tags.push(Tag { label: label.into(), colors: colors.clone(), scale, group, size, boxed, margin, last: 0 });
        self.tags.len() - 1
    }

    /// The mark painted at its size and `scale`, painted on first use; marks unused longest go past KEEP_MARKS.
    fn mark(&mut self, gpu: &Gpu, kind: &MarkKind, size_px: f32, scale: f32, fonts: &cat_text::Fonts) -> usize {
        let at = match self.marks.iter().position(|m| m.kind == *kind && m.size_px == size_px && m.scale == scale) {
            Some(at) => at,
            None => {
                if self.marks.len() >= KEEP_MARKS {
                    if let Some(old) = (0..self.marks.len()).filter(|&i| self.marks[i].last != self.frames).min_by_key(|&i| self.marks[i].last) {
                        self.marks.swap_remove(old);
                        let moved = self.marks.len();
                        self.mark_frame.iter_mut().filter(|at| **at == moved).for_each(|at| *at = old);
                    }
                }
                let (px, size) = marks::paint(kind, size_px as f64, scale as f64, fonts);
                let group = upload(gpu, &self.layout, &self.smooth, "mark", &px, size);
                self.marks.push(Mark { kind: kind.clone(), size_px, scale, group, size, last: 0 });
                self.marks.len() - 1
            }
        };
        self.marks[at].last = self.frames;
        at
    }

    /// The Zzz's letter at `font_px` and `scale`, painted again when either changes: its size and step.
    fn letter(&mut self, gpu: &Gpu, font_px: f32, scale: f32, fonts: &cat_text::Fonts) -> ((u32, u32), f32) {
        if !self.letter.as_ref().is_some_and(|l| (l.font_px, l.scale) == (font_px, scale)) {
            let (px, size, step) = zzz::letter(font_px as f64, scale as f64, fonts);
            let group = upload(gpu, &self.layout, &self.smooth, "zzz", &px, size);
            self.letter = Some(Letter { font_px, scale, group, size, step: step as f32 });
        }
        self.letter.as_ref().map_or(((0, 0), 0.0), |l| (l.size, l.step))
    }

    /// Paints the marks and tags the list needs and stages their quads: the marks', the Zzz's, then the chips', each
    /// chip's box bottom centre on its point (as the list projects it) less its lift, snapped to whole pixels of the
    /// `target` (its width and height in device pixels, `scale` of them per CSS pixel).
    pub fn prepare(&mut self, gpu: &Gpu, belt: &mut util::StagingBelt, encoder: &mut Option<CommandEncoder>, list: &DrawList, (w, h, scale): (u32, u32, f32), fonts: &cat_text::Fonts) {
        self.frame.clear();
        self.frames += 1;
        let mut quads = Vec::new();
        self.mark_frame.clear();
        for m in list.marks.iter().filter(|m| m.opacity > 0.0).take(MARKS) {
            let at = self.mark(gpu, &m.kind, m.size_px, scale, fonts);
            marks::quad(m, list, self.marks[at].size, (w, h, scale), &mut quads);
            self.mark_frame.push(at);
        }
        let (w, h) = (w as f32, h as f32);
        self.letters = 0;
        if let Some(z) = &list.zzz {
            let (size, step) = self.letter(gpu, z.font_px, scale, fonts);
            zzz::quads(z, list, size, step, (w, h, scale), &mut quads);
            self.letters = LETTERS as u32;
        }
        for chip in list.chips.iter().filter(|c| c.opacity > 0.0).take(MAX) {
            let at = self.tag(gpu, &chip.label, &chip.colors, scale, fonts);
            let t = &mut self.tags[at];
            t.last = self.frames;
            let p = list.view_proj.project_point3(chip.at.into());
            let (cx, cy) = ((p.x + 1.0) / 2.0 * w, (1.0 - p.y) / 2.0 * h - chip.lift * scale);
            let x0 = (cx - t.boxed.0 as f32 / 2.0).round() - t.margin as f32;
            let y0 = cy.round() - t.boxed.1 as f32 - t.margin as f32;
            let (x1, y1) = (x0 + t.size.0 as f32, y0 + t.size.1 as f32);
            let clip = |x: f32, y: f32| [2.0 * x / w - 1.0, 1.0 - 2.0 * y / h];
            for (x, y, u, v) in [(x0, y0, 0.0, 0.0), (x1, y0, 1.0, 0.0), (x0, y1, 0.0, 1.0), (x0, y1, 0.0, 1.0), (x1, y0, 1.0, 0.0), (x1, y1, 1.0, 1.0)] {
                quads.extend(clip(x, y));
                quads.extend([u, v, chip.opacity]);
            }
            self.frame.push(at);
        }
        if !quads.is_empty() {
            stage(belt, encoder, &gpu.device, &self.vertices, bytes(&quads));
        }
        // Beyond a few painted tags, those of keys typed longest ago go.
        while self.tags.len() > KEEP {
            let Some(old) = (0..self.tags.len()).filter(|&i| self.tags[i].last != self.frames).min_by_key(|&i| self.tags[i].last) else { break };
            let moved = self.tags.len() - 1;
            self.tags.swap_remove(old);
            self.frame.iter_mut().filter(|at| **at == moved).for_each(|at| *at = old);
        }
    }

    /// Draws the staged Zzz and chips into the pass (the outline pass, after the scene).
    pub fn draw(&self, pass: &mut RenderPass) {
        if self.frame.is_empty() && self.letters == 0 && self.mark_frame.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        for (n, &at) in self.mark_frame.iter().enumerate() {
            pass.set_bind_group(0, &self.marks[at].group, &[]);
            pass.draw(n as u32 * 6..n as u32 * 6 + 6, 0..1);
        }
        let marks = self.mark_frame.len() as u32;
        if let Some(l) = self.letter.as_ref().filter(|_| self.letters > 0) {
            pass.set_bind_group(0, &l.group, &[]);
            pass.draw(marks * 6..(marks + self.letters) * 6, 0..1);
        }
        for (n, &at) in self.frame.iter().enumerate() {
            pass.set_bind_group(0, &self.tags[at].group, &[]);
            let first = (marks + self.letters + n as u32) * 6;
            pass.draw(first..first + 6, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// pet.css's tag at 1x: "F" is 6.6 px of SF Mono (6.05 of Consolas) plus 16, 20.3 px high, so a 22 or 23 x 20 box,
    /// opaque inside its rounded corners, see-through past its shadow, the label's ink on its middle rows.
    #[test]
    fn paints_the_tag_as_pet_css_did() {
        let fonts = cat_text::Fonts::new();
        let (px, (w, h), (bw, bh), m) = paint("F", None, 1.0, &fonts);
        assert!((22..=23).contains(&bw) && bh == 20 && m == 10 && (w, h) == (bw + 20, bh + 20), "{bw} x {bh} in {w} x {h}");
        let at = |x: u32, y: u32| &px[((y * w + x) * 4) as usize..][..4];
        assert_eq!(at(0, 0)[3], 0, "past the shadow");
        assert!(at(m, m)[3] < 200, "a rounded corner: {:?}", at(m, m));
        assert_eq!(at(m + 2, m + bh / 2), [244, 246, 248, 255], "the box");
        let ink = (m..m + bh).flat_map(|y| (m..m + bw).map(move |x| (x, y))).filter(|&(x, y)| at(x, y)[0] < 100).count();
        assert!(ink > 8, "{ink} ink pixels");
    }
}
