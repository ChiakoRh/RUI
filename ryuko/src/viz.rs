use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::charts::Series;
use crate::forms::Date;
use crate::ui::{Size, Ui};

/// One labelled value of a bar list, treemap, ring or funnel.
#[derive(Clone, Copy, Debug)]
pub struct VizItem<'a> {
    label: Option<&'a str>,
    value: f32,
    color: Option<Color>,
}

impl<'a> VizItem<'a> {
    pub fn new(label: impl Into<Option<&'a str>>, value: f32) -> Self {
        Self {
            label: label.into(),
            value,
            color: None,
        }
    }

    /// `None` keeps the palette color for its place.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Options for `heatmap`. Mirrors `cui_heatmap_opts`.
#[derive(Clone, Debug, Default)]
pub struct HeatmapOpts {
    row_labels: Vec<String>,
    col_labels: Vec<String>,
    cell: f32,
    min: f32,
    max: f32,
    color: Option<Color>,
    format: Option<String>,
    width: Size,
}

impl HeatmapOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn row_labels(mut self, labels: &[&str]) -> Self {
        self.row_labels = labels.iter().map(|label| (*label).to_string()).collect();
        self
    }

    pub fn col_labels(mut self, labels: &[&str]) -> Self {
        self.col_labels = labels.iter().map(|label| (*label).to_string()).collect();
        self
    }

    /// Cell size; `0.0` fits the width.
    pub fn cell(mut self, cell: f32) -> Self {
        self.cell = cell;
        self
    }

    /// A fixed value range; the default fits the data.
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// The color of the top step.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// Options for `calendar_heatmap`. Mirrors `cui_calendar_heatmap_opts`.
#[derive(Clone, Debug, Default)]
pub struct CalendarHeatmapOpts {
    cell: f32,
    color: Option<Color>,
    format: Option<String>,
    unit: Option<String>,
}

impl CalendarHeatmapOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Size of a day's square; `0.0` is 11.
    pub fn cell(mut self, cell: f32) -> Self {
        self.cell = cell;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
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
}

/// Options for `bar_list`. Mirrors `cui_bar_list_opts`.
#[derive(Clone, Debug, Default)]
pub struct BarListOpts {
    width: Size,
    format: Option<String>,
    max_rows: i32,
    keep_order: bool,
    color: Option<Color>,
}

impl BarListOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Shows only this many rows from the top; `0` shows all.
    pub fn max_rows(mut self, max_rows: i32) -> Self {
        self.max_rows = max_rows;
        self
    }

    /// Keeps the given order instead of sorting largest first.
    pub fn keep_order(mut self, keep_order: bool) -> Self {
        self.keep_order = keep_order;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Options for `treemap`. Mirrors `cui_treemap_opts`.
#[derive(Clone, Debug, Default)]
pub struct TreemapOpts {
    width: Size,
    height: f32,
    format: Option<String>,
    selected: Option<i32>,
}

impl TreemapOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Height in points; `0.0` is 300.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Keeps a selection; a click selects, a second click clears.
    pub fn selected(mut self, selected: i32) -> Self {
        self.selected = Some(selected);
        self
    }
}

/// Options for `activity_rings`. Mirrors `cui_rings_opts`.
#[derive(Clone, Debug, Default)]
pub struct RingsOpts {
    size: f32,
    thickness: f32,
    center: Option<String>,
    caption: Option<String>,
    legend: bool,
}

impl RingsOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Width of each ring; `0.0` uses a tenth of `size`.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// Large text in the middle, such as a total.
    pub fn center(mut self, center: impl Into<String>) -> Self {
        self.center = Some(center.into());
        self
    }

    /// Small muted text under `center`.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Names and shares beside the rings.
    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }
}

/// Options for `scatter_chart`. Mirrors `cui_scatter_opts`.
#[derive(Clone, Debug, Default)]
pub struct ScatterOpts {
    width: Size,
    height: f32,
    x_label: Option<String>,
    y_label: Option<String>,
    x_format: Option<String>,
    y_format: Option<String>,
    no_legend: bool,
}

impl ScatterOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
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

    pub fn x_format(mut self, format: impl Into<String>) -> Self {
        self.x_format = Some(format.into());
        self
    }

    pub fn y_format(mut self, format: impl Into<String>) -> Self {
        self.y_format = Some(format.into());
        self
    }

    pub fn no_legend(mut self, no_legend: bool) -> Self {
        self.no_legend = no_legend;
        self
    }
}

/// Options for `radar_chart`. Mirrors `cui_radar_opts`.
#[derive(Clone, Debug, Default)]
pub struct RadarOpts {
    size: f32,
    max: f32,
    format: Option<String>,
    no_legend: bool,
}

impl RadarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The value at the outer ring; `0.0` picks a round number above the largest.
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    pub fn no_legend(mut self, no_legend: bool) -> Self {
        self.no_legend = no_legend;
        self
    }
}

/// Options for `funnel`. Mirrors `cui_funnel_opts`.
#[derive(Clone, Debug, Default)]
pub struct FunnelOpts {
    width: Size,
    height: f32,
    format: Option<String>,
    color: Option<Color>,
}

impl FunnelOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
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

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// One part of a `pattern_meter`.
#[derive(Clone, Copy, Debug)]
pub struct MeterPart<'a> {
    name: Option<&'a str>,
    value: f32,
    color: Option<Color>,
    density: f32,
}

impl<'a> MeterPart<'a> {
    pub fn new(name: impl Into<Option<&'a str>>, value: f32) -> Self {
        Self {
            name: name.into(),
            value,
            color: None,
            density: 0.0,
        }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Share of dots lit, 0 to 1; `0.0` takes the next default step.
    pub fn density(mut self, density: f32) -> Self {
        self.density = density;
        self
    }
}

/// Options for `pattern_meter`. Mirrors `cui_pattern_meter_opts`.
#[derive(Clone, Debug, Default)]
pub struct PatternMeterOpts {
    total: f32,
    label: Option<String>,
    unit: Option<String>,
    format: Option<String>,
    free_label: Option<String>,
    grayscale: bool,
    no_legend: bool,
    height: f32,
    width: Size,
}

impl PatternMeterOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The whole bar; `0.0` sums the parts and leaves no free space.
    pub fn total(mut self, total: f32) -> Self {
        self.total = total;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// The legend entry of the free space; `""` leaves it out.
    pub fn free_label(mut self, free_label: impl Into<String>) -> Self {
        self.free_label = Some(free_label.into());
        self
    }

    /// Every part in the foreground color, told apart by density alone.
    pub fn grayscale(mut self, grayscale: bool) -> Self {
        self.grayscale = grayscale;
        self
    }

    pub fn no_legend(mut self, no_legend: bool) -> Self {
        self.no_legend = no_legend;
        self
    }

    /// Bar height in points; `0.0` is 18.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

impl<'a> Ui<'a> {
    /// A grid of colored cells; returns the hovered cell index or `-1`.
    pub fn heatmap(
        &mut self,
        id: &str,
        values: &[f32],
        rows: i32,
        cols: i32,
        opts: HeatmapOpts,
    ) -> i32 {
        let mut raw: sys::cui_heatmap_opts = unsafe { mem::zeroed() };
        let row_labels: Vec<&str> = opts.row_labels.iter().map(String::as_str).collect();
        let row_pointers = self.cstr_array(&row_labels);
        if !row_pointers.is_empty() {
            raw.row_labels = row_pointers.as_ptr();
        }
        let col_labels: Vec<&str> = opts.col_labels.iter().map(String::as_str).collect();
        let col_pointers = self.cstr_array(&col_labels);
        if !col_pointers.is_empty() {
            raw.col_labels = col_pointers.as_ptr();
        }
        raw.cell = opts.cell;
        raw.min = opts.min;
        raw.max = opts.max;
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        raw.format = self.opt_str(opts.format.as_deref());
        raw.width = opts.width.raw();
        let id = self.arena.cstr(id);
        unsafe { sys::cui_heatmap_ex(self.raw, id, values.as_ptr(), rows, cols, &raw) }
    }

    /// One cell per day from `start`, weeks as columns.
    pub fn calendar_heatmap(
        &mut self,
        id: &str,
        start: Date,
        values: &[f32],
        opts: CalendarHeatmapOpts,
    ) -> i32 {
        let mut raw: sys::cui_calendar_heatmap_opts = unsafe { mem::zeroed() };
        raw.cell = opts.cell;
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        raw.format = self.opt_str(opts.format.as_deref());
        raw.unit = self.opt_str(opts.unit.as_deref());
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_calendar_heatmap_ex(
                self.raw,
                id,
                start.into(),
                values.as_ptr(),
                values.len() as i32,
                &raw,
            )
        }
    }

    /// Horizontal bars; returns the clicked index or `-1`.
    pub fn bar_list(&mut self, id: &str, items: &[VizItem<'_>], opts: BarListOpts) -> i32 {
        let items = self.viz_items(items);
        let mut raw: sys::cui_bar_list_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.format = self.opt_str(opts.format.as_deref());
        raw.max_rows = opts.max_rows;
        raw.keep_order = opts.keep_order;
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        let id = self.arena.cstr(id);
        unsafe { sys::cui_bar_list_ex(self.raw, id, items.as_ptr(), items.len() as i32, &raw) }
    }

    /// Rectangles with areas proportional to their values; returns the clicked index or `-1`.
    pub fn treemap(
        &mut self,
        id: &str,
        items: &[VizItem<'_>],
        selected: &mut i32,
        opts: TreemapOpts,
    ) -> i32 {
        let items = self.viz_items(items);
        let mut raw: sys::cui_treemap_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.format = self.opt_str(opts.format.as_deref());
        raw.selected = selected;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_treemap_ex(self.raw, id, items.as_ptr(), items.len() as i32, &raw) }
    }

    /// Concentric progress rings; returns the clicked ring index or `-1`.
    pub fn activity_rings(&mut self, id: &str, rings: &[VizItem<'_>], opts: RingsOpts) -> i32 {
        let items = self.viz_items(rings);
        let mut raw: sys::cui_rings_opts = unsafe { mem::zeroed() };
        raw.size = opts.size;
        raw.thickness = opts.thickness;
        raw.center = self.opt_str(opts.center.as_deref());
        raw.caption = self.opt_str(opts.caption.as_deref());
        raw.legend = opts.legend;
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_activity_rings_ex(self.raw, id, items.as_ptr(), items.len() as i32, &raw)
        }
    }

    /// Points per series, optionally with sizes for a bubble chart.
    pub fn scatter_chart(
        &mut self,
        id: &str,
        series: &[ScatterSeries<'_>],
        opts: ScatterOpts,
    ) -> i32 {
        // CUI reads the points during the call; the converted buffers outlive it.
        let points: Vec<Vec<sys::cui_vec2>> = series
            .iter()
            .map(|item| {
                item.points
                    .iter()
                    .map(|&(x, y)| sys::cui_vec2 { x, y })
                    .collect()
            })
            .collect();
        let mut raw_series = Vec::with_capacity(series.len());
        for (item, points) in series.iter().zip(&points) {
            let mut entry: sys::cui_scatter_series = unsafe { mem::zeroed() };
            entry.name = self.opt_str(item.name);
            entry.points = points.as_ptr();
            entry.sizes = item.sizes.map_or(std::ptr::null(), |sizes| sizes.as_ptr());
            entry.count = points.len() as i32;
            if let Some(color) = item.color {
                entry.color = color.0;
            }
            raw_series.push(entry);
        }
        let mut raw: sys::cui_scatter_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.x_label = self.opt_str(opts.x_label.as_deref());
        raw.y_label = self.opt_str(opts.y_label.as_deref());
        raw.x_format = self.opt_str(opts.x_format.as_deref());
        raw.y_format = self.opt_str(opts.y_format.as_deref());
        raw.no_legend = opts.no_legend;
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_scatter_chart_ex(
                self.raw,
                id,
                raw_series.as_ptr(),
                raw_series.len() as i32,
                &raw,
            )
        }
    }

    /// Series over shared axes; returns the clicked series index or `-1`.
    pub fn radar_chart(
        &mut self,
        id: &str,
        series: &[Series<'_>],
        axes: &[&str],
        opts: RadarOpts,
    ) -> i32 {
        let mut raw_series = Vec::with_capacity(series.len());
        for item in series {
            let mut entry: sys::cui_series = unsafe { mem::zeroed() };
            entry.name = self.opt_str(item.name);
            entry.values = item.values.as_ptr();
            entry.count = item.values.len() as i32;
            if let Some(color) = item.color {
                entry.color = color.0;
            }
            raw_series.push(entry);
        }
        let axes = self.cstr_array(axes);
        let mut raw: sys::cui_radar_opts = unsafe { mem::zeroed() };
        raw.size = opts.size;
        raw.max = opts.max;
        raw.format = self.opt_str(opts.format.as_deref());
        raw.no_legend = opts.no_legend;
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_radar_chart_ex(
                self.raw,
                id,
                raw_series.as_ptr(),
                raw_series.len() as i32,
                axes.as_ptr(),
                axes.len() as i32,
                &raw,
            )
        }
    }

    /// Stages narrowing by value, with the conversion between them.
    pub fn funnel(&mut self, id: &str, stages: &[VizItem<'_>], opts: FunnelOpts) -> i32 {
        let items = self.viz_items(stages);
        let mut raw: sys::cui_funnel_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.format = self.opt_str(opts.format.as_deref());
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        let id = self.arena.cstr(id);
        unsafe { sys::cui_funnel_ex(self.raw, id, items.as_ptr(), items.len() as i32, &raw) }
    }

    /// A bar of patterned parts, each with its own density.
    pub fn pattern_meter(
        &mut self,
        id: &str,
        parts: &[MeterPart<'_>],
        opts: PatternMeterOpts,
    ) -> i32 {
        let mut raw_parts = Vec::with_capacity(parts.len());
        for part in parts {
            let mut entry: sys::cui_meter_part = unsafe { mem::zeroed() };
            entry.name = self.opt_str(part.name);
            entry.value = part.value;
            if let Some(color) = part.color {
                entry.color = color.0;
            }
            entry.density = part.density;
            raw_parts.push(entry);
        }
        let mut raw: sys::cui_pattern_meter_opts = unsafe { mem::zeroed() };
        raw.total = opts.total;
        raw.label = self.opt_str(opts.label.as_deref());
        raw.unit = self.opt_str(opts.unit.as_deref());
        raw.format = self.opt_str(opts.format.as_deref());
        raw.free_label = self.opt_str(opts.free_label.as_deref());
        raw.grayscale = opts.grayscale;
        raw.no_legend = opts.no_legend;
        raw.height = opts.height;
        raw.width = opts.width.raw();
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_pattern_meter_ex(
                self.raw,
                id,
                raw_parts.as_ptr(),
                raw_parts.len() as i32,
                &raw,
            )
        }
    }

    pub(crate) fn viz_items(&mut self, items: &[VizItem<'_>]) -> Vec<sys::cui_viz_item> {
        let mut raw = Vec::with_capacity(items.len());
        for item in items {
            let mut entry: sys::cui_viz_item = unsafe { mem::zeroed() };
            entry.label = self.opt_str(item.label);
            entry.value = item.value;
            if let Some(color) = item.color {
                entry.color = color.0;
            }
            raw.push(entry);
        }
        raw
    }
}

/// One series of a scatter or bubble chart.
#[derive(Clone, Copy, Debug)]
pub struct ScatterSeries<'a> {
    name: Option<&'a str>,
    points: &'a [(f32, f32)],
    sizes: Option<&'a [f32]>,
    color: Option<Color>,
}

impl<'a> ScatterSeries<'a> {
    pub fn new(points: &'a [(f32, f32)]) -> Self {
        Self {
            name: None,
            points,
            sizes: None,
            color: None,
        }
    }

    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    /// One size per point; turns the chart into a bubble chart.
    pub fn sizes(mut self, sizes: &'a [f32]) -> Self {
        self.sizes = Some(sizes);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// One flow of a `sankey` chart.
#[derive(Clone, Copy, Debug)]
pub struct SankeyLink {
    pub from: i32,
    pub to: i32,
    pub value: f32,
}

impl SankeyLink {
    /// A flow from node `from` to node `to`; `value` sets its thickness.
    pub fn new(from: i32, to: i32, value: f32) -> Self {
        Self { from, to, value }
    }
}

/// Options for `sankey`. Mirrors `cui_sankey_opts`.
#[derive(Clone, Debug, Default)]
pub struct SankeyOpts {
    width: Size,
    height: f32,
    format: Option<String>,
    node_width: f32,
    node_colors: Vec<Color>,
}

impl SankeyOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// `0.0` is 300.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Value format for the labels; `"%.0f"` by default.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Width of the node bars in points; `0.0` is 6.
    pub fn node_width(mut self, node_width: f32) -> Self {
        self.node_width = node_width;
        self
    }

    /// One color per node, in node order; the rest fall back to the palette.
    pub fn node_colors(mut self, colors: &[Color]) -> Self {
        self.node_colors = colors.to_vec();
        self
    }
}

impl<'a> Ui<'a> {
    /// Flows between nodes; columns follow the links from the sources. Returns
    /// the clicked node index, `node_count` plus the clicked input link index,
    /// or `-1`.
    pub fn sankey(
        &mut self,
        id: &str,
        nodes: &[&str],
        links: &[SankeyLink],
        opts: SankeyOpts,
    ) -> i32 {
        let node_ptrs = self.cstr_array(nodes);
        let raw_links: Vec<sys::cui_sankey_link> = links
            .iter()
            .map(|link| sys::cui_sankey_link {
                from: link.from,
                to: link.to,
                value: link.value,
            })
            .collect();
        let mut raw: sys::cui_sankey_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.format = self.opt_str(opts.format.as_deref());
        raw.node_width = opts.node_width;
        let mut colors = vec![
            sys::cui_color {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            };
            nodes.len()
        ];
        for (slot, color) in colors.iter_mut().zip(&opts.node_colors) {
            *slot = color.0;
        }
        if !opts.node_colors.is_empty() {
            raw.node_colors = colors.as_ptr();
        }
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_sankey_ex(
                self.raw,
                id,
                node_ptrs.as_ptr(),
                node_ptrs.len() as i32,
                raw_links.as_ptr(),
                raw_links.len() as i32,
                &raw,
            )
        }
    }
}
