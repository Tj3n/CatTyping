//! The 3D cat as CPU data: the K53 spike's port of src/cat3d/catModel3d.js (three r124 conventions), animated from
//! input, drawn through a `DrawList`, picked by ray casts. No GPU, UI or OS code (`scripts/check-deps.sh`).
pub mod draw_list;
pub mod geom;
pub mod math;
pub mod name_tag;
pub mod paint;
pub mod pick;
pub mod present_gate;

mod model;

pub use draw_list::{Blend, CanvasTexture, CapGroup, CapInstance, ChipDraw, DrawItem, DrawList, SceneDump, ZzzDraw};
pub use geom::MeshData;
pub use model::{base_coat, hex, look_in_effect, styled_coat, Anchors, BoardTone, Cat3d, KeyboardLayout, PadClick, PadFrame, PadPoint, CAMERA_EYE, CAMERA_TARGET, HAT_COLORS, HAT_IDS};
pub use pick::{AlphaMask, PickScene, Side};
pub use present_gate::{Change, PresentGate};
