use std::mem;

use rui_sys as sys;

use crate::canvas::Color;
use crate::font::FontRole;
use crate::media::Texture;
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

/// Options for `counter`. Mirrors `cui_counter_opts`.
#[derive(Clone, Debug, Default)]
pub struct CounterOpts {
    format: Option<String>,
    size: f32,
    font: Option<FontRole>,
    color: Option<Color>,
    group_thousands: bool,
}

impl CounterOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// A `printf` format for the value; the default is `"%.0f"`.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Type size in points; `0.0` is 32.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// CUI reads `0` as the display face, so `FontRole::Body` draws display too.
    pub fn font(mut self, font: FontRole) -> Self {
        self.font = Some(font);
        self
    }

    /// Digit color; unset uses the theme foreground.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Commas between thousands: `48210` shows as `48,210`.
    pub fn group_thousands(mut self, group: bool) -> Self {
        self.group_thousands = group;
        self
    }
}

/// One row of `ticker`. Mirrors `cui_ticker_item`.
#[derive(Clone, Debug, Default)]
pub struct TickerItem {
    pub label: String,
    /// Text after the label in medium weight, such as a price.
    pub value: Option<String>,
    /// Percent change, drawn with a trend arrow; `0.0` hides it.
    pub delta: f32,
    /// A fall in `delta` is good news: it shows green instead of red.
    pub lower_is_better: bool,
}

impl TickerItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn delta(mut self, delta: f32) -> Self {
        self.delta = delta;
        self
    }

    pub fn lower_is_better(mut self, lower_is_better: bool) -> Self {
        self.lower_is_better = lower_is_better;
        self
    }
}

/// Options for `ticker`. Mirrors `cui_ticker_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TickerOpts {
    speed: f32,
    height: f32,
}

impl TickerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Points per second; `0.0` is 40.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// One pill of `reactions`. Mirrors `cui_reaction`.
#[derive(Clone, Debug, Default)]
pub struct Reaction {
    pub icon: String,
    /// The count beside the icon; a click adds or takes away one.
    pub count: i32,
    /// The user has reacted: the pill is highlighted and a click flips it.
    pub active: bool,
}

impl Reaction {
    pub fn new(icon: impl Into<String>, count: i32) -> Self {
        Self {
            icon: icon.into(),
            count,
            active: false,
        }
    }
}

/// Options for `result_card`. Mirrors `cui_result_card_opts`.
#[derive(Clone, Debug, Default)]
pub struct ResultCardOpts {
    caption: Option<String>,
    badge: Option<String>,
    badge_tone: Tone,
    image_w: i32,
    image_h: i32,
    width: Size,
    aspect: f32,
}

impl ResultCardOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The line under the title; it wraps.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// The status chip, such as `"Done in 4.2 s"`.
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// The chip's dot color.
    pub fn badge_tone(mut self, tone: Tone) -> Self {
        self.badge_tone = tone;
        self
    }

    /// The picture's size in pixels, so it is cropped instead of stretched.
    pub fn image_size(mut self, width: i32, height: i32) -> Self {
        self.image_w = width;
        self.image_h = height;
        self
    }

    /// Default fills, up to 320 points wide.
    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Height over width; `0.0` is 1.25.
    pub fn aspect(mut self, aspect: f32) -> Self {
        self.aspect = aspect;
        self
    }
}

impl<'a> Ui<'a> {
    /// A number whose digits roll to their new value.
    pub fn counter(&mut self, id: &str, value: f64, opts: CounterOpts) {
        let mut raw: sys::cui_counter_opts = unsafe { mem::zeroed() };
        raw.format = self.opt_str(opts.format.as_deref());
        raw.size = opts.size;
        raw.font = opts.font.map_or(0, |font| font.raw());
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        raw.group_thousands = opts.group_thousands;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_counter_ex(self.raw, id, value, &raw) };
    }

    /// Items that scroll by continuously, pausing on hover.
    pub fn ticker(&mut self, id: &str, items: &[TickerItem], opts: TickerOpts) {
        let raw_items: Vec<sys::cui_ticker_item> = items
            .iter()
            .map(|item| sys::cui_ticker_item {
                label: self.arena.cstr(&item.label),
                value: self.opt_str(item.value.as_deref()),
                delta: item.delta,
                lower_is_better: item.lower_is_better,
            })
            .collect();
        let mut raw: sys::cui_ticker_opts = unsafe { mem::zeroed() };
        raw.speed = opts.speed;
        raw.height = opts.height;
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_ticker_ex(
                self.raw,
                id,
                raw_items.as_ptr(),
                raw_items.len() as i32,
                &raw,
            )
        };
    }

    /// Icon pills with counts; returns the index that changed, or `-1`.
    pub fn reactions(&mut self, id: &str, items: &mut [Reaction]) -> i32 {
        let mut raw: Vec<sys::cui_reaction> = items
            .iter()
            .map(|item| sys::cui_reaction {
                icon: self.arena.cstr(&item.icon),
                count: item.count,
                active: item.active,
            })
            .collect();
        let id = self.arena.cstr(id);
        let changed =
            unsafe { sys::cui_reactions(self.raw, id, raw.as_mut_ptr(), raw.len() as i32) };
        // CUI edited the array; copy the counts back to the caller.
        for (item, updated) in items.iter_mut().zip(raw) {
            item.count = updated.count;
            item.active = updated.active;
        }
        changed
    }

    /// A card around a rendered picture, for export and generation results; a
    /// click or Enter returns true.
    pub fn result_card(
        &mut self,
        id: &str,
        image: Texture,
        title: &str,
        opts: ResultCardOpts,
    ) -> bool {
        let mut raw: sys::cui_result_card_opts = unsafe { mem::zeroed() };
        raw.caption = self.opt_str(opts.caption.as_deref());
        raw.badge = self.opt_str(opts.badge.as_deref());
        raw.badge_tone = opts.badge_tone.raw();
        raw.image_w = opts.image_w;
        raw.image_h = opts.image_h;
        raw.width = opts.width.raw();
        raw.aspect = opts.aspect;
        let id = self.arena.cstr(id);
        let title = self.arena.cstr(title);
        unsafe { sys::cui_result_card_ex(self.raw, id, image.0, title, &raw) }
    }
}
