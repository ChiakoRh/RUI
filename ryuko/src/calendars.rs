//! Calendars with events: a week on an hour grid, a month with bars, and the
//! plain two-month range calendar.

use std::mem;

use ryuko_sys as sys;

use crate::arena::Arena;
use crate::feedback::Tone;
use crate::forms::{Date, DateRange};
use crate::ui::{Size, Ui};

fn string(arena: &mut Arena, text: Option<&str>) -> *const std::ffi::c_char {
    match text {
        Some(text) => arena.cstr(text),
        None => std::ptr::null(),
    }
}

fn zeroed<T>() -> T {
    // Zero is CUI's "every field optional" default for option structs.
    unsafe { mem::zeroed() }
}

/// An event on the week calendar. CUI moves and resizes it in place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalendarEvent {
    pub title: String,
    /// A second line, such as the place; shown when the event is tall enough.
    pub detail: Option<String>,
    /// Day column, 0 (the day of `week_start`) to 6.
    pub day: i32,
    /// Start in hours; 13.5 is 13:30.
    pub start: f32,
    pub end: f32,
    pub tone: Tone,
}

/// Options for `week_calendar`. Mirrors `cui_week_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeekCalendarOpts {
    start_hour: f32,
    end_hour: f32,
    hour_height: f32,
    height: Size,
    read_only: bool,
}

impl WeekCalendarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The first hour shown; 0 uses 7. Set it together with `end_hour`.
    pub fn start_hour(mut self, start_hour: f32) -> Self {
        self.start_hour = start_hour;
        self
    }

    /// The last hour shown; 0 uses 21.
    pub fn end_hour(mut self, end_hour: f32) -> Self {
        self.end_hour = end_hour;
        self
    }

    /// Points per hour; 0 uses 52.
    pub fn hour_height(mut self, hour_height: f32) -> Self {
        self.hour_height = hour_height;
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    /// Events still activate but no longer drag.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
}

impl Ui<'_> {
    /// Seven day columns on an hour grid. Drags move and resize the events, so
    /// `events` is edited in place; the return value is the activated event.
    pub fn week_calendar(
        &mut self,
        id: &str,
        week_start: Date,
        events: &mut [CalendarEvent],
        opts: WeekCalendarOpts,
    ) -> Option<usize> {
        let mut raw = Vec::with_capacity(events.len());
        for event in events.iter() {
            let mut item: sys::cui_cal_event = zeroed();
            item.title = self.arena.cstr(&event.title);
            item.detail = string(self.arena, event.detail.as_deref());
            item.day = event.day;
            item.start = event.start;
            item.end = event.end;
            item.tone = event.tone.raw();
            raw.push(item);
        }
        let mut options: sys::cui_week_opts = zeroed();
        options.start_hour = opts.start_hour;
        options.end_hour = opts.end_hour;
        options.hour_height = opts.hour_height;
        options.height = opts.height.raw();
        options.read_only = opts.read_only;
        let id = self.arena.cstr(id);
        let week: sys::cui_date = week_start.into();
        let activated = unsafe {
            sys::cui_week_calendar_ex(
                self.raw,
                id,
                week,
                raw.as_mut_ptr(),
                raw.len() as i32,
                &options,
            )
        };
        for (event, item) in events.iter_mut().zip(raw.iter()) {
            event.day = item.day;
            event.start = item.start;
            event.end = item.end;
        }
        usize::try_from(activated).ok()
    }
}

/// A day or a span of days on the month calendar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MonthEvent {
    pub title: String,
    /// Inclusive; an unset or earlier end means one day.
    pub start: Date,
    pub end: Date,
    /// Hour of a timed event, 9.5 is 9:30; ignored when `all_day`.
    pub time: f32,
    pub all_day: bool,
    pub tone: Tone,
}

/// Options for `month_calendar`. Mirrors `cui_month_opts` without `selected`,
/// which is a separate argument.
#[derive(Clone, Debug, Default)]
pub struct MonthCalendarOpts {
    first_weekday: i32,
    cell_height: f32,
    month_names: Vec<String>,
    day_names: Vec<String>,
    hour12: bool,
    today: Option<Date>,
}

impl MonthCalendarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// 0 Monday (the default) to 6 Sunday.
    pub fn first_weekday(mut self, first_weekday: i32) -> Self {
        self.first_weekday = first_weekday;
        self
    }

    /// 0 uses 104 points, and 44 on a phone.
    pub fn cell_height(mut self, cell_height: f32) -> Self {
        self.cell_height = cell_height;
        self
    }

    /// Twelve month names for another language, January first.
    pub fn month_names(mut self, names: &[&str]) -> Self {
        self.month_names = names.iter().map(|name| (*name).to_string()).collect();
        self
    }

    /// Seven short day names, Monday first.
    pub fn day_names(mut self, names: &[&str]) -> Self {
        self.day_names = names.iter().map(|name| (*name).to_string()).collect();
        self
    }

    /// 9:30a rather than 9:30.
    pub fn hour12(mut self, hour12: bool) -> Self {
        self.hour12 = hour12;
        self
    }

    /// Overrides the system date, for another time zone or a test.
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }
}

/// What `month_calendar` reports. Mirrors `cui_month_result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonthCalendarResult {
    /// The clicked event.
    pub event: Option<usize>,
    /// A day was clicked or moved to with the keys; see the selected date.
    pub day_clicked: bool,
    /// Double clicked or Entered: add an event there.
    pub day_activated: bool,
    /// The arrows, Today or the keys changed the month.
    pub month_changed: bool,
}

impl Ui<'_> {
    /// A month grid with all-day bars and timed dots. `selected` is the
    /// selected day, yours to read and set; `month` is the month shown.
    pub fn month_calendar(
        &mut self,
        id: &str,
        month: &mut Date,
        events: &[MonthEvent],
        selected: Option<&mut Date>,
        opts: MonthCalendarOpts,
    ) -> MonthCalendarResult {
        let mut raw = Vec::with_capacity(events.len());
        for event in events {
            let mut item: sys::cui_month_event = zeroed();
            item.title = self.arena.cstr(&event.title);
            item.start = event.start.into();
            item.end = event.end.into();
            item.time = event.time;
            item.all_day = event.all_day;
            item.tone = event.tone.raw();
            raw.push(item);
        }
        let mut month_names = Vec::with_capacity(opts.month_names.len());
        for name in &opts.month_names {
            month_names.push(self.arena.cstr(name));
        }
        let month_names = self.arena.array(month_names);
        let mut day_names = Vec::with_capacity(opts.day_names.len());
        for name in &opts.day_names {
            day_names.push(self.arena.cstr(name));
        }
        let day_names = self.arena.array(day_names);
        let mut options: sys::cui_month_opts = zeroed();
        options.first_weekday = opts.first_weekday;
        options.cell_height = opts.cell_height;
        options.month_names = month_names.as_ptr();
        options.day_names = day_names.as_ptr();
        options.hour12 = opts.hour12;
        options.today = opts.today.map_or_else(zeroed, Into::into);
        let mut selected_value: Option<sys::cui_date> =
            selected.as_ref().map(|date| (**date).into());
        options.selected = selected_value
            .as_mut()
            .map_or(std::ptr::null_mut(), |date| date as *mut sys::cui_date);
        let mut month_value: sys::cui_date = (*month).into();
        let id = self.arena.cstr(id);
        let out = unsafe {
            sys::cui_month_calendar_ex(
                self.raw,
                id,
                &mut month_value,
                raw.as_ptr(),
                raw.len() as i32,
                &options,
            )
        };
        *month = month_value.into();
        if let (Some(selected), Some(value)) = (selected, selected_value) {
            *selected = value.into();
        }
        MonthCalendarResult {
            event: usize::try_from(out.event).ok(),
            day_clicked: out.day_clicked,
            day_activated: out.day_activated,
            month_changed: out.month_changed,
        }
    }

    /// Two months side by side for picking a span; returns true when it changed.
    pub fn range_calendar(&mut self, id: &str, range: &mut DateRange, months: i32) -> bool {
        let mut value = sys::cui_date_range {
            start: range.start.into(),
            end: range.end.into(),
        };
        let id = self.arena.cstr(id);
        let changed = unsafe { sys::cui_range_calendar(self.raw, id, &mut value, months) };
        *range = DateRange {
            start: value.start.into(),
            end: value.end.into(),
        };
        changed
    }
}
