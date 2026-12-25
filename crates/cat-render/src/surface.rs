//! A window's layer as a render target: transparent (premultiplied alpha), sRGB-tagged like WebKit's canvas.
use crate::{Gpu, Renderer3d, FORMAT};
use cat_scene3d::DrawList;
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use wgpu::*;

pub struct WindowSurface {
    surface: Surface<'static>,
    config: SurfaceConfiguration,
}

impl WindowSurface {
    /// A surface on a native view (an NSView on macOS), `width` x `height` device pixels.
    ///
    /// # Safety
    /// The view behind `window` must outlive the surface.
    pub unsafe fn new(gpu: &Gpu, window: RawWindowHandle, display: RawDisplayHandle, width: u32, height: u32) -> Result<WindowSurface, String> {
        let surface = unsafe { gpu.instance.create_surface_unsafe(SurfaceTargetUnsafe::RawHandle { raw_display_handle: Some(display), raw_window_handle: window }) }
            .map_err(|e| e.to_string())?;
        if !gpu.adapter.is_surface_supported(&surface) {
            return Err("the adapter cannot present to this view".into());
        }
        let caps = surface.get_capabilities(&gpu.adapter);
        let color_space = if caps.color_spaces(FORMAT).contains(SurfaceColorSpaces::SRGB) { SurfaceColorSpace::Srgb } else { SurfaceColorSpace::Auto };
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
        surface.configure(&gpu.device, &config);
        Ok(WindowSurface { surface, config })
    }

    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    pub fn resize(&mut self, gpu: &Gpu, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if (width, height) != (self.config.width, self.config.height) {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&gpu.device, &self.config);
        }
    }

    /// Draws one frame (`scene` false: over the scene kept from the last, `Renderer3d::draw`) and presents it; false
    /// when the layer had no drawable to give (skipped, try next frame).
    pub fn render(&mut self, gpu: &Gpu, renderer: &mut Renderer3d, list: &DrawList, pixel_ratio: f32, scene: bool) -> bool {
        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(f) | CurrentSurfaceTexture::Suboptimal(f) => f,
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                self.surface.configure(&gpu.device, &self.config);
                renderer.skip(gpu);
                return false;
            }
            _ => {
                renderer.skip(gpu);
                return false;
            }
        };
        let view = frame.texture.create_view(&Default::default());
        renderer.draw(gpu, &view, list, pixel_ratio, scene);
        gpu.queue.present(frame);
        true
    }
}
