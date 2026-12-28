//! The window: privacy, pause, the toy mouse side, and the edge peek (K38): the stage turns about the head so only
//! the head looks in past the screen edge; cursor and clicks are turned back into the stage.
use super::{Act, CatCore, ModelCall, Opt, PeekEdge, PeekPose};

/// The model's head at rest projected onto the pet box (CAMERA_EYE, CAMERA_TARGET, CAMERA_FOV_TALL at 420 x 440).
pub const PEEK_HEAD: (f64, f64) = (0.5, 0.356);
/// The centre of the Rust peek hit-test ellipse.
const PEEK_HEAD_X: f64 = 0.16;
/// Radians, the 2D tilt.
const PEEK_TILT: f64 = 1.28;
/// The 2D hover pop-out, 14 of 420 px.
const PEEK_POP: f64 = 0.033;
/// Still dragged at the edge: 90 % of the way, as in 2D.
const PEEK_PREVIEW: f64 = 0.9;

impl CatCore {
    pub(super) fn set_privacy(&mut self, on: bool) {
        // main.ts syncs this on every settings change; only a real change may touch the model or our sets.
        if on == self.privacy {
            return;
        }
        self.privacy = on;
        // The model drops its held keys itself in setSecure; keep ours in step.
        self.keys.clear();
        self.tail_keys.clear();
        self.buttons.clear();
        self.restart_work();
        if on {
            self.stop_scenes();
        }
        self.emit(ModelCall::SetSecure(on));
        if !on {
            self.touch();
        }
    }

    pub(super) fn set_paused(&mut self, on: bool) {
        // Sent at startup and on every game/GPU-eco update; only a real change restarts the idle wait.
        let changed = on != self.paused;
        self.paused = on;
        self.emit(ModelCall::Pause(on));
        if !changed {
            return;
        }
        if on {
            self.stop_scenes();
        } else {
            self.touch();
        }
    }

    /// setNameTag: the collar is on while the config says so; the model gets the tag to paint and the strap.
    pub(super) fn set_name_tag(&mut self, tag: crate::looks::NameTagConfig) {
        self.collar = tag.collar_active();
        self.emit(ModelCall::SetOptions(vec![Opt::Collar(Box::new(crate::looks::Collar { on: self.collar, tag }))]));
    }

    /// K15: the toy mouse on the cat's left paw (the screen's right).
    pub(super) fn set_left_mouse(&mut self, left: bool) {
        if left == self.left_mouse {
            return;
        }
        self.left_mouse = left;
        self.emit(ModelCall::SetOptions(vec![Opt::LeftMouse(left)]));
    }

    pub(super) fn peeking(&self) -> bool {
        self.peek_edge != PeekEdge::None || self.peek_preview != PeekEdge::None
    }

    /// The docked edge (after a drag, or None when pulled off it); ends the preview.
    pub(super) fn set_peek_edge(&mut self, edge: PeekEdge) {
        let had_preview = self.peek_preview != PeekEdge::None;
        self.peek_preview = PeekEdge::None;
        if edge == self.peek_edge && !had_preview {
            return;
        }
        if edge != self.peek_edge && edge != PeekEdge::None {
            self.calm();
        }
        self.peek_edge = edge;
        self.update_peek();
    }

    /// The live preview while the cat is still dragged at an edge.
    pub(super) fn set_peek_preview(&mut self, edge: PeekEdge) {
        if edge == self.peek_preview {
            return;
        }
        self.peek_preview = edge;
        if edge != PeekEdge::None {
            self.emit(ModelCall::PlayAct(Act::Ear));
        }
        self.update_peek();
    }

    /// Enters, moves or leaves the peek pose; any change wakes the cat. The desk, mouse, tail and key chips go while
    /// peeking; the paws still press the hidden keys.
    fn update_peek(&mut self) {
        let on = self.peeking();
        if on {
            self.stop_scenes();
        }
        self.emit(ModelCall::SetOptions(vec![
            Opt::ShowKeyboard(!on),
            Opt::ShowMouse(!on),
            Opt::ShowTail(!on),
            Opt::KeyLabels(self.s.key_labels && !on),
        ]));
        self.wake();
    }

    /// The turn of the stage; None when not peeking.
    pub(super) fn peek_pose(&self) -> Option<PeekPose> {
        let preview = self.peek_preview != PeekEdge::None;
        let edge = if preview { self.peek_preview } else { self.peek_edge };
        if edge == PeekEdge::None {
            return None;
        }
        let k = if preview { PEEK_PREVIEW } else { 1.0 };
        let pop = if preview || (self.over_cat && !self.privacy) { PEEK_POP } else { 0.0 };
        let left = edge == PeekEdge::Left;
        let head_x = if left { PEEK_HEAD_X + pop } else { 1.0 - PEEK_HEAD_X - pop };
        let rot = (if left { PEEK_TILT } else { -PEEK_TILT }) * k;
        Some(PeekPose { edge, dx: (head_x - PEEK_HEAD.0) * k, dy: (0.5 - PEEK_HEAD.1) * k, rot })
    }

    /// A point on the pet box (fractions) to the same point of the turned stage; unchanged when not peeking.
    pub(super) fn unpeek(&self, rel_x: f64, rel_y: f64) -> (f64, f64) {
        match self.peek_pose() {
            Some(p) => p.unpeek(rel_x, rel_y, self.s.stage_w, self.s.stage_h),
            None => (rel_x, rel_y),
        }
    }
}

impl PeekPose {
    /// A point on the pet box (fractions) to the same point of the turned stage (w x h CSS px).
    pub fn unpeek(&self, rel_x: f64, rel_y: f64, w: f64, h: f64) -> (f64, f64) {
        let px = (rel_x - PEEK_HEAD.0 - self.dx) * w;
        let py = (rel_y - PEEK_HEAD.1 - self.dy) * h;
        let (s, c) = self.rot.sin_cos();
        (PEEK_HEAD.0 + (px * c + py * s) / w, PEEK_HEAD.1 + (py * c - px * s) / h)
    }
}
