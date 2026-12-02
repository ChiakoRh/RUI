use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::feedback::Tone;
use crate::ui::{Size, Ui};

/// Options for `avatar`. Mirrors `cui_avatar_opts`.
#[derive(Clone, Debug, Default)]
pub struct AvatarOpts {
    size: f32,
    status: Option<String>,
    square: bool,
}

impl AvatarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Diameter in points; `0.0` is the theme default.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// A dot at the bottom right: "online", "busy", "away", or anything else gray.
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    pub fn square(mut self, square: bool) -> Self {
        self.square = square;
        self
    }
}

/// Options for `metric`. Mirrors `cui_metric_opts`.
#[derive(Clone, Debug, Default)]
pub struct MetricOpts {
    delta: f32,
    delta_label: Option<String>,
    spark: Vec<f32>,
    icon: Option<String>,
    width: Size,
    lower_is_better: bool,
}

impl MetricOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Change as a percentage; `0.0` hides the trend.
    pub fn delta(mut self, delta: f32) -> Self {
        self.delta = delta;
        self
    }

    /// Text shown instead of the percentage, such as "+12 this week".
    pub fn delta_label(mut self, label: impl Into<String>) -> Self {
        self.delta_label = Some(label.into());
        self
    }

    /// Values for the sparkline under the value; needs at least two.
    pub fn spark(mut self, values: &[f32]) -> Self {
        self.spark = values.to_vec();
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// For build times, errors or latency: a fall is good news, shown in green.
    pub fn lower_is_better(mut self, lower_is_better: bool) -> Self {
        self.lower_is_better = lower_is_better;
        self
    }
}

/// Options for `timeline_item`. Mirrors `cui_timeline_opts`.
#[derive(Clone, Debug, Default)]
pub struct TimelineOpts {
    time: Option<String>,
    description: Option<String>,
    icon: Option<String>,
    tone: Tone,
    last: bool,
}

impl TimelineOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Muted text at the right of the title, such as "2h ago".
    pub fn time(mut self, time: impl Into<String>) -> Self {
        self.time = Some(time.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The final item: no connector line below its dot.
    pub fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }
}

/// Options for `empty_state`. Mirrors `cui_empty_opts`.
#[derive(Clone, Debug, Default)]
pub struct EmptyOpts {
    icon: Option<String>,
    description: Option<String>,
    action: Option<String>,
}

impl EmptyOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Label of a button under the text.
    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = Some(action.into());
        self
    }
}

/// A spinner style. Mirrors `cui_spinner_style`.
#[derive(Clone, Copy, Debug, Default)]
pub enum SpinnerStyle {
    #[default]
    Arc,
    Comet,
    DotMatrix,
    FillDrain,
    Radar,
    Ripple,
    Upload,
    Download,
    Transfer,
    Orbit,
    Bounce,
    Scan,
    Pulse,
    Spiral,
    Plasma,
}

impl SpinnerStyle {
    fn raw(self) -> sys::cui_spinner_style {
        match self {
            SpinnerStyle::Arc => sys::cui_spinner_style_CUI_SPINNER_ARC,
            SpinnerStyle::Comet => sys::cui_spinner_style_CUI_SPINNER_COMET,
            SpinnerStyle::DotMatrix => sys::cui_spinner_style_CUI_SPINNER_DOT_MATRIX,
            SpinnerStyle::FillDrain => sys::cui_spinner_style_CUI_SPINNER_FILL_DRAIN,
            SpinnerStyle::Radar => sys::cui_spinner_style_CUI_SPINNER_RADAR,
            SpinnerStyle::Ripple => sys::cui_spinner_style_CUI_SPINNER_RIPPLE,
            SpinnerStyle::Upload => sys::cui_spinner_style_CUI_SPINNER_UPLOAD,
            SpinnerStyle::Download => sys::cui_spinner_style_CUI_SPINNER_DOWNLOAD,
            SpinnerStyle::Transfer => sys::cui_spinner_style_CUI_SPINNER_TRANSFER,
            SpinnerStyle::Orbit => sys::cui_spinner_style_CUI_SPINNER_ORBIT,
            SpinnerStyle::Bounce => sys::cui_spinner_style_CUI_SPINNER_BOUNCE,
            SpinnerStyle::Scan => sys::cui_spinner_style_CUI_SPINNER_SCAN,
            SpinnerStyle::Pulse => sys::cui_spinner_style_CUI_SPINNER_PULSE,
            SpinnerStyle::Spiral => sys::cui_spinner_style_CUI_SPINNER_SPIRAL,
            SpinnerStyle::Plasma => sys::cui_spinner_style_CUI_SPINNER_PLASMA,
        }
    }
}

/// Options for `spinner`. Mirrors `cui_spinner_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SpinnerOpts {
    style: SpinnerStyle,
    color: Option<Color>,
    track: Option<Color>,
}

impl SpinnerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn style(mut self, style: SpinnerStyle) -> Self {
        self.style = style;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn track(mut self, track: Color) -> Self {
        self.track = Some(track);
        self
    }
}

impl<'a> Ui<'a> {
    /// A round avatar showing the name's initials.
    pub fn avatar(&mut self, name: &str, opts: AvatarOpts) {
        let mut raw: sys::cui_avatar_opts = unsafe { mem::zeroed() };
        raw.size = opts.size;
        raw.status = self.opt_str(opts.status.as_deref());
        raw.square = opts.square;
        let name = self.arena.cstr(name);
        unsafe { sys::cui_avatar_ex(self.raw, name, &raw) };
    }

    /// Overlapping avatars, with a "+N" for the rest.
    pub fn avatar_group(&mut self, names: &[&str], max_visible: i32, size: f32) {
        let pointers = self.cstr_array(names);
        unsafe {
            sys::cui_avatar_group(
                self.raw,
                pointers.as_ptr(),
                pointers.len() as i32,
                max_visible,
                size,
            )
        };
    }

    /// A value with a trend and an optional sparkline.
    pub fn metric(&mut self, label: &str, value: &str, opts: MetricOpts) {
        let mut raw: sys::cui_metric_opts = unsafe { mem::zeroed() };
        raw.delta = opts.delta;
        raw.delta_label = self.opt_str(opts.delta_label.as_deref());
        raw.spark = if opts.spark.len() >= 2 {
            opts.spark.as_ptr()
        } else {
            std::ptr::null()
        };
        raw.spark_count = if opts.spark.len() >= 2 {
            opts.spark.len() as i32
        } else {
            0
        };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.width = opts.width.raw();
        raw.lower_is_better = opts.lower_is_better;
        let label = self.arena.cstr(label);
        let value = self.arena.cstr(value);
        unsafe { sys::cui_metric_ex(self.raw, label, value, &raw) };
    }

    /// One entry of a timeline; the connector line joins consecutive items.
    pub fn timeline_item(&mut self, title: &str, opts: TimelineOpts) {
        let mut raw: sys::cui_timeline_opts = unsafe { mem::zeroed() };
        raw.time = self.opt_str(opts.time.as_deref());
        raw.description = self.opt_str(opts.description.as_deref());
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.tone = opts.tone.raw();
        raw.last = opts.last;
        let title = self.arena.cstr(title);
        unsafe { sys::cui_timeline_item_ex(self.raw, title, &raw) };
    }

    /// An empty state; returns true when its action button is clicked.
    pub fn empty_state(&mut self, title: &str, opts: EmptyOpts) -> bool {
        let mut raw: sys::cui_empty_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.description = self.opt_str(opts.description.as_deref());
        raw.action = self.opt_str(opts.action.as_deref());
        let title = self.arena.cstr(title);
        unsafe { sys::cui_empty_state_ex(self.raw, title, &raw) }
    }

    /// A spinner; `size` is its height in points, `0.0` is 20.
    pub fn spinner(&mut self, size: f32, opts: SpinnerOpts) {
        let mut raw: sys::cui_spinner_opts = unsafe { mem::zeroed() };
        raw.style = opts.style.raw();
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        if let Some(track) = opts.track {
            raw.track = track.0;
        }
        unsafe { sys::cui_spinner_ex(self.raw, size, &raw) };
    }

    /// A loading placeholder block.
    pub fn skeleton(&mut self, width: Size, height: f32) {
        unsafe { sys::cui_skeleton(self.raw, width.raw(), height) };
    }

    /// A group of skeletons that share one shimmer, so they pulse together.
    pub fn skeleton_group<F: FnOnce(&mut Ui)>(&mut self, opts: SkeletonGroupOpts, f: F) {
        let mut raw: sys::cui_skeleton_group_opts = unsafe { mem::zeroed() };
        raw.dither = opts.dither;
        raw.width = opts.width.raw();
        raw.gap = opts.gap;
        unsafe { sys::cui_skeleton_group_begin_ex(self.raw, &raw) };
        let _guard = crate::nav::EndGuard(sys::cui_skeleton_group_end, self.raw);
        f(self);
    }

    /// One of five small animated loaders.
    pub fn loader(&mut self, opts: LoaderOpts) {
        let mut raw: sys::cui_loader_opts = unsafe { mem::zeroed() };
        raw.style = opts.style.raw();
        raw.size = opts.size;
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        unsafe { sys::cui_loader_ex(self.raw, &raw) };
    }
}

/// The loader animation. Mirrors `cui_loader_style`.
#[derive(Clone, Copy, Debug, Default)]
pub enum LoaderStyle {
    #[default]
    Dots,
    Bars,
    Pulse,
    Orbit,
    Grid,
}

impl LoaderStyle {
    fn raw(self) -> sys::cui_loader_style {
        match self {
            LoaderStyle::Dots => sys::cui_loader_style_CUI_LOADER_DOTS,
            LoaderStyle::Bars => sys::cui_loader_style_CUI_LOADER_BARS,
            LoaderStyle::Pulse => sys::cui_loader_style_CUI_LOADER_PULSE,
            LoaderStyle::Orbit => sys::cui_loader_style_CUI_LOADER_ORBIT,
            LoaderStyle::Grid => sys::cui_loader_style_CUI_LOADER_GRID,
        }
    }
}

/// Options for `loader`. Mirrors `cui_loader_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LoaderOpts {
    style: LoaderStyle,
    size: f32,
    color: Option<Color>,
}

impl LoaderOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn style(mut self, style: LoaderStyle) -> Self {
        self.style = style;
        self
    }

    /// `0.0` uses the theme size.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Options for `skeleton_group`. Mirrors `cui_skeleton_group_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SkeletonGroupOpts {
    dither: bool,
    width: Size,
    gap: f32,
}

impl SkeletonGroupOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Dots with a band of brighter dots passing over them.
    pub fn dither(mut self, dither: bool) -> Self {
        self.dither = dither;
        self
    }

    /// CUI defaults to fill.
    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Between the blocks built inside; CUI defaults to 8.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}
