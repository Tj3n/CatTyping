//! The device: one instance, adapter and queue for every surface and offscreen target.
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
        Ok(Gpu { instance, adapter, device, queue })
    }
}
