use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::feedback::Tone;
use crate::layout::TextAlign;
use crate::ui::{ControlSize, Size, Ui};

/// What a radial gauge looks like. Mirrors `cui_gauge_style`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GaugeStyle {
    /// Segments when bands are given, the arc otherwise.
    #[default]
    Auto,
    Arc,
    Segments,
    Ring,
}

impl GaugeStyle {
    fn raw(self) -> sys::cui_gauge_style {
        match self {
            GaugeStyle::Auto => sys::cui_gauge_style_CUI_GAUGE_AUTO,
            GaugeStyle::Arc => sys::cui_gauge_style_CUI_GAUGE_ARC,
            GaugeStyle::Segments => sys::cui_gauge_style_CUI_GAUGE_SEGMENTS,
            GaugeStyle::Ring => sys::cui_gauge_style_CUI_GAUGE_RING,
        }
    }
}

/// A colored stretch of the gauge's arc, from the band before it up to `to`.
/// Mirrors `cui_gauge_band`.
#[derive(Clone, Debug, Default)]
pub struct GaugeBand {
    pub to: f32,
    pub tone: Tone,
    /// Shown as a chip while the value is in this band; segments style only.
    pub name: Option<String>,
}

impl GaugeBand {
    pub fn new(to: f32, tone: Tone) -> Self {
        Self {
            to,
            tone,
            name: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// Options for `radial_gauge`. Mirrors `cui_radial_gauge_opts`.
#[derive(Clone, Debug)]
pub struct RadialGaugeOpts {
    label: Option<String>,
    format: Option<String>,
    unit: Option<String>,
    size: f32,
    sweep: f32,
    bands: Vec<GaugeBand>,
    ticks: i32,
    target: f32,
    show_target: bool,
    no_needle: bool,
    style: GaugeStyle,
    detail: Option<String>,
    color: Option<Color>,
}

impl Default for RadialGaugeOpts {
    fn default() -> Self {
        Self {
            label: None,
            format: None,
            unit: None,
            size: 0.0,
            sweep: 0.0,
            bands: Vec::new(),
            ticks: 0,
            target: 0.0,
            show_target: false,
            no_needle: false,
            style: GaugeStyle::Auto,
            detail: None,
            color: None,
        }
    }
}

impl RadialGaugeOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Text under the value.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A `printf` format for the value; the default shortens large numbers.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Smaller, muted text after the value.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Width in points; `0.0` keeps the default of 200 and the height follows
    /// the sweep.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Degrees of arc, `0.0` for 270.
    pub fn sweep(mut self, sweep: f32) -> Self {
        self.sweep = sweep;
        self
    }

    pub fn bands(mut self, bands: impl IntoIterator<Item = GaugeBand>) -> Self {
        self.bands = bands.into_iter().collect();
        self
    }

    /// `-1` hides the min and max labels at the ends of the arc.
    pub fn ticks(mut self, ticks: i32) -> Self {
        self.ticks = ticks;
        self
    }

    /// A marker on the arc, shown with `show_target`.
    pub fn target(mut self, target: f32) -> Self {
        self.target = target;
        self.show_target = true;
        self
    }

    pub fn no_needle(mut self, no_needle: bool) -> Self {
        self.no_needle = no_needle;
        self
    }

    pub fn style(mut self, style: GaugeStyle) -> Self {
        self.style = style;
        self
    }

    /// A muted line under the gauge, e.g. "190 of 500 GB".
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// The value's color; unset uses the band the value is in, else the accent.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Options for `knob`. Mirrors `cui_knob_opts`.
#[derive(Clone, Debug)]
pub struct KnobOpts {
    label: Option<String>,
    format: Option<String>,
    unit: Option<String>,
    size: f32,
    step: f32,
    reset: f32,
    bipolar: bool,
    log_scale: bool,
    hide_value: bool,
    disabled: bool,
    color: Option<Color>,
}

impl Default for KnobOpts {
    fn default() -> Self {
        Self {
            label: None,
            format: None,
            unit: None,
            size: 0.0,
            step: 0.0,
            reset: 0.0,
            bipolar: false,
            log_scale: false,
            hide_value: false,
            disabled: false,
            color: None,
        }
    }
}

impl KnobOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Text under the knob; unset repeats the id.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A `printf` format for the value; the default is `"%.0f"`.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Diameter in points; `0.0` keeps the default of 48.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// `0.0` is continuous; the keys then move 1% of the range.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Double-click value; the default is 0, clamped to the range.
    pub fn reset(mut self, reset: f32) -> Self {
        self.reset = reset;
        self
    }

    /// The arc grows from the middle: pan, EQ gain.
    pub fn bipolar(mut self, bipolar: bool) -> Self {
        self.bipolar = bipolar;
        self
    }

    /// Equal turns multiply the value; the minimum must be above zero.
    pub fn log_scale(mut self, log_scale: bool) -> Self {
        self.log_scale = log_scale;
        self
    }

    pub fn hide_value(mut self, hide_value: bool) -> Self {
        self.hide_value = hide_value;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Options for `fader`. Mirrors `cui_fader_opts`.
#[derive(Clone, Debug)]
pub struct FaderOpts {
    label: Option<String>,
    format: Option<String>,
    unit: Option<String>,
    length: f32,
    horizontal: bool,
    step: f32,
    reset: f32,
    ticks: Vec<f32>,
    meter: Vec<f32>,
    hide_value: bool,
    disabled: bool,
}

impl Default for FaderOpts {
    fn default() -> Self {
        Self {
            label: None,
            format: None,
            unit: None,
            length: 0.0,
            horizontal: false,
            step: 0.0,
            reset: 0.0,
            ticks: Vec::new(),
            meter: Vec::new(),
            hide_value: false,
            disabled: false,
        }
    }
}

impl FaderOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Text under a vertical fader, before a horizontal one; unset repeats the
    /// id.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A `printf` format for the value; the default is `"%.1f"`.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Track length in points; `0.0` keeps the default of 160.
    pub fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }

    /// The track runs left to right, with the label before it.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Double-click value; the default is 0, clamped to the range.
    pub fn reset(mut self, reset: f32) -> Self {
        self.reset = reset;
        self
    }

    /// Values to mark and label beside the track, e.g. dB marks.
    pub fn ticks(mut self, ticks: impl IntoIterator<Item = f32>) -> Self {
        self.ticks = ticks.into_iter().collect();
        self
    }

    /// Linear sample peaks, one per channel, for a level meter beside the
    /// track.
    pub fn meter(mut self, meter: impl IntoIterator<Item = f32>) -> Self {
        self.meter = meter.into_iter().collect();
        self
    }

    pub fn hide_value(mut self, hide_value: bool) -> Self {
        self.hide_value = hide_value;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Options for `level_meter`. Mirrors `cui_level_meter_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LevelMeterOpts {
    min_db: f32,
    max_db: f32,
    length: f32,
    thickness: f32,
    horizontal: bool,
    scale: bool,
    segmented: bool,
    hold: f32,
    decay: f32,
}

impl LevelMeterOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The bottom of the scale; `0.0` keeps -60 dB.
    pub fn min_db(mut self, min_db: f32) -> Self {
        self.min_db = min_db;
        self
    }

    /// The top of the scale; `0.0` keeps +6 dB.
    pub fn max_db(mut self, max_db: f32) -> Self {
        self.max_db = max_db;
        self
    }

    /// Bar length in points; `0.0` keeps the default of 160.
    pub fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }

    /// Each channel's bar width; `0.0` keeps the default of 6.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// Bars run left to right instead of bottom to top.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// dB labels beside the bars.
    pub fn scale(mut self, scale: bool) -> Self {
        self.scale = scale;
        self
    }

    /// LED segments instead of a solid bar.
    pub fn segmented(mut self, segmented: bool) -> Self {
        self.segmented = segmented;
        self
    }

    /// Peak hold in seconds; `0.0` keeps 1.5, negative drops it.
    pub fn hold(mut self, hold: f32) -> Self {
        self.hold = hold;
        self
    }

    /// Fall rate in dB per second; `0.0` keeps 20.
    pub fn decay(mut self, decay: f32) -> Self {
        self.decay = decay;
        self
    }
}

/// Options for `readout`. Mirrors `cui_readout_opts`.
#[derive(Clone, Debug)]
pub struct ReadoutOpts {
    unit: Option<String>,
    detail: Option<String>,
    size: ControlSize,
    tone: Tone,
    accent: bool,
    align: TextAlign,
    width: Size,
}

impl Default for ReadoutOpts {
    fn default() -> Self {
        Self {
            unit: None,
            detail: None,
            size: ControlSize::Md,
            tone: Tone::Neutral,
            accent: false,
            align: TextAlign::Start,
            width: Size::Fit,
        }
    }
}

impl ReadoutOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Smaller, muted text after the value.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// A muted line of context under the value.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The value in the accent color.
    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// Options for `dot_display`. Mirrors `cui_dot_display_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DotDisplayOpts {
    pitch: f32,
    color: Option<Color>,
    accent: bool,
    no_dim: bool,
    marquee: bool,
    align: TextAlign,
    width: Size,
}

impl DotDisplayOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Distance between dot centers in points; `0.0` keeps the default of 4.
    pub fn pitch(mut self, pitch: f32) -> Self {
        self.pitch = pitch;
        self
    }

    /// Lit dots in this color instead of the foreground.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Lit dots in the accent color.
    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }

    /// Hides the dim unlit dots.
    pub fn no_dim(mut self, no_dim: bool) -> Self {
        self.no_dim = no_dim;
        self
    }

    /// Scrolls text wider than the box instead of shrinking it.
    pub fn marquee(mut self, marquee: bool) -> Self {
        self.marquee = marquee;
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

impl Ui<'_> {
    /// An arc, segments or a ring up to `value` between `min` and `max`.
    pub fn radial_gauge(
        &mut self,
        id: &str,
        value: f32,
        min: f32,
        max: f32,
        opts: RadialGaugeOpts,
    ) {
        let mut raw: sys::cui_radial_gauge_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.format = self.opt_str(opts.format.as_deref());
        raw.unit = self.opt_str(opts.unit.as_deref());
        raw.size = opts.size;
        raw.sweep = opts.sweep;
        raw.ticks = opts.ticks;
        raw.target = opts.target;
        raw.show_target = opts.show_target;
        raw.no_needle = opts.no_needle;
        raw.style = opts.style.raw();
        raw.detail = self.opt_str(opts.detail.as_deref());
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        if !opts.bands.is_empty() {
            let mut bands = Vec::with_capacity(opts.bands.len());
            for band in &opts.bands {
                bands.push(sys::cui_gauge_band {
                    to: band.to,
                    tone: band.tone.raw(),
                    name: self.opt_str(band.name.as_deref()),
                });
            }
            raw.band_count = bands.len() as i32;
            raw.bands = self.arena.keep(bands);
        }
        let id = self.arena.cstr(id);
        unsafe { sys::cui_radial_gauge_ex(self.raw, id, value, min, max, &raw) };
    }

    /// A dial; dragging turns it and the keys step it. Returns true when the
    /// value changed.
    pub fn knob(&mut self, id: &str, value: &mut f32, min: f32, max: f32, opts: KnobOpts) -> bool {
        let mut raw: sys::cui_knob_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.format = self.opt_str(opts.format.as_deref());
        raw.unit = self.opt_str(opts.unit.as_deref());
        raw.size = opts.size;
        raw.step = opts.step;
        raw.reset = opts.reset;
        raw.bipolar = opts.bipolar;
        raw.log_scale = opts.log_scale;
        raw.hide_value = opts.hide_value;
        raw.disabled = opts.disabled;
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        let id = self.arena.cstr(id);
        unsafe { sys::cui_knob_ex(self.raw, id, value, min, max, &raw) }
    }

    /// A track with a handle, vertical or horizontal, with optional tick marks
    /// and a level meter beside it. Returns true when the value changed.
    pub fn fader(
        &mut self,
        id: &str,
        value: &mut f32,
        min: f32,
        max: f32,
        opts: FaderOpts,
    ) -> bool {
        let mut raw: sys::cui_fader_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.format = self.opt_str(opts.format.as_deref());
        raw.unit = self.opt_str(opts.unit.as_deref());
        raw.length = opts.length;
        raw.horizontal = opts.horizontal;
        raw.step = opts.step;
        raw.reset = opts.reset;
        raw.hide_value = opts.hide_value;
        raw.disabled = opts.disabled;
        if !opts.ticks.is_empty() {
            raw.tick_count = opts.ticks.len() as i32;
            raw.ticks = self.arena.keep(opts.ticks.clone());
        }
        if !opts.meter.is_empty() {
            raw.meter_channels = opts.meter.len() as i32;
            raw.meter = self.arena.keep(opts.meter.clone());
        }
        let id = self.arena.cstr(id);
        unsafe { sys::cui_fader_ex(self.raw, id, value, min, max, &raw) }
    }

    /// Bars that jump to each new peak and fall back, with a held peak mark and
    /// a clip light. Returns true when the clip light was cleared.
    pub fn level_meter(&mut self, id: &str, levels: &[f32], opts: LevelMeterOpts) -> bool {
        let mut raw: sys::cui_level_meter_opts = unsafe { mem::zeroed() };
        raw.min_db = opts.min_db;
        raw.max_db = opts.max_db;
        raw.length = opts.length;
        raw.thickness = opts.thickness;
        raw.horizontal = opts.horizontal;
        raw.scale = opts.scale;
        raw.segmented = opts.segmented;
        raw.hold = opts.hold;
        raw.decay = opts.decay;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_level_meter_ex(self.raw, id, levels.as_ptr(), levels.len() as i32, &raw) }
    }

    /// One figure as an instrument shows it: a label, the value in the
    /// monospaced font with its unit, and a muted line under it.
    pub fn readout(&mut self, label: &str, value: &str, opts: ReadoutOpts) {
        let mut raw: sys::cui_readout_opts = unsafe { mem::zeroed() };
        raw.unit = self.opt_str(opts.unit.as_deref());
        raw.detail = self.opt_str(opts.detail.as_deref());
        raw.size = opts.size.raw();
        raw.tone = opts.tone.raw();
        raw.accent = opts.accent;
        raw.align = opts.align.raw();
        raw.width = opts.width.raw();
        let label = self.arena.cstr(label);
        let value = self.arena.cstr(value);
        unsafe { sys::cui_readout_ex(self.raw, label, value, &raw) };
    }

    /// Text drawn with a 5 by 7 dot font, for clocks and counters.
    pub fn dot_display(&mut self, text: &str, opts: DotDisplayOpts) {
        let mut raw: sys::cui_dot_display_opts = unsafe { mem::zeroed() };
        raw.pitch = opts.pitch;
        raw.accent = opts.accent;
        raw.no_dim = opts.no_dim;
        raw.marquee = opts.marquee;
        raw.align = opts.align.raw();
        raw.width = opts.width.raw();
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        let text = self.arena.cstr(text);
        unsafe { sys::cui_dot_display_ex(self.raw, text, &raw) };
    }
}
