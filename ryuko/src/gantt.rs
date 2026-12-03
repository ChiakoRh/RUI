//! Gantt chart: a task list beside a timeline of bars.

use std::mem;

use ryuko_sys as sys;

use crate::feedback::Tone;
use crate::forms::Date;
use crate::ui::{Size, Ui};

/// How a bar is drawn. Mirrors `cui_gantt_state`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GanttState {
    /// From the progress and today.
    #[default]
    Auto,
    /// A green bar.
    Done,
    /// A bar in the first series color.
    Active,
    /// A dashed, lightly tinted bar.
    Planned,
}

impl GanttState {
    pub(crate) fn raw(self) -> sys::cui_gantt_state {
        match self {
            GanttState::Auto => sys::cui_gantt_state_CUI_GANTT_AUTO,
            GanttState::Done => sys::cui_gantt_state_CUI_GANTT_DONE,
            GanttState::Active => sys::cui_gantt_state_CUI_GANTT_ACTIVE,
            GanttState::Planned => sys::cui_gantt_state_CUI_GANTT_PLANNED,
        }
    }
}

/// One task. `start` and `end` are days counted from the chart's origin, and
/// dragging a bar writes them back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GanttTask {
    pub name: String,
    /// A name shown as that person's avatar; `None` for no avatar.
    pub owner: Option<String>,
    pub start: i32,
    /// The bar is `end - start` days long.
    pub end: i32,
    /// 0..1: the filled part, with the percentage at the bar's end.
    pub progress: f32,
    /// Overrides the state's color.
    pub tone: Option<Tone>,
    /// Index of the task this one waits for, or `None`.
    pub depends_on: Option<i32>,
    /// An outlined diamond at `start` instead of a bar.
    pub milestone: bool,
    pub state: GanttState,
}

impl GanttTask {
    pub fn new(name: impl Into<String>, start: i32, end: i32) -> Self {
        Self {
            name: name.into(),
            owner: None,
            start,
            end,
            progress: 0.0,
            tone: None,
            depends_on: None,
            milestone: false,
            state: GanttState::default(),
        }
    }

    pub fn owner(mut self, owner: impl Into<String>) -> Self {
        self.owner = Some(owner.into());
        self
    }

    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn depends_on(mut self, index: i32) -> Self {
        self.depends_on = Some(index);
        self
    }

    pub fn milestone(mut self, milestone: bool) -> Self {
        self.milestone = milestone;
        self
    }

    pub fn state(mut self, state: GanttState) -> Self {
        self.state = state;
        self
    }
}

/// Options for `gantt`. Mirrors `cui_gantt_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct GanttOpts {
    day_width: f32,
    row_height: f32,
    height: Size,
    today: i32,
    read_only: bool,
}

impl GanttOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Points per day.
    pub fn day_width(mut self, day_width: f32) -> Self {
        self.day_width = day_width;
        self
    }

    /// Points per task row.
    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    /// Day to mark as today, counted from the origin; `None` marks none.
    pub fn today(mut self, today: Option<i32>) -> Self {
        self.today = today.unwrap_or(0);
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
}

impl Ui<'_> {
    /// A task list beside a timeline. Returns the index of a clicked task.
    ///
    /// A drag writes `start`, `end` and `progress` back into `tasks`.
    pub fn gantt(
        &mut self,
        id: &str,
        tasks: &mut [GanttTask],
        origin: Date,
        days: i32,
        opts: GanttOpts,
    ) -> Option<usize> {
        let mut raw = Vec::with_capacity(tasks.len());
        for task in tasks.iter() {
            let name = self.arena.cstr(&task.name);
            let owner = match task.owner.as_deref() {
                Some(owner) => self.arena.cstr(owner),
                None => std::ptr::null(),
            };
            let mut item: sys::cui_gantt_task = unsafe { mem::zeroed() };
            item.name = name;
            item.owner = owner;
            item.start = task.start;
            item.end = task.end;
            item.progress = task.progress;
            if let Some(tone) = task.tone {
                item.tone = tone.raw();
            }
            item.depends_on = task.depends_on.unwrap_or(-1);
            item.milestone = task.milestone;
            item.state = task.state.raw();
            raw.push(item);
        }

        let mut options: sys::cui_gantt_opts = unsafe { mem::zeroed() };
        options.day_width = opts.day_width;
        options.row_height = opts.row_height;
        options.height = opts.height.raw();
        options.today = opts.today;
        options.read_only = opts.read_only;

        let id = self.arena.cstr(id);
        let hit = unsafe {
            sys::cui_gantt_ex(
                self.raw,
                id,
                raw.as_mut_ptr(),
                raw.len() as i32,
                origin.into(),
                days,
                &options,
            )
        };
        for (task, item) in tasks.iter_mut().zip(raw.iter()) {
            task.start = item.start;
            task.end = item.end;
            task.progress = item.progress;
        }
        usize::try_from(hit).ok()
    }
}
