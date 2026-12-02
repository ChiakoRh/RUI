use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::font::FontRole;
use crate::media::Texture;
use crate::ui::{ButtonVariant, ControlSize, Size, Ui};

/// CUI reads an all-zero color as "use the theme default".
fn color_or_none(color: Option<Color>) -> sys::cui_color {
    color.map_or(
        sys::cui_color {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        },
        |color| color.0,
    )
}

/// Semantic color, as CUI's `cui_tone`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

    /// A banner across the top of a view that collapses when dismissed; returns
    /// true when its action button is clicked.
    pub fn banner(&mut self, text: &str, open: &mut bool, opts: BannerOpts) -> bool {
        let mut raw: sys::cui_banner_opts = unsafe { mem::zeroed() };
        raw.tone = opts.tone.raw();
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.action = self.opt_str(opts.action.as_deref());
        raw.dismissible = opts.dismissible;
        let text = self.arena.cstr(text);
        unsafe { sys::cui_banner_ex(self.raw, text, open, &raw) }
    }

    /// Days, hours, minutes and seconds as rolling tiles.
    pub fn countdown(&mut self, id: &str, seconds_left: f64, opts: CountdownOpts) {
        let mut raw: sys::cui_countdown_opts = unsafe { mem::zeroed() };
        raw.hide_days = opts.hide_days;
        raw.compact = opts.compact;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_countdown_ex(self.raw, id, seconds_left, &raw) }
    }

    /// An onboarding checklist; `done` is written back into `steps`. Returns the
    /// index of the step that was just completed, or `-1`.
    pub fn checklist(&mut self, id: &str, steps: &mut [CheckStep], opts: ChecklistOpts) -> i32 {
        let mut raw: sys::cui_checklist_opts = unsafe { mem::zeroed() };
        raw.title = self.opt_str(opts.title.as_deref());
        raw.description = self.opt_str(opts.description.as_deref());
        let mut raw_steps: Vec<sys::cui_check_step> = steps
            .iter()
            .map(|step| sys::cui_check_step {
                title: self.arena.cstr(&step.title),
                description: self.opt_str(step.description.as_deref()),
                action: self.opt_str(step.action.as_deref()),
                done: step.done,
            })
            .collect();
        let id = self.arena.cstr(id);
        let changed = unsafe {
            sys::cui_checklist_ex(
                self.raw,
                id,
                raw_steps.as_mut_ptr(),
                raw_steps.len() as i32,
                &raw,
            )
        };
        for (step, raw) in steps.iter_mut().zip(&raw_steps) {
            step.done = raw.done;
        }
        changed
    }

    /// A button that shows what its work is doing: idle, busy, done or failed.
    pub fn status_button(&mut self, label: &str, status: Status, opts: StatusButtonOpts) -> bool {
        let mut raw: sys::cui_status_button_opts = unsafe { mem::zeroed() };
        raw.busy_label = self.opt_str(opts.busy_label.as_deref());
        raw.success_label = self.opt_str(opts.success_label.as_deref());
        raw.error_label = self.opt_str(opts.error_label.as_deref());
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.variant = opts.variant.raw();
        raw.size = opts.size.raw();
        let label = self.arena.cstr(label);
        unsafe { sys::cui_status_button_ex(self.raw, label, status.raw(), &raw) }
    }

    /// A ring while busy that resolves into a check or a cross; returns true
    /// while it shows something.
    pub fn status_spinner(&mut self, id: &str, status: Status, opts: StatusSpinnerOpts) -> bool {
        let mut raw: sys::cui_status_spinner_opts = unsafe { mem::zeroed() };
        raw.size = opts.size;
        raw.color = color_or_none(opts.color);
        raw.keep = opts.keep;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_status_spinner_ex(self.raw, id, status.raw(), &raw) }
    }

    /// A tag that names the state of a job; a removable tag returns true when
    /// it is dismissed.
    pub fn status_tag(&mut self, label: &str, status: TagStatus, opts: StatusTagOpts) -> bool {
        let mut raw: sys::cui_status_tag_opts = unsafe { mem::zeroed() };
        raw.size = opts.size.raw();
        raw.removable = opts.removable;
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.tone = opts.tone.map_or(0, |tone| tone.raw());
        raw.id = self.opt_str(opts.id.as_deref());
        let label = self.arena.cstr(label);
        unsafe { sys::cui_status_tag_ex(self.raw, label, status.raw(), &raw) }
    }

    /// A card whose header opens a body with a height spring.
    pub fn expandable_card<F: FnOnce(&mut Ui)>(
        &mut self,
        title: &str,
        open: &mut bool,
        opts: ExpandableCardOpts,
        f: F,
    ) {
        let mut raw: sys::cui_expandable_card_opts = unsafe { mem::zeroed() };
        raw.description = self.opt_str(opts.description.as_deref());
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.badge = self.opt_str(opts.badge.as_deref());
        raw.badge_tone = opts.badge_tone.raw();
        let title = self.arena.cstr(title);
        if !unsafe { sys::cui_expandable_card_begin(self.raw, title, open, &raw) } {
            return;
        }
        let _guard = crate::nav::EndGuard(sys::cui_expandable_card_end, self.raw);
        f(self);
    }

    /// Text clamped to a few lines with a fade and Show more / Show less;
    /// returns true when it is expanded.
    pub fn expandable_text(&mut self, id: &str, text: &str, opts: ExpandableTextOpts) -> bool {
        let mut raw: sys::cui_expandable_text_opts = unsafe { mem::zeroed() };
        raw.lines = opts.lines;
        raw.size = opts.size;
        raw.color = color_or_none(opts.color);
        raw.fade_to = color_or_none(opts.fade_to);
        let id = self.arena.cstr(id);
        let text = self.arena.cstr(text);
        unsafe { sys::cui_expandable_text_ex(self.raw, id, text, &raw) }
    }
}

/// What a job is doing, as CUI's `cui_status`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Idle,
    Busy,
    Success,
    Error,
}

impl Status {
    pub(crate) fn raw(self) -> sys::cui_status {
        match self {
            Status::Idle => sys::cui_status_CUI_STATUS_IDLE,
            Status::Busy => sys::cui_status_CUI_STATUS_BUSY,
            Status::Success => sys::cui_status_CUI_STATUS_SUCCESS,
            Status::Error => sys::cui_status_CUI_STATUS_ERROR,
        }
    }
}

/// The state a `status_tag` names, as CUI's `cui_tag_status`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TagStatus {
    #[default]
    Pending,
    InProgress,
    Submitted,
    InReview,
    Success,
    Failed,
    Expired,
    /// Only your own `icon` and `tone`.
    Custom,
}

impl TagStatus {
    pub(crate) fn raw(self) -> sys::cui_tag_status {
        match self {
            TagStatus::Pending => sys::cui_tag_status_CUI_TAG_PENDING,
            TagStatus::InProgress => sys::cui_tag_status_CUI_TAG_IN_PROGRESS,
            TagStatus::Submitted => sys::cui_tag_status_CUI_TAG_SUBMITTED,
            TagStatus::InReview => sys::cui_tag_status_CUI_TAG_IN_REVIEW,
            TagStatus::Success => sys::cui_tag_status_CUI_TAG_SUCCESS,
            TagStatus::Failed => sys::cui_tag_status_CUI_TAG_FAILED,
            TagStatus::Expired => sys::cui_tag_status_CUI_TAG_EXPIRED,
            TagStatus::Custom => sys::cui_tag_status_CUI_TAG_CUSTOM,
        }
    }
}

/// Options for `banner`. Mirrors `cui_banner_opts`.
#[derive(Clone, Debug, Default)]
pub struct BannerOpts {
    tone: Tone,
    icon: Option<String>,
    action: Option<String>,
    dismissible: bool,
}

impl BannerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A button in the banner; the call returns true when it is clicked.
    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = Some(action.into());
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }
}

/// Options for `countdown`. Mirrors `cui_countdown_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CountdownOpts {
    hide_days: bool,
    compact: bool,
}

impl CountdownOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// No days tile; the hours tile counts the days in.
    pub fn hide_days(mut self, hide_days: bool) -> Self {
        self.hide_days = hide_days;
        self
    }

    /// Small tiles joined by colons, without the unit names.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

/// One step of a `checklist`. Mirrors `cui_check_step`.
#[derive(Clone, Debug, Default)]
pub struct CheckStep {
    pub title: String,
    pub description: Option<String>,
    /// The button shown under the first step that is not done.
    pub action: Option<String>,
    pub done: bool,
}

impl CheckStep {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = Some(action.into());
        self
    }

    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }
}

/// Options for `checklist`. Mirrors `cui_checklist_opts`.
#[derive(Clone, Debug, Default)]
pub struct ChecklistOpts {
    title: Option<String>,
    description: Option<String>,
}

impl ChecklistOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The card heading; CUI defaults to "Get started".
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Options for `status_button`. Mirrors `cui_status_button_opts`.
#[derive(Clone, Debug, Default)]
pub struct StatusButtonOpts {
    busy_label: Option<String>,
    success_label: Option<String>,
    error_label: Option<String>,
    icon: Option<String>,
    variant: ButtonVariant,
    size: ControlSize,
}

impl StatusButtonOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// CUI defaults to the label plus "...".
    pub fn busy_label(mut self, busy_label: impl Into<String>) -> Self {
        self.busy_label = Some(busy_label.into());
        self
    }

    pub fn success_label(mut self, success_label: impl Into<String>) -> Self {
        self.success_label = Some(success_label.into());
        self
    }

    pub fn error_label(mut self, error_label: impl Into<String>) -> Self {
        self.error_label = Some(error_label.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// CUI defaults to primary.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

/// Options for `status_spinner`. Mirrors `cui_status_spinner_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct StatusSpinnerOpts {
    size: f32,
    color: Option<Color>,
    keep: bool,
}

impl StatusSpinnerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Points; CUI defaults to 20.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The ring while busy; CUI defaults to the text color.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The check or cross stays instead of dissolving away.
    pub fn keep(mut self, keep: bool) -> Self {
        self.keep = keep;
        self
    }
}

/// Options for `status_tag`. Mirrors `cui_status_tag_opts`.
#[derive(Clone, Debug, Default)]
pub struct StatusTagOpts {
    size: ControlSize,
    removable: bool,
    icon: Option<String>,
    tone: Option<Tone>,
    id: Option<String>,
}

impl StatusTagOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// The tag shows an x on hover and returns true when it is dismissed.
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Instead of the state's icon.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Instead of the state's color.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// Identity of a removable tag when two share a label.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// Options for `expandable_card`. Mirrors `cui_expandable_card_opts`.
#[derive(Clone, Debug, Default)]
pub struct ExpandableCardOpts {
    description: Option<String>,
    icon: Option<String>,
    badge: Option<String>,
    badge_tone: Tone,
}

impl ExpandableCardOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn badge_tone(mut self, tone: Tone) -> Self {
        self.badge_tone = tone;
        self
    }
}

/// Options for `expandable_text`. Mirrors `cui_expandable_text_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ExpandableTextOpts {
    lines: i32,
    size: f32,
    color: Option<Color>,
    fade_to: Option<Color>,
}

impl ExpandableTextOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lines shown while collapsed; CUI defaults to 3.
    pub fn lines(mut self, lines: i32) -> Self {
        self.lines = lines;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The color the last line fades into; defaults to the background.
    pub fn fade_to(mut self, fade_to: Color) -> Self {
        self.fade_to = Some(fade_to);
        self
    }
}
