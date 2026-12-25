//! Pet commands: the menu, hotkeys, agents and remote pets (src/cat/petInteraction.ts) and the adapter's demos.
use super::mood::DIZZY_MS;
use super::{Act, CatCore, ModelCall, Mood, Sound, EMOTION_MS};
use crate::input::CoreEvent;
use serde_json::Value;

const BOOP_MS: f64 = 1650.0;
/// K114: the eye moods' length; drowsy takes two nods.
const EYES_MS: f64 = 4000.0;
const DROWSY_MS: f64 = 5200.0;
/// What a finished agent job plays with CatTyping+; None is happy.
const DONE_MOODS: [Option<Mood>; 5] = [None, Some(Mood::Sparkle), Some(Mood::Stars), Some(Mood::Idea), Some(Mood::Drowsy)];
const PET_MS: f64 = 1200.0;
const REMOTE_PET_MS: f64 = 1500.0;
/// K59: each meow's length, in cat-audio's `MEOWS` order, so the mouth closes as the sound ends (cat-audio's tests
/// check them against the clips).
pub const MEOW_MS: [f64; 5] = [1740.0, 1840.0, 730.0, 870.0, 750.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PetZone {
    Head,
    Chin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapZone {
    Nose,
    Tail,
    Head,
    Chin,
    Body,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PetCommand {
    Happy { ms: f64 },
    Cross,
    Boop,
    ChinScratch { ms: f64 },
    Dizzy { ms: f64 },
    Sleep,
    Curious,
    Wake,
    TailPat,
    /// K59: a reminder is due.
    Meow,
    /// K114: one of the moods that change the eyes alone, with CatTyping+.
    Eyes(Mood),
    /// An agent finished a job: happy, with CatTyping+ one of DONE_MOODS at random, never the same twice in a row.
    Done,
    /// `x`: where along the head, 0..1 (left of the middle pets from the left).
    RemotePet { zone: PetZone, x: f64 },
    RemoteTap { zone: TapZone },
    CallName,
}

/// JS truthiness of a JSON value.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

impl PetCommand {
    /// applyPetInteraction: a PetInteractionEvent (agents, hotkeys, the menu) as core events; unknown ones give none.
    /// A drag event gives the drag events it stands for.
    pub fn from_interaction(ev: &Value) -> Vec<CoreEvent> {
        let pet = |c: PetCommand| vec![CoreEvent::Pet(c)];
        match ev["kind"].as_str() {
            Some("emotion") => {
                let ms = ev["durationMs"].as_f64().unwrap_or(EMOTION_MS);
                let cmd = match ev["emotion"].as_str().unwrap_or("").to_lowercase().as_str() {
                    "happy" | "pet" => PetCommand::Happy { ms },
                    "angry" | "cross" => PetCommand::Cross,
                    "boop" | "sneeze" => PetCommand::Boop,
                    "chin" | "heart" | "hearts" => PetCommand::ChinScratch { ms },
                    "dizzy" => PetCommand::Dizzy { ms: DIZZY_MS },
                    "meow" => PetCommand::Meow,
                    "done" => PetCommand::Done,
                    "sparkle" => PetCommand::Eyes(Mood::Sparkle),
                    "stars" => PetCommand::Eyes(Mood::Stars),
                    "idea" => PetCommand::Eyes(Mood::Idea),
                    "drowsy" => PetCommand::Eyes(Mood::Drowsy),
                    "sleep" | "nap" => PetCommand::Sleep,
                    "curious" => PetCommand::Curious,
                    "wake" | "reset" => PetCommand::Wake,
                    _ => return Vec::new(),
                };
                pet(cmd)
            }
            Some("pet") => {
                let zone = if ev["zone"] == "chin" { PetZone::Chin } else { PetZone::Head };
                pet(PetCommand::RemotePet { zone, x: ev["petX"].as_f64().unwrap_or(0.0) })
            }
            Some("tap") => {
                let zone = match ev["zone"].as_str() {
                    Some("nose") => TapZone::Nose,
                    Some("tail") => TapZone::Tail,
                    Some("head") => TapZone::Head,
                    Some("chin") => TapZone::Chin,
                    Some("body") => TapZone::Body,
                    _ => return Vec::new(),
                };
                pet(PetCommand::RemoteTap { zone })
            }
            Some("drag") => {
                let (vx, vy) = (ev["vx"].as_f64(), ev["vy"].as_f64());
                if vx.is_some() || vy.is_some() {
                    vec![CoreEvent::Drag { on: true }, CoreEvent::DragVelocity { vx: vx.unwrap_or(0.0), vy: vy.unwrap_or(0.0) }]
                } else {
                    vec![CoreEvent::Drag { on: truthy(&ev["active"]) }]
                }
            }
            Some("callName") => pet(PetCommand::CallName),
            _ => Vec::new(),
        }
    }
}

impl CatCore {
    pub(super) fn apply_pet(&mut self, cmd: PetCommand) {
        match cmd {
            PetCommand::Happy { ms } => {
                self.wake();
                self.calm();
                self.emit(ModelCall::Pet { ms, side: None });
            }
            PetCommand::Cross => self.trigger_cross(),
            PetCommand::Boop => self.trigger_boop(),
            PetCommand::ChinScratch { ms } => {
                if self.privacy {
                    return;
                }
                self.wake();
                self.calm();
                self.emit(ModelCall::Pet { ms, side: None });
                self.emit(ModelCall::SetMood { mood: Some(Mood::Chin), ms: Some(ms) });
            }
            PetCommand::Dizzy { ms } => self.trigger_dizzy(ms),
            PetCommand::Meow => {
                if self.privacy {
                    return;
                }
                self.wake();
                self.calm();
                let n = (self.rng.range(0.0, MEOW_MS.len() as f64) as usize).min(MEOW_MS.len() - 1);
                self.emit(ModelCall::SetMood { mood: Some(Mood::Meow), ms: Some(MEOW_MS[n]) });
                self.out.sounds.push(Sound::Meow { n });
            }
            PetCommand::Done => {
                let mut mood = None;
                if self.s.scenes && !self.privacy {
                    // One of the others: the last one's place is skipped.
                    let last = self.last_done.unwrap_or(DONE_MOODS.len() - 1);
                    let others = DONE_MOODS.len() - 1;
                    let n = (last + 1 + (self.rng.range(0.0, others as f64) as usize).min(others - 1)) % DONE_MOODS.len();
                    self.last_done = Some(n);
                    mood = DONE_MOODS[n];
                }
                self.apply_pet(mood.map_or(PetCommand::Happy { ms: EMOTION_MS }, PetCommand::Eyes));
            }
            PetCommand::Eyes(mood) => {
                if self.privacy || !self.s.scenes {
                    return;
                }
                self.wake();
                self.calm();
                let ms = if mood == Mood::Drowsy { DROWSY_MS } else { EYES_MS };
                self.emit(ModelCall::SetMood { mood: Some(mood), ms: Some(ms) });
                // As with the boop, hovering does not pet meanwhile: that would shut the eyes.
                self.boop_until = self.now + ms;
                self.pet_until = 0.0;
                self.pet_last_at = f64::NEG_INFINITY;
                self.hover_anchor = None;
            }
            PetCommand::Sleep => self.trigger_sleep(),
            PetCommand::Curious => {
                self.wake();
                self.calm();
                self.emit(ModelCall::Stare);
            }
            PetCommand::Wake => {
                self.wake();
                self.calm();
            }
            PetCommand::TailPat => {
                self.wake();
                self.emit(ModelCall::PlayAct(Act::Tail));
            }
            PetCommand::RemotePet { x, .. } => {
                self.touch();
                self.calm();
                self.emit(ModelCall::Pet { ms: REMOTE_PET_MS, side: Some(if x < 0.5 { -1 } else { 1 }) });
            }
            PetCommand::RemoteTap { zone } => {
                self.wake();
                // 2D boops on these zones, which ends a cross mood.
                if matches!(zone, TapZone::Head | TapZone::Nose | TapZone::Chin) {
                    self.calm();
                }
                if zone == TapZone::Head {
                    self.emit(ModelCall::Pet { ms: PET_MS, side: None });
                } else {
                    self.emit(ModelCall::PlayAct(Act::Ear));
                }
            }
            PetCommand::CallName => {
                self.wake();
                self.emit(ModelCall::Stare);
            }
        }
    }

    pub(super) fn trigger_boop(&mut self) {
        if self.privacy {
            return;
        }
        self.wake();
        self.calm();
        self.emit(ModelCall::SetMood { mood: Some(Mood::Boop), ms: Some(BOOP_MS) });
        self.out.sounds.push(Sound::Boop);
        // As in 2D, hovering does not pet during the boop (that would shut its eyes), and the hearts count starts over.
        self.boop_until = self.now + BOOP_MS;
        self.pet_until = 0.0;
        self.pet_last_at = f64::NEG_INFINITY;
        self.hover_anchor = None;
    }
}
