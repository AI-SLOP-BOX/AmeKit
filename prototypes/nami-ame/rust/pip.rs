//! Picture-in-Picture (PiP) state model for Nami.
//! Designed to bridge directly with Android PictureInPictureParams / iOS AVPictureInPictureController (#920).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipAspectRatio {
    Landscape16x9,
    Portrait9x16,
    Classic4x3,
}

impl PipAspectRatio {
    pub fn as_tuple(self) -> (u32, u32) {
        match self {
            Self::Landscape16x9 => (16, 9),
            Self::Portrait9x16 => (9, 16),
            Self::Classic4x3 => (4, 3),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PipState {
    pub active: bool,
    pub playing: bool,
    pub muted: bool,
    pub auto_enter_on_background: bool,
    pub playback_rate: f32,
    pub position_secs: u64,
    pub duration_secs: u64,
    pub aspect: PipAspectRatio,
    pub title: String,
    pub source_url: String,
}

impl Default for PipState {
    fn default() -> Self {
        Self {
            active: false,
            playing: false,
            muted: false,
            auto_enter_on_background: true,
            playback_rate: 1.0,
            position_secs: 0,
            duration_secs: 0,
            aspect: PipAspectRatio::Landscape16x9,
            title: String::new(),
            source_url: String::new(),
        }
    }
}

impl PipState {
    pub fn enter(&mut self, title: impl Into<String>, source_url: impl Into<String>, aspect: PipAspectRatio) {
        self.title = title.into();
        self.source_url = source_url.into();
        self.aspect = aspect;
        self.active = true;
        self.playing = true;
    }

    pub fn exit(&mut self) {
        self.active = false;
    }

    pub fn toggle_play(&mut self) {
        self.playing = !self.playing;
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    pub fn seek_by(&mut self, delta_secs: i64) {
        if delta_secs >= 0 {
            let next = self.position_secs.saturating_add(delta_secs as u64);
            self.position_secs = if self.duration_secs > 0 {
                next.min(self.duration_secs)
            } else {
                next
            };
        } else {
            self.position_secs = self.position_secs.saturating_sub(delta_secs.unsigned_abs());
        }
    }

    pub fn cycle_playback_rate(&mut self) {
        self.playback_rate = match self.playback_rate {
            r if r < 1.1 => 1.25,
            r if r < 1.4 => 1.5,
            r if r < 1.9 => 2.0,
            _ => 1.0,
        };
    }

    pub fn should_auto_enter(&self) -> bool {
        self.auto_enter_on_background && self.playing && !self.active
    }
}
