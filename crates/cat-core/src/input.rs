//! Input the core takes: the hook's and the cursor poll's events, plus the app's commands and settings
//! (plus/docs/wgpu-port.md §4 `CoreEvent`). The 3D model (cat-scene3d) reads the first five; the rest drive
//! `behaviour::CatCore` only.
use crate::behaviour::{BehaviourSettings, IdleScene, PeekEdge, PetCommand};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
    /// Back, forward and the rest: activity only.
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CoreEvent {
    /// A Windows virtual key, as the hook reports it on both platforms.
    Key { vk: u32, down: bool, repeat: bool },
    Button { button: Button, down: bool },
    /// Screen pixels.
    MouseMove { x: f64, y: f64 },
    /// `glass` is the scroll direction of the glass paws (-1, 0, 1); `still` a scroll that does not move the page.
    Wheel { dy: i16, glass: i8, still: bool },
    /// The pointer relative to the pet window (0..1 inside), and whether it is over the cat.
    Cursor { rel_x: f64, rel_y: f64, over_cat: bool },
    /// The pointer on the pet's monitor, -1..1 from its middle (y down); sent before `Cursor`.
    ScreenCursor { x: f64, y: f64 },
    /// A click on the cat, relative to the pet window.
    CatTap { rel_x: f64, rel_y: f64 },
    /// A pet command: the menu, hotkeys, agents, remote pets.
    Pet(PetCommand),
    /// K131: the cat stops its work for an agent to move to the music for `ms`; 0 ends it.
    Groove { ms: f64 },
    /// K132: music started (or plays already), or stopped.
    Music(bool),
    /// A test build's button: this idle scene now, over any input.
    PlayScene(IdleScene),
    /// Typing in a password field while privacy is on: wakes the cat, nothing else.
    PrivacyTyping,
    /// Fingers on the trackpad while the cat's trackpad is on (cat3dEngine.onTrackpad with contacts).
    PadContact,
    Privacy(bool),
    /// Game mode / GPU eco: the model freezes.
    Pause(bool),
    /// The window is being dragged.
    Drag { on: bool },
    /// Drag velocity, as main.ts reports it.
    DragVelocity { vx: f64, vy: f64 },
    /// The edge the window docked on after a drag (`None` when pulled off it).
    PeekEdge(PeekEdge),
    /// The live preview while still dragged at an edge.
    PeekPreview(PeekEdge),
    /// The toy mouse on the cat's left paw.
    LeftMouse(bool),
    Settings(Box<BehaviourSettings>),
    /// setNameTag: the per-cat name tag and collar (a tap on an active collar calls the cat).
    NameTag(Box<crate::looks::NameTagConfig>),
}
