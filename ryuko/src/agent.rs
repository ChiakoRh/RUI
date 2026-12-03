use std::mem;

use ryuko_sys as sys;

use crate::chat::Model;
use crate::nav::EndGuard;
use crate::overlay::Placement;
use crate::ui::Ui;
use crate::viz::VizItem;

/// How a step or a tool call is doing. Mirrors `cui_task_status`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TaskStatus {
    #[default]
    Pending,
    Running,
    Done,
    Failed,
    Skipped,
}

impl TaskStatus {
    pub(crate) fn raw(self) -> sys::cui_task_status {
        match self {
            TaskStatus::Pending => sys::cui_task_status_CUI_TASK_PENDING,
            TaskStatus::Running => sys::cui_task_status_CUI_TASK_RUNNING,
            TaskStatus::Done => sys::cui_task_status_CUI_TASK_DONE,
            TaskStatus::Failed => sys::cui_task_status_CUI_TASK_FAILED,
            TaskStatus::Skipped => sys::cui_task_status_CUI_TASK_SKIPPED,
        }
    }
}

/// Options for `reasoning`. Mirrors `cui_reasoning_opts`.
#[derive(Clone, Debug, Default)]
pub struct ReasoningOpts {
    thinking: bool,
    seconds: f32,
    title: Option<String>,
}

impl ReasoningOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Still thinking: the header shimmers and the body stays open. Turning it
    /// false folds the body away unless the reader opened it.
    pub fn thinking(mut self, thinking: bool) -> Self {
        self.thinking = thinking;
        self
    }

    /// Seconds spent, for "Thinking for 12s" and "Thought for 12s".
    pub fn seconds(mut self, seconds: f32) -> Self {
        self.seconds = seconds;
        self
    }

    /// Header text instead of the "Thinking" and "Thought for" lines.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// Options for `tool_call`. Mirrors `cui_tool_call_opts`.
#[derive(Clone, Debug, Default)]
pub struct ToolCallOpts {
    status: TaskStatus,
    icon: Option<String>,
    detail: Option<String>,
    input: Option<String>,
    output: Option<String>,
    seconds: f32,
}

impl ToolCallOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn status(mut self, status: TaskStatus) -> Self {
        self.status = status;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Muted text after the tool's name, e.g. the file or query it works on.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// What was sent to the tool; the row then opens to show it, as JSON when
    /// it parses.
    pub fn input(mut self, input: impl Into<String>) -> Self {
        self.input = Some(input.into());
        self
    }

    /// What the tool returned, labelled "Error" when the status failed.
    pub fn output(mut self, output: impl Into<String>) -> Self {
        self.output = Some(output.into());
        self
    }

    /// How long the call took; `0.0` hides it.
    pub fn seconds(mut self, seconds: f32) -> Self {
        self.seconds = seconds;
        self
    }
}

/// One step of an `agent_plan`. Mirrors `cui_plan_step`.
#[derive(Clone, Debug, Default)]
pub struct PlanStep {
    pub title: String,
    /// Smaller muted line under the title; red when the step failed.
    pub detail: Option<String>,
    pub status: TaskStatus,
}

impl PlanStep {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn status(mut self, status: TaskStatus) -> Self {
        self.status = status;
        self
    }
}

/// Options for `agent_plan`. Mirrors `cui_agent_plan_opts`.
#[derive(Clone, Debug, Default)]
pub struct AgentPlanOpts {
    title: Option<String>,
}

impl AgentPlanOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Heading of the plan; the default is "Plan".
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// Options for `agent_status`. Mirrors `cui_agent_status_opts`.
#[derive(Clone, Debug, Default)]
pub struct AgentStatusOpts {
    status: TaskStatus,
    seconds: f32,
    icon: Option<String>,
}

impl AgentStatusOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn status(mut self, status: TaskStatus) -> Self {
        self.status = status;
        self
    }

    /// Elapsed time shown after the text, as 42s or 1m 05s; `0.0` hides it.
    pub fn seconds(mut self, seconds: f32) -> Self {
        self.seconds = seconds;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// A document an answer used. Mirrors `cui_source`.
#[derive(Clone, Debug, Default)]
pub struct Source {
    /// The card's heading; `None` shows the URL's domain.
    pub title: Option<String>,
    pub url: String,
    /// An excerpt, shown in the hover card of a citation.
    pub snippet: Option<String>,
}

impl Source {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ..Self::default()
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn snippet(mut self, snippet: impl Into<String>) -> Self {
        self.snippet = Some(snippet.into());
        self
    }
}

/// Options for `context_meter`. Mirrors `cui_context_opts`; the breakdown parts
/// are a separate argument.
#[derive(Clone, Debug, Default)]
pub struct ContextOpts {
    unit: Option<String>,
}

impl ContextOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The unit of the amounts, e.g. `"tokens"`.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }
}

/// What `response_actions` reported. Mirrors the `CUI_RESPONSE_*` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResponseActions {
    pub copy: bool,
    pub regenerate: bool,
    pub up: bool,
    pub down: bool,
    pub share: bool,
}

/// Options for `response_actions`. Mirrors `cui_response_actions_opts`; the vote
/// out-pointer is a separate argument.
#[derive(Clone, Debug, Default)]
pub struct ResponseActionsOpts {
    copy_text: Option<String>,
    no_regenerate: bool,
    no_share: bool,
}

impl ResponseActionsOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The text the copy button copies; without it the button is left out.
    pub fn copy_text(mut self, text: impl Into<String>) -> Self {
        self.copy_text = Some(text.into());
        self
    }

    pub fn no_regenerate(mut self, no_regenerate: bool) -> Self {
        self.no_regenerate = no_regenerate;
        self
    }

    pub fn no_share(mut self, no_share: bool) -> Self {
        self.no_share = no_share;
        self
    }
}

/// Options for `model_picker`. Mirrors `cui_model_picker_opts`.
#[derive(Clone, Debug, Default)]
pub struct ModelPickerOpts {
    ghost: bool,
    placement: Placement,
}

impl ModelPickerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// No border or fill until hovered, for use inside another control.
    pub fn ghost(mut self, ghost: bool) -> Self {
        self.ghost = ghost;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
}

/// A card to start a conversation with. Mirrors `cui_prompt_suggestion`.
#[derive(Clone, Debug, Default)]
pub struct PromptSuggestion {
    pub icon: Option<String>,
    pub title: String,
    pub detail: Option<String>,
}

impl PromptSuggestion {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// Options for `prompt_suggestions`. Mirrors `cui_prompt_suggestions_opts`.
#[derive(Clone, Debug, Default)]
pub struct PromptSuggestionsOpts {
    columns: i32,
}

impl PromptSuggestionsOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cards per row; `0` is the default 2.
    pub fn columns(mut self, columns: i32) -> Self {
        self.columns = columns;
        self
    }
}

impl Ui<'_> {
    /// A model's thinking: a header that shimmers while thinking and counts the
    /// seconds, and a body that folds away once it is done. `f` builds the
    /// thoughts and only runs while the body is open.
    pub fn reasoning<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: ReasoningOpts, f: F) {
        let mut raw: sys::cui_reasoning_opts = unsafe { mem::zeroed() };
        raw.thinking = opts.thinking;
        raw.seconds = opts.seconds;
        raw.title = self.opt_str(opts.title.as_deref());
        let id = self.arena.cstr(id);
        let open = unsafe { sys::cui_reasoning_begin(self.raw, id, &raw) };
        // Ends the body even if the closure panics; a closed one is a no-op.
        let _guard = EndGuard(sys::cui_reasoning_end, self.raw);
        if open {
            f(self);
        }
    }

    /// A compact row for one tool call, opening to its input and output.
    pub fn tool_call(&mut self, id: &str, name: &str, opts: ToolCallOpts) {
        let mut raw: sys::cui_tool_call_opts = unsafe { mem::zeroed() };
        raw.status = opts.status.raw();
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.detail = self.opt_str(opts.detail.as_deref());
        raw.input = self.opt_str(opts.input.as_deref());
        raw.output = self.opt_str(opts.output.as_deref());
        raw.seconds = opts.seconds;
        let id = self.arena.cstr(id);
        let name = self.arena.cstr(name);
        unsafe { sys::cui_tool_call_ex(self.raw, id, name, &raw) };
    }

    /// Steps with their status on a connected rail, plus progress. Returns the
    /// step that was clicked.
    pub fn agent_plan(
        &mut self,
        id: &str,
        steps: &[PlanStep],
        opts: AgentPlanOpts,
    ) -> Option<usize> {
        let mut raw_steps = Vec::with_capacity(steps.len());
        for step in steps {
            let mut entry: sys::cui_plan_step = unsafe { mem::zeroed() };
            entry.title = self.arena.cstr(&step.title);
            entry.detail = self.opt_str(step.detail.as_deref());
            entry.status = step.status.raw();
            raw_steps.push(entry);
        }
        let mut raw: sys::cui_agent_plan_opts = unsafe { mem::zeroed() };
        raw.title = self.opt_str(opts.title.as_deref());
        let id = self.arena.cstr(id);
        let clicked = unsafe {
            sys::cui_agent_plan_ex(
                self.raw,
                id,
                raw_steps.as_ptr(),
                raw_steps.len() as i32,
                &raw,
            )
        };
        usize::try_from(clicked).ok()
    }

    /// A pill for what the agent is doing right now and for how long.
    pub fn agent_status(&mut self, text: &str, opts: AgentStatusOpts) {
        let mut raw: sys::cui_agent_status_opts = unsafe { mem::zeroed() };
        raw.status = opts.status.raw();
        raw.seconds = opts.seconds;
        raw.icon = self.opt_str(opts.icon.as_deref());
        let text = self.arena.cstr(text);
        unsafe { sys::cui_agent_status_ex(self.raw, text, &raw) };
    }

    /// Cards for the documents an answer used. Returns the card that was
    /// clicked.
    pub fn source_list(&mut self, id: &str, sources: &[Source]) -> Option<usize> {
        let mut raw = Vec::with_capacity(sources.len());
        for source in sources {
            let mut entry: sys::cui_source = unsafe { mem::zeroed() };
            entry.title = self.opt_str(source.title.as_deref());
            entry.url = self.arena.cstr(&source.url);
            entry.snippet = self.opt_str(source.snippet.as_deref());
            raw.push(entry);
        }
        let id = self.arena.cstr(id);
        let clicked = unsafe { sys::cui_source_list(self.raw, id, raw.as_ptr(), raw.len() as i32) };
        usize::try_from(clicked).ok()
    }

    /// An inline citation that shows a card on hover. Returns true when it is
    /// clicked.
    pub fn citation(&mut self, number: i32, source: &Source) -> bool {
        let mut raw: sys::cui_source = unsafe { mem::zeroed() };
        raw.title = self.opt_str(source.title.as_deref());
        raw.url = self.arena.cstr(&source.url);
        raw.snippet = self.opt_str(source.snippet.as_deref());
        unsafe { sys::cui_citation(self.raw, number, &raw) }
    }

    /// A small ring of how full the context is, with `parts` as the hover
    /// breakdown. Amber past 80%, red past 95%.
    pub fn context_meter(
        &mut self,
        id: &str,
        used: f32,
        limit: f32,
        parts: &[VizItem<'_>],
        opts: ContextOpts,
    ) {
        let raw_parts = self.viz_items(parts);
        let mut raw: sys::cui_context_opts = unsafe { mem::zeroed() };
        raw.parts = raw_parts.as_ptr();
        raw.part_count = raw_parts.len() as i32;
        raw.unit = self.opt_str(opts.unit.as_deref());
        let id = self.arena.cstr(id);
        unsafe { sys::cui_context_meter_ex(self.raw, id, used, limit, &raw) };
    }

    /// Copy, regenerate, vote and share under an answer. CUI keeps `vote`
    /// (1 up, -1 down, 0 none) up to date when it is given.
    pub fn response_actions(
        &mut self,
        id: &str,
        vote: Option<&mut i32>,
        opts: ResponseActionsOpts,
    ) -> ResponseActions {
        let mut raw: sys::cui_response_actions_opts = unsafe { mem::zeroed() };
        raw.copy_text = self.opt_str(opts.copy_text.as_deref());
        raw.vote = vote.map_or(std::ptr::null_mut(), |vote| vote as *mut i32);
        raw.no_regenerate = opts.no_regenerate;
        raw.no_share = opts.no_share;
        let id = self.arena.cstr(id);
        let flags = unsafe { sys::cui_response_actions_ex(self.raw, id, &raw) };
        ResponseActions {
            copy: flags & sys::CUI_RESPONSE_COPY != 0,
            regenerate: flags & sys::CUI_RESPONSE_REGENERATE != 0,
            up: flags & sys::CUI_RESPONSE_UP != 0,
            down: flags & sys::CUI_RESPONSE_DOWN != 0,
            share: flags & sys::CUI_RESPONSE_SHARE != 0,
        }
    }

    /// The current model on a button; a list with details opens. Writes the
    /// chosen index into `selected` and returns true when it changes.
    pub fn model_picker(
        &mut self,
        id: &str,
        models: &[Model],
        selected: &mut i32,
        opts: ModelPickerOpts,
    ) -> bool {
        let mut raw_models = Vec::with_capacity(models.len());
        for item in models {
            let mut entry: sys::cui_model = unsafe { mem::zeroed() };
            entry.name = self.arena.cstr(&item.name);
            entry.detail = self.opt_str(item.detail.as_deref());
            entry.badge = self.opt_str(item.badge.as_deref());
            entry.icon = self.opt_str(item.icon.as_deref());
            raw_models.push(entry);
        }
        let mut raw: sys::cui_model_picker_opts = unsafe { mem::zeroed() };
        raw.ghost = opts.ghost;
        raw.placement = opts.placement.raw();
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_model_picker_ex(
                self.raw,
                id,
                raw_models.as_ptr(),
                raw_models.len() as i32,
                selected,
                &raw,
            )
        }
    }

    /// Cards to start a conversation with. Returns the card that was clicked.
    pub fn prompt_suggestions(
        &mut self,
        id: &str,
        items: &[PromptSuggestion],
        opts: PromptSuggestionsOpts,
    ) -> Option<usize> {
        let mut raw_items = Vec::with_capacity(items.len());
        for item in items {
            let mut entry: sys::cui_prompt_suggestion = unsafe { mem::zeroed() };
            entry.icon = self.opt_str(item.icon.as_deref());
            entry.title = self.arena.cstr(&item.title);
            entry.detail = self.opt_str(item.detail.as_deref());
            raw_items.push(entry);
        }
        let mut raw: sys::cui_prompt_suggestions_opts = unsafe { mem::zeroed() };
        raw.columns = opts.columns;
        let id = self.arena.cstr(id);
        let clicked = unsafe {
            sys::cui_prompt_suggestions_ex(
                self.raw,
                id,
                raw_items.as_ptr(),
                raw_items.len() as i32,
                &raw,
            )
        };
        usize::try_from(clicked).ok()
    }
}
