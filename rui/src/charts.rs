use std::mem;

use rui_sys as sys;

use crate::canvas::Color;
use crate::ui::{Size, Ui};

/// One data series of a line or bar chart.
#[derive(Clone, Copy, Debug)]
pub struct Series<'a> {
    pub(crate) name: Option<&'a str>,
    pub(crate) values: &'a [f32],
    pub(crate) color: Option<Color>,
}

impl<'a> Series<'a> {
    pub fn new(values: &'a [f32]) -> Self {
        Self {
            name: None,
            values,
            color: None,
        }
    }

    /// Shown in the legend and in the hover tooltip.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    /// `None` uses the series palette.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Options for the chart widgets. Mirrors `cui_chart_opts`.
#[derive(Clone, Debug, Default)]
pub struct ChartOpts {
    width: Size,
    height: f32,
    labels: Vec<String>,
    area: bool,
    no_grid: bool,
    no_legend: bool,
    stacked: bool,
    smooth: bool,
    format: Option<String>,
    min: f32,
    max: f32,
    dither: bool,
}

impl ChartOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Height in points; `0.0` is the default 220.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// X axis labels; without them there is one label per data point.
    pub fn labels(mut self, labels: &[&str]) -> Self {
        self.labels = labels.iter().map(|label| (*label).to_string()).collect();
        self
    }

    /// Fill under lines.
    pub fn area(mut self, area: bool) -> Self {
        self.area = area;
        self
    }

    pub fn no_grid(mut self, no_grid: bool) -> Self {
        self.no_grid = no_grid;
        self
    }

    pub fn no_legend(mut self, no_legend: bool) -> Self {
        self.no_legend = no_legend;
        self
    }

    /// Bars stack in one column; lines stack on the series before them.
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }

    pub fn smooth(mut self, smooth: bool) -> Self {
        self.smooth = smooth;
        self
    }

    /// Value format for the axis and the tooltip; `"%.0f"` by default.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// A fixed value range; the default fits the data.
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Fill each series with dots that thin out from its line.
    pub fn dither(mut self, dither: bool) -> Self {
        self.dither = dither;
        self
    }
}

impl<'a> Ui<'a> {
    pub fn line_chart(&mut self, id: &str, series: &[Series<'_>], opts: ChartOpts) {
        let (raw_series, count) = self.series_array(series);
        let mut raw: sys::cui_chart_opts = unsafe { mem::zeroed() };
        let _labels = self.fill_chart_opts(&mut raw, opts);
        let id = self.arena.cstr(id);
        unsafe { sys::cui_line_chart_ex(self.raw, id, raw_series.as_ptr(), count, &raw) };
    }

    pub fn bar_chart(&mut self, id: &str, series: &[Series<'_>], opts: ChartOpts) {
        let (raw_series, count) = self.series_array(series);
        let mut raw: sys::cui_chart_opts = unsafe { mem::zeroed() };
        let _labels = self.fill_chart_opts(&mut raw, opts);
        let id = self.arena.cstr(id);
        unsafe { sys::cui_bar_chart_ex(self.raw, id, raw_series.as_ptr(), count, &raw) };
    }

    pub fn donut_chart(&mut self, id: &str, values: &[f32], labels: &[&str], opts: ChartOpts) {
        let label_ptrs = self.cstr_array(labels);
        let mut raw: sys::cui_chart_opts = unsafe { mem::zeroed() };
        let _labels = self.fill_chart_opts(&mut raw, opts);
        let id = self.arena.cstr(id);
        let count = values.len().min(label_ptrs.len()) as i32;
        unsafe {
            sys::cui_donut_chart_ex(
                self.raw,
                id,
                values.as_ptr(),
                label_ptrs.as_ptr(),
                count,
                &raw,
            )
        };
    }

    /// A small line without axes.
    pub fn sparkline(&mut self, values: &[f32], width: Size, height: f32, color: Color) {
        unsafe {
            sys::cui_sparkline(
                self.raw,
                values.as_ptr(),
                values.len() as i32,
                width.raw(),
                height,
                color.0,
            )
        };
    }

    /// A dial with a value in the middle.
    pub fn gauge(&mut self, label: &str, value: f32, size: f32) {
        let label = self.arena.cstr(label);
        unsafe { sys::cui_gauge(self.raw, label, value, size) };
    }

    /// Converts the series into C structs; their strings and slices outlive the call.
    fn series_array(&mut self, series: &[Series<'_>]) -> (Vec<sys::cui_series>, i32) {
        let mut raw = Vec::with_capacity(series.len());
        for item in series {
            let mut entry: sys::cui_series = unsafe { mem::zeroed() };
            entry.name = self.opt_str(item.name);
            entry.values = item.values.as_ptr();
            entry.count = item.values.len() as i32;
            if let Some(color) = item.color {
                entry.color = color.0;
            }
            raw.push(entry);
        }
        let count = raw.len() as i32;
        (raw, count)
    }

    /// Fills the option struct; the returned pointers must live until the CUI call.
    fn fill_chart_opts(
        &mut self,
        raw: &mut sys::cui_chart_opts,
        opts: ChartOpts,
    ) -> Option<crate::arena::CStrArray> {
        raw.width = opts.width.raw();
        raw.height = opts.height;
        let labels: Vec<&str> = opts.labels.iter().map(String::as_str).collect();
        let pointers = if labels.is_empty() {
            None
        } else {
            Some(self.cstr_array(&labels))
        };
        if let Some(pointers) = &pointers {
            raw.labels = pointers.as_ptr();
            raw.label_count = pointers.len() as i32;
        }
        raw.area = opts.area;
        raw.no_grid = opts.no_grid;
        raw.no_legend = opts.no_legend;
        raw.stacked = opts.stacked;
        raw.smooth = opts.smooth;
        raw.format = self.opt_str(opts.format.as_deref());
        raw.min = opts.min;
        raw.max = opts.max;
        raw.dither = opts.dither;
        pointers
    }
}
