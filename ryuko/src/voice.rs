use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::media::PlayerEvent;
use crate::ui::{Size, Ui};

/// A level that means no audio at all: silence, or the assistant thinking.
pub const SILENT: f32 = -1.0;

/// What a voice session is doing. Mirrors `cui_voice_state`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VoiceState {
    #[default]
    Idle,
    Listening,
    Thinking,
    Speaking,
    Muted,
}

impl VoiceState {
    pub(crate) fn raw(self) -> sys::cui_voice_state {
        match self {
            VoiceState::Idle => sys::cui_voice_state_CUI_VOICE_IDLE,
            VoiceState::Listening => sys::cui_voice_state_CUI_VOICE_LISTENING,
            VoiceState::Thinking => sys::cui_voice_state_CUI_VOICE_THINKING,
            VoiceState::Speaking => sys::cui_voice_state_CUI_VOICE_SPEAKING,
            VoiceState::Muted => sys::cui_voice_state_CUI_VOICE_MUTED,
        }
    }
}

/// Whose voice a level belongs to. Mirrors `cui_voice_owner`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VoiceOwner {
    #[default]
    You,
    Reply,
}

impl VoiceOwner {
    fn raw(self) -> sys::cui_voice_owner {
        match self {
            VoiceOwner::You => sys::cui_voice_owner_CUI_VOICE_YOU,
            VoiceOwner::Reply => sys::cui_voice_owner_CUI_VOICE_REPLY,
        }
    }
}

/// Options for `voice_orb`. Mirrors `cui_voice_orb_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct VoiceOrbOpts {
    size: f32,
    color: Option<Color>,
}

impl VoiceOrbOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Options for `voice_wave`. Mirrors `cui_voice_wave_opts`; the levels, the
/// owners and the progress out-pointer are separate arguments.
#[derive(Clone, Copy, Debug, Default)]
pub struct VoiceWaveOpts {
    clip: bool,
    owner: VoiceOwner,
    color: Option<Color>,
    pitch: f32,
    step: f32,
    width: Size,
}

impl VoiceWaveOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Resamples the whole clip to the width instead of scrolling the newest
    /// levels in.
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    pub fn owner(mut self, owner: VoiceOwner) -> Self {
        self.owner = owner;
        self
    }

    /// Lit dots in this color instead of the owner's.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Distance between dot centers in points; `0.0` keeps the default.
    pub fn pitch(mut self, pitch: f32) -> Self {
        self.pitch = pitch;
        self
    }

    /// How far an arrow key seeks, as a fraction of the clip.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// Options for `voice_note`. Mirrors `cui_voice_note_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct VoiceNoteOpts {
    mine: bool,
    width: Size,
}

impl VoiceNoteOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// A message you sent: tinted with the accent and placed at the end.
    pub fn mine(mut self, mine: bool) -> Self {
        self.mine = mine;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// A recorded message. `position` and `playing` are read and written each
/// frame; `speed` moves through 1, 1.5 and 2 when the chip is clicked.
#[derive(Clone, Copy, Debug, Default)]
pub struct VoiceNote {
    pub position: f32,
    pub duration: f32,
    pub speed: f32,
    pub playing: bool,
}

/// Options for `voice_session`. Mirrors `cui_voice_session_opts`; the owners
/// and the `muted` out-pointer are separate arguments.
#[derive(Clone, Debug, Default)]
pub struct VoiceSessionOpts {
    label: Option<String>,
    transcript: Option<String>,
    upcoming: Option<String>,
    speaker: VoiceOwner,
    you: Option<String>,
    assistant: Option<String>,
    no_end: bool,
    width: Size,
}

impl VoiceSessionOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Text for the state instead of "Listening" and friends.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The words of the current turn spoken so far.
    pub fn transcript(mut self, transcript: impl Into<String>) -> Self {
        self.transcript = Some(transcript.into());
        self
    }

    /// The rest of the turn, dimmed after the transcript.
    pub fn upcoming(mut self, upcoming: impl Into<String>) -> Self {
        self.upcoming = Some(upcoming.into());
        self
    }

    /// Whose turn the transcript is, named before it.
    pub fn speaker(mut self, speaker: VoiceOwner) -> Self {
        self.speaker = speaker;
        self
    }

    pub fn you(mut self, name: impl Into<String>) -> Self {
        self.you = Some(name.into());
        self
    }

    pub fn assistant(mut self, name: impl Into<String>) -> Self {
        self.assistant = Some(name.into());
        self
    }

    /// Leaves the End button out.
    pub fn no_end(mut self, no_end: bool) -> Self {
        self.no_end = no_end;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// What the user did in a voice session, from `CUI_VOICE_SESSION_*`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VoiceSessionEvent {
    pub mute: bool,
    pub end: bool,
}

impl VoiceSessionEvent {
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }
}

impl Ui<'_> {
    /// A living shape for voice modes; `level` is the loudness in `0..=1`.
    /// Returns true when clicked.
    pub fn voice_orb(
        &mut self,
        id: &str,
        state: VoiceState,
        level: f32,
        opts: VoiceOrbOpts,
    ) -> bool {
        let mut raw: sys::cui_voice_orb_opts = unsafe { mem::zeroed() };
        raw.size = opts.size;
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        let id = self.arena.cstr(id);
        unsafe { sys::cui_voice_orb_ex(self.raw, id, state.raw(), level, &raw) }
    }

    /// A voice as fine dots: one column per level, newest last, with the owners
    /// when two voices share the timeline. A level below zero is `SILENT`.
    /// With a progress out-pointer the played part is accented and seeking
    /// works; returns true when it seeked.
    pub fn voice_wave(
        &mut self,
        id: &str,
        levels: &[f32],
        owners: Option<&[VoiceOwner]>,
        progress: Option<&mut f32>,
        opts: VoiceWaveOpts,
    ) -> bool {
        let mut raw: sys::cui_voice_wave_opts = unsafe { mem::zeroed() };
        raw.clip = opts.clip;
        raw.owner = opts.owner.raw();
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        raw.pitch = opts.pitch;
        raw.step = opts.step;
        raw.width = opts.width.raw();
        raw.progress = match progress {
            Some(progress) => progress as *mut f32,
            None => std::ptr::null_mut(),
        };
        if let Some(owners) = owners {
            let tags: Vec<u8> = owners.iter().map(|owner| owner.raw() as u8).collect();
            raw.owners = self.arena.keep(tags);
        }
        let id = self.arena.cstr(id);
        unsafe { sys::cui_voice_wave_ex(self.raw, id, levels.as_ptr(), levels.len() as i32, &raw) }
    }

    /// A recorded message in a bubble with play, pause, a seek bar, the time
    /// and a speed chip. Writes the position, the speed and the playing flag
    /// back to `note`.
    pub fn voice_note(
        &mut self,
        id: &str,
        levels: &[f32],
        note: &mut VoiceNote,
        opts: VoiceNoteOpts,
    ) -> PlayerEvent {
        let mut raw: sys::cui_voice_note = unsafe { mem::zeroed() };
        raw.levels = levels.as_ptr();
        raw.count = levels.len() as i32;
        raw.position = note.position;
        raw.duration = note.duration;
        raw.speed = note.speed;
        raw.playing = note.playing;

        let mut raw_opts: sys::cui_voice_note_opts = unsafe { mem::zeroed() };
        raw_opts.mine = opts.mine;
        raw_opts.width = opts.width.raw();

        let id = self.arena.cstr(id);
        let flags = unsafe { sys::cui_voice_note_ex(self.raw, id, &mut raw, &raw_opts) };
        note.position = raw.position;
        note.speed = raw.speed;
        note.playing = raw.playing;
        PlayerEvent::from_raw(flags)
    }

    /// A spoken conversation on one timeline: both voices, the state label, a
    /// legend, the live transcript and Mute and End buttons. While the
    /// assistant thinks push `SILENT`.
    pub fn voice_session(
        &mut self,
        id: &str,
        state: VoiceState,
        levels: &[f32],
        owners: Option<&[VoiceOwner]>,
        muted: Option<&mut bool>,
        opts: VoiceSessionOpts,
    ) -> VoiceSessionEvent {
        let mut raw: sys::cui_voice_session_opts = unsafe { mem::zeroed() };
        if let Some(owners) = owners {
            let tags: Vec<u8> = owners.iter().map(|owner| owner.raw() as u8).collect();
            raw.owners = self.arena.keep(tags);
        }
        raw.label = self.opt_str(opts.label.as_deref());
        raw.transcript = self.opt_str(opts.transcript.as_deref());
        raw.upcoming = self.opt_str(opts.upcoming.as_deref());
        raw.speaker = opts.speaker.raw();
        raw.you = self.opt_str(opts.you.as_deref());
        raw.assistant = self.opt_str(opts.assistant.as_deref());
        raw.no_end = opts.no_end;
        raw.width = opts.width.raw();
        raw.muted = match muted {
            Some(muted) => muted as *mut bool,
            None => std::ptr::null_mut(),
        };
        let id = self.arena.cstr(id);
        let flags = unsafe {
            sys::cui_voice_session_ex(
                self.raw,
                id,
                state.raw(),
                levels.as_ptr(),
                levels.len() as i32,
                &raw,
            )
        };
        VoiceSessionEvent {
            mute: flags & sys::CUI_VOICE_SESSION_MUTE != 0,
            end: flags & sys::CUI_VOICE_SESSION_END != 0,
        }
    }
}

/// Resamples a clip to `columns` levels the way the clip strip does: the
/// loudest of each stretch, and `SILENT` where there is no audio.
pub fn voice_resample(levels: &[f32], columns: usize) -> Vec<f32> {
    let mut out = vec![0.0; columns];
    let written = unsafe {
        sys::cui_voice_resample(
            levels.as_ptr(),
            levels.len() as i32,
            out.as_mut_ptr(),
            columns as i32,
        )
    };
    out.truncate(written.max(0) as usize);
    out
}
