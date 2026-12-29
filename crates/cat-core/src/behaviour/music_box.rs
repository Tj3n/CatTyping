//! K132 (CatTyping+): while music plays a music box stands behind the tail. Here: when it shows, and which one.
use super::{CatCore, ModelCall};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicBox {
    /// A wooden box with brass gears in view and a gold fish that turns on top.
    Fish,
    Record,
    Radio,
    Boombox,
}

impl MusicBox {
    pub const ALL: [MusicBox; 4] = [MusicBox::Fish, MusicBox::Record, MusicBox::Radio, MusicBox::Boombox];

    /// Its name in the settings.
    pub fn id(self) -> &'static str {
        match self {
            MusicBox::Fish => "fish",
            MusicBox::Record => "record",
            MusicBox::Radio => "radio",
            MusicBox::Boombox => "boombox",
        }
    }

    pub fn from_id(id: &str) -> Option<MusicBox> {
        MusicBox::ALL.into_iter().find(|b| b.id() == id)
    }
}

/// The settings' types; the first is a new draw each time a box shows.
pub const MUSIC_BOX_TYPES: [&str; 5] = ["random", "fish", "record", "radio", "boombox"];

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct State {
    playing: bool,
    shown: Option<MusicBox>,
    /// The last one shown: a draw takes another.
    last: Option<MusicBox>,
}

impl CatCore {
    pub(super) fn set_music(&mut self, playing: bool) {
        self.music.playing = playing;
        self.update_music_box(false);
    }

    /// `retyped`: the user picked another type, so a random box is drawn again.
    pub(super) fn update_music_box(&mut self, retyped: bool) {
        let State { playing, shown, last } = self.music;
        let next = if !playing || !self.s.music_box {
            None
        } else if self.s.music_box_type.is_some() {
            self.s.music_box_type
        } else if shown.is_some() && !retyped {
            shown
        } else {
            let others: Vec<MusicBox> = MusicBox::ALL.into_iter().filter(|b| Some(*b) != last).collect();
            Some(others[self.rng.range(0.0, others.len() as f64) as usize])
        };
        if next != shown {
            self.music.shown = next;
            self.music.last = next.or(last);
            self.emit(ModelCall::MusicBox(next));
        }
    }
}
