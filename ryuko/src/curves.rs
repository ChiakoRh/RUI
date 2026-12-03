use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::ui::{Size, Ui, WellEvent};

/// How the segment leaving a key is drawn. Mirrors `cui_curve_mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurveMode {
    /// Automatic tangents, flat at the ends and at peaks, no overshoot.
    #[default]
    Smooth,
    /// The key's own handles.
    Free,
    /// A straight line to the next key.
    Linear,
    /// Holds this value until the next key.
    Step,
}

impl CurveMode {
    pub(crate) fn raw(self) -> sys::cui_curve_mode {
        match self {
            CurveMode::Smooth => sys::cui_curve_mode_CUI_CURVE_SMOOTH,
            CurveMode::Free => sys::cui_curve_mode_CUI_CURVE_FREE,
            CurveMode::Linear => sys::cui_curve_mode_CUI_CURVE_LINEAR,
            CurveMode::Step => sys::cui_curve_mode_CUI_CURVE_STEP,
        }
    }

    pub(crate) fn from_raw(mode: u8) -> Self {
        match mode as i32 {
            sys::cui_curve_mode_CUI_CURVE_FREE => CurveMode::Free,
            sys::cui_curve_mode_CUI_CURVE_LINEAR => CurveMode::Linear,
            sys::cui_curve_mode_CUI_CURVE_STEP => CurveMode::Step,
            _ => CurveMode::Smooth,
        }
    }
}

/// A keyframe on a curve. Mirrors `cui_curve_key`; the handles are relative to
/// the key and only used by `CurveMode::Free`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveKey {
    pub x: f32,
    pub y: f32,
    pub in_dx: f32,
    pub in_dy: f32,
    pub out_dx: f32,
    pub out_dy: f32,
    pub mode: CurveMode,
}

impl CurveKey {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            in_dx: 0.0,
            in_dy: 0.0,
            out_dx: 0.0,
            out_dy: 0.0,
            mode: CurveMode::Smooth,
        }
    }

    pub fn mode(mut self, mode: CurveMode) -> Self {
        self.mode = mode;
        self
    }

    pub(crate) fn raw(self) -> sys::cui_curve_key {
        sys::cui_curve_key {
            x: self.x,
            y: self.y,
            in_dx: self.in_dx,
            in_dy: self.in_dy,
            out_dx: self.out_dx,
            out_dy: self.out_dy,
            mode: self.mode.raw() as u8,
        }
    }

    pub(crate) fn from_raw(raw: &sys::cui_curve_key) -> Self {
        Self {
            x: raw.x,
            y: raw.y,
            in_dx: raw.in_dx,
            in_dy: raw.in_dy,
            out_dx: raw.out_dx,
            out_dy: raw.out_dy,
            mode: CurveMode::from_raw(raw.mode),
        }
    }
}

/// Options for `curve_editor`. Mirrors `cui_curve_opts`; the selected index is
/// a separate argument.
#[derive(Clone, Debug)]
pub struct CurveOpts {
    x_min: f32,
    x_max: f32,
    y_min: f32,
    y_max: f32,
    width: Size,
    height: f32,
    x_format: Option<String>,
    y_format: Option<String>,
    x_label: Option<String>,
    y_label: Option<String>,
    snap: bool,
    show_playhead: bool,
    playhead: f32,
}

impl Default for CurveOpts {
    fn default() -> Self {
        Self {
            x_min: 0.0,
            x_max: 0.0,
            y_min: 0.0,
            y_max: 0.0,
            width: Size::Fill,
            height: 0.0,
            x_format: None,
            y_format: None,
            x_label: None,
            y_label: None,
            snap: false,
            show_playhead: false,
            playhead: 0.0,
        }
    }
}

impl CurveOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The plotted range; both zero plots `0..1`.
    pub fn x_range(mut self, min: f32, max: f32) -> Self {
        self.x_min = min;
        self.x_max = max;
        self
    }

    /// The plotted range; both zero plots `0..1`. Leave room for overshoot.
    pub fn y_range(mut self, min: f32, max: f32) -> Self {
        self.y_min = min;
        self.y_max = max;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Plot height in points; `0.0` keeps the default of 220.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn x_format(mut self, format: impl Into<String>) -> Self {
        self.x_format = Some(format.into());
        self
    }

    pub fn y_format(mut self, format: impl Into<String>) -> Self {
        self.y_format = Some(format.into());
        self
    }

    pub fn x_label(mut self, label: impl Into<String>) -> Self {
        self.x_label = Some(label.into());
        self
    }

    pub fn y_label(mut self, label: impl Into<String>) -> Self {
        self.y_label = Some(label.into());
        self
    }

    /// Drags always snap to the grid; otherwise Shift does.
    pub fn snap(mut self, snap: bool) -> Self {
        self.snap = snap;
        self
    }

    /// A marker at x = `playhead`.
    pub fn playhead(mut self, playhead: f32) -> Self {
        self.playhead = playhead;
        self.show_playhead = true;
        self
    }
}

/// What the curve editor did this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct CurveResult {
    pub changed: bool,
    /// Index of the key added this frame.
    pub added: Option<usize>,
    /// The index the removed key had.
    pub removed: Option<usize>,
    pub selected: Option<usize>,
    pub hovered: bool,
    pub hover_x: f32,
    pub hover_y: f32,
}

/// A color stop on a gradient. Mirrors `cui_gradient_stop`.
#[derive(Clone, Copy, Debug)]
pub struct GradientStop {
    pub pos: f32,
    pub color: Color,
}

impl Default for GradientStop {
    fn default() -> Self {
        Self {
            pos: 0.0,
            color: Color::TRANSPARENT,
        }
    }
}

impl GradientStop {
    pub fn new(pos: f32, color: Color) -> Self {
        Self { pos, color }
    }
}

/// Options for `gradient_editor`. Mirrors `cui_gradient_opts`; the selected
/// index is a separate argument.
#[derive(Clone, Copy, Debug)]
pub struct GradientOpts {
    width: Size,
    height: f32,
}

impl Default for GradientOpts {
    fn default() -> Self {
        Self {
            width: Size::Fill,
            height: 0.0,
        }
    }
}

impl GradientOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Ramp height in points; `0.0` keeps the default of 28.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// What the gradient editor did this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct GradientResult {
    pub changed: bool,
    pub added: Option<usize>,
    pub removed: Option<usize>,
    pub selected: Option<usize>,
}

/// The built-in track of `gradient_slider`. Mirrors `cui_gradient_track`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GradientTrack {
    #[default]
    Hue,
    Temperature,
    Opacity,
}

impl GradientTrack {
    fn raw(self) -> sys::cui_gradient_track {
        match self {
            GradientTrack::Hue => sys::cui_gradient_track_CUI_GRADIENT_HUE,
            GradientTrack::Temperature => sys::cui_gradient_track_CUI_GRADIENT_TEMPERATURE,
            GradientTrack::Opacity => sys::cui_gradient_track_CUI_GRADIENT_OPACITY,
        }
    }
}

/// Options for `gradient_slider`. Mirrors `cui_gradient_slider_opts`; the color
/// under the thumb is a separate out-pointer.
#[derive(Clone, Debug)]
pub struct GradientSliderOpts {
    track: GradientTrack,
    stops: Vec<GradientStop>,
    color: Option<Color>,
    step: f32,
    format: Option<String>,
    value: Option<String>,
    swatch: bool,
    tool: Option<String>,
    tool_tooltip: Option<String>,
    tool_on: bool,
    plain: bool,
    disabled: bool,
}

impl Default for GradientSliderOpts {
    fn default() -> Self {
        Self {
            track: GradientTrack::Hue,
            stops: Vec::new(),
            color: None,
            step: 0.0,
            format: None,
            value: None,
            swatch: false,
            tool: None,
            tool_tooltip: None,
            tool_on: false,
            plain: false,
            disabled: false,
        }
    }
}

impl GradientSliderOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The built-in track; ignored when `stops` are set.
    pub fn track(mut self, track: GradientTrack) -> Self {
        self.track = track;
        self
    }

    /// Your own track, positions `0..1`.
    pub fn stops(mut self, stops: impl IntoIterator<Item = GradientStop>) -> Self {
        self.stops = stops.into_iter().collect();
        self
    }

    /// Opacity track: the color it fades in; unset uses the accent.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Snap to multiples of `step` from the minimum; zero is continuous.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Text at the right of the label instead of the formatted value.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// A dot in the color under the thumb after the track.
    pub fn swatch(mut self, swatch: bool) -> Self {
        self.swatch = swatch;
        self
    }

    /// A button after the track; a click reports `WellEvent::action`.
    pub fn tool(mut self, icon: impl Into<String>) -> Self {
        self.tool = Some(icon.into());
        self
    }

    pub fn tool_tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tool_tooltip = Some(tooltip.into());
        self
    }

    pub fn tool_on(mut self, tool_on: bool) -> Self {
        self.tool_on = tool_on;
        self
    }

    /// No well around it.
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
    /// Keyframes on a plot. Edits `keys` in place up to `count` entries and
    /// writes the new count back; `capacity` is `keys.len()`.
    pub fn curve_editor(
        &mut self,
        id: &str,
        keys: &mut [CurveKey],
        count: &mut usize,
        selected: Option<&mut i32>,
        opts: CurveOpts,
    ) -> CurveResult {
        let mut raw = Vec::with_capacity(keys.len());
        for key in keys.iter() {
            raw.push(key.raw());
        }
        let mut raw_count = (*count).min(keys.len()) as i32;

        let mut raw_opts: sys::cui_curve_opts = unsafe { mem::zeroed() };
        raw_opts.x_min = opts.x_min;
        raw_opts.x_max = opts.x_max;
        raw_opts.y_min = opts.y_min;
        raw_opts.y_max = opts.y_max;
        raw_opts.width = opts.width.raw();
        raw_opts.height = opts.height;
        raw_opts.x_format = self.opt_str(opts.x_format.as_deref());
        raw_opts.y_format = self.opt_str(opts.y_format.as_deref());
        raw_opts.x_label = self.opt_str(opts.x_label.as_deref());
        raw_opts.y_label = self.opt_str(opts.y_label.as_deref());
        raw_opts.snap = opts.snap;
        raw_opts.show_playhead = opts.show_playhead;
        raw_opts.playhead = opts.playhead;
        raw_opts.selected = match selected {
            Some(selected) => selected as *mut i32,
            None => std::ptr::null_mut(),
        };

        let id = self.arena.cstr(id);
        let result = unsafe {
            sys::cui_curve_editor_ex(
                self.raw,
                id,
                raw.as_mut_ptr(),
                &mut raw_count,
                keys.len() as i32,
                &raw_opts,
            )
        };
        *count = raw_count.max(0) as usize;
        for (key, raw) in keys.iter_mut().zip(raw.iter()) {
            *key = CurveKey::from_raw(raw);
        }
        CurveResult {
            changed: result.changed,
            added: index(result.added),
            removed: index(result.removed),
            selected: index(result.selected),
            hovered: result.hovered,
            hover_x: result.hover_x,
            hover_y: result.hover_y,
        }
    }

    /// A color ramp with its stops underneath. Edits `stops` in place up to
    /// `count` entries and writes the new count back.
    pub fn gradient_editor(
        &mut self,
        id: &str,
        stops: &mut [GradientStop],
        count: &mut usize,
        selected: Option<&mut i32>,
        opts: GradientOpts,
    ) -> GradientResult {
        let mut raw = Vec::with_capacity(stops.len());
        for stop in stops.iter() {
            raw.push(sys::cui_gradient_stop {
                pos: stop.pos,
                color: stop.color.0,
            });
        }
        let mut raw_count = (*count).min(stops.len()) as i32;

        let mut raw_opts: sys::cui_gradient_opts = unsafe { mem::zeroed() };
        raw_opts.width = opts.width.raw();
        raw_opts.height = opts.height;
        raw_opts.selected = match selected {
            Some(selected) => selected as *mut i32,
            None => std::ptr::null_mut(),
        };

        let id = self.arena.cstr(id);
        let result = unsafe {
            sys::cui_gradient_editor_ex(
                self.raw,
                id,
                raw.as_mut_ptr(),
                &mut raw_count,
                stops.len() as i32,
                &raw_opts,
            )
        };
        *count = raw_count.max(0) as usize;
        for (stop, raw) in stops.iter_mut().zip(raw.iter()) {
            stop.pos = raw.pos;
            stop.color = Color(raw.color);
        }
        GradientResult {
            changed: result.changed,
            added: index(result.added),
            removed: index(result.removed),
            selected: index(result.selected),
        }
    }

    /// A slider over a hue wheel, a temperature ramp, an opacity fade or your
    /// own stops. `color_out` receives the color under the thumb.
    pub fn gradient_slider(
        &mut self,
        label: &str,
        value: &mut f32,
        min: f32,
        max: f32,
        color_out: Option<&mut Color>,
        opts: GradientSliderOpts,
    ) -> WellEvent {
        let mut raw: sys::cui_gradient_slider_opts = unsafe { mem::zeroed() };
        raw.track = opts.track.raw();
        if !opts.stops.is_empty() {
            let stops: Vec<sys::cui_gradient_stop> = opts
                .stops
                .iter()
                .map(|stop| sys::cui_gradient_stop {
                    pos: stop.pos,
                    color: stop.color.0,
                })
                .collect();
            raw.stop_count = stops.len() as i32;
            raw.stops = self.arena.keep(stops);
        }
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        raw.step = opts.step;
        raw.format = self.opt_str(opts.format.as_deref());
        raw.value = self.opt_str(opts.value.as_deref());
        raw.swatch = opts.swatch;
        raw.tool = self.opt_str(opts.tool.as_deref());
        raw.tool_tooltip = self.opt_str(opts.tool_tooltip.as_deref());
        raw.tool_on = opts.tool_on;
        raw.plain = opts.plain;
        raw.disabled = opts.disabled;

        let mut color = sys::cui_color {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        };
        raw.color_out = match color_out {
            Some(_) => &mut color,
            None => std::ptr::null_mut(),
        };
        let label = self.arena.cstr(label);
        let flags = unsafe { sys::cui_gradient_slider_ex(self.raw, label, value, min, max, &raw) };
        if let Some(out) = color_out {
            *out = Color(color);
        }
        WellEvent::from_raw(flags)
    }
}

/// The curve's value at `x`, exactly what the editor draws.
pub fn curve_eval(keys: &[CurveKey], x: f32) -> f32 {
    let raw: Vec<sys::cui_curve_key> = keys.iter().map(|key| key.raw()).collect();
    unsafe { sys::cui_curve_eval(raw.as_ptr(), raw.len() as i32, x) }
}

/// The color at `t`, exactly what the ramp shows.
pub fn gradient_eval(stops: &[GradientStop], t: f32) -> Color {
    let raw: Vec<sys::cui_gradient_stop> = stops
        .iter()
        .map(|stop| sys::cui_gradient_stop {
            pos: stop.pos,
            color: stop.color.0,
        })
        .collect();
    Color(unsafe { sys::cui_gradient_eval(raw.as_ptr(), raw.len() as i32, t) })
}

fn index(value: i32) -> Option<usize> {
    if value < 0 {
        None
    } else {
        Some(value as usize)
    }
}
