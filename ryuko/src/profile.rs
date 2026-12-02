//! Profilers: the flame graph, the trace viewer, the network waterfall and the
//! coverage report.

use std::ffi::CString;
use std::mem;

use ryuko_sys as sys;

use crate::feedback::Tone;
use crate::ui::{Id, Rect, Size, Ui};

/// One frame of a flame graph. `name` is drawn in the span when it fits.
#[derive(Clone, Debug, PartialEq)]
pub struct FlameSpan {
    pub name: String,
    /// Seconds.
    pub start: f64,
    pub end: f64,
    /// Row, `0` at the top.
    pub depth: i32,
    /// Picks the color; `0` hashes the name.
    pub color_key: u32,
}

impl FlameSpan {
    pub fn new(name: impl Into<String>, start: f64, end: f64, depth: i32) -> Self {
        Self {
            name: name.into(),
            start,
            end,
            depth,
            color_key: 0,
        }
    }

    pub fn color_key(mut self, color_key: u32) -> Self {
        self.color_key = color_key;
        self
    }

    /// Sort into the order the graph needs: by depth, then start, longer first
    /// on ties. Mirrors `cui_flame_sort`.
    pub fn sort(spans: &mut [FlameSpan]) {
        let names: Vec<CString> = spans.iter().map(|span| cstring(&span.name)).collect();
        let mut raw: Vec<sys::cui_flame_span> = spans
            .iter()
            .zip(&names)
            .map(|(span, name)| sys::cui_flame_span {
                name: name.as_ptr(),
                start: span.start,
                end: span.end,
                depth: span.depth,
                color_key: span.color_key,
            })
            .collect();
        unsafe { sys::cui_flame_sort(raw.as_mut_ptr(), raw.len() as i32) };
        let order = order_by_name(&names, raw.iter().map(|span| span.name));
        reorder(spans, &order);
    }
}

/// The visible part of a flame graph.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlameView {
    /// Visible time range; `end <= start` fits every span.
    pub start: f64,
    pub end: f64,
    /// Rows scrolled off the top, in points.
    pub scroll: f32,
}

/// Options for `flame_graph`. Mirrors `cui_flame_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FlameOpts {
    width: Size,
    height: f32,
    row_height: f32,
    min_range: f64,
}

impl FlameOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Height in points; the default fits the rows up to 360.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    /// The deepest zoom, in seconds.
    pub fn min_range(mut self, min_range: f64) -> Self {
        self.min_range = min_range;
        self
    }
}

/// What a `flame_graph` reported this frame. Mirrors `cui_flame_result`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FlameResult {
    pub selection_changed: bool,
    pub view_changed: bool,
    /// The span under the pointer, or `-1`.
    pub hovered: i32,
    /// The span zoomed to this frame, or `-1`.
    pub zoomed: i32,
}

/// One lane of a `trace_view`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraceTrack {
    pub name: String,
    /// Only the top row is drawn; a click on the name toggles it.
    pub collapsed: bool,
}

impl TraceTrack {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            collapsed: false,
        }
    }
}

/// One span of a `trace_view`.
#[derive(Clone, Debug, PartialEq)]
pub struct TraceSpan {
    pub name: String,
    pub start: f64,
    pub end: f64,
    /// Index into the tracks.
    pub track: i32,
    /// Row within the lane, `0` at the top.
    pub depth: i32,
    pub color_key: u32,
}

impl TraceSpan {
    pub fn new(name: impl Into<String>, start: f64, end: f64, track: i32, depth: i32) -> Self {
        Self {
            name: name.into(),
            start,
            end,
            track,
            depth,
            color_key: 0,
        }
    }

    /// Sort by track, then depth, then start, as the view needs. Mirrors
    /// `cui_trace_sort`.
    pub fn sort(spans: &mut [TraceSpan]) {
        let names: Vec<CString> = spans.iter().map(|span| cstring(&span.name)).collect();
        let mut raw: Vec<sys::cui_trace_span> = spans
            .iter()
            .zip(&names)
            .map(|(span, name)| sys::cui_trace_span {
                name: name.as_ptr(),
                start: span.start,
                end: span.end,
                track: span.track,
                depth: span.depth,
                color_key: span.color_key,
            })
            .collect();
        unsafe { sys::cui_trace_sort(raw.as_mut_ptr(), raw.len() as i32) };
        let order = order_by_name(&names, raw.iter().map(|span| span.name));
        reorder(spans, &order);
    }
}

/// A moment drawn across every lane of a `trace_view`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraceMarker {
    pub name: String,
    pub time: f64,
    pub tone: Tone,
}

impl TraceMarker {
    pub fn new(name: impl Into<String>, time: f64) -> Self {
        Self {
            name: name.into(),
            time,
            tone: Tone::Neutral,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// A dependency curve between two spans of a `trace_view`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TraceLink {
    /// The span the curve leaves.
    pub from: i32,
    /// The span the curve enters.
    pub to: i32,
    /// `Tone::Neutral` uses the emphasis color.
    pub tone: Tone,
    /// Line width in points; `0` is 1.25.
    pub width: f32,
    /// A weaker or inferred dependency.
    pub dashed: bool,
}

impl TraceLink {
    pub fn new(from: i32, to: i32) -> Self {
        Self {
            from,
            to,
            tone: Tone::Neutral,
            width: 0.0,
            dashed: false,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }
}

/// The visible part of a `trace_view`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TraceView {
    /// Visible time range; `end <= start` fits everything.
    pub start: f64,
    pub end: f64,
    /// Points scrolled down.
    pub scroll: f32,
    /// The measured range; `mark_end <= mark_start` means none.
    pub mark_start: f64,
    pub mark_end: f64,
}

/// Options for `trace_view`. Mirrors `cui_trace_opts`.
#[derive(Clone, Debug, Default)]
pub struct TraceOpts {
    width: Size,
    height: f32,
    row_height: f32,
    markers: Vec<TraceMarker>,
    links: Vec<TraceLink>,
}

impl TraceOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Height in points, default 320.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    /// Moments drawn as lines across every lane.
    pub fn markers(mut self, markers: impl Into<Vec<TraceMarker>>) -> Self {
        self.markers = markers.into();
        self
    }

    /// Dependencies drawn as curves between spans.
    pub fn links(mut self, links: impl Into<Vec<TraceLink>>) -> Self {
        self.links = links.into();
        self
    }
}

/// What a `trace_view` reported this frame. Mirrors `cui_trace_result`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TraceResult {
    pub selection_changed: bool,
    pub view_changed: bool,
    pub hovered: i32,
    pub hovered_link: i32,
}

/// One request of a `waterfall`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetRequest {
    pub name: String,
    pub method: String,
    /// `0` while pending or when it failed.
    pub status: i32,
    /// `"fetch"`, `"script"`, `"image"` and so on.
    pub kind: String,
    /// Bytes transferred.
    pub size: f64,
    /// Seconds from the start of the page.
    pub start: f64,
    /// Seconds: queued, dns, connect, tls, waiting, download.
    pub timing: [f32; 6],
}

impl NetRequest {
    pub fn new(name: impl Into<String>, method: impl Into<String>, start: f64) -> Self {
        Self {
            name: name.into(),
            method: method.into(),
            status: 200,
            kind: "fetch".to_string(),
            size: 0.0,
            start,
            timing: [0.0; 6],
        }
    }

    pub fn status(mut self, status: i32) -> Self {
        self.status = status;
        self
    }

    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = kind.into();
        self
    }

    pub fn size(mut self, size: f64) -> Self {
        self.size = size;
        self
    }

    pub fn timing(mut self, timing: [f32; 6]) -> Self {
        self.timing = timing;
        self
    }
}

/// Options for `waterfall`. Mirrors `cui_waterfall_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaterfallOpts {
    width: Size,
    height: f32,
    dom_loaded: f64,
    loaded: f64,
}

impl WaterfallOpts {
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

    /// Seconds; `0` draws no line.
    pub fn dom_loaded(mut self, dom_loaded: f64) -> Self {
        self.dom_loaded = dom_loaded;
        self
    }

    /// Seconds; `0` draws no line.
    pub fn loaded(mut self, loaded: f64) -> Self {
        self.loaded = loaded;
        self
    }
}

/// What a `waterfall` reported this frame. Mirrors `cui_waterfall_result`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaterfallResult {
    /// The request clicked this frame, or `-1`.
    pub clicked: i32,
    /// The request double-clicked or chosen with Enter, or `-1`.
    pub activated: i32,
    pub hovered: i32,
}

/// One file of a `coverage` report.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CoverageFile {
    pub path: String,
    /// Lines that can be covered.
    pub lines: i32,
    pub lines_hit: i32,
    /// `0` branches: not measured.
    pub branches: i32,
    pub branches_hit: i32,
    pub functions: i32,
    pub functions_hit: i32,
}

impl CoverageFile {
    pub fn new(path: impl Into<String>, lines: i32, lines_hit: i32) -> Self {
        Self {
            path: path.into(),
            lines,
            lines_hit,
            branches: 0,
            branches_hit: 0,
            functions: 0,
            functions_hit: 0,
        }
    }

    pub fn branches(mut self, branches: i32, branches_hit: i32) -> Self {
        self.branches = branches;
        self.branches_hit = branches_hit;
        self
    }

    pub fn functions(mut self, functions: i32, functions_hit: i32) -> Self {
        self.functions = functions;
        self.functions_hit = functions_hit;
        self
    }
}

/// Options for `coverage`. Mirrors `cui_coverage_opts`.
#[derive(Clone, Copy, Debug)]
pub struct CoverageOpts {
    width: Size,
    height: f32,
    low: f32,
    high: f32,
}

impl Default for CoverageOpts {
    fn default() -> Self {
        // CUI's own defaults: 50 and 80 percent.
        Self {
            width: Size::Fill,
            height: 0.0,
            low: 50.0,
            high: 80.0,
        }
    }
}

impl CoverageOpts {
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

    /// The percent below which a file reads as low, and above which as high.
    pub fn thresholds(mut self, low: f32, high: f32) -> Self {
        self.low = low;
        self.high = high;
        self
    }
}

/// What a `coverage` report reported this frame. Mirrors `cui_coverage_result`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CoverageResult {
    /// The file opened this frame, or `-1`.
    pub activated: i32,
    /// Percent of all lines covered.
    pub lines: f32,
}

impl Ui<'_> {
    /// A flame graph: nested spans on one time axis, zoomable with the wheel.
    /// `selected` is an index into `spans`, `-1` for none.
    pub fn flame_graph(
        &mut self,
        id: &str,
        spans: &[FlameSpan],
        view: &mut FlameView,
        selected: &mut i32,
        opts: FlameOpts,
    ) -> FlameResult {
        let names: Vec<*const std::ffi::c_char> = spans
            .iter()
            .map(|span| self.arena.cstr(&span.name) as *const _)
            .collect();
        let raw: Vec<sys::cui_flame_span> = spans
            .iter()
            .zip(&names)
            .map(|(span, name)| sys::cui_flame_span {
                name: *name,
                start: span.start,
                end: span.end,
                depth: span.depth,
                color_key: span.color_key,
            })
            .collect();
        let mut raw_opts: sys::cui_flame_opts = unsafe { mem::zeroed() };
        raw_opts.width = opts.width.raw();
        raw_opts.height = opts.height;
        raw_opts.row_height = opts.row_height;
        raw_opts.min_range = opts.min_range;
        let mut raw_view = sys::cui_flame_view {
            start: view.start,
            end: view.end,
            scroll: view.scroll,
        };
        let id = self.arena.cstr(id);
        let result = unsafe {
            sys::cui_flame_graph_ex(
                self.raw,
                id,
                raw.as_ptr(),
                raw.len() as i32,
                &mut raw_view,
                selected,
                &raw_opts,
            )
        };
        view.start = raw_view.start;
        view.end = raw_view.end;
        view.scroll = raw_view.scroll;
        FlameResult {
            selection_changed: result.selection_changed,
            view_changed: result.view_changed,
            hovered: result.hovered,
            zoomed: result.zoomed,
        }
    }

    /// Where a span was drawn in the latest `flame_graph` frame. Pass the id
    /// of that graph (`Ui::last_id` right after the call).
    pub fn flame_span_rect(&mut self, graph: Id, span: &FlameSpan) -> Rect {
        let name = self.arena.cstr(&span.name);
        let raw = sys::cui_flame_span {
            name: name as *const _,
            start: span.start,
            end: span.end,
            depth: span.depth,
            color_key: span.color_key,
        };
        unsafe { sys::cui_flame_span_rect(self.raw, graph.0, &raw) }.into()
    }

    /// A tracing timeline: lanes of nested spans, markers and dependency
    /// curves. `spans` must be sorted with `TraceSpan::sort`.
    #[allow(clippy::too_many_arguments)]
    pub fn trace_view(
        &mut self,
        id: &str,
        tracks: &mut [TraceTrack],
        spans: &[TraceSpan],
        view: &mut TraceView,
        selected: &mut i32,
        opts: TraceOpts,
    ) -> TraceResult {
        let mut raw_tracks: Vec<sys::cui_trace_track> = tracks
            .iter()
            .map(|track| sys::cui_trace_track {
                name: self.arena.cstr(&track.name) as *const _,
                collapsed: track.collapsed,
            })
            .collect();
        let names: Vec<*const std::ffi::c_char> = spans
            .iter()
            .map(|span| self.arena.cstr(&span.name) as *const _)
            .collect();
        let raw_spans: Vec<sys::cui_trace_span> = spans
            .iter()
            .zip(&names)
            .map(|(span, name)| sys::cui_trace_span {
                name: *name,
                start: span.start,
                end: span.end,
                track: span.track,
                depth: span.depth,
                color_key: span.color_key,
            })
            .collect();
        let markers: Vec<sys::cui_trace_marker> = opts
            .markers
            .iter()
            .map(|marker| sys::cui_trace_marker {
                name: self.arena.cstr(&marker.name) as *const _,
                time: marker.time,
                tone: marker.tone.raw(),
            })
            .collect();
        let links: Vec<sys::cui_trace_link> = opts
            .links
            .iter()
            .map(|link| sys::cui_trace_link {
                from: link.from,
                to: link.to,
                tone: link.tone.raw(),
                width: link.width,
                dashed: link.dashed,
            })
            .collect();
        let mut raw_opts: sys::cui_trace_opts = unsafe { mem::zeroed() };
        raw_opts.width = opts.width.raw();
        raw_opts.height = opts.height;
        raw_opts.row_height = opts.row_height;
        raw_opts.markers = markers.as_ptr();
        raw_opts.marker_count = markers.len() as i32;
        raw_opts.links = links.as_ptr();
        raw_opts.link_count = links.len() as i32;
        let mut raw_view = sys::cui_trace_view {
            start: view.start,
            end: view.end,
            scroll: view.scroll,
            mark_start: view.mark_start,
            mark_end: view.mark_end,
        };
        let id = self.arena.cstr(id);
        let result = unsafe {
            sys::cui_trace_view_ex(
                self.raw,
                id,
                raw_tracks.as_mut_ptr(),
                raw_tracks.len() as i32,
                raw_spans.as_ptr(),
                raw_spans.len() as i32,
                &mut raw_view,
                selected,
                &raw_opts,
            )
        };
        // A click on a lane's name folds it in CUI's copy.
        for (track, raw) in tracks.iter_mut().zip(&raw_tracks) {
            track.collapsed = raw.collapsed;
        }
        view.start = raw_view.start;
        view.end = raw_view.end;
        view.scroll = raw_view.scroll;
        view.mark_start = raw_view.mark_start;
        view.mark_end = raw_view.mark_end;
        TraceResult {
            selection_changed: result.selection_changed,
            view_changed: result.view_changed,
            hovered: result.hovered,
            hovered_link: result.hovered_link,
        }
    }

    /// Where a span was drawn in the latest `trace_view` frame. Pass the id of
    /// that view (`Ui::last_id` right after the call).
    pub fn trace_span_rect(&mut self, view: Id, span: &TraceSpan) -> Rect {
        let name = self.arena.cstr(&span.name);
        let raw = sys::cui_trace_span {
            name: name as *const _,
            start: span.start,
            end: span.end,
            track: span.track,
            depth: span.depth,
            color_key: span.color_key,
        };
        unsafe { sys::cui_trace_span_rect(self.raw, view.0, &raw) }.into()
    }

    /// A network waterfall: one bar per request on a shared time scale, with
    /// the page's load lines. `selected` is kept by the caller.
    pub fn waterfall(
        &mut self,
        id: &str,
        requests: &[NetRequest],
        selected: &mut i32,
        opts: WaterfallOpts,
    ) -> WaterfallResult {
        let raw: Vec<sys::cui_net_request> = requests
            .iter()
            .map(|request| sys::cui_net_request {
                name: self.arena.cstr(&request.name) as *const _,
                method: self.arena.cstr(&request.method) as *const _,
                status: request.status,
                type_: self.arena.cstr(&request.kind) as *const _,
                size: request.size,
                start: request.start,
                timing: request.timing,
            })
            .collect();
        let mut raw_opts: sys::cui_waterfall_opts = unsafe { mem::zeroed() };
        raw_opts.width = opts.width.raw();
        raw_opts.height = opts.height;
        raw_opts.selected = selected;
        raw_opts.dom_loaded = opts.dom_loaded;
        raw_opts.loaded = opts.loaded;
        let id = self.arena.cstr(id);
        let result = unsafe {
            sys::cui_waterfall_ex(self.raw, id, raw.as_ptr(), raw.len() as i32, &raw_opts)
        };
        WaterfallResult {
            clicked: result.clicked,
            activated: result.activated,
            hovered: result.hovered,
        }
    }

    /// A coverage report: a row per file with its line, branch and function
    /// percentages.
    pub fn coverage(
        &mut self,
        id: &str,
        files: &[CoverageFile],
        opts: CoverageOpts,
    ) -> CoverageResult {
        let raw: Vec<sys::cui_coverage_file> = files
            .iter()
            .map(|file| sys::cui_coverage_file {
                path: crate::strings::intern(&file.path),
                lines: file.lines,
                lines_hit: file.lines_hit,
                branches: file.branches,
                branches_hit: file.branches_hit,
                functions: file.functions,
                functions_hit: file.functions_hit,
            })
            .collect();
        let mut raw_opts: sys::cui_coverage_opts = unsafe { mem::zeroed() };
        raw_opts.width = opts.width.raw();
        raw_opts.height = opts.height;
        raw_opts.low = opts.low;
        raw_opts.high = opts.high;
        let id = self.arena.cstr(id);
        let result = unsafe {
            sys::cui_coverage_ex(self.raw, id, raw.as_ptr(), raw.len() as i32, &raw_opts)
        };
        CoverageResult {
            activated: result.activated,
            lines: result.lines,
        }
    }
}

fn cstring(text: &str) -> CString {
    // A NUL cannot appear in a C string; the rest of the name is kept.
    CString::new(text).unwrap_or_default()
}

/// The original index of every sorted pointer, by pointer identity.
fn order_by_name<'a>(
    names: &[CString],
    sorted: impl Iterator<Item = *const std::ffi::c_char> + 'a,
) -> Vec<usize> {
    sorted
        .map(|name| {
            names
                .iter()
                .position(|own| std::ptr::eq(own.as_ptr(), name))
                .expect("a sorted span keeps its name pointer")
        })
        .collect()
}

fn reorder<T: Clone>(items: &mut [T], order: &[usize]) {
    let sorted: Vec<T> = order.iter().map(|&i| items[i].clone()).collect();
    items.clone_from_slice(&sorted);
}
