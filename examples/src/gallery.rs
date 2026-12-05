//! Renders one widget from the catalog headlessly, for the site.
//!
//! ```text
//! gallery --list
//! gallery <id> <out.png> [--theme dark|light] [--accent violet] [--scale 2]
//!         [--width 720] [--height 480] [--frames 3]
//! ```

use ryuko::{
    curve_eval, icons, markdown_apply_task, voice_resample, Accent, AgentPlanOpts, AgentStatusOpts,
    AlertOpts, ApiEndpoint, ApiExplorerOpts, ApiParam, Aspect, AspectPickerOpts, AvatarOpts,
    BadgeOpts, BannerOpts, BlameCommit, BlameOpts, BoardItemOpts, BoardLinkOpts, BoardOpts,
    BoxOpts, ButtonOpts, ButtonVariant, CalendarEvent, Candle, CandlestickOpts, CanvasControlsOpts,
    CanvasOpts, CanvasToggle, CardStackOpts, CarouselOpts, ChartOpts, ChatOpts, CheckOpts,
    CheckStep, ChecklistOpts, ChipOpts, Choice, CodeOpts, Color, Command, CommentOpts, CommitEntry,
    CommitGraphOpts, ComposerOpts, ConfirmOpts, Context, ContextOpts, ControlTileOpts,
    CountdownOpts, CounterOpts, CoverageFile, CoverageOpts, CurveKey, CurveOpts, Date, DateRange,
    DateRangeOpts, Diagnostic, DiffOpts, DockPanelOpts, DockspaceOpts, DotChartOpts,
    DotDisplayOpts, DotSeries, DropzoneOpts, EmojiPickerOpts, EventTrackOpts, ExpandableCardOpts,
    ExpandableTextOpts, FaderOpts, FeatureFlag, FeatureFlagsOpts, FileBrowserOpts, FilePickerOpts,
    FilterField, FlameOpts, FlameSpan, FlameView, FontRole, Format, FormatBarOpts, FunnelOpts,
    GanttOpts, GanttTask, GaugeBand, GaugeStyle, GradientOpts, GradientSliderOpts, GradientStop,
    GradientTextOpts, GradientTrack, GraphEdge, GraphNode, GraphViewOpts, GridColumn, GridOpts,
    GridState, HeatmapOpts, HexRange, HexSelection, HexViewOpts, HistogramOpts, HistogramSeries,
    HoldOpts, HttpMethod, InlineEditOpts, InputOpts, InspectorOpts, JobStatus, KanbanColumnOpts,
    Key, KeyCombo, KeymapBinding, KeymapOpts, KnobOpts, KvEditorOpts, KvPair, LevelMeterOpts,
    ListItemOpts, LiveCursorsOpts, LiveUser, Log, LogLevel, LogViewOpts, MarkdownOpts,
    MenuItemOpts, MetricOpts, Model, ModelPickerOpts, Mods, MoneyOpts, MonthCalendarOpts,
    MonthEvent, MultiSelectOpts, NetRequest, NodeEditorOpts, NodeOpts, NodeView, NowPlaying,
    NowPlayingOpts, OptionActionOpts, PaletteStripOpts, PathBarOpts, PinOpts, PipelineJob,
    PipelineOpts, PlanStep, PresencePillOpts, PresenceUser, ProblemsOpts, ProgressOpts,
    PromptSuggestion, PromptSuggestionsOpts, PropOpts, QueryBuilderOpts, QueryField, QueryNode,
    QueryType, RadialGaugeOpts, RadioCardsOpts, RatioSliderOpts, Reaction, ReadoutOpts,
    ReasoningOpts, Rect, RegexTesterOpts, RequestBarOpts, ResponseActionsOpts, ResultCardOpts,
    RulerSliderOpts, ScheduleOpts, ScrollOpts, ScrubOpts, SeedFieldOpts, SegmentedOpts, SelectOpts,
    SelectionAction, SelectionBarOpts, SelectionRingOpts, Series, Severity, ShortcutRecorderOpts,
    SignatureOpts, Size, SkeletonGroupOpts, SliderOpts, Source, SpeedAction, SpeedDialOpts,
    SpinnerOpts, SplitBarOpts, SplitButtonOpts, StackFrame, StackTraceOpts, Status,
    StatusButtonOpts, StatusSpinnerOpts, StatusTagOpts, StepSliderOpts, SwipeAction, TabsOpts,
    TagOpts, TagStatus, TaskStatus, Terminal, TerminalOpts, TestExplorerOpts, TestItem, TextAlign,
    TextBuffer, TextFxOpts, TextStyle, Texture, ThemeMode, TickerItem, TickerOpts,
    TimeHistogramOpts, TimeOpts, TimelineClip, TimelineEditorOpts, TimelineTrack, TimelineView,
    TitleBarOpts, TocItem, ToggleGroupOpts, Token, Tone, ToolCallOpts, TraceLink, TraceMarker,
    TraceOpts, TraceSpan, TraceTrack, TraceView, TreeNode, TreeTableOpts, TreeTableState,
    TreemapOpts, Ui, UptimeOpts, UptimeService, UserMenuOpts, VeilOpts, VizItem, VoiceNote,
    VoiceNoteOpts, VoiceOrbOpts, VoiceOwner, VoiceSessionOpts, VoiceState, VoiceWaveOpts,
    WaffleOpts, WaterfallOpts, WaveformOpts, WeekCalendarOpts, WheelOpts, REGEX_ICASE, SILENT,
};

/// Every demo, in catalog order. `w` is the logical width; the image is cropped
/// to the drawn content, so the height only has to be generous.
pub struct Demo {
    pub id: &'static str,
    pub title: &'static str,
    pub group: &'static str,
    pub w: i32,
}

pub const DEMOS: &[Demo] = &[
    Demo {
        id: "button",
        title: "Button",
        group: "Actions",
        w: 420,
    },
    Demo {
        id: "icon-button",
        title: "Icon button",
        group: "Actions",
        w: 320,
    },
    Demo {
        id: "flyout-mark",
        title: "Flyout mark",
        group: "Actions",
        w: 300,
    },
    Demo {
        id: "toggle-group",
        title: "Toggle group",
        group: "Actions",
        w: 380,
    },
    Demo {
        id: "split-button",
        title: "Split button",
        group: "Actions",
        w: 380,
    },
    Demo {
        id: "confirm-button",
        title: "Confirm button",
        group: "Actions",
        w: 360,
    },
    Demo {
        id: "hold-button",
        title: "Hold button",
        group: "Actions",
        w: 360,
    },
    Demo {
        id: "copy-button",
        title: "Copy button",
        group: "Actions",
        w: 200,
    },
    Demo {
        id: "command-palette",
        title: "Command palette",
        group: "Actions",
        w: 640,
    },
    Demo {
        id: "badge",
        title: "Badge",
        group: "Display",
        w: 380,
    },
    Demo {
        id: "counter",
        title: "Counter",
        group: "Display",
        w: 420,
    },
    Demo {
        id: "ticker",
        title: "Ticker",
        group: "Display",
        w: 520,
    },
    Demo {
        id: "shortcut-label",
        title: "Shortcut label",
        group: "Display",
        w: 360,
    },
    Demo {
        id: "status-tag",
        title: "Status tag",
        group: "Display",
        w: 460,
    },
    Demo {
        id: "reactions",
        title: "Reactions",
        group: "Feedback",
        w: 380,
    },
    Demo {
        id: "banner",
        title: "Banner",
        group: "Feedback",
        w: 560,
    },
    Demo {
        id: "countdown",
        title: "Countdown",
        group: "Feedback",
        w: 460,
    },
    Demo {
        id: "checklist",
        title: "Checklist",
        group: "Feedback",
        w: 460,
    },
    Demo {
        id: "status-button",
        title: "Status button",
        group: "Feedback",
        w: 420,
    },
    Demo {
        id: "status-spinner",
        title: "Status spinner",
        group: "Feedback",
        w: 200,
    },
    Demo {
        id: "skeleton-group",
        title: "Skeleton group",
        group: "Feedback",
        w: 420,
    },
    Demo {
        id: "alert",
        title: "Alert",
        group: "Feedback",
        w: 480,
    },
    Demo {
        id: "switch",
        title: "Switch",
        group: "Forms",
        w: 320,
    },
    Demo {
        id: "checkbox",
        title: "Checkbox",
        group: "Forms",
        w: 380,
    },
    Demo {
        id: "radio",
        title: "Radio",
        group: "Forms",
        w: 320,
    },
    Demo {
        id: "slider",
        title: "Slider",
        group: "Forms",
        w: 440,
    },
    Demo {
        id: "input",
        title: "Input",
        group: "Forms",
        w: 380,
    },
    Demo {
        id: "textarea",
        title: "Textarea",
        group: "Forms",
        w: 380,
    },
    Demo {
        id: "select",
        title: "Select",
        group: "Forms",
        w: 340,
    },
    Demo {
        id: "chip",
        title: "Chip",
        group: "Forms",
        w: 420,
    },
    Demo {
        id: "inline-edit",
        title: "Inline edit",
        group: "Forms",
        w: 420,
    },
    Demo {
        id: "money-input",
        title: "Money input",
        group: "Forms",
        w: 380,
    },
    Demo {
        id: "multi-select",
        title: "Multi select",
        group: "Forms",
        w: 380,
    },
    Demo {
        id: "otp-input",
        title: "OTP input",
        group: "Forms",
        w: 380,
    },
    Demo {
        id: "radio-cards",
        title: "Radio cards",
        group: "Forms",
        w: 640,
    },
    Demo {
        id: "rating",
        title: "Rating",
        group: "Forms",
        w: 360,
    },
    Demo {
        id: "search",
        title: "Search",
        group: "Forms",
        w: 380,
    },
    Demo {
        id: "segmented",
        title: "Segmented",
        group: "Forms",
        w: 420,
    },
    Demo {
        id: "tag-input",
        title: "Tag input",
        group: "Forms",
        w: 420,
    },
    Demo {
        id: "time-picker",
        title: "Time picker",
        group: "Forms",
        w: 360,
    },
    Demo {
        id: "date-range",
        title: "Date range",
        group: "Forms",
        w: 400,
    },
    Demo {
        id: "week-calendar",
        title: "Week calendar",
        group: "Forms",
        w: 900,
    },
    Demo {
        id: "month-calendar",
        title: "Month calendar",
        group: "Forms",
        w: 820,
    },
    Demo {
        id: "range-calendar",
        title: "Range calendar",
        group: "Forms",
        w: 720,
    },
    Demo {
        id: "wheel-picker",
        title: "Wheel picker",
        group: "Forms",
        w: 420,
    },
    Demo {
        id: "prop-color",
        title: "Color input",
        group: "Forms",
        w: 400,
    },
    Demo {
        id: "password-strength",
        title: "Password strength",
        group: "Forms",
        w: 360,
    },
    Demo {
        id: "shortcut-recorder",
        title: "Shortcut recorder",
        group: "Forms",
        w: 360,
    },
    Demo {
        id: "inspector-group",
        title: "Inspector group",
        group: "Foundations",
        w: 380,
    },
    Demo {
        id: "histogram-slider",
        title: "Histogram slider",
        group: "Forms",
        w: 480,
    },
    Demo {
        id: "progress",
        title: "Progress",
        group: "Feedback",
        w: 480,
    },
    Demo {
        id: "spinner",
        title: "Spinner",
        group: "Feedback",
        w: 300,
    },
    Demo {
        id: "avatar",
        title: "Avatar",
        group: "Display",
        w: 300,
    },
    Demo {
        id: "tabs",
        title: "Tabs",
        group: "Navigation",
        w: 440,
    },
    Demo {
        id: "button-group",
        title: "Button group",
        group: "Navigation",
        w: 340,
    },
    Demo {
        id: "card-stack",
        title: "Card stack",
        group: "Navigation",
        w: 360,
    },
    Demo {
        id: "carousel",
        title: "Carousel",
        group: "Navigation",
        w: 520,
    },
    Demo {
        id: "swipe-item",
        title: "Swipe item",
        group: "Navigation",
        w: 460,
    },
    Demo {
        id: "toc",
        title: "Table of contents",
        group: "Navigation",
        w: 560,
    },
    Demo {
        id: "user-menu",
        title: "User menu",
        group: "Navigation",
        w: 300,
    },
    Demo {
        id: "dockspace",
        title: "Dockspace",
        group: "Navigation",
        w: 760,
    },
    Demo {
        id: "data-grid",
        title: "Data grid",
        group: "Data",
        w: 640,
    },
    Demo {
        id: "filter-bar",
        title: "Filter bar",
        group: "Data",
        w: 560,
    },
    Demo {
        id: "tree-table",
        title: "Tree table",
        group: "Data",
        w: 620,
    },
    Demo {
        id: "tree-cell",
        title: "Tree cell",
        group: "Data",
        w: 420,
    },
    Demo {
        id: "inspector",
        title: "Inspector",
        group: "Forms",
        w: 420,
    },
    Demo {
        id: "kv-editor",
        title: "Key-value editor",
        group: "Forms",
        w: 560,
    },
    Demo {
        id: "terminal",
        title: "Terminal",
        group: "Dev tools",
        w: 640,
    },
    Demo {
        id: "log-view",
        title: "Log view",
        group: "Dev tools",
        w: 620,
    },
    Demo {
        id: "hex-view",
        title: "Hex view",
        group: "Dev tools",
        w: 620,
    },
    Demo {
        id: "request-bar",
        title: "Request bar",
        group: "Dev tools",
        w: 620,
    },
    Demo {
        id: "problems",
        title: "Problems panel",
        group: "Dev tools",
        w: 600,
    },
    Demo {
        id: "pipeline",
        title: "Pipeline",
        group: "Dev tools",
        w: 760,
    },
    Demo {
        id: "keymap",
        title: "Keymap",
        group: "Dev tools",
        w: 760,
    },
    Demo {
        id: "commit-graph",
        title: "Commit graph",
        group: "Dev tools",
        w: 720,
    },
    Demo {
        id: "graph-view",
        title: "Dependency graph",
        group: "Dev tools",
        w: 640,
    },
    Demo {
        id: "test-explorer",
        title: "Test explorer",
        group: "Dev tools",
        w: 640,
    },
    Demo {
        id: "stack-trace",
        title: "Stack trace",
        group: "Dev tools",
        w: 660,
    },
    Demo {
        id: "blame",
        title: "Blame",
        group: "Dev tools",
        w: 720,
    },
    Demo {
        id: "feature-flags",
        title: "Feature flags",
        group: "Dev tools",
        w: 720,
    },
    Demo {
        id: "api-explorer",
        title: "API explorer",
        group: "Dev tools",
        w: 580,
    },
    Demo {
        id: "flame-graph",
        title: "Flame graph",
        group: "Profilers",
        w: 660,
    },
    Demo {
        id: "trace-view",
        title: "Trace view",
        group: "Profilers",
        w: 700,
    },
    Demo {
        id: "waterfall",
        title: "Network waterfall",
        group: "Profilers",
        w: 700,
    },
    Demo {
        id: "coverage",
        title: "Coverage",
        group: "Profilers",
        w: 760,
    },
    Demo {
        id: "node-editor",
        title: "Node editor",
        group: "Profilers",
        w: 720,
    },
    Demo {
        id: "board",
        title: "Board",
        group: "Data",
        w: 760,
    },
    Demo {
        id: "title-bar",
        title: "Title bar",
        group: "Navigation",
        w: 720,
    },
    Demo {
        id: "kanban",
        title: "Kanban board",
        group: "Data",
        w: 760,
    },
    Demo {
        id: "gantt",
        title: "Gantt chart",
        group: "Charts",
        w: 880,
    },
    Demo {
        id: "schedule",
        title: "Schedule picker",
        group: "Forms",
        w: 420,
    },
    Demo {
        id: "regex",
        title: "Regex tester",
        group: "Forms",
        w: 520,
    },
    Demo {
        id: "query-builder",
        title: "Query builder",
        group: "Forms",
        w: 520,
    },
    Demo {
        id: "timeline",
        title: "Timeline editor",
        group: "Charts",
        w: 760,
    },
    Demo {
        id: "list",
        title: "List",
        group: "Data",
        w: 400,
    },
    Demo {
        id: "metric",
        title: "Metric",
        group: "Data",
        w: 480,
    },
    Demo {
        id: "line-chart",
        title: "Line chart",
        group: "Charts",
        w: 560,
    },
    Demo {
        id: "heatmap",
        title: "Heatmap",
        group: "Charts",
        w: 480,
    },
    Demo {
        id: "funnel",
        title: "Funnel",
        group: "Charts",
        w: 460,
    },
    Demo {
        id: "treemap",
        title: "Treemap",
        group: "Charts",
        w: 480,
    },
    Demo {
        id: "gauge",
        title: "Gauge",
        group: "Charts",
        w: 320,
    },
    Demo {
        id: "markdown",
        title: "Markdown",
        group: "Content",
        w: 520,
    },
    Demo {
        id: "chat-thread",
        title: "Chat thread",
        group: "Content",
        w: 560,
    },
    Demo {
        id: "comment-thread",
        title: "Comment thread",
        group: "Content",
        w: 560,
    },
    Demo {
        id: "text-effects",
        title: "Text effects",
        group: "Content",
        w: 620,
    },
    Demo {
        id: "text-motion",
        title: "Text motion",
        group: "Content",
        w: 620,
    },
    Demo {
        id: "voice-session",
        title: "Voice session",
        group: "Content",
        w: 640,
    },
    Demo {
        id: "voice-note",
        title: "Voice note",
        group: "Content",
        w: 560,
    },
    Demo {
        id: "now-playing",
        title: "Now playing",
        group: "Content",
        w: 400,
    },
    Demo {
        id: "presence",
        title: "Presence",
        group: "Content",
        w: 560,
    },
    Demo {
        id: "gauges",
        title: "Gauges",
        group: "Display",
        w: 620,
    },
    Demo {
        id: "dial-controls",
        title: "Dials and meters",
        group: "Display",
        w: 620,
    },
    Demo {
        id: "curve-editor",
        title: "Curve editor",
        group: "Display",
        w: 620,
    },
    Demo {
        id: "gradient-editor",
        title: "Gradient editor",
        group: "Display",
        w: 620,
    },
    Demo {
        id: "signature-pad",
        title: "Signature pad",
        group: "Content",
        w: 560,
    },
    Demo {
        id: "adjusters",
        title: "Adjusters",
        group: "Forms",
        w: 560,
    },
    Demo {
        id: "pickers",
        title: "Pickers",
        group: "Forms",
        w: 600,
    },
    Demo {
        id: "tiles-dial",
        title: "Tiles and dial",
        group: "Forms",
        w: 520,
    },
    Demo {
        id: "waffle-split",
        title: "Waffle and split bar",
        group: "Charts",
        w: 480,
    },
    Demo {
        id: "candlestick",
        title: "Candlestick",
        group: "Charts",
        w: 720,
    },
    Demo {
        id: "dot-chart",
        title: "Dot chart and histogram",
        group: "Charts",
        w: 640,
    },
    Demo {
        id: "uptime",
        title: "Uptime board",
        group: "Charts",
        w: 600,
    },
    Demo {
        id: "event-track",
        title: "Event track",
        group: "Charts",
        w: 680,
    },
    Demo {
        id: "format-bar",
        title: "Format bar",
        group: "Display",
        w: 560,
    },
    Demo {
        id: "canvas-chrome",
        title: "Canvas controls",
        group: "Display",
        w: 600,
    },
    Demo {
        id: "file-browser",
        title: "File browser",
        group: "Navigation",
        w: 720,
    },
    Demo {
        id: "file-picker",
        title: "Dropzone and picker",
        group: "Forms",
        w: 560,
    },
    Demo {
        id: "emoji",
        title: "Emoji",
        group: "Content",
        w: 400,
    },
    Demo {
        id: "fonts",
        title: "Font roles",
        group: "Content",
        w: 620,
    },
    Demo {
        id: "agent-plan",
        title: "Agent plan",
        group: "Agent",
        w: 560,
    },
    Demo {
        id: "reasoning",
        title: "Reasoning",
        group: "Agent",
        w: 620,
    },
    Demo {
        id: "prompt-suggestions",
        title: "Prompt suggestions",
        group: "Agent",
        w: 620,
    },
    Demo {
        id: "chat-composer",
        title: "Chat composer",
        group: "Content",
        w: 640,
    },
    Demo {
        id: "code",
        title: "Code block",
        group: "Content",
        w: 520,
    },
    Demo {
        id: "diff",
        title: "Diff",
        group: "Content",
        w: 520,
    },
    Demo {
        id: "result-card",
        title: "Result card",
        group: "Content",
        w: 340,
    },
    Demo {
        id: "expandable-card",
        title: "Expandable card",
        group: "Content",
        w: 460,
    },
    Demo {
        id: "expandable-text",
        title: "Expandable text",
        group: "Content",
        w: 460,
    },
    Demo {
        id: "veil",
        title: "Veil",
        group: "Content",
        w: 420,
    },
    Demo {
        id: "theme",
        title: "Theme",
        group: "Foundations",
        w: 500,
    },
];

/// The demo for a catalog id, if there is one.
pub fn demo(id: &str) -> Option<&'static Demo> {
    DEMOS.iter().find(|d| d.id == id)
}

/// Renders one demo in the padded column the gallery and the site share.
pub fn draw(id: &str, ui: &mut Ui, state: &mut State) {
    ui.column(BoxOpts::new().pad(16.0).gap(10.0), |ui| {
        run(id, ui, state);
    });
}

pub struct State {
    text: TextBuffer,
    notes: TextBuffer,
    chat: TextBuffer,
    chat_model: i32,
    vote: i32,
    agent_model: i32,
    comment_likes: i32,
    comment_liked: bool,
    flag: bool,
    choice: i32,
    item: i32,
    tab: i32,
    value: f32,
    low: f32,
    high: f32,
    diff_row: i32,
    bins: [f32; 16],
    series: [f32; 24],
    other: [f32; 24],
    cells: [f32; 84],
    reactions: [Reaction; 3],
    image: Option<Texture>,
    chip_on: bool,
    label: TextBuffer,
    money: f64,
    picked: [bool; 4],
    otp: TextBuffer,
    plan: i32,
    stars: i32,
    query: TextBuffer,
    segment: i32,
    tags: TextBuffer,
    hour: i32,
    minute: i32,
    range: DateRange,
    month: i32,
    accent: Color,
    transform_open: bool,
    toggles: [bool; 3],
    split: i32,
    palette_open: bool,
    combo: KeyCombo,
    password: TextBuffer,
    banner_open: bool,
    steps: [CheckStep; 3],
    card_open: bool,
    revealed: bool,
    slide: i32,
    deck: i32,
    panels: [bool; 3],
    grid: GridState,
    filters: [u32; 2],
    search: TextBuffer,
    tree: TreeTableState,
    tree_nodes: Vec<TreeNode>,
    tree_menu: i32,
    folders: [bool; 2],
    inspector_open: bool,
    inspector_style: bool,
    width: f32,
    columns: i32,
    margin: [f32; 4],
    shadow: bool,
    name: TextBuffer,
    mode: i32,
    headers: [KvPair; 4],
    header_count: i32,
    term: Terminal,
    log: Log,
    hex: HexSelection,
    bytes: Vec<u8>,
    req_method: HttpMethod,
    req_url: TextBuffer,
    req_status: i32,
    req_seconds: f64,
    flame_spans: Vec<FlameSpan>,
    flame_view: FlameView,
    flame_sel: i32,
    tracks: Vec<TraceTrack>,
    trace_spans: Vec<TraceSpan>,
    trace_view: TraceView,
    trace_sel: i32,
    requests: Vec<NetRequest>,
    net_sel: i32,
    files: Vec<CoverageFile>,
    node_view: NodeView,
    node_pos: [(f32, f32); 3],
    cron: TextBuffer,
    regex_pattern: TextBuffer,
    regex_text: TextBuffer,
    regex_flags: i32,
    query_nodes: Vec<QueryNode>,
    tl_tracks: Vec<TimelineTrack>,
    tl_time: f32,
    tl_view: TimelineView,
    md_text: String,
    cal_month: Date,
    cal_selected: Date,
    cal_range: DateRange,
    week_events: Vec<CalendarEvent>,
    job_selected: i32,
    commit_selected: i32,
    node_selected: i32,
    endpoint_selected: i32,
    flags: Vec<FeatureFlag>,
    voice_progress: f32,
    voice_muted: bool,
    voice: VoiceNote,
    voice_reply: VoiceNote,
    track: NowPlaying,
    gain: f32,
    pan: f32,
    channels: [f32; 2],
    ease: [CurveKey; 8],
    ease_count: usize,
    ease_sel: i32,
    stops: [GradientStop; 6],
    stops_count: usize,
    stop_sel: i32,
    hue: f32,
    hue_color: Color,
    opacity: f32,
    warmth: f32,
    range_lo: f32,
    range_hi: f32,
    coffee: f32,
    ruler_size: f32,
    blur: f32,
    variations: i32,
    tile_on: bool,
    aspect_pick: i32,
    save_format: i32,
    seed: u32,
    seed_locked: bool,
    palette: [Color; 5],
    palette_locked: [bool; 5],
    palette_seed: u32,
    dial_hour: i32,
    dial_minute: i32,
    track_times: [f64; 16],
    track_count: usize,
    track_selected: i32,
    format: Format,
    format_link: bool,
    canvas_view: NodeView,
    canvas_grid: bool,
    canvas_snaps: bool,
    selected_rows: [bool; 4],
    browser_path: String,
    picker_open: bool,
    picker_note: String,
    avatar: Texture,
    emoji_tone: i32,
    emoji_picked: String,
    path_segment: i32,
    path_clicked: Option<usize>,
    font_role: i32,
    board_rects: [Rect; 3],
    board_view: NodeView,
    board_label: TextBuffer,
}

#[allow(clippy::new_without_default)] // the site calls new(); a Default adds nothing
impl State {
    pub fn new() -> Self {
        Self {
            text: TextBuffer::new("Ryuko"),
            notes: TextBuffer::new("Safe Rust over CUI"),
            chat: TextBuffer::new(""),
            chat_model: 1,
            vote: 0,
            agent_model: 0,
            comment_likes: 12,
            comment_liked: false,
            flag: true,
            choice: 1,
            item: 0,
            tab: 0,
            value: 62.0,
            low: 20.0,
            high: 80.0,
            diff_row: 0,
            bins: [
                1.0, 2.0, 4.0, 7.0, 9.0, 8.0, 5.0, 3.0, 4.0, 6.0, 8.0, 6.0, 3.0, 2.0, 1.0, 1.0,
            ],
            series: [
                3.0, 5.0, 4.0, 7.0, 6.0, 9.0, 8.0, 11.0, 10.0, 8.0, 12.0, 14.0, 13.0, 15.0, 12.0,
                10.0, 11.0, 13.0, 15.0, 17.0, 16.0, 18.0, 20.0, 19.0,
            ],
            other: [
                2.0, 3.0, 5.0, 4.0, 6.0, 7.0, 6.0, 8.0, 9.0, 7.0, 9.0, 11.0, 10.0, 12.0, 11.0, 9.0,
                10.0, 11.0, 13.0, 14.0, 13.0, 15.0, 16.0, 17.0,
            ],
            cells: [0.0; 84],
            reactions: [
                Reaction {
                    icon: icons::HEART.into(),
                    count: 12,
                    active: true,
                },
                Reaction {
                    icon: icons::THUMBS_UP.into(),
                    count: 4,
                    active: false,
                },
                Reaction {
                    icon: icons::SPARKLES.into(),
                    count: 2,
                    active: false,
                },
            ],
            image: None,
            chip_on: true,
            label: TextBuffer::new("Untitled document"),
            money: 1299.5,
            picked: [true, true, false, false],
            otp: TextBuffer::with_capacity("", 7),
            plan: 1,
            stars: 4,
            query: TextBuffer::new(""),
            segment: 1,
            tags: TextBuffer::new("rust, immediate-mode"),
            hour: 14,
            minute: 30,
            range: DateRange::new(Date::new(2026, 11, 1), Date::new(2026, 11, 28)),
            month: 10,
            accent: Color::rgb(96, 132, 240),
            transform_open: true,
            toggles: [true, false, false],
            split: -1,
            palette_open: true,
            combo: KeyCombo::new(Mods::CTRL | Mods::SHIFT, Key::P),
            password: TextBuffer::new("correct horse battery staple"),
            banner_open: true,
            steps: [
                CheckStep::new("Create a project").done(true),
                CheckStep::new("Invite a teammate").action("Invite"),
                CheckStep::new("Ship your first frame"),
            ],
            card_open: true,
            revealed: false,
            slide: 0,
            deck: 0,
            panels: [true, true, true],
            grid: GridState::new(5),
            filters: [1u32, 0u32],
            search: TextBuffer::new(""),
            tree: TreeTableState::new(),
            tree_nodes: {
                let mut nodes = vec![TreeNode::new(); 5];
                nodes[0].first_child = 1;
                nodes[0] = nodes[0].open(true);
                nodes[1].parent = 0;
                nodes[1].first_child = 3;
                nodes[1].next_sibling = 2;
                nodes[1] = nodes[1].open(true);
                nodes[2].parent = 0;
                nodes[2].next_sibling = 4;
                nodes[3].parent = 1;
                nodes[4].parent = 0;
                nodes
            },
            tree_menu: -1,
            folders: [true, false],
            inspector_open: true,
            inspector_style: true,
            width: 280.0,
            columns: 3,
            margin: [8.0, 12.0, 8.0, 12.0],
            shadow: true,
            name: TextBuffer::new("Panel"),
            mode: 1,
            headers: [
                KvPair::new("Accept", "application/json"),
                KvPair::new("Authorization", "Bearer ..."),
                KvPair::default(),
                KvPair::default(),
            ],
            header_count: 2,
            term: {
                let mut term = Terminal::new(8192, 128);
                term.writeln("$ cargo test");
                term.writeln("   Compiling ryuko v0.1.0");
                term.writeln("    Finished in 2.4s");
                term.write("\x1b[32mok\x1b[0m 33 test binaries passed\n");
                term
            },
            log: {
                let mut log = Log::new(16384, 256);
                log.set_time(1.5);
                log.append(LogLevel::Info, "dev server listening on :3000");
                log.set_time(2.25);
                log.append(LogLevel::Debug, "hot reload: 3 modules");
                log.set_time(4.0);
                log.append(LogLevel::Warn, "slow query took 812 ms");
                log.set_time(6.75);
                log.append(LogLevel::Error, "connection reset by peer");
                log
            },
            hex: HexSelection::default(),
            bytes: {
                let mut bytes: Vec<u8> = (0..=127u8).collect();
                bytes[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
                bytes
            },
            req_method: HttpMethod::Get,
            req_url: TextBuffer::new("https://api.dev/items"),
            req_status: 200,
            req_seconds: 0.184,
            flame_spans: {
                let mut spans = vec![
                    FlameSpan::new("main", 0.0, 1.0, 0),
                    FlameSpan::new("parse", 0.0, 0.35, 1),
                    FlameSpan::new("lex", 0.0, 0.12, 2),
                    FlameSpan::new("ast", 0.12, 0.35, 2),
                    FlameSpan::new("render", 0.35, 1.0, 1),
                    FlameSpan::new("layout", 0.35, 0.6, 2),
                    FlameSpan::new("paint", 0.6, 1.0, 2),
                ];
                FlameSpan::sort(&mut spans);
                spans
            },
            flame_view: FlameView::default(),
            flame_sel: -1,
            tracks: vec![TraceTrack::new("main"), TraceTrack::new("worker")],
            trace_spans: {
                let mut spans = vec![
                    TraceSpan::new("request", 0.0, 0.9, 0, 0),
                    TraceSpan::new("auth", 0.05, 0.2, 0, 1),
                    TraceSpan::new("db", 0.2, 0.5, 0, 1),
                    TraceSpan::new("job", 0.15, 0.85, 1, 0),
                    TraceSpan::new("chunk", 0.2, 0.45, 1, 1),
                    TraceSpan::new("flush", 0.5, 0.8, 1, 1),
                ];
                TraceSpan::sort(&mut spans);
                spans
            },
            trace_view: TraceView::default(),
            trace_sel: -1,
            requests: vec![
                NetRequest::new("/index.html", "GET", 0.0)
                    .size(1240.0)
                    .kind("document")
                    .timing([0.0, 0.01, 0.02, 0.03, 0.06, 0.04]),
                NetRequest::new("/app.js", "GET", 0.12)
                    .size(48210.0)
                    .kind("script")
                    .timing([0.01, 0.0, 0.02, 0.03, 0.08, 0.12]),
                NetRequest::new("/api/items", "GET", 0.3)
                    .size(8600.0)
                    .timing([0.02, 0.0, 0.03, 0.04, 0.18, 0.05]),
                NetRequest::new("/theme.css", "GET", 0.36)
                    .size(3120.0)
                    .kind("stylesheet")
                    .timing([0.01, 0.0, 0.01, 0.02, 0.04, 0.03]),
                NetRequest::new("/api/save", "POST", 0.62)
                    .size(420.0)
                    .status(204)
                    .timing([0.01, 0.0, 0.02, 0.03, 0.12, 0.01]),
            ],
            net_sel: -1,
            files: vec![
                CoverageFile::new("ryuko/src/ui.rs", 820, 790)
                    .branches(140, 120)
                    .functions(64, 62),
                CoverageFile::new("ryuko/src/table.rs", 610, 520)
                    .branches(96, 71)
                    .functions(38, 35),
                CoverageFile::new("ryuko/src/forms.rs", 940, 610)
                    .branches(180, 96)
                    .functions(72, 58),
                CoverageFile::new("ryuko/src/nav.rs", 520, 470)
                    .branches(88, 74)
                    .functions(31, 30),
                CoverageFile::new("ryuko-sys/build.rs", 210, 120)
                    .branches(24, 9)
                    .functions(12, 9),
            ],
            node_view: NodeView::default(),
            node_pos: [(0.0, 0.0), (250.0, -40.0), (250.0, 130.0)],
            cron: TextBuffer::new("0 9 * * 1-5"),
            regex_pattern: TextBuffer::new("([a-z]+)@([a-z]+)"),
            regex_text: TextBuffer::new("mira@ryuko.dev and al@cui.dev"),
            regex_flags: REGEX_ICASE,
            query_nodes: vec![
                QueryNode {
                    group: true,
                    ..QueryNode::default()
                },
                QueryNode {
                    depth: 1,
                    field: 1,
                    value: "open".to_string(),
                    ..QueryNode::default()
                },
                QueryNode {
                    depth: 1,
                    field: 0,
                    op: 2,
                    value: "mira".to_string(),
                    ..QueryNode::default()
                },
            ],
            tl_tracks: {
                let mut rotation = Vec::with_capacity(16);
                rotation.extend([
                    CurveKey::new(0.0, 0.0),
                    CurveKey::new(1.2, 40.0),
                    CurveKey::new(2.6, 20.0),
                    CurveKey::new(4.0, 0.0),
                ]);
                let mut opacity = Vec::with_capacity(16);
                opacity.extend([CurveKey::new(0.0, 0.0), CurveKey::new(4.0, 180.0)]);
                vec![
                    TimelineTrack {
                        name: "Hero".to_string(),
                        ..TimelineTrack::default()
                    },
                    TimelineTrack {
                        name: "Rotation".to_string(),
                        color: 2,
                        keys: rotation,
                        ..TimelineTrack::default()
                    },
                    TimelineTrack {
                        name: "Opacity".to_string(),
                        color: 3,
                        keys: opacity,
                        clips: vec![TimelineClip {
                            start: 0.5,
                            end: 2.5,
                            offset: 0.0,
                            name: "take 1".to_string(),
                            selected: false,
                        }],
                        ..TimelineTrack::default()
                    },
                ]
            },
            tl_time: 1.2,
            tl_view: TimelineView::default(),
            md_text: String::from(
                "## Notes\n\nRyuko is a **safe** wrapper over `CUI`.\n\n- [x] no unsafe in the public API\n- [ ] one method per widget\n- [ ] a headless test each\n",
            ),
            cal_month: Date::new(2026, 12, 1),
            cal_selected: Date::new(2026, 12, 3),
            cal_range: DateRange::new(Date::new(2026, 12, 1), Date::new(2026, 12, 10)),
            week_events: vec![
                CalendarEvent {
                    title: "Standup".to_string(),
                    detail: Some("Room 2".to_string()),
                    day: 0,
                    start: 9.0,
                    end: 9.5,
                    tone: Tone::Info,
                },
                CalendarEvent {
                    title: "Design review".to_string(),
                    detail: Some("Studio".to_string()),
                    day: 2,
                    start: 13.5,
                    end: 15.0,
                    tone: Tone::Accent,
                },
                CalendarEvent {
                    title: "Pair on the grid".to_string(),
                    detail: None,
                    day: 3,
                    start: 11.0,
                    end: 12.5,
                    tone: Tone::Success,
                },
                CalendarEvent {
                    title: "Release".to_string(),
                    detail: None,
                    day: 4,
                    start: 16.0,
                    end: 17.0,
                    tone: Tone::Warning,
                },
            ],
            job_selected: -1,
            commit_selected: -1,
            node_selected: -1,
            endpoint_selected: -1,
            flags: vec![
                FeatureFlag {
                    key: "new_home".to_string(),
                    description: "The redesigned home page".to_string(),
                    on: [true, true, false, false, false, false, false, false],
                    rollout: [100, 25, 0, 0, 0, 0, 0, 0],
                },
                FeatureFlag {
                    key: "fast_search".to_string(),
                    description: "Search behind the command palette".to_string(),
                    on: [true, true, true, false, false, false, false, false],
                    rollout: [100, 100, 50, 0, 0, 0, 0, 0],
                },
                FeatureFlag {
                    key: "beta_canvas".to_string(),
                    description: "The new canvas renderer".to_string(),
                    on: [true, false, false, false, false, false, false, false],
                    rollout: [100, 0, 0, 0, 0, 0, 0, 0],
                },
            ],
            voice_progress: 0.35,
            voice_muted: false,
            voice: VoiceNote {
                duration: 18.0,
                ..VoiceNote::default()
            },
            voice_reply: VoiceNote {
                duration: 9.5,
                ..VoiceNote::default()
            },
            track: NowPlaying {
                title: "Kite".to_string(),
                artist: "Sora".to_string(),
                position: 42.0,
                duration: 186.0,
                playing: true,
                ..NowPlaying::default()
            },
            gain: 0.6,
            pan: -0.2,
            channels: [0.82, 0.54],
            ease: {
                let mut ease = [CurveKey::new(0.0, 0.0); 8];
                ease[0] = CurveKey::new(0.0, 0.0);
                ease[1] = CurveKey::new(0.42, 0.1);
                ease[2] = CurveKey::new(0.62, 0.88);
                ease[3] = CurveKey::new(1.0, 1.0);
                ease
            },
            ease_count: 4,
            ease_sel: -1,
            stops: {
                let mut stops = [GradientStop::new(0.0, Color::TRANSPARENT); 6];
                stops[0] = GradientStop::new(0.0, Color::rgb(0x0E, 0x9F, 0x6E));
                stops[1] = GradientStop::new(0.55, Color::rgb(0x38, 0xBD, 0xF8));
                stops[2] = GradientStop::new(1.0, Color::rgb(0x8B, 0x5C, 0xF6));
                stops
            },
            stops_count: 3,
            stop_sel: -1,
            hue: 210.0,
            hue_color: Color::TRANSPARENT,
            opacity: 0.72,
            warmth: 4200.0,
            range_lo: 20.0,
            range_hi: 80.0,
            coffee: 0.4,
            ruler_size: 12.0,
            blur: 4.0,
            variations: 2,
            tile_on: true,
            aspect_pick: 2,
            save_format: 0,
            seed: 7,
            seed_locked: false,
            palette: [
                Color::rgb(0x0E, 0x9F, 0x6E),
                Color::rgb(0x38, 0xBD, 0xF8),
                Color::rgb(0x8B, 0x5C, 0xF6),
                Color::rgb(0xF5, 0x9E, 0x0B),
                Color::rgb(0xEF, 0x44, 0x44),
            ],
            palette_locked: [false; 5],
            palette_seed: 11,
            dial_hour: 9,
            dial_minute: 30,
            track_times: [0.5, 2.25, 5.0, 8.5, 12.0, 15.75, 19.0, 21.5, 0.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 0.0, 0.0],
            track_count: 8,
            track_selected: -1,
            format: Format::default(),
            format_link: false,
            canvas_view: NodeView {
                x: 0.0,
                y: 0.0,
                zoom: 1.0,
            },
            canvas_grid: true,
            canvas_snaps: false,
            selected_rows: [true, true, false, false],
            browser_path: "web".to_owned(),
            picker_open: false,
            picker_note: String::new(),
            avatar: Texture::NONE,
            emoji_tone: 0,
            emoji_picked: String::new(),
            path_segment: -1,
            path_clicked: None,
            font_role: 0,
            board_rects: [
                Rect {
                    x: 24.0,
                    y: 24.0,
                    w: 190.0,
                    h: 104.0,
                },
                Rect {
                    x: 300.0,
                    y: 132.0,
                    w: 190.0,
                    h: 104.0,
                },
                Rect {
                    x: 24.0,
                    y: 248.0,
                    w: 190.0,
                    h: 104.0,
                },
            ],
            board_view: NodeView {
                x: 0.0,
                y: 0.0,
                zoom: 1.0,
            },
            board_label: TextBuffer::new("next"),
        }
    }
}

pub fn run(id: &str, ui: &mut Ui, state: &mut State) {
    match id {
        "button" => {
            ui.row(BoxOpts::new().gap(8.0), |ui| {
                ui.button("Primary", ButtonOpts::new().variant(ButtonVariant::Primary));
                ui.button("Outline", ButtonOpts::new().variant(ButtonVariant::Outline));
                ui.button("Ghost", ButtonOpts::new());
                ui.button("Disabled", ButtonOpts::new().disabled(true));
            });
        }
        "icon-button" => {
            ui.row(BoxOpts::new().gap(6.0), |ui| {
                ui.icon_button(icons::PLUS, ButtonOpts::new().tooltip("Add"));
                ui.icon_button(
                    icons::SETTINGS,
                    ButtonOpts::new().variant(ButtonVariant::Outline),
                );
                ui.icon_button(
                    icons::TRASH_2,
                    ButtonOpts::new().variant(ButtonVariant::Secondary),
                );
                ui.icon_button(
                    icons::PLAY,
                    ButtonOpts::new()
                        .variant(ButtonVariant::Primary)
                        .selected(true),
                );
            });
        }
        "flyout-mark" => {
            ui.row(BoxOpts::new().gap(6.0), |ui| {
                ui.button("Export", ButtonOpts::new().variant(ButtonVariant::Outline));
                ui.flyout_mark();
                ui.button("Share", ButtonOpts::new());
                ui.flyout_mark();
            });
        }
        "counter" => {
            ui.counter("c", 48210.0, CounterOpts::new().group_thousands(true));
            ui.gap(4.0);
            ui.counter(
                "c2",
                1234.5,
                CounterOpts::new()
                    .format("%.1f")
                    .size(22.0)
                    .group_thousands(true),
            );
        }
        "ticker" => {
            let items = [
                TickerItem::new("BTC").value("64,120").delta(2.4),
                TickerItem::new("ETH").value("3,180").delta(-1.2),
                TickerItem::new("LATENCY")
                    .value("41 ms")
                    .delta(-6.0)
                    .lower_is_better(true),
            ];
            ui.ticker("t", &items, TickerOpts::new().height(44.0));
        }
        "shortcut-label" => {
            let combos = [
                KeyCombo::new(Mods::CTRL, Key::S),
                KeyCombo::new(Mods::CTRL | Mods::SHIFT, Key::K),
                KeyCombo::new(Mods::ALT, Key::Enter),
            ];
            ui.row(BoxOpts::new().gap(8.0), |ui| {
                for combo in combos {
                    let label = ui.shortcut_label(combo);
                    ui.kbd(&label);
                }
            });
        }
        "reactions" => {
            ui.reactions("reactions", &mut state.reactions);
        }
        "result-card" => {
            let image = *state.image.get_or_insert_with(|| {
                let mut rgba = Vec::with_capacity(96 * 96 * 4);
                for y in 0..96 {
                    for x in 0..96 {
                        rgba.extend_from_slice(&[
                            (30 + x * 2) as u8,
                            (40 + y * 2) as u8,
                            (90 + (x + y) / 2) as u8,
                            255,
                        ]);
                    }
                }
                ui.image_create(96, 96, &rgba)
            });
            ui.result_card(
                "res",
                image,
                "Cover render",
                ResultCardOpts::new()
                    .caption("A generated frame, cropped to the card")
                    .badge("Done in 4.2 s"),
            );
        }
        "badge" => {
            ui.row(BoxOpts::new().gap(8.0), |ui| {
                ui.badge("New", BadgeOpts::new().tone(Tone::Info).dot(true));
                ui.badge("Stable", BadgeOpts::new().tone(Tone::Success).solid(true));
                ui.badge("Beta", BadgeOpts::new().tone(Tone::Warning));
                ui.badge("Failed", BadgeOpts::new().tone(Tone::Danger));
            });
        }
        "alert" => {
            ui.alert(
                "Heads up",
                AlertOpts::new().description("Ryuko wraps CUI without hiding it."),
            );
            ui.gap(8.0);
            ui.alert(
                "Saved",
                AlertOpts::new()
                    .tone(Tone::Success)
                    .description("The frame rendered cleanly."),
            );
        }
        "switch" => {
            ui.switch("Enabled", &mut state.flag);
        }
        "checkbox" => {
            ui.checkbox("Subscribe", &mut state.flag, CheckOpts::new());
            ui.gap(6.0);
            ui.checkbox(
                "With a hint",
                &mut state.flag,
                CheckOpts::new().description("One line under the label"),
            );
        }
        "radio" => {
            ui.radio("Fast", &mut state.choice, 0, CheckOpts::new());
            ui.radio("Balanced", &mut state.choice, 1, CheckOpts::new());
            ui.radio("Thorough", &mut state.choice, 2, CheckOpts::new());
        }
        "slider" => {
            ui.slider(
                "Volume",
                &mut state.value,
                0.0,
                100.0,
                SliderOpts::new().show_value(true),
            );
        }
        "input" => {
            ui.input("name", &mut state.text, InputOpts::new().label("Name"));
        }
        "textarea" => {
            ui.textarea(
                "notes",
                &mut state.notes,
                InputOpts::new().label("Notes").height(72.0),
            );
        }
        "select" => {
            ui.select(
                "item",
                &["Alpha", "Beta", "Gamma"],
                &mut state.item,
                SelectOpts::new().label("Item"),
            );
        }
        "chip" => {
            ui.row(BoxOpts::new().gap(6.0), |ui| {
                ui.chip("Beta", &mut state.chip_on, ChipOpts::new());
                ui.chip("Stable", &mut false, ChipOpts::new());
                ui.chip(
                    "Archived",
                    &mut false,
                    ChipOpts::new().icon(icons::ARCHIVE).disabled(true),
                );
            });
        }
        "inline-edit" => {
            ui.inline_edit("name", &mut state.label, InlineEditOpts::new());
            ui.gap(4.0);
            ui.inline_edit(
                "note",
                &mut state.notes,
                InlineEditOpts::new().placeholder("Click to rename"),
            );
        }
        "money-input" => {
            ui.money_input(
                "price",
                &mut state.money,
                MoneyOpts::new()
                    .label("Invoice total")
                    .code("USD")
                    .decimals(2),
            );
        }
        "multi-select" => {
            ui.multi_select(
                "labels",
                &["Bug", "Docs", "UI", "Performance"],
                &mut state.picked,
                MultiSelectOpts::new().label("Labels").searchable(true),
            );
        }
        "otp-input" => {
            ui.otp_input("otp", &mut state.otp, 6);
        }
        "radio-cards" => {
            let choices = [
                Choice::new("Starter")
                    .description("One seat, community support")
                    .icon(icons::BOX),
                Choice::new("Team")
                    .description("Ten seats, priority queue")
                    .icon(icons::SPARKLES)
                    .badge("Popular"),
                Choice::new("Studio")
                    .description("Unlimited seats, SSO")
                    .icon(icons::BUILDING_2),
            ];
            ui.radio_cards("plan", &choices, &mut state.plan, RadioCardsOpts::new());
        }
        "rating" => {
            ui.rating("stars", &mut state.stars, 5);
        }
        "search" => {
            ui.search(
                "q",
                &mut state.query,
                InputOpts::new().placeholder("Search components"),
            );
        }
        "segmented" => {
            ui.segmented(
                "period",
                &["Day", "Week", "Month"],
                &mut state.segment,
                SegmentedOpts::new(),
            );
        }
        "tag-input" => {
            ui.tag_input(
                "tags",
                &mut state.tags,
                TagOpts::new().label("Tags").placeholder("Add a tag"),
            );
        }
        "time-picker" => {
            ui.time_picker(
                "time",
                &mut state.hour,
                &mut state.minute,
                TimeOpts::new().label("Starts at").twelve_hour(true),
            );
        }
        "date-range" => {
            ui.date_range_picker(
                "range",
                &mut state.range,
                DateRangeOpts::new().label("Sprint"),
            );
        }
        "wheel-picker" => {
            let months = [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ];
            ui.row(BoxOpts::new().gap(6.0), |ui| {
                ui.wheel_picker(
                    "month",
                    &months,
                    &mut state.month,
                    WheelOpts::new().join_right(true),
                );
                ui.wheel_picker(
                    "year",
                    &["2024", "2025", "2026", "2027"],
                    &mut state.item,
                    WheelOpts::new().join_left(true),
                );
            });
        }
        "prop-color" => {
            ui.prop_color("Accent", &mut state.accent, PropOpts::new());
        }
        "inspector-group" => {
            ui.inspector_group("Transform", &mut state.transform_open);
            ui.text("Position, size and rotation");
        }
        "toggle-group" => {
            ui.toggle_group(
                "toggles",
                &["Bold", "Italic", "Underline"],
                &mut state.toggles,
                ToggleGroupOpts::new(),
            );
        }
        "split-button" => {
            state.split = ui.split_button(
                "Deploy",
                &["Preview", "Production"],
                SplitButtonOpts::new().icon(icons::ROCKET),
            );
        }
        "confirm-button" => {
            ui.confirm_button(
                "Delete project",
                ConfirmOpts::new()
                    .variant(ButtonVariant::Danger)
                    .confirm_label("Really delete"),
            );
        }
        "hold-button" => {
            ui.hold_button(
                "Erase disk",
                HoldOpts::new().variant(ButtonVariant::Danger).duration(1.2),
            );
        }
        "copy-button" => {
            ui.copy_button(
                "copy",
                "ryuko = { git = \"https://github.com/ChiakoRh/Ryuko\" }",
            );
        }
        "command-palette" => {
            let commands = [
                Command::new("New file").group("File").shortcut("Ctrl N"),
                Command::new("Open file").group("File").shortcut("Ctrl O"),
                Command::new("Toggle theme")
                    .group("View")
                    .shortcut("Ctrl K"),
                Command::new("Go to line").group("View").shortcut("Ctrl G"),
            ];
            ui.command_palette(&mut state.palette_open, &commands);
        }
        "password-strength" => {
            ui.password_strength(state.password.as_str());
        }
        "shortcut-recorder" => {
            ui.shortcut_recorder(
                "rec",
                &mut state.combo,
                ShortcutRecorderOpts::new().placeholder("Press keys"),
            );
        }
        "banner" => {
            ui.banner(
                "Ryuko 0.2 is out: headless snapshots now crop to content.",
                &mut state.banner_open,
                BannerOpts::new()
                    .tone(Tone::Info)
                    .icon(icons::SPARKLES)
                    .action("Read more")
                    .dismissible(true),
            );
        }
        "countdown" => {
            ui.countdown("launch", 93_784.0, CountdownOpts::new());
        }
        "checklist" => {
            ui.checklist("start", &mut state.steps, ChecklistOpts::new());
        }
        "status-button" => {
            ui.status_button(
                "Deploy",
                Status::Busy,
                StatusButtonOpts::new().icon(icons::ROCKET),
            );
        }
        "status-spinner" => {
            ui.status_spinner("spin", Status::Success, StatusSpinnerOpts::new().size(28.0));
        }
        "status-tag" => {
            ui.row(BoxOpts::new().gap(6.0), |ui| {
                ui.status_tag("Build", TagStatus::InReview, StatusTagOpts::new());
                ui.status_tag("Tests", TagStatus::Success, StatusTagOpts::new());
                ui.status_tag("Deploy", TagStatus::Failed, StatusTagOpts::new());
            });
        }
        "expandable-card" => {
            ui.expandable_card(
                "Advanced",
                &mut state.card_open,
                ExpandableCardOpts::new()
                    .description("Rarely needed settings")
                    .icon(icons::SETTINGS)
                    .badge("New")
                    .badge_tone(Tone::Info),
                |ui| {
                    ui.text("Retries, timeouts and the render scale live here.");
                },
            );
        }
        "expandable-text" => {
            ui.expandable_text(
                "bio",
                "Ryuko keeps the C engine untouched and puts a typed, safe layer over it. \
                 Every option struct mirrors the C one, containers close with a Drop guard, \
                 and strings live until the frame ends. Tests draw into memory, so a widget \
                 is checked without opening a window.",
                ExpandableTextOpts::new().lines(2),
            );
        }
        "veil" => {
            ui.veil(
                "veil",
                &mut state.revealed,
                VeilOpts::new()
                    .label("API key")
                    .hint("Click to show")
                    .toggle(true)
                    .radius(10.0),
                |ui| {
                    ui.column(BoxOpts::new().gap(6.0), |ui| {
                        ui.text("sk_live_51H8xQ2eZvKYlo2C");
                        ui.text("created 2026-11-28");
                        ui.text("read and write");
                    });
                },
            );
        }
        "skeleton-group" => {
            ui.skeleton_group(SkeletonGroupOpts::new().gap(10.0), |ui| {
                ui.row(BoxOpts::new().gap(10.0), |ui| {
                    ui.skeleton(Size::Px(40.0), 40.0);
                    ui.column(BoxOpts::new().gap(8.0), |ui| {
                        ui.skeleton(Size::Px(180.0), 14.0);
                        ui.skeleton(Size::Px(120.0), 14.0);
                    });
                });
                ui.skeleton(Size::Fill, 14.0);
            });
        }
        "histogram-slider" => {
            ui.histogram_slider(
                "Range",
                &state.bins,
                &mut state.low,
                &mut state.high,
                0.0,
                120.0,
                HistogramOpts::new(),
            );
        }
        "progress" => {
            ui.progress(0.35, ProgressOpts::new().label("Loading").show_value(true));
            ui.gap(10.0);
            ui.progress(0.7, ProgressOpts::new().tone(Tone::Success));
            ui.gap(10.0);
            ui.progress(0.0, ProgressOpts::new().indeterminate(true));
        }
        "spinner" => {
            ui.row(BoxOpts::new().gap(14.0), |ui| {
                ui.spinner(18.0, SpinnerOpts::new());
                ui.spinner(26.0, SpinnerOpts::new());
                ui.spinner(34.0, SpinnerOpts::new());
            });
        }
        "avatar" => {
            ui.row(BoxOpts::new().gap(10.0), |ui| {
                ui.avatar("Aiko", AvatarOpts::new().status("online"));
                ui.avatar("Cui", AvatarOpts::new().square(true));
            });
        }
        "tabs" => {
            ui.tabs(
                "tabs",
                &["Overview", "API", "Examples"],
                &mut state.tab,
                TabsOpts::new(),
            );
        }
        "button-group" => {
            ui.button_group(|ui| {
                ui.button("Day", ButtonOpts::new().variant(ButtonVariant::Secondary));
                ui.button("Week", ButtonOpts::new().variant(ButtonVariant::Secondary));
                ui.button("Month", ButtonOpts::new().variant(ButtonVariant::Secondary));
            });
        }
        "card-stack" => {
            let titles = ["Ada Lovelace", "Grace Hopper", "Alan Turing"];
            state.deck = ui.card_stack(
                "deck",
                3,
                CardStackOpts::new().height(150.0).width(Size::Px(260.0)),
                |ui| {
                    for (depth, title) in titles.iter().enumerate() {
                        ui.card_stack_item(depth as i32, |ui| {
                            ui.column(BoxOpts::new().pad(16.0).gap(6.0), |ui| {
                                ui.heading(title, 3);
                                ui.text("Flick the top card away.");
                            });
                        });
                    }
                },
            );
        }
        "carousel" => {
            ui.carousel(
                "tour",
                3,
                &mut state.slide,
                CarouselOpts::new().height(160.0).looping(true),
                |ui| {
                    for (index, title) in ["Safe API", "Headless tests", "One C engine"]
                        .iter()
                        .enumerate()
                    {
                        ui.carousel_slide(|ui| {
                            ui.column(BoxOpts::new().pad(20.0).gap(6.0), |ui| {
                                ui.heading(title, 3);
                                ui.text(&format!("Slide {} of 3", index + 1));
                            });
                        });
                    }
                },
            );
        }
        "swipe-item" => {
            ui.swipe_item(
                "row",
                &[SwipeAction::new(icons::TRASH_2, "Delete").tone(Tone::Danger)],
                &[SwipeAction::new(icons::STAR, "Star")],
                |ui| {
                    ui.list_item(
                        "Design tokens",
                        ListItemOpts::new().subtitle("Drag the row sideways"),
                    );
                },
            );
        }
        "toc" => {
            ui.row(BoxOpts::new().gap(20.0), |ui| {
                ui.scroll(
                    ScrollOpts::new().id("toc-body").height(Size::Px(220.0)),
                    |ui| {
                        for (anchor, title) in [
                            ("intro", "Introduction"),
                            ("install", "Install"),
                            ("api", "API"),
                            ("tests", "Tests"),
                        ] {
                            ui.toc_anchor(anchor);
                            ui.heading(title, 3);
                            ui.text("A paragraph of documentation that fills the section.");
                        }
                    },
                );
                ui.toc(
                    "toc-body",
                    &[
                        TocItem::new("Introduction", "intro"),
                        TocItem::new("Install", "install"),
                        TocItem::new("API", "api").level(1),
                        TocItem::new("Tests", "tests"),
                    ],
                );
            });
        }
        "user-menu" => {
            ui.user_menu(
                "Ada Lovelace",
                UserMenuOpts::new()
                    .detail("ada@example.com")
                    .status("online")
                    .width(220.0),
                |ui| {
                    ui.menu_item("Settings", MenuItemOpts::new().icon(icons::SETTINGS));
                    ui.menu_separator();
                    ui.menu_item("Sign out", MenuItemOpts::new().danger(true));
                },
            );
        }
        "dockspace" => {
            let titles = ["Scene", "Viewport", "Log"];
            ui.dockspace(
                "dock1",
                DockspaceOpts::new()
                    .height(Size::Px(260.0))
                    .layout("dock1 h0.3([*Scene],v0.65([*Viewport],[*Log]))"),
                |ui| {
                    for (index, title) in titles.iter().enumerate() {
                        ui.dock_panel(
                            title,
                            &mut state.panels[index],
                            DockPanelOpts::new().dirty(index == 2),
                            |ui| {
                                ui.text(&format!("{title} panel"));
                                ui.text("Split, tab and close panels.");
                                ui.text("Ctrl+Tab moves between leaves.");
                            },
                        );
                    }
                },
            );
        }
        "data-grid" => {
            let files = [
                ("index.rs", "412", "today"),
                ("table.rs", "318", "yesterday"),
                ("nav.rs", "604", "2 days ago"),
                ("lib.rs", "96", "2 days ago"),
                ("gallery.rs", "1240", "3 days ago"),
            ];
            let columns = [
                GridColumn::new("File").width(240.0).sortable(true),
                GridColumn::new("Lines")
                    .width(90.0)
                    .align(TextAlign::End)
                    .sortable(true),
                GridColumn::new("Edited"),
            ];
            ui.data_grid(
                "files",
                &columns,
                files.len() as i32,
                &mut state.grid,
                GridOpts::new()
                    .striped(true)
                    .selectable(true)
                    .height(Size::Px(240.0)),
                |ui, row, _| {
                    let (name, lines, edited) = files[row as usize];
                    ui.grid_cell_text(name);
                    ui.grid_cell_text(lines);
                    ui.grid_cell_text(edited);
                },
            );
        }
        "filter-bar" => {
            let fields = [
                FilterField::new("Status").options(&["Open", "Merged", "Closed"]),
                FilterField::new("Owner").options(&["Ada", "Grace", "Alan"]),
            ];
            ui.filter_bar("filters", &fields, &mut state.filters, &mut state.search);
        }
        "tree-table" => {
            let names = ["src", "nav.rs", "table.rs", "dock.rs", "lib.rs"];
            let lines = ["", "604", "860", "210", "96"];
            let events = ui.tree_table(
                "tree",
                &[
                    GridColumn::new("Name").width(280.0),
                    GridColumn::new("Lines").width(90.0).align(TextAlign::End),
                ],
                &mut state.tree_nodes,
                &mut state.tree,
                TreeTableOpts::new()
                    .height(Size::Px(260.0))
                    .guides(true)
                    .draggable(true),
                |ui, node, _depth| {
                    ui.tree_table_name(names[node as usize], None);
                    ui.grid_cell_text(lines[node as usize]);
                },
            );
            let mut menu_node = state.tree_menu;
            ui.tree_table_menu("tree", &mut menu_node, |ui| {
                ui.menu_item("Rename", MenuItemOpts::new());
                ui.menu_item("Duplicate", MenuItemOpts::new());
                ui.menu_separator();
                ui.menu_item("Delete", MenuItemOpts::new().danger(true));
            });
            state.tree_menu = menu_node;
            if events.activated >= 0 {
                ui.text(&format!("Activated: {}", names[events.activated as usize]));
            }
            if !events.dropped.is_empty() {
                ui.text(&format!("Dropped {} node(s)", events.dropped.len()));
            }
        }
        "tree-cell" => {
            ui.tree_cell("src", 0, true, Some(&mut state.folders[0]), None);
            if state.folders[0] {
                ui.tree_cell("nav.rs", 1, false, None, None);
                ui.tree_cell("table.rs", 1, false, None, None);
            }
            ui.tree_cell("tests", 0, true, Some(&mut state.folders[1]), None);
            if state.folders[1] {
                ui.tree_cell("p5.rs", 1, false, None, None);
            }
            ui.tree_cell("README.md", 0, false, None, None);
        }
        "inspector" => {
            ui.inspector(
                "props",
                InspectorOpts::new()
                    .width(Size::Px(360.0))
                    .label_width(110.0),
                |ui| {
                    if ui.inspector_group("Layout", &mut state.inspector_open) {
                        ui.prop_float(
                            "Width",
                            &mut state.width,
                            PropOpts::new().range(0.0, 400.0).suffix("px"),
                        );
                        ui.prop_int(
                            "Columns",
                            &mut state.columns,
                            PropOpts::new().range(1.0, 12.0),
                        );
                        ui.prop_vec(
                            "Margin",
                            &mut state.margin,
                            PropOpts::new().range(0.0, 48.0),
                        );
                    }
                    ui.inspector_group("Style", &mut state.inspector_style);
                    if state.inspector_style {
                        ui.prop_bool("Shadow", &mut state.shadow, PropOpts::new());
                        ui.prop_text("Name", &mut state.name, PropOpts::new());
                        ui.prop_enum(
                            "Mode",
                            &["Light", "Dark", "System"],
                            &mut state.mode,
                            PropOpts::new(),
                        );
                        ui.prop_color("Accent", &mut state.accent, PropOpts::new());
                    }
                },
            );
        }
        "kv-editor" => {
            ui.kv_editor(
                "headers",
                &mut state.headers,
                &mut state.header_count,
                KvEditorOpts::new()
                    .key_placeholder("Header")
                    .value_placeholder("Value"),
            );
        }
        "terminal" => {
            let result = ui.terminal(
                "term",
                &mut state.term,
                TerminalOpts::new().height(300.0).prompt("$ "),
            );
            if let Some(command) = result.command {
                state.term.writeln(&format!("ran {command}"));
            }
            if result.interrupt {
                state.term.writeln("^C");
            }
        }
        "log-view" => {
            ui.log_view(
                "log",
                &mut state.log,
                LogViewOpts::new().height(280.0).timestamps(true),
            );
        }
        "hex-view" => {
            let ranges = [
                HexRange::new(0, 4).label("PNG signature"),
                HexRange::new(4, 12).tone(Tone::Info).label("IHDR header"),
                HexRange::new(16, 8)
                    .tone(Tone::Danger)
                    .label("width and height"),
            ];
            ui.hex_view(
                "hex",
                &state.bytes,
                &mut state.hex,
                HexViewOpts::new().height(260.0).base(0x1000),
                &ranges,
            );
        }
        "request-bar" => {
            let result = ui.request_bar(
                "bar",
                &mut state.req_method,
                &mut state.req_url,
                RequestBarOpts::new().placeholder("https://api.dev/items"),
            );
            if result.send {
                state.req_status = 200;
                state.req_seconds = 0.184;
            }
            ui.response_status(state.req_status, state.req_seconds, 4821.0);
        }
        "flame-graph" => {
            ui.flame_graph(
                "flame",
                &state.flame_spans,
                &mut state.flame_view,
                &mut state.flame_sel,
                FlameOpts::new(),
            );
        }
        "trace-view" => {
            ui.trace_view(
                "trace",
                &mut state.tracks,
                &state.trace_spans,
                &mut state.trace_view,
                &mut state.trace_sel,
                TraceOpts::new()
                    .height(160.0)
                    .markers(vec![TraceMarker::new("deploy", 0.55).tone(Tone::Info)])
                    .links(vec![
                        TraceLink::new(1, 3),
                        TraceLink::new(2, 4).dashed(true),
                    ]),
            );
        }
        "waterfall" => {
            ui.waterfall(
                "net",
                &state.requests,
                &mut state.net_sel,
                WaterfallOpts::new()
                    .height(200.0)
                    .dom_loaded(0.42)
                    .loaded(0.86),
            );
        }
        "coverage" => {
            ui.coverage("cov", &state.files, CoverageOpts::new().height(300.0));
        }
        "kanban" => {
            let cols: [(&str, Color, &[&str]); 3] = [
                (
                    "Backlog",
                    Color::rgb(120, 130, 150),
                    &["Wire the data grid", "Dark theme pass"],
                ),
                ("In progress", Color::rgb(90, 140, 220), &["Kanban board"]),
                ("Done", Color::rgb(90, 170, 120), &["Fuzzy search"]),
            ];
            let mut id = 1;
            ui.kanban("board", |ui| {
                for (title, dot, cards) in cols {
                    let count = cards.len() as i32;
                    ui.kanban_column(
                        title,
                        count,
                        KanbanColumnOpts::new().dot(dot).limit(3).width(240.0),
                        |ui| {
                            for card in cards {
                                let this = id;
                                id += 1;
                                ui.kanban_card(this, |ui| {
                                    ui.label(card);
                                });
                            }
                        },
                    );
                }
            });
        }
        "gantt" => {
            let mut tasks = vec![
                GanttTask::new("Design", 0, 4).progress(1.0).owner("Mira"),
                GanttTask::new("Build the table", 4, 9)
                    .progress(0.45)
                    .owner("Al"),
                GanttTask::new("Dark theme pass", 9, 12).progress(0.15),
                GanttTask::new("Release", 15, 15).milestone(true),
            ];
            tasks[1].depends_on = Some(0);
            tasks[2].depends_on = Some(1);
            ui.gantt(
                "plan",
                &mut tasks,
                Date::new(2026, 12, 1),
                18,
                GanttOpts::new().height(Size::Px(260.0)).today(Some(6)),
            );
        }
        "schedule" => {
            ui.schedule_picker(
                "sched",
                &mut state.cron,
                ScheduleOpts::new().width(Size::Px(360.0)).next_count(3),
            );
        }
        "regex" => {
            ui.regex_tester(
                "rx",
                &mut state.regex_pattern,
                &mut state.regex_text,
                &mut state.regex_flags,
                RegexTesterOpts::new().width(Size::Px(400.0)).height(220.0),
            );
        }
        "query-builder" => {
            let fields = [
                QueryField::new("Owner", QueryType::Text),
                QueryField::choice("Status", &["open", "merged", "closed"]),
                QueryField::new("Stars", QueryType::Number),
            ];
            let mut nodes = std::mem::take(&mut state.query_nodes);
            nodes.reserve(12);
            ui.query_builder(
                "q",
                &fields,
                &mut nodes,
                QueryBuilderOpts::new().width(Size::Px(460.0)),
            );
            state.query_nodes = nodes;
        }
        "timeline" => {
            let mut tracks = std::mem::take(&mut state.tl_tracks);
            ui.timeline_editor(
                "anim",
                &mut tracks,
                &mut state.tl_time,
                Some(&mut state.tl_view),
                TimelineEditorOpts::new()
                    .range(0.0, 4.0)
                    .fps(24.0)
                    .height(300.0)
                    .toggles(true),
            );
            state.tl_tracks = tracks;
        }
        "problems" => {
            let diagnostics = vec![
                Diagnostic {
                    severity: Severity::Error,
                    message: "cannot find value `hits` in this scope".to_string(),
                    file: "src/search.rs".to_string(),
                    line: 41,
                    column: 9,
                    source: Some("rustc".to_string()),
                    code: Some("E0425".to_string()),
                },
                Diagnostic {
                    severity: Severity::Warning,
                    message: "unused import: `std::mem`".to_string(),
                    file: "src/search.rs".to_string(),
                    line: 3,
                    column: 5,
                    source: Some("rustc".to_string()),
                    code: Some("unused_imports".to_string()),
                },
                Diagnostic {
                    severity: Severity::Hint,
                    message: "this loop can be an iterator".to_string(),
                    file: "src/grid.rs".to_string(),
                    line: 88,
                    column: 5,
                    source: Some("clippy".to_string()),
                    code: Some("needless_range_loop".to_string()),
                },
                Diagnostic {
                    severity: Severity::Info,
                    message: "function is never used: `report`".to_string(),
                    file: "src/grid.rs".to_string(),
                    line: 12,
                    column: 4,
                    source: None,
                    code: None,
                },
            ];
            ui.problems(
                "problems",
                &diagnostics,
                ProblemsOpts::new().width(Size::Px(560.0)).height(240.0),
            );
        }
        "pipeline" => {
            let stages = ["build", "test", "deploy"];
            let jobs = vec![
                PipelineJob {
                    name: "cargo build".to_string(),
                    stage: 0,
                    status: JobStatus::Passed,
                    duration: 42.0,
                    allow_failure: false,
                },
                PipelineJob {
                    name: "cargo fmt".to_string(),
                    stage: 0,
                    status: JobStatus::Passed,
                    duration: 3.5,
                    allow_failure: false,
                },
                PipelineJob {
                    name: "cargo test".to_string(),
                    stage: 1,
                    status: JobStatus::Running,
                    duration: -1.0,
                    allow_failure: false,
                },
                PipelineJob {
                    name: "clippy".to_string(),
                    stage: 1,
                    status: JobStatus::Passed,
                    duration: 21.0,
                    allow_failure: false,
                },
                PipelineJob {
                    name: "pages".to_string(),
                    stage: 2,
                    status: JobStatus::Pending,
                    duration: -1.0,
                    allow_failure: true,
                },
            ];
            let mut selected = state.job_selected;
            ui.pipeline(
                "ci",
                &stages,
                &jobs,
                Some(&mut selected),
                PipelineOpts::new().width(Size::Px(720.0)),
            );
            state.job_selected = selected;
        }
        "keymap" => {
            let bindings = vec![
                KeymapBinding {
                    combo: KeyCombo::new(Mods::CTRL, Key::K),
                    action: "Command palette".to_string(),
                    category: 0,
                },
                KeymapBinding {
                    combo: KeyCombo::new(Mods::CTRL, Key::S),
                    action: "Save".to_string(),
                    category: 0,
                },
                KeymapBinding {
                    combo: KeyCombo::new(Mods::CTRL, Key::P),
                    action: "Quick open".to_string(),
                    category: 1,
                },
                KeymapBinding {
                    combo: KeyCombo::new(Mods::CTRL, Key::F),
                    action: "Find".to_string(),
                    category: 1,
                },
                KeymapBinding {
                    combo: KeyCombo::new(Mods::ALT, Key::Left),
                    action: "Back".to_string(),
                    category: 1,
                },
                KeymapBinding {
                    combo: KeyCombo::new(Mods::ALT, Key::Right),
                    action: "Forward".to_string(),
                    category: 1,
                },
                KeymapBinding {
                    combo: KeyCombo::new(Mods::CTRL, Key::B),
                    action: "Toggle sidebar".to_string(),
                    category: 2,
                },
                KeymapBinding {
                    combo: KeyCombo::new(Mods::CTRL, Key::Enter),
                    action: "Run".to_string(),
                    category: 2,
                },
            ];
            ui.keymap(
                "keys",
                &bindings,
                KeymapOpts::new()
                    .categories(&["Editing", "Navigation", "View"])
                    .width(Size::Px(720.0)),
            );
        }
        "commit-graph" => {
            let commits = vec![
                CommitEntry {
                    hash: "ca9c5561a".to_string(),
                    message: "timeline: wrap the editor".to_string(),
                    author: "Mira".to_string(),
                    date: "2 hours ago".to_string(),
                    refs: Some("main".to_string()),
                    parents: [1, -1],
                },
                CommitEntry {
                    hash: "f47f17304".to_string(),
                    message: "query: wrap the builder".to_string(),
                    author: "Al".to_string(),
                    date: "5 hours ago".to_string(),
                    refs: None,
                    parents: [2, -1],
                },
                CommitEntry {
                    hash: "8f9842b22".to_string(),
                    message: "schedule: wrap the picker".to_string(),
                    author: "Mira".to_string(),
                    date: "yesterday".to_string(),
                    refs: None,
                    parents: [3, 4],
                },
                CommitEntry {
                    hash: "9f7f7ca15".to_string(),
                    message: "regex: wrap the tester".to_string(),
                    author: "Al".to_string(),
                    date: "2 days ago".to_string(),
                    refs: Some("tag: v0.1".to_string()),
                    parents: [5, -1],
                },
                CommitEntry {
                    hash: "9972bd8c0".to_string(),
                    message: "kanban: wrap the board".to_string(),
                    author: "Mira".to_string(),
                    date: "3 days ago".to_string(),
                    refs: None,
                    parents: [5, -1],
                },
                CommitEntry {
                    hash: "547e4ef31".to_string(),
                    message: "0.1.0".to_string(),
                    author: "Mira".to_string(),
                    date: "4 days ago".to_string(),
                    refs: None,
                    parents: [-1, -1],
                },
            ];
            let mut selected = state.commit_selected;
            ui.commit_graph(
                "log",
                &commits,
                Some(&mut selected),
                CommitGraphOpts::new().width(Size::Px(680.0)).height(220.0),
            );
            state.commit_selected = selected;
        }
        "graph-view" => {
            let nodes = vec![
                GraphNode {
                    label: "ryuko".to_string(),
                    detail: Some("crate".to_string()),
                    tone: Tone::Accent,
                },
                GraphNode {
                    label: "ryuko-sys".to_string(),
                    detail: Some("crate".to_string()),
                    tone: Tone::Info,
                },
                GraphNode {
                    label: "CUI".to_string(),
                    detail: Some("c".to_string()),
                    tone: Tone::Neutral,
                },
                GraphNode {
                    label: "app".to_string(),
                    detail: Some("bin".to_string()),
                    tone: Tone::Success,
                },
                GraphNode {
                    label: "gallery".to_string(),
                    detail: Some("bin".to_string()),
                    tone: Tone::Success,
                },
            ];
            let edges = vec![
                GraphEdge { from: 0, to: 1 },
                GraphEdge { from: 1, to: 2 },
                GraphEdge { from: 3, to: 0 },
                GraphEdge { from: 4, to: 0 },
            ];
            let mut selected = state.node_selected;
            ui.graph_view(
                "deps",
                &nodes,
                &edges,
                Some(&mut selected),
                GraphViewOpts::new().width(Size::Px(600.0)).height(280.0),
            );
            state.node_selected = selected;
        }
        "test-explorer" => {
            let items = vec![
                TestItem {
                    name: "ryuko".to_string(),
                    depth: 0,
                    status: JobStatus::Passed,
                    duration: -1.0,
                    message: None,
                },
                TestItem {
                    name: "kanban::columns".to_string(),
                    depth: 1,
                    status: JobStatus::Passed,
                    duration: 0.04,
                    message: None,
                },
                TestItem {
                    name: "gantt::drag".to_string(),
                    depth: 1,
                    status: JobStatus::Failed,
                    duration: 0.02,
                    message: Some("left: 4, right: 5".to_string()),
                },
                TestItem {
                    name: "timeline::keys".to_string(),
                    depth: 1,
                    status: JobStatus::Passed,
                    duration: 0.11,
                    message: None,
                },
                TestItem {
                    name: "query::nodes".to_string(),
                    depth: 1,
                    status: JobStatus::Skipped,
                    duration: -1.0,
                    message: None,
                },
            ];
            ui.test_explorer(
                "tests",
                &items,
                TestExplorerOpts::new().width(Size::Px(600.0)).height(220.0),
            );
        }
        "stack-trace" => {
            let frames = vec![
                StackFrame {
                    function: "ryuko::gantt::gantt".to_string(),
                    file: "ryuko/src/gantt.rs".to_string(),
                    line: 198,
                    column: 9,
                    external: false,
                    source: vec![
                        "    let hit = unsafe {".to_string(),
                        "        sys::cui_gantt_ex(".to_string(),
                        "            self.raw,".to_string(),
                    ],
                    source_first: 196,
                },
                StackFrame {
                    function: "ryuko::ui::Ui::frame".to_string(),
                    file: "ryuko/src/ui.rs".to_string(),
                    line: 84,
                    column: 5,
                    external: false,
                    source: Vec::new(),
                    source_first: 0,
                },
                StackFrame {
                    function: "core::ops::function::FnOnce::call_once".to_string(),
                    file: "library/core/src/ops/function.rs".to_string(),
                    line: 250,
                    column: 1,
                    external: true,
                    source: Vec::new(),
                    source_first: 0,
                },
            ];
            ui.stack_trace(
                "trace",
                &frames,
                StackTraceOpts::new()
                    .width(Size::Px(620.0))
                    .title("PanicError")
                    .message("index out of bounds: the len is 3 but the index is 4")
                    .lang("rust"),
            );
        }
        "blame" => {
            let lines = [
                "pub fn push(&mut self, span: Span) {",
                "    self.spans.push(span);",
                "    if self.spans.len() > self.capacity {",
                "        self.spans.remove(0);",
                "    }",
                "}",
                "",
                "/// The spans, newest last.",
            ];
            let line_commit = [0, 1, 0, 2, 1, 0, 0, 1];
            let commits = vec![
                BlameCommit {
                    hash: "ca9c556".to_string(),
                    author: "Mira".to_string(),
                    summary: "timeline: wrap the editor".to_string(),
                    time: 1_700_000_000,
                },
                BlameCommit {
                    hash: "f47f173".to_string(),
                    author: "Al".to_string(),
                    summary: "query: wrap the builder".to_string(),
                    time: 1_699_000_000,
                },
                BlameCommit {
                    hash: "9972bd8".to_string(),
                    author: "Mira".to_string(),
                    summary: "kanban: wrap the board".to_string(),
                    time: 1_698_000_000,
                },
            ];
            ui.blame(
                "blame",
                &lines,
                &line_commit,
                &commits,
                BlameOpts::new()
                    .width(Size::Px(680.0))
                    .height(280.0)
                    .lang("rust")
                    .now(1_700_010_000),
            );
        }
        "feature-flags" => {
            let envs = ["dev", "staging", "prod"];
            ui.feature_flags(
                "flags",
                &envs,
                &mut state.flags,
                FeatureFlagsOpts::new().width(Size::Px(680.0)).height(220.0),
            );
        }
        "api-explorer" => {
            let endpoints = vec![
                ApiEndpoint {
                    method: "GET".to_string(),
                    path: "/users/{id}".to_string(),
                    summary: "One user by id".to_string(),
                    tag: "Users".to_string(),
                    deprecated: false,
                    params: vec![ApiParam {
                        name: "id".to_string(),
                        location: "path".to_string(),
                        type_name: "string".to_string(),
                        required: true,
                        description: Some("The user's id".to_string()),
                    }],
                },
                ApiEndpoint {
                    method: "POST".to_string(),
                    path: "/users".to_string(),
                    summary: "Create a user".to_string(),
                    tag: "Users".to_string(),
                    deprecated: false,
                    params: vec![
                        ApiParam {
                            name: "email".to_string(),
                            location: "body".to_string(),
                            type_name: "string".to_string(),
                            required: true,
                            description: None,
                        },
                        ApiParam {
                            name: "name".to_string(),
                            location: "body".to_string(),
                            type_name: "string".to_string(),
                            required: false,
                            description: Some("Display name".to_string()),
                        },
                    ],
                },
                ApiEndpoint {
                    method: "GET".to_string(),
                    path: "/search".to_string(),
                    summary: "Search users and projects".to_string(),
                    tag: "Search".to_string(),
                    deprecated: false,
                    params: vec![ApiParam {
                        name: "q".to_string(),
                        location: "query".to_string(),
                        type_name: "string".to_string(),
                        required: true,
                        description: None,
                    }],
                },
                ApiEndpoint {
                    method: "GET".to_string(),
                    path: "/legacy/feed".to_string(),
                    summary: "The old activity feed".to_string(),
                    tag: "Feed".to_string(),
                    deprecated: true,
                    params: Vec::new(),
                },
            ];
            let mut selected = state.endpoint_selected;
            ui.api_explorer(
                "api",
                &endpoints,
                Some(&mut selected),
                ApiExplorerOpts::new().width(Size::Px(540.0)).height(260.0),
            );
            state.endpoint_selected = selected;
        }
        "week-calendar" => {
            ui.week_calendar(
                "week",
                Date::new(2026, 12, 1),
                &mut state.week_events,
                WeekCalendarOpts::new()
                    .start_hour(8.0)
                    .end_hour(18.0)
                    .hour_height(20.0),
            );
        }
        "month-calendar" => {
            let events = vec![
                MonthEvent {
                    title: "Release 0.2".to_string(),
                    start: Date::new(2026, 12, 3),
                    end: Date::new(2026, 12, 5),
                    time: 0.0,
                    all_day: true,
                    tone: Tone::Success,
                },
                MonthEvent {
                    title: "Sync".to_string(),
                    start: Date::new(2026, 12, 9),
                    end: Date::new(2026, 12, 9),
                    time: 10.0,
                    all_day: false,
                    tone: Tone::Info,
                },
                MonthEvent {
                    title: "Hack day".to_string(),
                    start: Date::new(2026, 12, 17),
                    end: Date::new(2026, 12, 17),
                    time: 0.0,
                    all_day: true,
                    tone: Tone::Accent,
                },
                MonthEvent {
                    title: "Retro".to_string(),
                    start: Date::new(2026, 12, 22),
                    end: Date::new(2026, 12, 22),
                    time: 15.5,
                    all_day: false,
                    tone: Tone::Warning,
                },
            ];
            let mut month = state.cal_month;
            let mut selected = state.cal_selected;
            ui.month_calendar(
                "month",
                &mut month,
                &events,
                Some(&mut selected),
                MonthCalendarOpts::new()
                    .today(Date::new(2026, 12, 3))
                    .cell_height(42.0),
            );
            state.cal_month = month;
            state.cal_selected = selected;
        }
        "range-calendar" => {
            ui.range_calendar("range", &mut state.cal_range, 2);
        }
        "node-editor" => {
            let mut pos = state.node_pos;
            ui.node_editor(
                "nodes",
                &mut state.node_view,
                NodeEditorOpts::new().height(Size::Px(360.0)).minimap(true),
                |ui| {
                    ui.node(
                        1,
                        &mut pos[0].0,
                        &mut pos[0].1,
                        "Source",
                        NodeOpts::new(),
                        |ui| {
                            ui.node_output(10, "out", PinOpts::new());
                        },
                    );
                    ui.node(
                        2,
                        &mut pos[1].0,
                        &mut pos[1].1,
                        "Filter",
                        NodeOpts::new(),
                        |ui| {
                            ui.node_input(20, "in", PinOpts::new());
                            ui.node_content(|ui| ui.muted("keep > 0"));
                            ui.node_output(21, "out", PinOpts::new());
                        },
                    );
                    ui.node(
                        3,
                        &mut pos[2].0,
                        &mut pos[2].1,
                        "Sink",
                        NodeOpts::new(),
                        |ui| {
                            ui.node_input(30, "in", PinOpts::new());
                        },
                    );
                    ui.node_link(1, 10, 20);
                    ui.node_link(2, 21, 30);
                },
            );
            state.node_pos = pos;
        }
        "board" => {
            let mut rects = state.board_rects;
            let label = &mut state.board_label;
            ui.board(
                "board",
                &mut state.board_view,
                BoardOpts::new()
                    .height(Size::Px(400.0))
                    .minimap(true)
                    .snap(8.0),
                |board, _events| {
                    let items = [
                        ("Intake", "3 open issues", Tone::Info),
                        ("Triage", "runs every hour", Tone::Warning),
                        ("Ship", "2 blocked", Tone::Success),
                    ];
                    for (index, rect) in rects.iter_mut().enumerate() {
                        let (title, meta, tone) = items[index];
                        board.item(
                            index as i32 + 1,
                            rect,
                            BoardItemOpts::new().tone(tone),
                            |ui| {
                                ui.label(title);
                                ui.muted(meta);
                            },
                        );
                    }
                    board.link(10, 1, 2, BoardLinkOpts::new(), Some(label));
                    board.link(11, 2, 3, BoardLinkOpts::new().label("next"), None);
                    board.link(12, 1, 3, BoardLinkOpts::new().label("later"), None);
                },
            );
            state.board_rects = rects;
        }
        "title-bar" => {
            ui.title_bar(
                "title-bar",
                TitleBarOpts::new()
                    .icon(icons::SPARKLES)
                    .title("Ryuko Board")
                    .no_window_buttons(true),
                |ui| {
                    ui.row(BoxOpts::new().gap(6.0), |ui| {
                        ui.button("Open", ButtonOpts::new());
                        ui.button("Share", ButtonOpts::new().variant(ButtonVariant::Outline));
                    });
                },
            );
            ui.muted("A custom title bar: the platform keeps the caption draggable.");
        }
        "list" => {
            ui.list_item(
                "Design tokens",
                ListItemOpts::new().subtitle("Colors, radii and type"),
            );
            ui.list_item(
                "Widgets",
                ListItemOpts::new()
                    .subtitle("Everything CUI draws")
                    .selected(true),
            );
            ui.list_item(
                "Charts",
                ListItemOpts::new().subtitle("Series, heatmaps, trees"),
            );
        }
        "metric" => {
            ui.row(BoxOpts::new().gap(18.0), |ui| {
                ui.metric(
                    "Requests",
                    "12,480",
                    MetricOpts::new().delta(8.2).delta_label("vs last week"),
                );
                ui.metric(
                    "Latency",
                    "42 ms",
                    MetricOpts::new().delta(-3.1).delta_label("vs last week"),
                );
            });
        }
        "line-chart" => {
            ui.line_chart(
                "chart",
                &[
                    Series::new(&state.series).name("This week"),
                    Series::new(&state.other).name("Last week"),
                ],
                ChartOpts::new().height(180.0),
            );
        }
        "heatmap" => {
            for (index, cell) in state.cells.iter_mut().enumerate() {
                *cell = ((index * 7) % 11) as f32 / 10.0;
            }
            let cells = state.cells;
            ui.heatmap(
                "heat",
                &cells,
                6,
                14,
                HeatmapOpts::new().width(Size::Px(320.0)),
            );
        }
        "funnel" => {
            ui.funnel(
                "funnel",
                &[
                    VizItem::new("Visits", 1280.0),
                    VizItem::new("Signups", 420.0),
                    VizItem::new("Activated", 180.0),
                    VizItem::new("Paid", 64.0),
                ],
                FunnelOpts::new(),
            );
        }
        "treemap" => {
            ui.treemap(
                "treemap",
                &[
                    VizItem::new("Core", 42.0),
                    VizItem::new("Forms", 26.0),
                    VizItem::new("Charts", 18.0),
                    VizItem::new("Content", 14.0),
                ],
                &mut state.item,
                TreemapOpts::new().width(Size::Px(320.0)),
            );
        }
        "gauge" => {
            ui.row(BoxOpts::new().gap(12.0), |ui| {
                ui.gauge("CPU", 0.42, 90.0);
                ui.gauge("Memory", 0.68, 90.0);
            });
        }
        "markdown" => {
            let out = ui.markdown(
                "md",
                &state.md_text,
                MarkdownOpts::new().width(Size::Px(520.0)),
            );
            if out.task_offset > 0 {
                markdown_apply_task(&mut state.md_text, &out);
            }
        }
        "chat-thread" => {
            ui.chat_divider("Today");
            ui.chat_message(
                "Shipped **0.2.0** today. The calendars are in.",
                ChatOpts::new()
                    .author("Ada Lovelace")
                    .time("09:20")
                    .last_in_group(true),
            );
            ui.chat_message(
                "Nice. The week view drag is the part I wanted.",
                ChatOpts::new()
                    .mine(true)
                    .last_in_group(false)
                    .grouped(true),
            );
            ui.chat_message(
                "Same. I moved the release into it and nothing broke.",
                ChatOpts::new()
                    .mine(true)
                    .time("09:24")
                    .status("Read")
                    .last_in_group(true),
            );
            ui.chat_message(
                "Then a *month* view, with **bars** for the multi day events.",
                ChatOpts::new()
                    .author("Ada Lovelace")
                    .time("09:31")
                    .markdown(true)
                    .last_in_group(true),
            );
            ui.typing_indicator("Ada Lovelace");
        }
        "comment-thread" => {
            let mut likes = state.comment_likes;
            let mut liked = state.comment_liked;
            ui.comment(
                "comment-1",
                "Ada Lovelace",
                "The arena owns every string the frame hands to C, so a temporary array is fine.",
                Some(&mut likes),
                Some(&mut liked),
                CommentOpts::new().time("2h ago").badge("Author"),
            );
            ui.comment(
                "comment-2",
                "Grace Hopper",
                "That is how it should be. Nothing borrowed past the call.",
                None,
                None,
                CommentOpts::new().time("1h ago").depth(1),
            );
            ui.comment(
                "comment-3",
                "Alan Turing",
                "Agreed, and the tree move keeps the order.",
                None,
                None,
                CommentOpts::new().time("40m ago").depth(1).edited(true),
            );
            state.comment_likes = likes;
            state.comment_liked = liked;
        }
        "chat-composer" => {
            let models = [
                Model::new("Fast").detail("quick answers, small context"),
                Model::new("Deep")
                    .detail("slower, reasons in more steps")
                    .badge("New"),
            ];
            let event = ui.chat_composer(
                "composer",
                &mut state.chat,
                &models,
                &mut state.chat_model,
                ComposerOpts::new()
                    .placeholder("Ask anything")
                    .attachments(["calendars.rs"])
                    .mic(true),
                &[],
            );
            if event.send {
                state.chat = TextBuffer::new("");
            }
        }
        "text-effects" => {
            ui.gradient_text(
                "Ryuko",
                GradientTextOpts::new()
                    .size(44.0)
                    .from(Color::rgb(0x0E, 0x9F, 0x6E))
                    .to(Color::rgb(0x38, 0xBD, 0xF8))
                    .animate(true)
                    .width(Size::Fill),
            );
            ui.shimmer_text(
                "Wrapping the last of the C API",
                TextFxOpts::new().size(18.0).speed(1.2),
            );
        }
        "text-motion" => {
            ui.typewriter(
                "typed",
                "Typed one character at a time, then it stays.",
                TextFxOpts::new().speed(32.0).caret(true),
            );
            ui.text_reveal(
                "reveal",
                "Words rise into place one after another.",
                TextFxOpts::new().size(18.0),
            );
            ui.word_rotate(
                "rotate",
                &["safe", "small", "fast"],
                2.0,
                TextFxOpts::new().size(28.0),
            );
            ui.number_roll("roll", "$64,210", TextFxOpts::new().size(36.0));
        }
        "voice-session" => {
            let levels = voice_levels();
            let owners = voice_owners();
            ui.voice_session(
                "call",
                VoiceState::Listening,
                &levels,
                Some(&owners),
                Some(&mut state.voice_muted),
                VoiceSessionOpts::new()
                    .transcript("So the wrapper owns the strings and the levels stay yours.")
                    .you("Mira")
                    .assistant("Ryuko"),
            );
            ui.voice_wave(
                "strip",
                &levels,
                None,
                Some(&mut state.voice_progress),
                VoiceWaveOpts::new().width(Size::Fill),
            );
            ui.voice_orb(
                "orb",
                VoiceState::Listening,
                0.6,
                VoiceOrbOpts::new().size(56.0),
            );
        }
        "voice-note" => {
            let levels = voice_levels();
            ui.voice_note(
                "vn-you",
                &levels,
                &mut state.voice,
                VoiceNoteOpts::new().mine(true),
            );
            ui.voice_note(
                "vn-reply",
                &levels,
                &mut state.voice_reply,
                VoiceNoteOpts::new(),
            );
            let short = voice_resample(&levels, 32);
            ui.waveform(
                "wf",
                &short,
                Some(&mut state.voice_progress),
                WaveformOpts::new().height(36.0).width(Size::Fill),
            );
        }
        "now-playing" => {
            ui.now_playing("np", &mut state.track, NowPlayingOpts::new());
        }
        "presence" => {
            let here = [
                PresenceUser {
                    name: "Mira",
                    color: Color::rgb(0x8B, 0x5C, 0xF6),
                    ..PresenceUser::default()
                },
                PresenceUser {
                    name: "Ada",
                    color: Color::rgb(0x22, 0xC5, 0x5E),
                    ..PresenceUser::default()
                },
                PresenceUser {
                    name: "Jon",
                    color: Color::rgb(0xF5, 0x9E, 0x0B),
                    idle: true,
                    ..PresenceUser::default()
                },
            ];
            ui.presence("here", &here, 5, 32.0);
            ui.presence_pill(
                "pill",
                &[
                    LiveUser {
                        name: "Mira",
                        speaking: true,
                        ..LiveUser::default()
                    },
                    LiveUser {
                        name: "Ada",
                        ..LiveUser::default()
                    },
                    LiveUser {
                        name: "Jon",
                        away: true,
                        ..LiveUser::default()
                    },
                ],
                PresencePillOpts::new(),
            );
            ui.boxed(
                BoxOpts::new()
                    .width(Size::Fill)
                    .height(Size::Px(150.0))
                    .radius(12.0)
                    .border(1.0, Color::token(Token::Border)),
                |_| {},
            );
            ui.live_cursors(
                "cursors",
                &[
                    LiveUser {
                        name: "Mira",
                        tone: Some(Tone::Accent),
                        x: 90.0,
                        y: 60.0,
                        says: Some("this line"),
                        ..LiveUser::default()
                    },
                    LiveUser {
                        name: "Ada",
                        tone: Some(Tone::Success),
                        x: 210.0,
                        y: 110.0,
                        ..LiveUser::default()
                    },
                ],
                LiveCursorsOpts::new(),
            );
        }
        "gauges" => {
            let bands = [
                GaugeBand::new(60.0, Tone::Success),
                GaugeBand::new(85.0, Tone::Warning).name("Elevated"),
                GaugeBand::new(100.0, Tone::Danger),
            ];
            ui.row(BoxOpts::new().gap(16.0), |ui| {
                ui.radial_gauge(
                    "cpu",
                    62.0,
                    0.0,
                    100.0,
                    RadialGaugeOpts::new()
                        .label("CPU load")
                        .unit("%")
                        .size(170.0)
                        .bands(bands),
                );
                ui.radial_gauge(
                    "disk",
                    38.0,
                    0.0,
                    100.0,
                    RadialGaugeOpts::new()
                        .label("Disk")
                        .unit("%")
                        .size(170.0)
                        .style(GaugeStyle::Ring)
                        .detail("190 of 500 GB"),
                );
                ui.radial_gauge(
                    "temp",
                    54.0,
                    0.0,
                    120.0,
                    RadialGaugeOpts::new()
                        .label("Board")
                        .unit("°C")
                        .size(170.0)
                        .style(GaugeStyle::Segments)
                        .ticks(-1),
                );
            });
            ui.row(BoxOpts::new().gap(24.0), |ui| {
                ui.readout(
                    "TOTAL",
                    "1,842",
                    ReadoutOpts::new()
                        .unit("ms")
                        .detail("p95 over the last hour"),
                );
                ui.readout(
                    "THROUGHPUT",
                    "312",
                    ReadoutOpts::new()
                        .unit("req/s")
                        .accent(true)
                        .detail("peak 418 at 09:12"),
                );
            });
            ui.dot_display(
                "12:04",
                DotDisplayOpts::new()
                    .accent(true)
                    .pitch(5.0)
                    .width(Size::Fill),
            );
        }
        "dial-controls" => {
            ui.row(BoxOpts::new().gap(24.0), |ui| {
                ui.knob(
                    "gain",
                    &mut state.gain,
                    -60.0,
                    6.0,
                    KnobOpts::new().label("Gain").unit("dB").size(72.0),
                );
                ui.knob(
                    "pan",
                    &mut state.pan,
                    -1.0,
                    1.0,
                    KnobOpts::new()
                        .label("Pan")
                        .bipolar(true)
                        .format("%.2f")
                        .size(72.0),
                );
            });
            ui.fader(
                "level",
                &mut state.value,
                0.0,
                100.0,
                FaderOpts::new()
                    .label("Level")
                    .horizontal(true)
                    .length(280.0)
                    .ticks([0.0, 25.0, 50.0, 75.0, 100.0])
                    .meter([0.82, 0.54]),
            );
            ui.row(BoxOpts::new().gap(24.0), |ui| {
                ui.level_meter(
                    "stereo",
                    &state.channels,
                    LevelMeterOpts::new()
                        .segmented(true)
                        .scale(true)
                        .length(140.0)
                        .thickness(10.0),
                );
                ui.level_meter(
                    "master",
                    &state.channels[..1],
                    LevelMeterOpts::new().length(140.0).thickness(14.0),
                );
            });
        }
        "curve-editor" => {
            let result = ui.curve_editor(
                "ease",
                &mut state.ease,
                &mut state.ease_count,
                Some(&mut state.ease_sel),
                CurveOpts::new()
                    .x_range(0.0, 1.0)
                    .y_range(-0.2, 1.2)
                    .snap(true)
                    .playhead(0.42),
            );
            let at = curve_eval(&state.ease[..state.ease_count], 0.42);
            ui.readout(
                "EASE AT 0.42",
                &format!("{at:.3}"),
                ReadoutOpts::new().unit("y").detail(if result.changed {
                    "the last drag moved a key"
                } else {
                    "drag a key, double click to add one"
                }),
            );
        }
        "gradient-editor" => {
            ui.gradient_editor(
                "ramp",
                &mut state.stops,
                &mut state.stops_count,
                Some(&mut state.stop_sel),
                GradientOpts::new().height(32.0),
            );
            ui.gradient_slider(
                "Hue",
                &mut state.hue,
                0.0,
                360.0,
                Some(&mut state.hue_color),
                GradientSliderOpts::new().swatch(true),
            );
            ui.gradient_slider(
                "Opacity",
                &mut state.opacity,
                0.0,
                1.0,
                None,
                GradientSliderOpts::new()
                    .track(GradientTrack::Opacity)
                    .color(Color::rgb(0x38, 0xBD, 0xF8)),
            );
            ui.gradient_slider(
                "Warmth",
                &mut state.warmth,
                2000.0,
                10000.0,
                None,
                GradientSliderOpts::new().track(GradientTrack::Temperature),
            );
        }
        "pickers" => {
            ui.aspect_picker(
                "ASPECT RATIO",
                &mut state.aspect_pick,
                AspectPickerOpts::new()
                    .ratios([Aspect::new(1, 1), Aspect::new(3, 2), Aspect::new(16, 9)])
                    .custom(true),
            );
            ui.option_action(
                "SAVE AS",
                &["PNG", "JPG", "WebP"],
                &mut state.save_format,
                icons::DOWNLOAD,
                OptionActionOpts::new().tooltip("Download"),
            );
            let same_every_run = state.seed_locked;
            ui.seed_field(
                "SEED",
                &mut state.seed,
                &mut state.seed_locked,
                SeedFieldOpts::new().value(if same_every_run {
                    "Same image every run"
                } else {
                    "Random each run"
                }),
            );
            ui.palette_strip(
                "PALETTE",
                &mut state.palette,
                &mut state.palette_locked,
                Some(&mut state.palette_seed),
                PaletteStripOpts::new().value("Click a swatch to lock it"),
            );
        }
        "event-track" => {
            let count = state.track_count as i32;
            ui.text(&format!("{count} markers on the day"));
            let track = ui.event_track(
                "events",
                &mut state.track_times,
                &mut state.track_count,
                Some(&mut state.track_selected),
                EventTrackOpts::new()
                    .width(Size::Fill)
                    .step(0.25)
                    .range(0.0, 24.0)
                    .format("%.0f:00"),
            );
            if track.changed {
                ui.text("the track changed this frame");
            }
        }
        "format-bar" => {
            ui.boxed(BoxOpts::new().width(Size::Fill).pad(12.0), |ui| {
                ui.heading("Release notes", 3);
                ui.secondary("Select a line and the bar edits its weight, colour and list.");
                ui.muted("The bar follows the selection, never the whole page.");
            });
            let event = ui.format_bar(
                "format",
                &mut state.format,
                FormatBarOpts::new()
                    .styles([
                        TextStyle::new("Title").size(32.0).preview_size(20.0),
                        TextStyle::new("Body").size(16.0).preview_size(16.0),
                    ])
                    .footer("Text options")
                    .footer_keys("Ctrl Alt 0"),
            );
            if event.changed {
                state.format_link = state.format.link;
            }
            ui.secondary(if state.format.bold {
                "the selection is bold"
            } else {
                "the selection is plain"
            });
        }
        "canvas-chrome" => {
            ui.boxed(
                BoxOpts::new()
                    .width(Size::Px(520.0))
                    .height(Size::Px(220.0))
                    .bg(Color::rgb(0x14, 0x14, 0x16))
                    .radius(12.0)
                    .pad(16.0),
                |ui| {
                    ui.muted("a canvas with three nodes");
                    ui.gap(6.0);
                    ui.secondary("the rail floats over it");
                },
            );
            let event = ui.canvas_controls(
                "zoom",
                &mut state.canvas_view,
                CanvasControlsOpts::new()
                    .steps([0.5, 1.0, 2.0])
                    .content(0.0, 0.0, 280.0, 220.0)
                    .toggles([
                        CanvasToggle::new(&mut state.canvas_grid)
                            .icon(icons::GRID_3X3)
                            .label("Grid"),
                        CanvasToggle::new(&mut state.canvas_snaps)
                            .icon(icons::MOVE)
                            .label("Snap"),
                    ]),
            );
            if event.fit {
                state.canvas_view.zoom = 1.0;
            }
            let actions = [
                SelectionAction::new("Copy").icon(icons::COPY),
                SelectionAction::new("Delete")
                    .icon(icons::TRASH_2)
                    .tone(Tone::Danger),
            ];
            let picked = ui.selection_bar(
                "selection",
                2,
                &actions,
                Some(&mut state.selected_rows),
                SelectionBarOpts::new(),
            );
            if picked.cleared {
                state.selected_rows = [false; 4];
            }
            ui.selection_ring(
                Color::rgb(0x8B, 0x5C, 0xF6),
                SelectionRingOpts::new().name("Ada").radius(12.0),
            );
        }
        "file-browser" => {
            let segments = ["Home", "Projects", "Ryuko", "web"];
            let bar = ui.path_bar(
                "path",
                &segments,
                PathBarOpts::new().icon(icons::FOLDER).menus(true),
            );
            state.path_clicked = bar.clicked;
            ui.path_bar_menu("path", &mut state.path_segment, |ui| {
                ui.menu_item("site", MenuItemOpts::new());
                ui.menu_item("docs", MenuItemOpts::new());
            });
            let browser = ui.file_browser(
                "browse",
                &state.browser_path,
                FileBrowserOpts::new()
                    .filter("*.rs;*.md;*.json")
                    .height(Size::Px(300.0)),
            );
            if browser.navigated {
                state.browser_path = browser.path;
            }
            if let Some(picked) = browser.picked {
                state.browser_path = picked;
            }
        }
        "file-picker" => {
            ui.avatar_upload("me", "Ada", &mut state.avatar, 64.0);
            let zone = ui.dropzone(
                "drop",
                DropzoneOpts::new()
                    .title("Drop a screenshot here")
                    .description("or click to browse")
                    .accept("png;jpg;webp")
                    .icon(icons::UPLOAD),
            );
            if zone.clicked {
                state.picker_open = true;
            }
            if let Some(path) = ui.file_picker(
                "open",
                &mut state.picker_open,
                FilePickerOpts::new()
                    .title("Open a screenshot")
                    .start(&state.browser_path)
                    .filter("*.png;*.jpg;*.webp")
                    .filter_label("Images"),
            ) {
                state.picker_note = path;
            }
            if !state.picker_note.is_empty() {
                ui.muted(&state.picker_note);
            }
        }
        "emoji" => {
            if let Some(picked) = ui.emoji_picker(
                "emoji",
                Some(&mut state.emoji_tone),
                EmojiPickerOpts::new().height(240.0),
            ) {
                state.emoji_picked = picked;
            }
            ui.row(BoxOpts::new().gap(8.0), |ui| {
                ui.emoji("\u{1F600}", 24.0);
                ui.emoji("\u{1F680}", 24.0);
                ui.emoji("\u{2764}\u{FE0F}", 24.0);
                if !state.emoji_picked.is_empty() {
                    let picked = state.emoji_picked.clone();
                    ui.emoji(&picked, 24.0);
                }
            });
        }
        "fonts" => {
            let roles = [
                (FontRole::Body, "Body", 16.0),
                (FontRole::Medium, "Medium", 16.0),
                (FontRole::Display, "Display", 24.0),
                (FontRole::Mono, "Mono", 16.0),
                (FontRole::MonoOpen, "OpenMono", 18.0),
            ];
            let picked = ui.segmented(
                "role",
                &["Body", "Medium", "Display", "Mono", "OpenMono"],
                &mut state.font_role,
                SegmentedOpts::new(),
            );
            let active = state.font_role as usize;
            ui.canvas(
                "font-samples",
                Size::Fill,
                Size::Px(252.0),
                CanvasOpts::new(),
                move |c| {
                    for (i, (role, name, size)) in roles.iter().enumerate() {
                        let y = 58.0 + i as f32 * 46.0;
                        let color = if i == active {
                            Color::token(Token::Accent)
                        } else {
                            Color::token(Token::Foreground)
                        };
                        c.text_font(
                            name,
                            (22.0, y),
                            13.0,
                            Color::token(Token::TextMuted),
                            FontRole::Body,
                        );
                        c.text_font("The quick brown fox 0123", (160.0, y), *size, color, *role);
                    }
                },
            );
            let _ = picked;
            ui.muted("Icons keep their own role and are drawn with ui.icon().");
        }
        "waffle-split" => {
            let share = [
                VizItem::new("Shipped", 68.0),
                VizItem::new("In review", 22.0),
                VizItem::new("Blocked", 10.0),
            ];
            ui.waffle("waffle", &share, WaffleOpts::new().cell(16.0));
            ui.split_bar("split", &share, SplitBarOpts::new().height(18.0));
        }
        "candlestick" => {
            let candles = [
                Candle::new(96.0, 101.0, 94.0, 99.0).volume(120.0),
                Candle::new(99.0, 104.0, 97.0, 102.0).volume(98.0),
                Candle::new(102.0, 103.0, 96.0, 97.5).volume(141.0),
                Candle::new(97.5, 100.5, 95.0, 100.0).volume(87.0),
                Candle::new(100.0, 108.0, 99.0, 106.0).volume(160.0),
                Candle::new(106.0, 107.5, 101.0, 102.5).volume(112.0),
                Candle::new(102.5, 105.0, 100.0, 104.5).volume(76.0),
                Candle::new(104.5, 112.0, 104.0, 110.5).volume(173.0),
                Candle::new(110.5, 113.0, 108.0, 109.0).volume(95.0),
                Candle::new(109.0, 111.0, 103.0, 104.0).volume(128.0),
                Candle::new(104.0, 109.5, 103.5, 108.5).volume(104.0),
                Candle::new(108.5, 115.0, 108.0, 114.0).volume(152.0),
            ];
            let labels = [
                "Dec 1", "Dec 2", "Dec 3", "Dec 4", "Dec 5", "Dec 6", "Dec 7", "Dec 8", "Dec 9",
                "Dec 10", "Dec 11", "Dec 12",
            ];
            ui.candlestick(
                "prices",
                &candles,
                CandlestickOpts::new()
                    .height(300.0)
                    .labels(labels)
                    .format("$%.0f"),
            );
        }
        "dot-chart" => {
            let traffic = [4.0, 6.0, 3.0, 8.0, 5.0, 9.0, 2.0, 6.0, 7.0, 4.0, 8.0, 5.0];
            ui.dot_chart(
                "traffic",
                &[DotSeries::new(&traffic).name("Requests")],
                traffic.len(),
                DotChartOpts::new()
                    .height(170.0)
                    .x_range(0.0, 11.0)
                    .unit("k"),
            );
            let buckets = [12.0, 30.0, 18.0, 44.0, 26.0, 52.0];
            let mut sel_start = 0.0;
            let mut sel_end = 0.0;
            ui.time_histogram(
                "logs",
                &[HistogramSeries::new(&buckets)
                    .name("Errors")
                    .tone(Tone::Danger)],
                &mut sel_start,
                &mut sel_end,
                TimeHistogramOpts::new()
                    .height(140.0)
                    .start(1_700_000_000.0)
                    .bucket_seconds(3600.0),
            );
        }
        "uptime" => {
            let api = [1.0, 1.0, 0.99, 1.0, 0.94, 1.0, 1.0, 0.98, 1.0, 1.0];
            let web = [1.0, 0.97, 1.0, 1.0, 1.0, 0.88, 1.0, 1.0, 0.99, 1.0];
            let workers = [1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0, 1.0, 0.91];
            ui.uptime(
                "status",
                &[
                    UptimeService::new(&api).name("API"),
                    UptimeService::new(&web).name("Web"),
                    UptimeService::new(&workers).name("Workers"),
                ],
                UptimeOpts::new().last_day(Date::new(2026, 12, 4)),
            );
        }
        "tiles-dial" => {
            ui.control_tile(
                "Grid",
                &mut state.tile_on,
                ControlTileOpts::new()
                    .icon(icons::GRID_3X3)
                    .detail("Snap to 8 px"),
            );
            ui.time_dial("clock", &mut state.dial_hour, &mut state.dial_minute, 180.0);
            ui.speed_dial(
                "create",
                &[
                    SpeedAction::new("Note").icon(icons::FILE_TEXT),
                    SpeedAction::new("Image").icon(icons::IMAGE),
                ],
                SpeedDialOpts::new().icon(icons::PLUS).tooltip("Create"),
            );
        }
        "adjusters" => {
            ui.range_slider(
                "PRICE RANGE",
                &mut state.range_lo,
                &mut state.range_hi,
                0.0,
                100.0,
            );
            ui.ratio_slider(
                "COFFEE",
                "MILK",
                &mut state.coffee,
                RatioSliderOpts::new().tone(Tone::Warning),
            );
            ui.ruler_slider(
                "SIZE",
                &mut state.ruler_size,
                0.0,
                64.0,
                RulerSliderOpts::new().step(1.0).unit("mm").major_every(10),
            );
            ui.scrub(
                "BLUR",
                &mut state.blur,
                0.0,
                32.0,
                ScrubOpts::new().suffix("px").step(0.5),
            );
            ui.step_slider(
                "VARIATIONS",
                &mut state.variations,
                1,
                4,
                StepSliderOpts::new()
                    .labels(["One", "Two", "Three", "Four"])
                    .tool(icons::REFRESH_CW)
                    .tool_tooltip("Generate another"),
            );
        }
        "signature-pad" => {
            let drawn = ui.signature_pad(
                "sign",
                SignatureOpts::new()
                    .height(180.0)
                    .placeholder("Sign with the mouse"),
            );
            let points = ui.signature_points("sign");
            ui.readout(
                "CAPTURED",
                &format!(
                    "{} points in {} strokes",
                    points.points.len(),
                    points.stroke_ends.len()
                ),
                ReadoutOpts::new().detail(if drawn {
                    "the pad changed this frame"
                } else {
                    "draw with the mouse, then read the strokes back"
                }),
            );
        }
        "agent-plan" => {
            let steps = [
                PlanStep::new("Read the request")
                    .status(TaskStatus::Done)
                    .detail("6 files"),
                PlanStep::new("Wrap the tree relink")
                    .status(TaskStatus::Done)
                    .detail("tree_move, tree_sort"),
                PlanStep::new("Wrap the event calendars")
                    .status(TaskStatus::Running)
                    .detail("week, month, range"),
                PlanStep::new("Write the headless tests").status(TaskStatus::Pending),
                PlanStep::new("Publish 0.3.0")
                    .status(TaskStatus::Skipped)
                    .detail("waiting for the release rule"),
            ];
            ui.agent_status(
                "Wrapping the calendars",
                AgentStatusOpts::new()
                    .status(TaskStatus::Running)
                    .seconds(128.0)
                    .icon(icons::LOADER_CIRCLE),
            );
            ui.agent_plan("plan", &steps, AgentPlanOpts::new().title("This batch"));
        }
        "reasoning" => {
            let mut vote = 0;
            ui.reasoning(
                "thought",
                ReasoningOpts::new().thinking(false).seconds(12.0),
                |ui| {
                    ui.label("The drag writes back into the caller's slice, so the");
                    ui.label("Rust wrapper only has to hand over a mutable slice.");
                },
            );
            ui.tool_call(
                "tool",
                "read_file",
                ToolCallOpts::new()
                    .status(TaskStatus::Done)
                    .detail("ryuko/src/table.rs")
                    .input("{\"path\":\"ryuko/src/table.rs\",\"lines\":[178,248]}")
                    .output("{\"nodes\":3,\"root\":0}")
                    .seconds(0.3),
            );
            ui.tool_call(
                "tool-fail",
                "run_tests",
                ToolCallOpts::new()
                    .status(TaskStatus::Failed)
                    .detail("p6")
                    .output("assertion failed: the events are unchanged")
                    .seconds(2.1),
            );
            ui.citation(
                1,
                &Source::new("https://github.com/yappologistic/CUI").title("CUI"),
            );
            ui.citation(2, &Source::new("https://docs.rs/ryuko"));
            ui.source_list(
                "sources",
                &[
                    Source::new("https://github.com/yappologistic/CUI")
                        .title("CUI 1.5.0")
                        .snippet("the C engine, MIT"),
                    Source::new("https://docs.rs/ryuko").title("Ryuko on docs.rs"),
                ],
            );
            let actions = ui.response_actions(
                "actions",
                Some(&mut vote),
                ResponseActionsOpts::new().copy_text("The drag writes back."),
            );
            if actions.up || actions.down {
                state.vote = vote;
            }
        }
        "prompt-suggestions" => {
            ui.context_meter(
                "context",
                162.0,
                200.0,
                &[
                    VizItem::new("history", 96.0),
                    VizItem::new("docs", 44.0),
                    VizItem::new("tools", 22.0),
                ],
                ContextOpts::new().unit("k tokens"),
            );
            let models = [
                Model::new("Fast").detail("quick answers, small context"),
                Model::new("Deep")
                    .detail("slower, reasons in more steps")
                    .badge("New"),
            ];
            ui.model_picker(
                "picker",
                &models,
                &mut state.agent_model,
                ModelPickerOpts::new(),
            );
            ui.prompt_suggestions(
                "prompts",
                &[
                    PromptSuggestion::new("Explain the arena")
                        .icon(icons::BOOKMARK)
                        .detail("why every string lives until the frame ends"),
                    PromptSuggestion::new("Port a widget").icon(icons::CODE),
                    PromptSuggestion::new("Write a headless test")
                        .icon(icons::SPARKLES)
                        .detail("two frames, no input"),
                    PromptSuggestion::new("Review the diff").icon(icons::GIT_BRANCH),
                ],
                PromptSuggestionsOpts::new().columns(2),
            );
        }
        "code" => {
            ui.code_block(
                "code",
                "let mut ctx = Context::headless(320, 200);\nctx.frame(1.0 / 60.0, |ui| {\n    ui.button(\"Go\", ButtonOpts::new());\n});",
                CodeOpts::new().lang("rust").line_numbers(true),
            );
        }
        "diff" => {
            ui.diff_view(
                "diff",
                "let value = 1;\nlet label = \"old\";\n",
                "let value = 2;\nlet label = \"new\";\n",
                &mut state.diff_row,
                DiffOpts::new(),
            );
        }
        "theme" => {
            let swatches = [
                ryuko::Token::Background,
                ryuko::Token::SurfaceRaised,
                ryuko::Token::Border,
                ryuko::Token::Foreground,
                ryuko::Token::Accent,
                ryuko::Token::AccentStrong,
                ryuko::Token::Success,
                ryuko::Token::Warning,
                ryuko::Token::Danger,
                ryuko::Token::Info,
            ];
            let colors: Vec<Color> = swatches
                .iter()
                .map(|token| ui.token_color(*token))
                .collect();
            let edge = ui.token_color(ryuko::Token::Border);
            ui.row(BoxOpts::new().gap(8.0), |ui| {
                for color in colors {
                    // The border keeps white tokens visible on a white canvas.
                    ui.boxed(
                        BoxOpts::new()
                            .width(Size::Px(40.0))
                            .height(Size::Px(40.0))
                            .radius(8.0)
                            .border(1.0, edge)
                            .bg(color),
                        |_| {},
                    );
                }
            });
        }
        _ => {
            ui.text("no demo for this id");
        }
    }
}

#[allow(dead_code)] // the binary uses these; the library target shares the file
struct Args {
    id: String,
    out: String,
    theme: ThemeMode,
    accent: Accent,
    scale: f32,
    width: i32,
    height: i32,
    frames: u32,
}

#[allow(dead_code)] // the binary uses these; the library target shares the file
fn parse(argv: &[String]) -> Option<Args> {
    let mut args = Args {
        id: String::new(),
        out: String::new(),
        theme: ThemeMode::Light,
        accent: Accent::Neutral,
        scale: 1.0,
        // Zero means "use the demo's own size".
        width: 0,
        height: 0,
        frames: 3,
    };
    let mut rest = Vec::new();
    let mut index = 0;
    while index < argv.len() {
        match argv[index].as_str() {
            "--theme" => {
                index += 1;
                args.theme = match argv.get(index).map(String::as_str) {
                    Some("dark") => ThemeMode::Dark,
                    _ => ThemeMode::Light,
                };
            }
            "--accent" => {
                index += 1;
                let name = argv.get(index).map(String::as_str).unwrap_or("neutral");
                args.accent = Accent::ALL
                    .into_iter()
                    .find(|accent| accent.name() == name)
                    .unwrap_or(Accent::Neutral);
            }
            "--scale" => {
                index += 1;
                args.scale = argv.get(index).and_then(|v| v.parse().ok()).unwrap_or(1.0);
            }
            "--width" => {
                index += 1;
                args.width = argv.get(index).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "--height" => {
                index += 1;
                args.height = argv.get(index).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "--frames" => {
                index += 1;
                args.frames = argv.get(index).and_then(|v| v.parse().ok()).unwrap_or(3);
            }
            other => rest.push(other.to_string()),
        }
        index += 1;
    }
    args.id = rest.first()?.clone();
    args.out = rest.get(1).cloned().unwrap_or_default();
    Some(args)
}

pub fn cli() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|arg| arg == "--list") {
        for demo in DEMOS {
            println!("{}\t{}\t{}", demo.id, demo.title, demo.group);
        }
        return;
    }

    let args = parse(&argv).unwrap_or_else(|| {
        eprintln!("usage: gallery <id> <out.png> [--theme dark] [--accent violet] [--scale 2]");
        std::process::exit(2);
    });
    let demo = DEMOS
        .iter()
        .find(|demo| demo.id == args.id)
        .unwrap_or_else(|| {
            eprintln!("unknown id: {}", args.id);
            std::process::exit(2);
        });
    let width = if args.width > 0 { args.width } else { demo.w };
    // Tall enough for any demo; the crop below removes the empty part.
    let height = if args.height > 0 { args.height } else { 620 };

    let scale = args.scale.max(1.0);
    let mut ctx = Context::headless(
        (width as f32 * scale) as i32,
        (height as f32 * scale) as i32,
    );
    ctx.set_scale(scale);
    ctx.set_reduced_motion(true);
    ctx.set_theme(args.theme);
    ctx.set_accent(args.accent);

    let mut state = State::new();
    let id = args.id.clone();
    // The first frame lays out; later frames have hover and animation state.
    for _ in 0..args.frames.max(1) {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(16.0).gap(10.0), |ui| {
                run(&id, ui, &mut state);
            });
        });
    }

    if args.out.is_empty() {
        let (vertices, commands) = ctx.draw_counts();
        println!("{}: {vertices} vertices, {commands} commands", args.id);
        return;
    }

    let pixel_w = (width as f32 * scale) as i32;
    let pixel_h = (height as f32 * scale) as i32;
    let pixels = ctx.render_rgba();
    let (image, image_w, image_h) = crop(&pixels, pixel_w, pixel_h, (10.0 * scale) as i32);
    if !ctx.write_png_rgba(&args.out, image_w, image_h, &image) {
        eprintln!("could not write {}", args.out);
        std::process::exit(1);
    }
    println!("wrote {} ({image_w}x{image_h})", args.out);
}

/// Trims the uniform border, keeping `margin` device pixels around the content.
#[allow(dead_code)] // the binary uses these; the library target shares the file
fn crop(pixels: &[u8], width: i32, height: i32, margin: i32) -> (Vec<u8>, i32, i32) {
    let background = &pixels[..4];
    let (mut left, mut top, mut right, mut bottom) = (width, height, -1, -1);
    for y in 0..height {
        for x in 0..width {
            let i = ((y * width + x) * 4) as usize;
            if pixels[i..i + 4] != *background {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x);
                bottom = bottom.max(y);
            }
        }
    }
    if right < left {
        // Nothing was drawn: keep the full frame.
        return (pixels.to_vec(), width, height);
    }
    let left = (left - margin).max(0);
    let top = (top - margin).max(0);
    let right = (right + margin).min(width - 1);
    let bottom = (bottom + margin).min(height - 1);
    let (out_w, out_h) = (right - left + 1, bottom - top + 1);
    let mut out = Vec::with_capacity((out_w * out_h * 4) as usize);
    for y in top..=bottom {
        let start = ((y * width + left) * 4) as usize;
        out.extend_from_slice(&pixels[start..start + (out_w * 4) as usize]);
    }
    (out, out_w, out_h)
}

fn voice_levels() -> [f32; 40] {
    let mut levels = [0.0; 40];
    for (i, level) in levels.iter_mut().enumerate() {
        *level = if (18..21).contains(&i) {
            SILENT
        } else {
            (i as f32 * 0.55).sin().abs() * 0.85 + 0.1
        };
    }
    levels
}

fn voice_owners() -> [VoiceOwner; 40] {
    let mut owners = [VoiceOwner::You; 40];
    for owner in owners.iter_mut().skip(22) {
        *owner = VoiceOwner::Reply;
    }
    owners
}
