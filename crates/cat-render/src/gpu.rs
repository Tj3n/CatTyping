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
    /// The default adapter of the compiled backends (Metal on macOS). Err when there is none.
    pub fn new() -> Result<Gpu, String> {
        let instance = Instance::new(InstanceDescriptor { backends: Backends::PRIMARY, ..InstanceDescriptor::new_without_display_handle() });
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor { label: Some("cat"), ..Default::default() })).map_err(|e| e.to_string())?;
        // wgpu's default handler panics, and the release build aborts on panic: log instead (the frame is lost).
        device.on_uncaptured_error(Arc::new(|e| eprintln!("native3d: wgpu: {e}")));
        Ok(Gpu { instance, adapter, device, queue })
    }
}
