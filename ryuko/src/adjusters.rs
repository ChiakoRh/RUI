use std::ffi::c_char;
use std::mem;

use ryuko_sys as sys;

use crate::feedback::Tone;
use crate::ui::{Size, Ui, WellEvent};

fn put(raw: &mut *const c_char, ui: &mut Ui<'_>, text: Option<&str>) {
    if let Some(text) = text {
        *raw = ui.arena.cstr(text);
    }
}

/// Options for `ratio_slider`. Mirrors `cui_ratio_slider_opts`.
#[derive(Default)]
pub struct RatioSliderOpts {
    tone: Tone,
    step: f32,
    height: f32,
    width: Option<Size>,
    disabled: bool,
}

impl RatioSliderOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Colour of the first part; the default is the accent.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Arrow key step as a share; `0.0` keeps the default of one percent.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Height in points; `0.0` keeps the default of 52.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Options for `ruler_slider`. Mirrors `cui_ruler_opts`.
#[derive(Default)]
pub struct RulerSliderOpts {
    step: f32,
    major_every: i32,
    spacing: f32,
    format: Option<String>,
    unit: Option<String>,
    width: Option<Size>,
}

impl RulerSliderOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Distance between two snaps; `0.0` lets CUI pick one.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Every Nth tick is long and labelled; `0` keeps the default of 10.
    pub fn major_every(mut self, major_every: i32) -> Self {
        self.major_every = major_every;
        self
    }

    /// Points between two ticks; `0.0` keeps the default of 9.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// printf format for the value.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Unit drawn after the value.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }
}

/// Options for `scrub`. Mirrors `cui_scrub_opts`.
#[derive(Default)]
pub struct ScrubOpts {
    step: f32,
    format: Option<String>,
    suffix: Option<String>,
    icon: Option<String>,
    width: Option<Size>,
}

impl ScrubOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Value change per drag step; `0.0` keeps the default of a hundredth of the range.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// printf format; the default is `"%.0f"`.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Text after the number, such as `"px"`.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// An icon shown instead of the label.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }
}

/// Options for `step_slider`. Mirrors `cui_step_slider_opts`.
#[derive(Default)]
pub struct StepSliderOpts {
    labels: Vec<String>,
    format: Option<String>,
    value: Option<String>,
    tool: Option<String>,
    tool_tooltip: Option<String>,
    tool_on: bool,
    plain: bool,
    disabled: bool,
}

impl StepSliderOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// A name for each stop, shown as the value.
    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// printf format for the value; the default is `"%d"`.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Text shown instead of the formatted value.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Icon of a button after the track; a click reports `WellEvent::action`.
    pub fn tool(mut self, tool: impl Into<String>) -> Self {
        self.tool = Some(tool.into());
        self
    }

    /// Tooltip of the tool button.
    pub fn tool_tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tool_tooltip = Some(tooltip.into());
        self
    }

    /// Shows the tool button pressed.
    pub fn tool_on(mut self, tool_on: bool) -> Self {
        self.tool_on = tool_on;
        self
    }

    /// Drops the well around the control.
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Ui<'_> {
    /// A slider with two thumbs. Returns `true` when either one moved.
    pub fn range_slider(
        &mut self,
        label: &str,
        lo: &mut f32,
        hi: &mut f32,
        min: f32,
        max: f32,
    ) -> bool {
        let label = self.arena.cstr(label);
        // SAFETY: the label lives in the frame arena and the two values are the caller's.
        unsafe { sys::cui_range_slider(self.raw, label, lo, hi, min, max) }
    }

    /// A whole split into two named parts, with `ratio` as the first part's share.
    pub fn ratio_slider(
        &mut self,
        first: &str,
        second: &str,
        ratio: &mut f32,
        opts: RatioSliderOpts,
    ) -> bool {
        let mut raw: sys::cui_ratio_slider_opts = unsafe { mem::zeroed() };
        raw.tone = opts.tone.raw();
        raw.step = opts.step;
        raw.height = opts.height;
        raw.width = opts
            .width
            .map(|w| w.raw())
            .unwrap_or_else(|| Size::Fill.raw());
        raw.disabled = opts.disabled;
        let first = self.arena.cstr(first);
        let second = self.arena.cstr(second);
        // SAFETY: both names live in the frame arena and raw only holds copied fields.
        unsafe { sys::cui_ratio_slider_ex(self.raw, first, second, ratio, &raw) }
    }

    /// A tape measure that slides under a fixed marker. Returns `true` when it moved.
    pub fn ruler_slider(
        &mut self,
        label: &str,
        value: &mut f32,
        min: f32,
        max: f32,
        opts: RulerSliderOpts,
    ) -> bool {
        let mut raw: sys::cui_ruler_opts = unsafe { mem::zeroed() };
        raw.step = opts.step;
        raw.major_every = opts.major_every;
        raw.spacing = opts.spacing;
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        let label = self.arena.cstr(label);
        put(&mut raw.format, self, opts.format.as_deref());
        put(&mut raw.unit, self, opts.unit.as_deref());
        // SAFETY: every string lives in the frame arena and value is the caller's.
        unsafe { sys::cui_ruler_slider_ex(self.raw, label, value, min, max, &raw) }
    }

    /// A number field you drag sideways, or click to type. Returns `true` when it changed.
    pub fn scrub(
        &mut self,
        label: &str,
        value: &mut f32,
        min: f32,
        max: f32,
        opts: ScrubOpts,
    ) -> bool {
        let mut raw: sys::cui_scrub_opts = unsafe { mem::zeroed() };
        raw.step = opts.step;
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        let label = self.arena.cstr(label);
        put(&mut raw.format, self, opts.format.as_deref());
        put(&mut raw.suffix, self, opts.suffix.as_deref());
        put(&mut raw.icon, self, opts.icon.as_deref());
        // SAFETY: every string lives in the frame arena and value is the caller's.
        unsafe { sys::cui_scrub_ex(self.raw, label, value, min, max, &raw) }
    }

    /// A slider over a few discrete stops, marked with dots.
    pub fn step_slider(
        &mut self,
        label: &str,
        value: &mut i32,
        min: i32,
        max: i32,
        opts: StepSliderOpts,
    ) -> WellEvent {
        let mut raw: sys::cui_step_slider_opts = unsafe { mem::zeroed() };
        raw.tool_on = opts.tool_on;
        raw.plain = opts.plain;
        raw.disabled = opts.disabled;
        if !opts.labels.is_empty() {
            let pointers: Vec<*const c_char> = opts
                .labels
                .iter()
                .map(|label| self.arena.cstr(label))
                .collect();
            raw.labels = self.arena.array(pointers).as_ptr();
        }
        let label = self.arena.cstr(label);
        put(&mut raw.format, self, opts.format.as_deref());
        put(&mut raw.value, self, opts.value.as_deref());
        put(&mut raw.tool, self, opts.tool.as_deref());
        put(&mut raw.tool_tooltip, self, opts.tool_tooltip.as_deref());
        // SAFETY: every string and the label array live in the frame arena.
        let flags = unsafe { sys::cui_step_slider_ex(self.raw, label, value, min, max, &raw) };
        WellEvent::from_raw(flags)
    }
}
