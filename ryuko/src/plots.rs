use std::ffi::c_int;
use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::charts::Series;
use crate::feedback::Tone;
use crate::forms::Date;
use crate::ui::{Size, Ui};
use crate::viz::VizItem;

fn some_index(value: c_int) -> Option<usize> {
    usize::try_from(value).ok()
}

/// What the numbers on an axis stand for. Mirrors `cui_axis_units`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AxisUnits {
    #[default]
    Number,
    /// Hours shown as a time of day: 12.25 is 12:15.
    Hours,
}

impl AxisUnits {
    pub(crate) fn raw(self) -> sys::cui_axis_units {
        match self {
            AxisUnits::Number => sys::cui_axis_units_CUI_AXIS_NUMBER,
            AxisUnits::Hours => sys::cui_axis_units_CUI_AXIS_HOURS,
        }
    }
}

/// Options for `waffle`. Mirrors `cui_waffle_opts`.
#[derive(Default)]
pub struct WaffleOpts {
    cell: f32,
    columns: i32,
    rows: i32,
    format: Option<String>,
}

impl WaffleOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Size of a square in points; `0.0` keeps the default of 18.
    pub fn cell(mut self, cell: f32) -> Self {
        self.cell = cell;
        self
    }

    /// Squares per row, at most 60; `0` keeps the default of 10.
    pub fn columns(mut self, columns: i32) -> Self {
        self.columns = columns;
        self
    }

    /// Rows of squares, at most 60; `0` keeps the default of 10.
    pub fn rows(mut self, rows: i32) -> Self {
        self.rows = rows;
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }
}

/// Options for `split_bar`. Mirrors `cui_split_bar_opts`.
#[derive(Default)]
pub struct SplitBarOpts {
    width: Option<Size>,
    height: f32,
    format: Option<String>,
    no_legend: bool,
}

impl SplitBarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Drops the legend under the bar.
    pub fn no_legend(mut self, no_legend: bool) -> Self {
        self.no_legend = no_legend;
        self
    }
}

/// One period of a candlestick chart. Mirrors `cui_candle`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Candle {
    pub open: f32,
    pub high: f32,
    pub low: f32,
    pub close: f32,
    /// Drawn as a bar under the candle; `0.0` for none.
    pub volume: f32,
}

impl Candle {
    pub fn new(open: f32, high: f32, low: f32, close: f32) -> Self {
        Self {
            open,
            high,
            low,
            close,
            volume: 0.0,
        }
    }

    pub fn volume(mut self, volume: f32) -> Self {
        self.volume = volume;
        self
    }
}

/// Options for `candlestick`. Mirrors `cui_candlestick_opts`.
pub struct CandlestickOpts<'a> {
    raw: sys::cui_candlestick_opts,
    width: Option<Size>,
    height: f32,
    labels: Vec<String>,
    format: Option<String>,
    overlays: Vec<Series<'a>>,
}

impl Default for CandlestickOpts<'_> {
    fn default() -> Self {
        Self {
            raw: unsafe { mem::zeroed() },
            width: None,
            height: 0.0,
            labels: Vec::new(),
            format: None,
            overlays: Vec::new(),
        }
    }
}

impl<'a> CandlestickOpts<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// Height in points; `0.0` keeps the default of 320.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// One label per candle: the time axis and the tooltip.
    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// printf format for prices; the default is `"%.2f"`.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Lines drawn over the candles, such as moving averages.
    pub fn overlays(mut self, overlays: impl IntoIterator<Item = Series<'a>>) -> Self {
        self.overlays = overlays.into_iter().collect();
        self
    }

    /// Keeps the volume bars out even when candles carry volume.
    pub fn no_volume(mut self, no_volume: bool) -> Self {
        self.raw.no_volume = no_volume;
        self
    }

    /// Draws OHLC bars instead of candle bodies.
    pub fn ohlc(mut self, ohlc: bool) -> Self {
        self.raw.ohlc = ohlc;
        self
    }

    /// Colour of a rising period; the default is the success colour.
    pub fn up(mut self, up: Color) -> Self {
        self.raw.up = up.0;
        self
    }

    /// Colour of a falling period; the default is the danger colour.
    pub fn down(mut self, down: Color) -> Self {
        self.raw.down = down.0;
        self
    }
}

/// One series of a dot chart. Mirrors `cui_dot_series`.
pub struct DotSeries<'a> {
    values: &'a [f32],
    name: Option<&'a str>,
    accent: bool,
}

impl<'a> DotSeries<'a> {
    pub fn new(values: &'a [f32]) -> Self {
        Self {
            values,
            name: None,
            accent: false,
        }
    }

    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }
}

/// Options for `dot_chart`. Mirrors `cui_dot_chart_opts`.
#[derive(Default)]
pub struct DotChartOpts {
    width: Option<Size>,
    height: f32,
    x_min: f64,
    x_max: f64,
    x_units: AxisUnits,
    x_format: Option<String>,
    x_step: f64,
    min: f32,
    max: f32,
    format: Option<String>,
    unit: Option<String>,
    pitch: f32,
    no_grid: bool,
    no_axis: bool,
    no_readout: bool,
}

impl DotChartOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// The plot and its labels in points; `0.0` keeps the default of 200.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// What the first and last sample stand for; equal values mean 0 to count-1.
    pub fn x_range(mut self, x_min: f64, x_max: f64) -> Self {
        self.x_min = x_min;
        self.x_max = x_max;
        self
    }

    pub fn x_units(mut self, x_units: AxisUnits) -> Self {
        self.x_units = x_units;
        self
    }

    pub fn x_format(mut self, x_format: impl Into<String>) -> Self {
        self.x_format = Some(x_format.into());
        self
    }

    /// Spacing of the x labels in x units; `0.0` picks one that fits.
    pub fn x_step(mut self, x_step: f64) -> Self {
        self.x_step = x_step;
        self
    }

    /// Value range; equal values fit the largest stacked value.
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Distance between dot centres in points; `0.0` keeps the default of 6.
    pub fn pitch(mut self, pitch: f32) -> Self {
        self.pitch = pitch;
        self
    }

    /// Hides the dim dots of the empty grid.
    pub fn no_grid(mut self, no_grid: bool) -> Self {
        self.no_grid = no_grid;
        self
    }

    pub fn no_axis(mut self, no_axis: bool) -> Self {
        self.no_axis = no_axis;
        self
    }

    pub fn no_readout(mut self, no_readout: bool) -> Self {
        self.no_readout = no_readout;
        self
    }
}

/// What the pointer or the keyboard points at in a dot chart.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DotChartResult {
    pub hovered: Option<usize>,
    pub x: f64,
    pub value: f32,
    pub clicked: bool,
}

/// One series of a time histogram. Mirrors `cui_histogram_series`.
pub struct HistogramSeries<'a> {
    name: Option<&'a str>,
    counts: &'a [f32],
    tone: Tone,
}

impl<'a> HistogramSeries<'a> {
    pub fn new(counts: &'a [f32]) -> Self {
        Self {
            name: None,
            counts,
            tone: Tone::Neutral,
        }
    }

    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// Options for `time_histogram`. Mirrors `cui_time_histogram_opts`.
#[derive(Default)]
pub struct TimeHistogramOpts {
    width: Option<Size>,
    height: f32,
    utc: bool,
    start: f64,
    bucket_seconds: f64,
}

impl TimeHistogramOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// Height in points; `0.0` keeps the default of 140.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Labels the times in UTC instead of local time.
    pub fn utc(mut self, utc: bool) -> Self {
        self.utc = utc;
        self
    }

    /// Unix seconds of the first bucket.
    pub fn start(mut self, start: f64) -> Self {
        self.start = start;
        self
    }

    /// Width of one bucket in seconds.
    pub fn bucket_seconds(mut self, seconds: f64) -> Self {
        self.bucket_seconds = seconds;
        self
    }
}

/// What a time histogram reports this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimeHistogramResult {
    pub selection_changed: bool,
    pub hovered: Option<usize>,
}

/// One service on an uptime board. Mirrors `cui_uptime_service`.
pub struct UptimeService<'a> {
    name: Option<&'a str>,
    days: &'a [f32],
}

impl<'a> UptimeService<'a> {
    /// `days` is oldest first: the fraction of the day it was up, 0..1, or
    /// negative for no data.
    pub fn new(days: &'a [f32]) -> Self {
        Self { name: None, days }
    }

    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }
}

/// Options for `uptime`. Mirrors `cui_uptime_opts`.
#[derive(Default)]
pub struct UptimeOpts {
    width: Option<Size>,
    last_day: Option<Date>,
}

impl UptimeOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// The date of the last value, used in the tooltips.
    pub fn last_day(mut self, last_day: Date) -> Self {
        self.last_day = Some(last_day);
        self
    }
}

/// The bar under the pointer in an uptime board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UptimeResult {
    pub service: Option<usize>,
    pub day: Option<usize>,
}

impl Ui<'_> {
    /// A 10 x 10 grid of squares split by share, with a legend.
    pub fn waffle(&mut self, id: &str, items: &[VizItem<'_>], opts: WaffleOpts) -> Option<usize> {
        let mut raw: sys::cui_waffle_opts = unsafe { mem::zeroed() };
        raw.cell = opts.cell;
        raw.columns = opts.columns;
        raw.rows = opts.rows;
        raw.format = self.opt_str(opts.format.as_deref());
        let items = self.viz_items(items);
        let id = self.arena.cstr(id);
        // SAFETY: the items and their labels live in the frame arena.
        let picked =
            unsafe { sys::cui_waffle_ex(self.raw, id, items.as_ptr(), items.len() as c_int, &raw) };
        some_index(picked)
    }

    /// One bar split into parts, with a legend of values and shares.
    pub fn split_bar(
        &mut self,
        id: &str,
        items: &[VizItem<'_>],
        opts: SplitBarOpts,
    ) -> Option<usize> {
        let mut raw: sys::cui_split_bar_opts = unsafe { mem::zeroed() };
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        raw.height = opts.height;
        raw.format = self.opt_str(opts.format.as_deref());
        raw.no_legend = opts.no_legend;
        let items = self.viz_items(items);
        let id = self.arena.cstr(id);
        // SAFETY: the items and their labels live in the frame arena.
        let picked = unsafe {
            sys::cui_split_bar_ex(self.raw, id, items.as_ptr(), items.len() as c_int, &raw)
        };
        some_index(picked)
    }

    /// A price chart with volume, zoom and a crosshair.
    pub fn candlestick(
        &mut self,
        id: &str,
        candles: &[Candle],
        opts: CandlestickOpts<'_>,
    ) -> Option<usize> {
        let mut raw = opts.raw;
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        raw.height = opts.height;
        raw.format = self.opt_str(opts.format.as_deref());
        if !opts.labels.is_empty() {
            let pointers: Vec<*const std::ffi::c_char> = opts
                .labels
                .iter()
                .map(|label| self.arena.cstr(label))
                .collect();
            raw.labels = self.arena.array(pointers).as_ptr();
        }
        let mut overlays = Vec::with_capacity(opts.overlays.len());
        for overlay in &opts.overlays {
            let mut entry: sys::cui_series = unsafe { mem::zeroed() };
            entry.name = self.opt_str(overlay.name);
            entry.values = overlay.values.as_ptr();
            entry.count = overlay.values.len() as c_int;
            if let Some(color) = overlay.color {
                entry.color = color.0;
            }
            overlays.push(entry);
        }
        if !overlays.is_empty() {
            raw.overlays = overlays.as_ptr();
            raw.overlay_count = overlays.len() as c_int;
        }
        let raw_candles: Vec<sys::cui_candle> = candles
            .iter()
            .map(|candle| sys::cui_candle {
                open: candle.open,
                high: candle.high,
                low: candle.low,
                close: candle.close,
                volume: candle.volume,
            })
            .collect();
        let id = self.arena.cstr(id);
        // SAFETY: the labels, overlays and candle array outlive the call.
        let picked = unsafe {
            sys::cui_candlestick_ex(
                self.raw,
                id,
                raw_candles.as_ptr(),
                raw_candles.len() as c_int,
                &raw,
            )
        };
        some_index(picked)
    }

    /// A grid of dots per sample, stacked by series.
    pub fn dot_chart(
        &mut self,
        id: &str,
        series: &[DotSeries<'_>],
        count: usize,
        opts: DotChartOpts,
    ) -> DotChartResult {
        let mut raw: sys::cui_dot_chart_opts = unsafe { mem::zeroed() };
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        raw.height = opts.height;
        raw.x_min = opts.x_min;
        raw.x_max = opts.x_max;
        raw.x_units = opts.x_units.raw();
        raw.x_format = self.opt_str(opts.x_format.as_deref());
        raw.x_step = opts.x_step;
        raw.min = opts.min;
        raw.max = opts.max;
        raw.format = self.opt_str(opts.format.as_deref());
        raw.unit = self.opt_str(opts.unit.as_deref());
        raw.pitch = opts.pitch;
        raw.no_grid = opts.no_grid;
        raw.no_axis = opts.no_axis;
        raw.no_readout = opts.no_readout;
        let mut raw_series = Vec::with_capacity(series.len());
        for item in series {
            let mut entry: sys::cui_dot_series = unsafe { mem::zeroed() };
            entry.values = item.values.as_ptr();
            entry.name = self.opt_str(item.name);
            entry.accent = item.accent;
            raw_series.push(entry);
        }
        let id = self.arena.cstr(id);
        // SAFETY: the series and their labels live in the frame arena.
        let result = unsafe {
            sys::cui_dot_chart_ex(
                self.raw,
                id,
                raw_series.as_ptr(),
                raw_series.len() as c_int,
                count as c_int,
                &raw,
            )
        };
        DotChartResult {
            hovered: some_index(result.hovered),
            x: result.x,
            value: result.value,
            clicked: result.clicked,
        }
    }

    /// Event counts over time, stacked by series, with drag selection.
    pub fn time_histogram(
        &mut self,
        id: &str,
        series: &[HistogramSeries<'_>],
        sel_start: &mut f64,
        sel_end: &mut f64,
        opts: TimeHistogramOpts,
    ) -> TimeHistogramResult {
        let mut raw: sys::cui_time_histogram_opts = unsafe { mem::zeroed() };
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        raw.height = opts.height;
        raw.utc = opts.utc;
        let start = opts.start;
        let bucket_seconds = opts.bucket_seconds;
        let buckets = series
            .iter()
            .map(|item| item.counts.len())
            .max()
            .unwrap_or(0);
        let mut raw_series = Vec::with_capacity(series.len());
        for item in series {
            let mut entry: sys::cui_histogram_series = unsafe { mem::zeroed() };
            entry.name = self.opt_str(item.name);
            entry.counts = item.counts.as_ptr();
            entry.tone = item.tone.raw();
            raw_series.push(entry);
        }
        let id = self.arena.cstr(id);
        // SAFETY: the series and their labels live in the frame arena.
        let result = unsafe {
            sys::cui_time_histogram_ex(
                self.raw,
                id,
                start,
                bucket_seconds,
                buckets as c_int,
                raw_series.as_ptr(),
                raw_series.len() as c_int,
                sel_start,
                sel_end,
                &raw,
            )
        };
        TimeHistogramResult {
            selection_changed: result.selection_changed,
            hovered: some_index(result.hovered),
        }
    }

    /// A status board: each service with its uptime and one bar per day.
    pub fn uptime(
        &mut self,
        id: &str,
        services: &[UptimeService<'_>],
        opts: UptimeOpts,
    ) -> UptimeResult {
        let mut raw: sys::cui_uptime_opts = unsafe { mem::zeroed() };
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        if let Some(last_day) = opts.last_day {
            raw.last_day = last_day.into();
        }
        let mut raw_services = Vec::with_capacity(services.len());
        for service in services {
            let mut entry: sys::cui_uptime_service = unsafe { mem::zeroed() };
            entry.name = self.opt_str(service.name);
            entry.days = service.days.as_ptr();
            entry.day_count = service.days.len() as c_int;
            raw_services.push(entry);
        }
        let id = self.arena.cstr(id);
        // SAFETY: the services and their names live in the frame arena.
        let result = unsafe {
            sys::cui_uptime_ex(
                self.raw,
                id,
                raw_services.as_ptr(),
                raw_services.len() as c_int,
                &raw,
            )
        };
        UptimeResult {
            service: some_index(result.service),
            day: some_index(result.day),
        }
    }
}
