//! Cron schedules: a picker that edits an expression the friendly way, and
//! the two helpers that read one.

use std::ffi::CStr;
use std::mem;

use ryuko_sys as sys;

use crate::forms::TextBuffer;
use crate::ui::{Size, Ui};

/// Options for `schedule_picker`. Mirrors `cui_schedule_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScheduleOpts {
    width: Size,
    now: i64,
    utc: bool,
    next_count: i32,
}

impl ScheduleOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// The next runs are counted from here, in Unix seconds; 0 uses the clock.
    pub fn now(mut self, now: i64) -> Self {
        self.now = now;
        self
    }

    pub fn utc(mut self, utc: bool) -> Self {
        self.utc = utc;
        self
    }

    /// How many runs to list; 0 hides them.
    pub fn next_count(mut self, next_count: i32) -> Self {
        self.next_count = next_count;
        self
    }
}

/// What the picker reports this frame. Mirrors `cui_schedule_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScheduleResult {
    /// `cron` was edited this frame.
    pub changed: bool,
    /// `cron` is a valid expression.
    pub valid: bool,
    /// The next run, in Unix seconds; 0 when there is none.
    pub next: i64,
}

impl Ui<'_> {
    /// A cron schedule edited the friendly way. It reads and writes `cron`.
    pub fn schedule_picker(
        &mut self,
        id: &str,
        cron: &mut TextBuffer,
        opts: ScheduleOpts,
    ) -> ScheduleResult {
        let mut raw: sys::cui_schedule_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.now = opts.now;
        raw.utc = opts.utc;
        raw.next_count = opts.next_count;
        let id = self.arena.cstr(id);
        let (text, cap) = cron.raw();
        let out = unsafe { sys::cui_schedule_picker_ex(self.raw, id, text, cap, &raw) };
        ScheduleResult {
            changed: out.changed,
            valid: out.valid,
            next: out.next,
        }
    }

    /// What an expression means, in words. `None` when it does not parse.
    pub fn cron_describe(&mut self, cron: &str) -> Option<String> {
        let cron = self.arena.cstr(cron);
        let text = unsafe { sys::cui_cron_describe(self.raw, cron) };
        if text.is_null() {
            return None;
        }
        // The text is CUI's frame storage; copy it before the frame ends.
        Some(
            unsafe { CStr::from_ptr(text) }
                .to_string_lossy()
                .into_owned(),
        )
    }
}

/// The first time after `after` an expression matches, in Unix seconds.
/// `utc_offset` is in seconds east of UTC.
pub fn cron_next(cron: &str, after: i64, utc_offset: i32) -> Option<i64> {
    let cron = std::ffi::CString::new(cron).ok()?;
    let mut next = 0;
    let hit = unsafe { sys::cui_cron_next(cron.as_ptr(), after, utc_offset, &mut next) };
    if hit {
        Some(next)
    } else {
        None
    }
}
