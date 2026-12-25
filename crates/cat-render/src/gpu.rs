//! The device: one instance, adapter and queue for every surface and offscreen target.
use std::sync::Arc;
use wgpu::*;

pub struct Gpu {
    pub(crate) instance: Instance,
    pub(crate) adapter: Adapter,
    pub(crate) device: Device,
    pub(crate) queue: Queue,
}

impl Gpu {
    /// The default adapter of the compiled backends (Metal on macOS, DX12 on Windows), else the software one (WARP
    /// on a Windows VM or CI runner). Err when there is none.
    pub fn new() -> Result<Gpu, String> {
        let mut desc = InstanceDescriptor { backends: Backends::PRIMARY, ..InstanceDescriptor::new_without_display_handle() };
        // DX12: a swapchain on a DirectComposition visual of the window, behind its child windows (the webview), the
        // only kind that keeps transparency.
        desc.backend_options.dx12.presentation_system = Dx12SwapchainKind::DxgiFromVisual;
        let instance = Instance::new(desc);
        let adapter = match pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())) {
            Ok(a) => a,
            Err(_) => pollster::block_on(instance.request_adapter(&RequestAdapterOptions { force_fallback_adapter: true, ..Default::default() }))
                .map_err(|e| e.to_string())?,
        };
        let info = adapter.get_info();
        eprintln!("native3d: {:?} {} ({:?})", info.backend, info.name, info.device_type);
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor { label: Some("cat"), ..Default::default() })).map_err(|e| e.to_string())?;
        // wgpu's default handler panics, and the release build aborts on panic: log instead (the frame is lost).
        device.on_uncaptured_error(Arc::new(|e| eprintln!("native3d: wgpu: {e}")));
        // shortcut: no device-lost recovery; a GPU reset (Windows TDR, a driver update) leaves the cat still until the
        // app restarts. Rebuild Gpu, surface and renderer from set_device_lost_callback if that gets reported.
        Ok(Gpu { instance, adapter, device, queue })
    }
}
