//! Safe Rust API over [CUI](https://github.com/yappologistic/CUI).

mod adjusters;
mod agent;
mod app;
mod arena;
mod board;
mod calendars;
mod canvas;
mod canvas_chrome;
mod charts;
mod chat;
mod chrome;
mod content;
mod curves;
mod data;
mod devtools;
mod feedback;
mod files;
mod font;
mod forms;
mod gantt;
mod host;
mod http;
pub mod icons;
mod input;
mod instruments;
mod kanban;
mod layout;
mod media;
mod nav;
mod nodes;
mod overlay;
mod pickers;
mod plots;
mod presence;
mod profile;
mod query;
mod regex;
mod runtime;
mod schedule;
mod signature;
mod strings;
mod table;
mod textfx;
mod theme;
mod timeline;
mod ui;
mod views;
mod viz;
mod voice;

pub use adjusters::{RatioSliderOpts, RulerSliderOpts, ScrubOpts, StepSliderOpts};
pub use agent::{
    AgentPlanOpts, AgentStatusOpts, ContextOpts, ModelPickerOpts, PlanStep, PromptSuggestion,
    PromptSuggestionsOpts, ReasoningOpts, ResponseActions, ResponseActionsOpts, Source, TaskStatus,
    ToolCallOpts,
};
pub use app::{App, AppDesc, Context, InputEvent, InputEventKind, InputRoute, MouseButton};
pub use board::{
    Board, BoardCap, BoardDash, BoardEvent, BoardItemOpts, BoardLinkOpts, BoardOpts, BoardPath,
    BoardTarget,
};
pub use calendars::{
    CalendarEvent, MonthCalendarOpts, MonthCalendarResult, MonthEvent, WeekCalendarOpts,
};
pub use canvas::{Canvas, CanvasOpts, CanvasResult, Color, Token};
pub use canvas_chrome::{
    CanvasControlsOpts, CanvasEvent, CanvasToggle, EventTrackOpts, EventTrackResult, Format,
    FormatAlign, FormatBarOpts, FormatEvent, FormatList, SelectionAction, SelectionBarOpts,
    SelectionBarResult, SelectionRingOpts, TextStyle,
};
pub use charts::{AnnotationKind, ChartAnnotation, ChartOpts, Series};
pub use chat::{ChatOpts, CommentOpts, CommentResult, ComposerEvent, ComposerOpts, Model};
pub use chrome::{
    DocTab, DocTabsOpts, DocTabsResult, DockItemOpts, DockOpts, MenuBarMenuOpts, MenuBarOpts,
    StatusBarOpts, StatusItemOpts, StatusProgressOpts, TabBarItem, TabBarOpts, TitleBarHit,
    TitleBarOpts, ToolOpts, ToolbarOpts, ToolbarStyle,
};
pub use content::{
    diff_compute, diff_words, markdown_apply_task, DiffHunk, DiffRange, DiffRow, DiffRowKind,
    DiffStats,
};
pub use content::{
    CodeEditorOpts, CodeEditorResult, CodeOpts, DiffMode, DiffOpts, DiffResult, JsonOpts,
    JsonSelection, MarkdownOpts, MarkdownResult, TextMark,
};
pub use curves::{
    curve_eval, gradient_eval, CurveKey, CurveMode, CurveOpts, CurveResult, GradientOpts,
    GradientResult, GradientSliderOpts, GradientStop, GradientTrack,
};
pub use data::{
    AvatarOpts, EmptyOpts, LoaderOpts, LoaderStyle, MetricOpts, SkeletonGroupOpts, SpinnerOpts,
    SpinnerStyle, TimelineOpts,
};
pub use devtools::{
    HexRange, HexResult, HexSelection, HexViewOpts, Log, LogLevel, LogViewOpts, Terminal,
    TerminalOpts, TerminalResult,
};
pub use feedback::{
    BadgeOpts, BannerOpts, CheckStep, ChecklistOpts, CountdownOpts, CounterOpts, DialogOpts,
    ExpandableCardOpts, ExpandableTextOpts, ProgressOpts, Reaction, ResultCardOpts, Status,
    StatusButtonOpts, StatusSpinnerOpts, StatusTagOpts, TagStatus, TickerItem, TickerOpts,
    ToastOpts, Tone,
};
pub use files::{
    fs_list, path_has_extension, AvatarEvent, DropzoneOpts, DropzoneResult, EmojiPickerOpts,
    FileBrowserOpts, FileBrowserResult, FileEntry, FilePickerOpts, PathBarOpts, PathBarResult,
};
pub use font::{Font, FontRole, TextMetrics};
pub use forms::{
    CheckOpts, ChipOpts, Choice, Date, DateOpts, DateRange, DateRangeOpts, HistogramOpts,
    InlineEditOpts, InputOpts, InputResult, InspectorOpts, KvEditorOpts, KvPair, MoneyOpts,
    MultiSelectOpts, NumberOpts, PropOpts, RadioCardsOpts, SegmentedOpts, SelectOpts,
    ShortcutRecorderOpts, SliderOpts, TagOpts, TextBuffer, TimeOpts, WheelOpts,
};
pub use gantt::{GanttOpts, GanttState, GanttTask};
pub use host::{Platform, Renderer, TextureFormat, WindowButton, WindowFrame};
pub use http::{
    http_reason, url_params, url_set_params, HttpMethod, RequestBarOpts, RequestBarResult,
};
pub use input::{Key, KeyCombo, Mods};
pub use instruments::{
    DotDisplayOpts, FaderOpts, GaugeBand, GaugeStyle, KnobOpts, LevelMeterOpts, RadialGaugeOpts,
    ReadoutOpts,
};
pub use kanban::{KanbanColumnOpts, KanbanMove};
pub use layout::{
    CardOpts, Column, ListItemOpts, Row, ScrollOpts, SplitOpts, Table, TableOpts, TabsOpts,
    TabsVariant, TextAlign, VeilOpts,
};
pub use media::{
    CompareOpts, CropperOpts, ImageOpts, ImageView, ImageViewerOpts, NowPlaying, NowPlayingOpts,
    PlayerEvent, Texture, WaveformOpts,
};
pub use nav::{
    CardStackOpts, CarouselOpts, DockPanelOpts, DockspaceOpts, NavOpts, SwipeAction, TocItem,
    TreeOpts, UserMenuOpts,
};
pub use nodes::{NodeEditorOpts, NodeEvent, NodeOpts, NodeView, PinOpts};
pub use overlay::{
    AlertOpts, Command, ConfirmPopoverOpts, HoverCardOpts, MenuItemOpts, MenuOpts, Placement,
    PopoverOpts, SheetOpts, Side, SpotlightOpts, TourAction, TourOpts, TourStep,
};
pub use pickers::{
    Aspect, AspectPickerOpts, ControlTileOpts, OptionActionOpts, PaletteStripOpts, SeedFieldOpts,
    SpeedAction, SpeedDialOpts,
};
pub use plots::{
    AxisUnits, Candle, CandlestickOpts, DotChartOpts, DotChartResult, DotSeries, HistogramSeries,
    SplitBarOpts, TimeHistogramOpts, TimeHistogramResult, UptimeOpts, UptimeResult, UptimeService,
    WaffleOpts,
};
pub use presence::{LiveCursorsOpts, LiveUser, PresencePillOpts, PresenceUser};
pub use profile::{
    CoverageFile, CoverageOpts, CoverageResult, FlameOpts, FlameResult, FlameSpan, FlameView,
    NetRequest, TraceLink, TraceMarker, TraceOpts, TraceResult, TraceSpan, TraceTrack, TraceView,
    WaterfallOpts, WaterfallResult,
};
pub use query::{query_match, query_text, QueryBuilderOpts, QueryField, QueryNode, QueryType};
pub use regex::{
    regex_search, RegexError, RegexGroup, RegexMatch, RegexTesterOpts, RegexTesterResult,
    REGEX_DOTALL, REGEX_ICASE, REGEX_MULTILINE,
};
pub use runtime::Cursor;
pub use schedule::{cron_next, ScheduleOpts, ScheduleResult};
pub use signature::{SignatureOpts, SignaturePoints};
pub use strings::Strings;
pub use table::{
    tree_move, tree_sort, DropWhere, FilterField, GridColumn, GridOpts, GridSort, GridState,
    TreeEvents, TreeNode, TreeTableOpts, TreeTableState,
};
pub use textfx::{GradientTextOpts, TextFxOpts};
pub use theme::{Accent, TextStep, Theme, ThemeChoice, ThemeMode};
pub use timeline::{
    TimelineClip, TimelineEditorOpts, TimelineEditorResult, TimelineRuler, TimelineTrack,
    TimelineView,
};
pub use ui::{
    BoxOpts, ButtonOpts, ButtonVariant, ConfirmOpts, ControlSize, HoldOpts, Id, Rect, Size,
    SplitButtonOpts, ToggleGroupOpts, Ui, WellEvent,
};
pub use views::{
    ApiEndpoint, ApiExplorerOpts, ApiExplorerResult, ApiParam, BlameCommit, BlameOpts, BlameResult,
    CommitEntry, CommitGraphOpts, CommitGraphResult, Diagnostic, FeatureFlag, FeatureFlagsOpts,
    FeatureFlagsResult, GraphEdge, GraphNode, GraphResult, GraphViewOpts, JobStatus, KeymapBinding,
    KeymapOpts, KeymapResult, PipelineJob, PipelineOpts, PipelineResult, ProblemsOpts,
    ProblemsResult, Severity, StackFrame, StackTraceOpts, StackTraceResult, TestExplorerOpts,
    TestExplorerResult, TestItem,
};
pub use viz::{
    BarListOpts, CalendarHeatmapOpts, FunnelOpts, HeatmapOpts, MeterPart, PatternMeterOpts,
    RadarOpts, RingsOpts, SankeyLink, SankeyOpts, ScatterOpts, ScatterSeries, TreemapOpts, VizItem,
};
pub use voice::{
    voice_resample, VoiceNote, VoiceNoteOpts, VoiceOrbOpts, VoiceOwner, VoiceSessionEvent,
    VoiceSessionOpts, VoiceState, VoiceWaveOpts, SILENT,
};

pub use ryuko_sys as sys;

/// Builds one frame over a context owned by an embedder. Not stable API: the
/// browser preview module uses it because the page, not Rust, drives frames
/// and end-of-frame. A panic is contained so it cannot unwind into the host.
#[doc(hidden)]
pub unsafe fn with_raw_ui<F: FnOnce(&mut Ui)>(raw: *mut sys::cui_ctx, f: F) {
    use std::cell::RefCell;
    // An embedder ends the frame after this returns, and a few widgets keep
    // pointers into the arena for their paint pass: `stack_trace` stores the
    // frame array, for one. Hold the arena until the next frame is built,
    // which is safely after the previous end-of-frame paint.
    thread_local! {
        static LAST: RefCell<Option<crate::arena::Arena>> = const { RefCell::new(None) };
    }
    LAST.with(|slot| slot.borrow_mut().take());
    let mut arena = crate::arena::Arena::new();
    let mut ui = Ui::new(raw, &mut arena);
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&mut ui)));
    LAST.with(|slot| *slot.borrow_mut() = Some(arena));
}
