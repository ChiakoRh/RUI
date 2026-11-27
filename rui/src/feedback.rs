use std::mem;

use rui_sys as sys;

use crate::ui::{ControlSize, Size, Ui};

/// Semantic color, as CUI's `cui_tone`.
#[derive(Clone, Copy, Debug, Default)]
pub enum Tone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
    Violet,
    Teal,
    Rose,
    Accent,
}

impl Tone {
    pub(crate) fn raw(self) -> sys::cui_tone {
        match self {
            Tone::Neutral => sys::cui_tone_CUI_TONE_NEUTRAL,
            Tone::Info => sys::cui_tone_CUI_TONE_INFO,
            Tone::Success => sys::cui_tone_CUI_TONE_SUCCESS,
            Tone::Warning => sys::cui_tone_CUI_TONE_WARNING,
            Tone::Danger => sys::cui_tone_CUI_TONE_DANGER,
            Tone::Violet => sys::cui_tone_CUI_TONE_VIOLET,
            Tone::Teal => sys::cui_tone_CUI_TONE_TEAL,
            Tone::Rose => sys::cui_tone_CUI_TONE_ROSE,
            Tone::Accent => sys::cui_tone_CUI_TONE_ACCENT,
        }
    }
}

/// Options for `progress`. Mirrors `cui_progress_opts`.
#[derive(Clone, Debug, Default)]
pub struct ProgressOpts {
    indeterminate: bool,
    tone: Tone,
    height: f32,
    label: Option<String>,
    show_value: bool,
    width: Size,
    dither: bool,
}

impl ProgressOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Track height in points; `0.0` is the theme default.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn dither(mut self, dither: bool) -> Self {
        self.dither = dither;
        self
    }
}

/// Options for `badge`. Mirrors `cui_badge_opts`.
#[derive(Clone, Debug, Default)]
pub struct BadgeOpts {
    tone: Tone,
    dot: bool,
    solid: bool,
    icon: Option<String>,
    size: ControlSize,
}

impl BadgeOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    pub fn solid(mut self, solid: bool) -> Self {
        self.solid = solid;
        self
    }

    /// An icon name; CUI's icon constants are the strings in `cui_icons.h`.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

/// Options for `toast`. Mirrors `cui_toast_opts`.
#[derive(Clone, Debug, Default)]
pub struct ToastOpts {
    description: Option<String>,
    tone: Tone,
    duration: f32,
    action: Option<String>,
    show_timer: bool,
}

impl ToastOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Seconds; `0.0` is the default 4, negative means until dismissed.
    pub fn duration(mut self, duration: f32) -> Self {
        self.duration = duration;
        self
    }

    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = Some(action.into());
        self
    }

    pub fn show_timer(mut self, show: bool) -> Self {
        self.show_timer = show;
        self
    }
}

/// Options for `dialog`. Mirrors `cui_dialog_opts`.
#[derive(Clone, Debug, Default)]
pub struct DialogOpts {
    description: Option<String>,
    width: f32,
    no_close_button: bool,
    persistent: bool,
    draggable: bool,
    resizable: bool,
}

impl DialogOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Width in points; `0.0` is the default 440.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn no_close_button(mut self, no_close_button: bool) -> Self {
        self.no_close_button = no_close_button;
        self
    }

    /// Escape and a click outside do not close the dialog.
    pub fn persistent(mut self, persistent: bool) -> Self {
        self.persistent = persistent;
        self
    }

    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }
}

impl<'a> Ui<'a> {
    pub fn separator(&mut self) {
        unsafe { sys::cui_separator(self.raw) };
    }

    /// A progress bar over `0.0..=1.0`; `indeterminate` ignores the value.
    pub fn progress(&mut self, value: f32, opts: ProgressOpts) {
        let mut raw: sys::cui_progress_opts = unsafe { mem::zeroed() };
        raw.indeterminate = opts.indeterminate;
        raw.tone = opts.tone.raw();
        raw.height = opts.height;
        raw.label = self.opt_str(opts.label.as_deref());
        raw.show_value = opts.show_value;
        raw.width = opts.width.raw();
        raw.dither = opts.dither;
        unsafe { sys::cui_progress_ex(self.raw, value, &raw) };
    }

    /// A small status label with an optional dot and icon.
    pub fn badge(&mut self, text: &str, opts: BadgeOpts) {
        let mut raw: sys::cui_badge_opts = unsafe { mem::zeroed() };
        raw.tone = opts.tone.raw();
        raw.dot = opts.dot;
        raw.solid = opts.solid;
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.size = opts.size.raw();
        let text = self.arena.cstr(text);
        unsafe { sys::cui_badge_ex(self.raw, text, &raw) };
    }

    /// Queues a toast and returns its handle.
    pub fn toast(&mut self, title: &str, opts: ToastOpts) -> i32 {
        let mut raw: sys::cui_toast_opts = unsafe { mem::zeroed() };
        raw.description = self.opt_str(opts.description.as_deref());
        raw.tone = opts.tone.raw();
        raw.duration = opts.duration;
        raw.action = self.opt_str(opts.action.as_deref());
        raw.show_timer = opts.show_timer;
        let title = self.arena.cstr(title);
        unsafe { sys::cui_toast_ex(self.raw, title, &raw) }
    }

    pub fn toast_action_clicked(&self, handle: i32) -> bool {
        unsafe { sys::cui_toast_action_clicked(self.raw, handle) }
    }

    pub fn toast_dismiss(&mut self, handle: i32) {
        unsafe { sys::cui_toast_dismiss(self.raw, handle) };
    }

    /// A modal dialog, shown while `open` is true. Closing it sets `open` to false.
    pub fn dialog<F: FnOnce(&mut Ui)>(
        &mut self,
        title: &str,
        open: &mut bool,
        opts: DialogOpts,
        f: F,
    ) {
        let mut raw: sys::cui_dialog_opts = unsafe { mem::zeroed() };
        raw.description = self.opt_str(opts.description.as_deref());
        raw.width = opts.width;
        raw.no_close_button = opts.no_close_button;
        raw.persistent = opts.persistent;
        raw.draggable = opts.draggable;
        raw.resizable = opts.resizable;
        let title = self.arena.cstr(title);

        if !unsafe { sys::cui_dialog_begin(self.raw, title, open, &raw) } {
            return;
        }
        // Ends the dialog even if the closure panics.
        let _guard = DialogGuard(self.raw);
        f(self);
    }

    /// A right-aligned row for dialog actions.
    pub fn dialog_footer<F: FnOnce(&mut Ui)>(&mut self, f: F) {
        unsafe { sys::cui_dialog_footer_begin(self.raw) };
        let _guard = FooterGuard(self.raw);
        f(self);
    }
}

struct DialogGuard(*mut sys::cui_ctx);

impl Drop for DialogGuard {
    fn drop(&mut self) {
        unsafe { sys::cui_dialog_end(self.0) };
    }
}

struct FooterGuard(*mut sys::cui_ctx);

impl Drop for FooterGuard {
    fn drop(&mut self) {
        unsafe { sys::cui_dialog_footer_end(self.0) };
    }
}
