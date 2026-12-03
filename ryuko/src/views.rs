//! The developer panels: problems, pipeline, keymap, commit graph, dependency
//! graph, test explorer, stack trace, blame, feature flags and API explorer.

use std::ffi::c_char;
use std::mem;

use ryuko_sys as sys;

use crate::arena::Arena;
use crate::feedback::Tone;
use crate::input::{Key, KeyCombo};
use crate::ui::{Size, Ui};

fn string(arena: &mut Arena, text: Option<&str>) -> *const c_char {
    match text {
        Some(text) => arena.cstr(text),
        None => std::ptr::null(),
    }
}

fn zeroed<T>() -> T {
    // Zero is CUI's "every field optional" default for option structs.
    unsafe { mem::zeroed() }
}

/// How serious a diagnostic is. Mirrors `cui_severity`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Severity {
    #[default]
    Error,
    Warning,
    Info,
    Hint,
}

impl Severity {
    pub(crate) fn raw(self) -> sys::cui_severity {
        match self {
            Severity::Error => sys::cui_severity_CUI_SEVERITY_ERROR,
            Severity::Warning => sys::cui_severity_CUI_SEVERITY_WARNING,
            Severity::Info => sys::cui_severity_CUI_SEVERITY_INFO,
            Severity::Hint => sys::cui_severity_CUI_SEVERITY_HINT,
        }
    }
}

/// One compiler or linter message.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    /// Groups the rows; empty groups them as "No file".
    pub file: String,
    /// 1 based; 0 leaves it out.
    pub line: i32,
    pub column: i32,
    pub source: Option<String>,
    pub code: Option<String>,
}

/// Options for `problems`. Mirrors `cui_problems_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProblemsOpts {
    width: Size,
    height: f32,
    no_toolbar: bool,
}

impl ProblemsOpts {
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

    pub fn no_toolbar(mut self, no_toolbar: bool) -> Self {
        self.no_toolbar = no_toolbar;
        self
    }
}

/// What `problems` reports. Mirrors `cui_problems_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProblemsResult {
    pub selected: Option<usize>,
    /// Opened this frame (Enter or a double click).
    pub activated: Option<usize>,
    /// Diagnostics that pass the filters.
    pub shown: i32,
}

impl Ui<'_> {
    /// Diagnostics grouped by file, with severity toggles and a filter field.
    pub fn problems(
        &mut self,
        id: &str,
        diagnostics: &[Diagnostic],
        opts: ProblemsOpts,
    ) -> ProblemsResult {
        let mut raw = Vec::with_capacity(diagnostics.len());
        for diagnostic in diagnostics {
            let mut item: sys::cui_diagnostic = zeroed();
            item.severity = diagnostic.severity.raw();
            item.message = self.arena.cstr(&diagnostic.message);
            item.file = self.arena.cstr(&diagnostic.file);
            item.line = diagnostic.line;
            item.column = diagnostic.column;
            item.source = string(self.arena, diagnostic.source.as_deref());
            item.code = string(self.arena, diagnostic.code.as_deref());
            raw.push(item);
        }
        let mut options: sys::cui_problems_opts = zeroed();
        options.width = opts.width.raw();
        options.height = opts.height;
        options.no_toolbar = opts.no_toolbar;
        let id = self.arena.cstr(id);
        let out =
            unsafe { sys::cui_problems_ex(self.raw, id, raw.as_ptr(), raw.len() as i32, &options) };
        ProblemsResult {
            selected: usize::try_from(out.selected).ok(),
            activated: usize::try_from(out.activated).ok(),
            shown: out.shown,
        }
    }
}

/// How a pipeline job or test ended. Mirrors `cui_job_status`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JobStatus {
    #[default]
    Pending,
    Running,
    Passed,
    Failed,
    Skipped,
    Canceled,
}

impl JobStatus {
    pub(crate) fn raw(self) -> sys::cui_job_status {
        match self {
            JobStatus::Pending => sys::cui_job_status_CUI_JOB_PENDING,
            JobStatus::Running => sys::cui_job_status_CUI_JOB_RUNNING,
            JobStatus::Passed => sys::cui_job_status_CUI_JOB_PASSED,
            JobStatus::Failed => sys::cui_job_status_CUI_JOB_FAILED,
            JobStatus::Skipped => sys::cui_job_status_CUI_JOB_SKIPPED,
            JobStatus::Canceled => sys::cui_job_status_CUI_JOB_CANCELED,
        }
    }
}

/// One job of a pipeline run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PipelineJob {
    pub name: String,
    /// Index into the stage names.
    pub stage: i32,
    pub status: JobStatus,
    /// Seconds; negative when it has not run.
    pub duration: f32,
    /// A failure does not fail the stage.
    pub allow_failure: bool,
}

/// Options for `pipeline`. Mirrors `cui_pipeline_opts` without `selected`,
/// which is a separate argument.
#[derive(Clone, Copy, Debug, Default)]
pub struct PipelineOpts {
    width: Size,
}

impl PipelineOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// What `pipeline` reports. Mirrors `cui_pipeline_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PipelineResult {
    pub clicked: Option<usize>,
    pub hovered: Option<usize>,
}

impl Ui<'_> {
    /// Stages left to right, each a column of jobs. `selected` keeps the job
    /// CUI marks when one is clicked.
    pub fn pipeline(
        &mut self,
        id: &str,
        stages: &[&str],
        jobs: &[PipelineJob],
        selected: Option<&mut i32>,
        opts: PipelineOpts,
    ) -> PipelineResult {
        let mut raw_stages = Vec::with_capacity(stages.len());
        for stage in stages {
            raw_stages.push(self.arena.cstr(stage));
        }
        let mut raw_jobs = Vec::with_capacity(jobs.len());
        for job in jobs {
            let mut item: sys::cui_pipeline_job = zeroed();
            item.name = self.arena.cstr(&job.name);
            item.stage = job.stage;
            item.status = job.status.raw();
            item.duration = job.duration;
            item.allow_failure = job.allow_failure;
            raw_jobs.push(item);
        }
        let mut options: sys::cui_pipeline_opts = zeroed();
        options.width = opts.width.raw();
        let mut selected = selected;
        options.selected = match selected.as_mut() {
            Some(selected) => *selected as *mut i32,
            None => std::ptr::null_mut(),
        };
        let id = self.arena.cstr(id);
        let out = unsafe {
            sys::cui_pipeline_ex(
                self.raw,
                id,
                raw_stages.as_ptr(),
                raw_stages.len() as i32,
                raw_jobs.as_ptr(),
                raw_jobs.len() as i32,
                &options,
            )
        };
        PipelineResult {
            clicked: usize::try_from(out.clicked).ok(),
            hovered: usize::try_from(out.hovered).ok(),
        }
    }
}

/// One action bound to a key combination.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeymapBinding {
    pub combo: KeyCombo,
    pub action: String,
    /// Index into the categories named in `KeymapOpts`.
    pub category: i32,
}

/// Options for `keymap`. Mirrors `cui_keymap_opts` without `mods`, which CUI
/// may keep itself.
#[derive(Clone, Debug, Default)]
pub struct KeymapOpts {
    width: Size,
    categories: Vec<String>,
    no_function_row: bool,
}

impl KeymapOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// The legend, and the colors of the keys.
    pub fn categories(mut self, categories: &[&str]) -> Self {
        self.categories = categories.iter().map(|c| (*c).to_string()).collect();
        self
    }

    /// Leaves out the row of function keys.
    pub fn no_function_row(mut self, no_function_row: bool) -> Self {
        self.no_function_row = no_function_row;
        self
    }
}

/// What `keymap` reports. Mirrors `cui_keymap_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeymapResult {
    pub clicked: Key,
    /// Bindings that repeat a combination another binding already uses.
    pub conflicts: i32,
}

impl Ui<'_> {
    /// The keyboard: every key that is bound, its action and the conflicts.
    pub fn keymap(
        &mut self,
        id: &str,
        bindings: &[KeymapBinding],
        opts: KeymapOpts,
    ) -> KeymapResult {
        let mut raw = Vec::with_capacity(bindings.len());
        for binding in bindings {
            let mut item: sys::cui_keymap_binding = zeroed();
            item.combo = binding.combo.raw();
            item.action = self.arena.cstr(&binding.action);
            item.category = binding.category;
            raw.push(item);
        }
        let mut categories = Vec::with_capacity(opts.categories.len());
        for category in &opts.categories {
            categories.push(self.arena.cstr(category));
        }
        let array = self.arena.array(categories);
        let mut options: sys::cui_keymap_opts = zeroed();
        options.width = opts.width.raw();
        options.categories = array.as_ptr();
        options.category_count = array.len() as i32;
        options.no_function_row = opts.no_function_row;
        let id = self.arena.cstr(id);
        let out =
            unsafe { sys::cui_keymap_ex(self.raw, id, raw.as_ptr(), raw.len() as i32, &options) };
        KeymapResult {
            clicked: Key::from_raw(out.clicked),
            conflicts: out.conflicts,
        }
    }
}

/// One row of version history.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommitEntry {
    pub hash: String,
    /// The first line is shown.
    pub message: String,
    pub author: String,
    /// Already formatted, such as "2 hours ago".
    pub date: String,
    /// "main, origin/main, tag: v1.2".
    pub refs: Option<String>,
    /// The row of each parent; -1 for none.
    pub parents: [i32; 2],
}

/// Options for `commit_graph`. Mirrors `cui_commit_graph_opts` without
/// `selected`, which is a separate argument.
#[derive(Clone, Copy, Debug, Default)]
pub struct CommitGraphOpts {
    width: Size,
    height: f32,
}

impl CommitGraphOpts {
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
}

/// What `commit_graph` reports. Mirrors `cui_commit_graph_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommitGraphResult {
    pub clicked: Option<usize>,
    pub activated: Option<usize>,
    pub hovered: Option<usize>,
}

impl Ui<'_> {
    /// Branch lanes beside each commit, newest first.
    pub fn commit_graph(
        &mut self,
        id: &str,
        commits: &[CommitEntry],
        selected: Option<&mut i32>,
        opts: CommitGraphOpts,
    ) -> CommitGraphResult {
        let mut raw = Vec::with_capacity(commits.len());
        for commit in commits {
            let mut item: sys::cui_commit = zeroed();
            item.hash = self.arena.cstr(&commit.hash);
            item.message = self.arena.cstr(&commit.message);
            item.author = self.arena.cstr(&commit.author);
            item.date = self.arena.cstr(&commit.date);
            item.refs = string(self.arena, commit.refs.as_deref());
            item.parent = commit.parents;
            raw.push(item);
        }
        let mut options: sys::cui_commit_graph_opts = zeroed();
        options.width = opts.width.raw();
        options.height = opts.height;
        let mut selected = selected;
        options.selected = match selected.as_mut() {
            Some(selected) => *selected as *mut i32,
            None => std::ptr::null_mut(),
        };
        let id = self.arena.cstr(id);
        let out = unsafe {
            sys::cui_commit_graph_ex(self.raw, id, raw.as_ptr(), raw.len() as i32, &options)
        };
        CommitGraphResult {
            clicked: usize::try_from(out.clicked).ok(),
            activated: usize::try_from(out.activated).ok(),
            hovered: usize::try_from(out.hovered).ok(),
        }
    }
}

/// One node of a dependency graph.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphNode {
    pub label: String,
    /// A smaller second line, such as the node's kind.
    pub detail: Option<String>,
    pub tone: Tone,
}

/// One directed edge, from an earlier node to a later one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GraphEdge {
    pub from: i32,
    pub to: i32,
}

/// Options for `graph_view`. Mirrors `cui_graph_opts` without `selected`,
/// which is a separate argument.
#[derive(Clone, Copy, Debug, Default)]
pub struct GraphViewOpts {
    width: Size,
    height: f32,
    top_down: bool,
}

impl GraphViewOpts {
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

    /// Layers stack from top to bottom instead of running side by side.
    pub fn top_down(mut self, top_down: bool) -> Self {
        self.top_down = top_down;
        self
    }
}

/// What `graph_view` reports. Mirrors `cui_graph_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GraphResult {
    pub clicked: Option<usize>,
    pub activated: Option<usize>,
    pub hovered: Option<usize>,
}

impl Ui<'_> {
    /// Nodes in layers, with directed edges; drag pans, wheel zooms.
    pub fn graph_view(
        &mut self,
        id: &str,
        nodes: &[GraphNode],
        edges: &[GraphEdge],
        selected: Option<&mut i32>,
        opts: GraphViewOpts,
    ) -> GraphResult {
        let mut raw_nodes = Vec::with_capacity(nodes.len());
        for node in nodes {
            let mut item: sys::cui_graph_node = zeroed();
            item.label = self.arena.cstr(&node.label);
            item.detail = string(self.arena, node.detail.as_deref());
            item.tone = node.tone.raw();
            raw_nodes.push(item);
        }
        let raw_edges: Vec<sys::cui_graph_edge> = edges
            .iter()
            .map(|edge| sys::cui_graph_edge {
                from: edge.from,
                to: edge.to,
            })
            .collect();
        let mut options: sys::cui_graph_opts = zeroed();
        options.width = opts.width.raw();
        options.height = opts.height;
        options.top_down = opts.top_down;
        let mut selected = selected;
        options.selected = match selected.as_mut() {
            Some(selected) => *selected as *mut i32,
            None => std::ptr::null_mut(),
        };
        let id = self.arena.cstr(id);
        let out = unsafe {
            sys::cui_graph_view_ex(
                self.raw,
                id,
                raw_nodes.as_ptr(),
                raw_nodes.len() as i32,
                raw_edges.as_ptr(),
                raw_edges.len() as i32,
                &options,
            )
        };
        GraphResult {
            clicked: usize::try_from(out.clicked).ok(),
            activated: usize::try_from(out.activated).ok(),
            hovered: usize::try_from(out.hovered).ok(),
        }
    }
}

/// A suite or a test in tree order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TestItem {
    pub name: String,
    /// 0 for the top suites.
    pub depth: i32,
    /// A suite's own status is ignored when it has tests.
    pub status: JobStatus,
    /// Seconds; negative when it has not run.
    pub duration: f32,
    /// Why it failed.
    pub message: Option<String>,
}

/// Options for `test_explorer`. Mirrors `cui_test_explorer_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TestExplorerOpts {
    width: Size,
    height: f32,
}

impl TestExplorerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// 0 uses 320 points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// What `test_explorer` reports. Mirrors `cui_test_explorer_result`; the counts
/// are tests, not suites.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TestExplorerResult {
    pub selected: Option<usize>,
    pub activated: Option<usize>,
    /// The item whose run button was pressed.
    pub run: Option<usize>,
    pub run_all: bool,
    pub passed: i32,
    pub failed: i32,
    pub skipped: i32,
    pub total: i32,
}

impl Ui<'_> {
    /// Test results as a tree, with a toolbar that runs and filters them.
    pub fn test_explorer(
        &mut self,
        id: &str,
        items: &[TestItem],
        opts: TestExplorerOpts,
    ) -> TestExplorerResult {
        let mut raw = Vec::with_capacity(items.len());
        for item in items {
            let mut entry: sys::cui_test_item = zeroed();
            entry.name = self.arena.cstr(&item.name);
            entry.depth = item.depth;
            entry.status = item.status.raw();
            entry.duration = item.duration;
            entry.message = string(self.arena, item.message.as_deref());
            raw.push(entry);
        }
        let mut options: sys::cui_test_explorer_opts = zeroed();
        options.width = opts.width.raw();
        options.height = opts.height;
        let id = self.arena.cstr(id);
        let out = unsafe {
            sys::cui_test_explorer_ex(self.raw, id, raw.as_ptr(), raw.len() as i32, &options)
        };
        TestExplorerResult {
            selected: usize::try_from(out.selected).ok(),
            activated: usize::try_from(out.activated).ok(),
            run: usize::try_from(out.run).ok(),
            run_all: out.run_all,
            passed: out.passed,
            failed: out.failed,
            skipped: out.skipped,
            total: out.total,
        }
    }
}

/// One frame of a call stack, with the lines around it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackFrame {
    /// Empty shows as `<anonymous>`.
    pub function: String,
    pub file: String,
    /// 1 based; 0 leaves it out.
    pub line: i32,
    pub column: i32,
    /// Library or runtime code.
    pub external: bool,
    /// The lines around the frame; empty for none.
    pub source: Vec<String>,
    /// The line number of `source[0]`.
    pub source_first: i32,
}

/// Options for `stack_trace`. Mirrors `cui_stack_trace_opts`.
#[derive(Clone, Debug, Default)]
pub struct StackTraceOpts {
    width: Size,
    title: Option<String>,
    message: Option<String>,
    lang: Option<String>,
}

impl StackTraceOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// The error's type, such as "TypeError".
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Highlights the source, as the code block does.
    pub fn lang(mut self, lang: impl Into<String>) -> Self {
        self.lang = Some(lang.into());
        self
    }
}

/// What `stack_trace` reports. Mirrors `cui_stack_trace_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StackTraceResult {
    pub clicked: Option<usize>,
}

impl Ui<'_> {
    /// An exception and its call stack; frames with source open to show it.
    pub fn stack_trace(
        &mut self,
        id: &str,
        frames: &[StackFrame],
        opts: StackTraceOpts,
    ) -> StackTraceResult {
        let mut raw = Vec::with_capacity(frames.len());
        for frame in frames {
            let mut item: sys::cui_stack_frame = zeroed();
            item.function = self.arena.cstr(&frame.function);
            item.file = self.arena.cstr(&frame.file);
            item.line = frame.line;
            item.column = frame.column;
            item.external = frame.external;
            if !frame.source.is_empty() {
                let mut lines = Vec::with_capacity(frame.source.len());
                for line in &frame.source {
                    lines.push(self.arena.cstr(line));
                }
                let array = self.arena.array(lines);
                item.source = array.as_ptr();
                item.source_count = array.len() as i32;
                item.source_first = frame.source_first;
            }
            raw.push(item);
        }
        let mut options: sys::cui_stack_trace_opts = zeroed();
        options.width = opts.width.raw();
        options.title = string(self.arena, opts.title.as_deref());
        options.message = string(self.arena, opts.message.as_deref());
        options.lang = string(self.arena, opts.lang.as_deref());
        let id = self.arena.cstr(id);
        // CUI keeps the frame pointer for its paint pass, after this call returns.
        let count = raw.len() as i32;
        let frames = self.arena.keep(raw);
        let out = unsafe { sys::cui_stack_trace_ex(self.raw, id, frames, count, &options) };
        StackTraceResult {
            clicked: usize::try_from(out.clicked).ok(),
        }
    }
}

/// One commit in a blame gutter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlameCommit {
    pub hash: String,
    pub author: String,
    /// The commit's message line, shown in the gutter's tooltip.
    pub summary: String,
    /// Unix seconds.
    pub time: i64,
}

/// Options for `blame`. Mirrors `cui_blame_opts`.
#[derive(Clone, Debug, Default)]
pub struct BlameOpts {
    width: Size,
    height: f32,
    lang: Option<String>,
    now: i64,
    first_line: i32,
}

impl BlameOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// 0 uses 360 points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn lang(mut self, lang: impl Into<String>) -> Self {
        self.lang = Some(lang.into());
        self
    }

    /// Ages are counted to here; 0 uses the clock.
    pub fn now(mut self, now: i64) -> Self {
        self.now = now;
        self
    }

    /// The number of the first line; 0 uses 1.
    pub fn first_line(mut self, first_line: i32) -> Self {
        self.first_line = first_line;
        self
    }
}

/// What `blame` reports. Mirrors `cui_blame_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlameResult {
    /// The commit whose gutter entry was clicked.
    pub clicked: Option<usize>,
    pub hovered: Option<usize>,
}

impl Ui<'_> {
    /// Source lines beside the commit that last touched each one.
    /// `line_commit[i]` is the index of the commit for `lines[i]`.
    pub fn blame(
        &mut self,
        id: &str,
        lines: &[&str],
        line_commit: &[i32],
        commits: &[BlameCommit],
        opts: BlameOpts,
    ) -> BlameResult {
        assert!(
            line_commit.len() >= lines.len(),
            "every line needs a commit index"
        );
        let mut raw_lines = Vec::with_capacity(lines.len());
        for line in lines {
            raw_lines.push(self.arena.cstr(line));
        }
        let mut raw_commits = Vec::with_capacity(commits.len());
        for commit in commits {
            let mut item: sys::cui_blame_commit = zeroed();
            item.hash = self.arena.cstr(&commit.hash);
            item.author = self.arena.cstr(&commit.author);
            item.summary = self.arena.cstr(&commit.summary);
            item.time = commit.time;
            raw_commits.push(item);
        }
        let mut options: sys::cui_blame_opts = zeroed();
        options.width = opts.width.raw();
        options.height = opts.height;
        options.lang = string(self.arena, opts.lang.as_deref());
        options.now = opts.now;
        options.first_line = opts.first_line;
        let id = self.arena.cstr(id);
        let out = unsafe {
            sys::cui_blame_ex(
                self.raw,
                id,
                raw_lines.as_ptr(),
                line_commit.as_ptr(),
                raw_lines.len() as i32,
                raw_commits.as_ptr(),
                raw_commits.len() as i32,
                &options,
            )
        };
        BlameResult {
            clicked: usize::try_from(out.clicked).ok(),
            hovered: usize::try_from(out.hovered).ok(),
        }
    }
}

/// One flag across the environments; CUI edits it in place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeatureFlag {
    pub key: String,
    pub description: String,
    /// One switch per environment, in the order of `envs`.
    pub on: [bool; 8],
    /// Percent of users while on; 0 and 100 mean everyone.
    pub rollout: [i32; 8],
}

/// Options for `feature_flags`. Mirrors `cui_feature_flags_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FeatureFlagsOpts {
    width: Size,
    height: f32,
}

impl FeatureFlagsOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// 0 fits the flags.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// What changed in `feature_flags`. Mirrors `cui_feature_flags_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeatureFlagsResult {
    pub flag: Option<usize>,
    pub env: Option<usize>,
}

impl Ui<'_> {
    /// Flags against environments, with a switch and a rollout per pair.
    /// `flags` is edited in place; at most 8 environments are used.
    pub fn feature_flags(
        &mut self,
        id: &str,
        envs: &[&str],
        flags: &mut [FeatureFlag],
        opts: FeatureFlagsOpts,
    ) -> FeatureFlagsResult {
        let mut raw = Vec::with_capacity(flags.len());
        for flag in flags.iter() {
            let mut item: sys::cui_feature_flag = zeroed();
            item.key = self.arena.cstr(&flag.key);
            item.description = self.arena.cstr(&flag.description);
            item.on = flag.on;
            item.rollout = flag.rollout;
            raw.push(item);
        }
        let mut raw_envs = Vec::with_capacity(envs.len());
        for env in envs {
            raw_envs.push(self.arena.cstr(env));
        }
        let mut options: sys::cui_feature_flags_opts = zeroed();
        options.width = opts.width.raw();
        options.height = opts.height;
        let id = self.arena.cstr(id);
        let out = unsafe {
            sys::cui_feature_flags_ex(
                self.raw,
                id,
                raw.as_mut_ptr(),
                raw.len() as i32,
                raw_envs.as_ptr(),
                raw_envs.len() as i32,
                &options,
            )
        };
        for (flag, item) in flags.iter_mut().zip(raw.iter()) {
            flag.on = item.on;
            flag.rollout = item.rollout;
        }
        FeatureFlagsResult {
            flag: usize::try_from(out.flag).ok(),
            env: usize::try_from(out.env).ok(),
        }
    }
}

/// One parameter of an endpoint.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ApiParam {
    pub name: String,
    /// Where it goes: "path", "query", "header" or "body".
    pub location: String,
    /// Such as "string".
    pub type_name: String,
    pub required: bool,
    pub description: Option<String>,
}

/// One endpoint of an API.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ApiEndpoint {
    /// "GET".
    pub method: String,
    /// "/users/{id}".
    pub path: String,
    pub summary: String,
    /// Groups the list; empty groups as "Other".
    pub tag: String,
    pub deprecated: bool,
    pub params: Vec<ApiParam>,
}

/// Options for `api_explorer`. Mirrors `cui_api_explorer_opts` without
/// `selected`, which is a separate argument.
#[derive(Clone, Copy, Debug, Default)]
pub struct ApiExplorerOpts {
    width: Size,
    height: f32,
}

impl ApiExplorerOpts {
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
}

/// What `api_explorer` reports. Mirrors `cui_api_explorer_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ApiExplorerResult {
    pub selected: Option<usize>,
    /// The endpoint whose "Try it" was pressed.
    pub try_it: Option<usize>,
}

impl Ui<'_> {
    /// Endpoints grouped by tag; a click opens one's parameters.
    pub fn api_explorer(
        &mut self,
        id: &str,
        endpoints: &[ApiEndpoint],
        selected: Option<&mut i32>,
        opts: ApiExplorerOpts,
    ) -> ApiExplorerResult {
        let mut raw_params: Vec<Vec<sys::cui_api_param>> = Vec::with_capacity(endpoints.len());
        let mut raw = Vec::with_capacity(endpoints.len());
        for endpoint in endpoints {
            let mut item: sys::cui_api_endpoint = zeroed();
            item.method = self.arena.cstr(&endpoint.method);
            item.path = self.arena.cstr(&endpoint.path);
            item.summary = self.arena.cstr(&endpoint.summary);
            item.tag = self.arena.cstr(&endpoint.tag);
            item.deprecated = endpoint.deprecated;
            let mut params = Vec::with_capacity(endpoint.params.len());
            for param in &endpoint.params {
                let mut raw_param: sys::cui_api_param = zeroed();
                raw_param.name = self.arena.cstr(&param.name);
                raw_param.in_ = self.arena.cstr(&param.location);
                raw_param.type_ = self.arena.cstr(&param.type_name);
                raw_param.required = param.required;
                raw_param.description = string(self.arena, param.description.as_deref());
                params.push(raw_param);
            }
            item.param_count = params.len() as i32;
            raw_params.push(params);
            raw.push(item);
        }
        for (item, params) in raw.iter_mut().zip(raw_params.iter()) {
            item.params = params.as_ptr();
        }
        let mut options: sys::cui_api_explorer_opts = zeroed();
        options.width = opts.width.raw();
        options.height = opts.height;
        let mut selected = selected;
        options.selected = match selected.as_mut() {
            Some(selected) => *selected as *mut i32,
            None => std::ptr::null_mut(),
        };
        let id = self.arena.cstr(id);
        let out = unsafe {
            sys::cui_api_explorer_ex(self.raw, id, raw.as_ptr(), raw.len() as i32, &options)
        };
        ApiExplorerResult {
            selected: usize::try_from(out.selected).ok(),
            try_it: usize::try_from(out.try_it).ok(),
        }
    }
}
