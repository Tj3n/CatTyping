//! Input the core takes: the hook's and the cursor poll's events (docs/wgpu-port.md §4 `CoreEvent`; P1 carries
//! what the 3D model consumes, the rest arrives with the behaviour core).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CoreEvent {
    /// A Windows virtual key, as the hook reports it on both platforms.
    Key { vk: u32, down: bool, repeat: bool },
    Button { button: Button, down: bool },
    /// Screen pixels.
    MouseMove { x: f64, y: f64 },
    Wheel { dy: i16 },
    /// The pointer relative to the pet window (0..1 inside), and whether it is over the cat.
    Cursor { rel_x: f64, rel_y: f64, over_cat: bool },
}
