//! Timeline editor: tracks of curve keys and clips under a ruler.

use std::mem;

use ryuko_sys as sys;

use crate::ui::{Size, Ui};

/// How a key is drawn. Mirrors `cui_curve_mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurveMode {
    /// A diamond, with smooth handles.
    #[default]
    Smooth,
    /// A diamond, with free handles.
    Free,
    /// A circle.
    Linear,
    /// A square.
    Step,
}

impl CurveMode {
    pub(crate) fn raw(self) -> i32 {
        match self {
            CurveMode::Smooth => sys::cui_curve_mode_CUI_CURVE_SMOOTH,
            CurveMode::Free => sys::cui_curve_mode_CUI_CURVE_FREE,
            CurveMode::Linear => sys::cui_curve_mode_CUI_CURVE_LINEAR,
            CurveMode::Step => sys::cui_curve_mode_CUI_CURVE_STEP,
        }
    }
}

/// One key on a track: `x` is the time in seconds and `y` the value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurveKey {
    pub x: f32,
    pub y: f32,
    pub mode: CurveMode,
}

impl CurveKey {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            mode: CurveMode::default(),
        }
    }
}

/// One clip on a track. Mirrors `cui_timeline_clip`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimelineClip {
    pub start: f32,
    /// Always after `start`.
    pub end: f32,
    /// Where the clip starts in its media; trimming the start moves it along.
    pub offset: f32,
    pub name: String,
    pub selected: bool,
}

/// One track. `depth` says which earlier track it belongs to: a track whose
/// following tracks are deeper is a group.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimelineTrack {
    pub name: String,
    /// An icon name drawn before the name.
    pub icon: Option<String>,
    pub depth: i32,
    pub collapsed: bool,
    pub muted: bool,
    /// A locked track cannot be edited.
    pub locked: bool,
    /// Series color 1..6; 0 takes the group's, or the next one at the top level.
    pub color: u8,
    /// Sorted by time; the capacity is how many keys CUI may create.
    pub keys: Vec<CurveKey>,
    /// Parallel to `keys`, kept by CUI.
    pub key_selected: Vec<bool>,
    /// Sorted by start and not overlapping.
    pub clips: Vec<TimelineClip>,
}

/// The visible time range and row scroll; keep it between frames to preserve
/// the zoom and pan.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimelineView {
    pub start: f32,
    /// `end <= start` fits the whole sequence.
    pub end: f32,
    /// Rows scrolled off the top, in points.
    pub scroll: f32,
}

/// The ruler labels. Mirrors `cui_timeline_ruler`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimelineRuler {
    #[default]
    Frames,
    Seconds,
    Timecode,
}

impl TimelineRuler {
    pub(crate) fn raw(self) -> sys::cui_timeline_ruler {
        match self {
            TimelineRuler::Frames => sys::cui_timeline_ruler_CUI_TIMELINE_FRAMES,
            TimelineRuler::Seconds => sys::cui_timeline_ruler_CUI_TIMELINE_SECONDS,
            TimelineRuler::Timecode => sys::cui_timeline_ruler_CUI_TIMELINE_TIMECODE,
        }
    }
}

/// Options for `timeline_editor`. Mirrors `cui_timeline_editor_opts`, except
/// the play range and the remembered key, which are left to CUI.
#[derive(Clone, Copy, Debug, Default)]
pub struct TimelineEditorOpts {
    start: f32,
    end: f32,
    fps: f32,
    ruler: TimelineRuler,
    width: Size,
    height: f32,
    row_height: f32,
    track_width: f32,
    toggles: bool,
    free_drag: bool,
}

impl TimelineEditorOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The sequence in seconds; both 0 shows 0..10.
    pub fn range(mut self, start: f32, end: f32) -> Self {
        self.start = start;
        self.end = end;
        self
    }

    /// Frames per second for snapping, stepping and frame labels; 0 uses 30.
    pub fn fps(mut self, fps: f32) -> Self {
        self.fps = fps;
        self
    }

    pub fn ruler(mut self, ruler: TimelineRuler) -> Self {
        self.ruler = ruler;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// 0 fits every track, up to 360 points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    /// The track list width; 0 uses 184 points.
    pub fn track_width(mut self, track_width: f32) -> Self {
        self.track_width = track_width;
        self
    }

    /// Hide and lock buttons on every track.
    pub fn toggles(mut self, toggles: bool) -> Self {
        self.toggles = toggles;
        self
    }

    /// Drags and scrubbing do not snap to frames.
    pub fn free_drag(mut self, free_drag: bool) -> Self {
        self.free_drag = free_drag;
        self
    }
}

/// What the editor did this frame. Mirrors `cui_timeline_editor_result`; the
/// `*_track`, `*_key` and clip indices are `-1` or `None` when they do not
/// apply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimelineEditorResult {
    /// Keys or clips moved, were added or removed, or a track flag changed.
    pub changed: bool,
    /// `time` moved.
    pub time_changed: bool,
    pub scrubbing: bool,
    /// Space: start or stop playback.
    pub play_toggled: bool,
    pub selection_changed: bool,
    /// The visible range or the row scroll changed.
    pub view_changed: bool,
    /// Selected keys moved this frame.
    pub keys_moved: bool,
    pub added_track: i32,
    pub added_key: i32,
    pub removed_keys: i32,
    pub removed_clips: i32,
    /// The clip moved or trimmed this frame, and its track.
    pub clip_track: i32,
    pub clip: i32,
    /// The track whose collapsed, muted or locked flag changed.
    pub toggled: i32,
    pub current_track: i32,
    pub current_key: i32,
    pub hovered_track: i32,
    pub hovered_key: i32,
}

impl Ui<'_> {
    /// Tracks of keys and clips under a ruler, edited in place. `time` is the
    /// playhead in seconds; the caller advances it while playing.
    pub fn timeline_editor(
        &mut self,
        id: &str,
        tracks: &mut [TimelineTrack],
        time: &mut f32,
        view: Option<&mut TimelineView>,
        opts: TimelineEditorOpts,
    ) -> TimelineEditorResult {
        let mut raw_tracks = Vec::with_capacity(tracks.len());
        let mut raw_keys: Vec<Vec<sys::cui_curve_key>> = Vec::with_capacity(tracks.len());
        let mut raw_selected: Vec<Vec<bool>> = Vec::with_capacity(tracks.len());
        let mut raw_clips: Vec<Vec<sys::cui_timeline_clip>> = Vec::with_capacity(tracks.len());

        for track in tracks.iter() {
            let mut raw: sys::cui_timeline_track = unsafe { mem::zeroed() };
            raw.name = self.arena.cstr(&track.name);
            raw.icon = match track.icon.as_deref() {
                Some(icon) => self.arena.cstr(icon),
                None => std::ptr::null(),
            };
            raw.depth = track.depth;
            raw.collapsed = track.collapsed;
            raw.muted = track.muted;
            raw.locked = track.locked;
            raw.color = track.color;

            // CUI writes up to the capacity through these pointers, so the
            // buffers must be that long, not just reserved.
            let capacity = track.keys.capacity().max(track.keys.len());
            let mut keys: Vec<sys::cui_curve_key> = track
                .keys
                .iter()
                .map(|key| sys::cui_curve_key {
                    x: key.x,
                    y: key.y,
                    in_dx: 0.0,
                    in_dy: 0.0,
                    out_dx: 0.0,
                    out_dy: 0.0,
                    mode: key.mode.raw() as u8,
                })
                .collect();
            keys.resize(capacity, unsafe { mem::zeroed() });
            let mut selected: Vec<bool> = track.key_selected.clone();
            selected.resize(capacity, false);
            raw.keys = keys.as_mut_ptr();
            raw.key_count = track.keys.len() as i32;
            raw.key_capacity = capacity as i32;
            raw.key_selected = selected.as_mut_ptr();

            let clips: Vec<sys::cui_timeline_clip> = track
                .clips
                .iter()
                .map(|clip| sys::cui_timeline_clip {
                    start: clip.start,
                    end: clip.end,
                    offset: clip.offset,
                    name: self.arena.cstr(&clip.name),
                    selected: clip.selected,
                })
                .collect();
            raw.clip_count = clips.len() as i32;
            let clips = if clips.is_empty() {
                // A NULL array is CUI's "no clips".
                Vec::new()
            } else {
                let mut clips = clips;
                clips.shrink_to_fit();
                raw.clips = clips.as_mut_ptr();
                clips
            };

            raw_keys.push(keys);
            raw_selected.push(selected);
            raw_clips.push(clips);
            raw_tracks.push(raw);
        }

        let mut options: sys::cui_timeline_editor_opts = unsafe { mem::zeroed() };
        options.start = opts.start;
        options.end = opts.end;
        options.fps = opts.fps;
        options.ruler = opts.ruler.raw();
        options.width = opts.width.raw();
        options.height = opts.height;
        options.row_height = opts.row_height;
        options.track_width = opts.track_width;
        options.toggles = opts.toggles;
        options.free_drag = opts.free_drag;
        let mut raw_view: sys::cui_timeline_view = unsafe { mem::zeroed() };
        let mut view = view;
        if let Some(view) = view.as_deref_mut() {
            raw_view.start = view.start;
            raw_view.end = view.end;
            raw_view.scroll = view.scroll;
            options.view = &mut raw_view;
        }

        let id = self.arena.cstr(id);
        let out = unsafe {
            sys::cui_timeline_editor_ex(
                self.raw,
                id,
                raw_tracks.as_mut_ptr(),
                raw_tracks.len() as i32,
                time,
                &options,
            )
        };

        for (index, track) in tracks.iter_mut().enumerate() {
            let raw = &raw_tracks[index];
            let count = (raw.key_count.max(0) as usize).min(raw_keys[index].len());
            track.keys.clear();
            track
                .keys
                .extend(raw_keys[index][..count].iter().map(|key| CurveKey {
                    x: key.x,
                    y: key.y,
                    mode: match key.mode as i32 {
                        sys::cui_curve_mode_CUI_CURVE_FREE => CurveMode::Free,
                        sys::cui_curve_mode_CUI_CURVE_LINEAR => CurveMode::Linear,
                        sys::cui_curve_mode_CUI_CURVE_STEP => CurveMode::Step,
                        _ => CurveMode::Smooth,
                    },
                }));
            track.key_selected.clear();
            track
                .key_selected
                .extend_from_slice(&raw_selected[index][..count]);
            track.collapsed = raw.collapsed;
            track.muted = raw.muted;
            track.locked = raw.locked;
            let clips = (raw.clip_count.max(0) as usize).min(raw_clips[index].len());
            track.clips.truncate(clips);
            for (clip, raw) in track.clips.iter_mut().zip(raw_clips[index].iter()) {
                clip.start = raw.start;
                clip.end = raw.end;
                clip.offset = raw.offset;
                clip.selected = raw.selected;
            }
        }

        if let Some(view) = view {
            view.start = raw_view.start;
            view.end = raw_view.end;
            view.scroll = raw_view.scroll;
        }

        TimelineEditorResult {
            changed: out.changed,
            time_changed: out.time_changed,
            scrubbing: out.scrubbing,
            play_toggled: out.play_toggled,
            selection_changed: out.selection_changed,
            view_changed: out.view_changed,
            keys_moved: out.keys_moved,
            added_track: out.added_track,
            added_key: out.added_key,
            removed_keys: out.removed_keys,
            removed_clips: out.removed_clips,
            clip_track: out.clip_track,
            clip: out.clip,
            toggled: out.toggled,
            current_track: out.current_track,
            current_key: out.current_key,
            hovered_track: out.hovered_track,
            hovered_key: out.hovered_key,
        }
    }
}
