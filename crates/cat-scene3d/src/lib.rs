//! The 3D cat as CPU data: the K53 spike's port of src/cat3d/catModel3d.js (three r124 conventions), animated from
//! input, drawn through a `DrawList`, picked by ray casts. No GPU, UI or OS code (`scripts/check-deps.sh`).
pub mod draw_list;
pub mod geom;
pub mod math;
pub mod name_tag;
pub mod paint;
pub mod pick;

mod model;

pub use draw_list::{Blend, CanvasTexture, CapGroup, CapInstance, DrawItem, DrawList, SceneDump};
pub use geom::MeshData;
pub use model::{base_coat, hex, look_in_effect, styled_coat, AnchorChip, Anchors, BoardTone, Cat3d, KeyboardLayout, PadClick, PadFrame, PadPoint, CAMERA_EYE, CAMERA_TARGET, HAT_COLORS, HAT_IDS};
pub use pick::{AlphaMask, PickScene, Side};
