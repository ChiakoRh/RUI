//! Calendar and picker strings, as CUI's `cui_strings`.

use std::collections::HashMap;
use std::ffi::CString;
use std::sync::{Mutex, OnceLock};

use ryuko_sys as sys;

use crate::app::Context;

/// A string CUI may keep past the frame, for widgets that cache the pointers
/// they are given (the coverage tree does). Deduplicated by content.
///
/// shortcut: one allocation per distinct label, never freed; fine for UI text,
/// upgrade to a per-widget store if a caller ever feeds unbounded strings.
pub(crate) fn intern(text: &str) -> *const std::ffi::c_char {
    static POOL: OnceLock<Mutex<HashMap<&'static str, &'static std::ffi::CStr>>> = OnceLock::new();
    let pool = POOL.get_or_init(|| Mutex::new(HashMap::new()));
    // A poisoned lock still holds valid strings.
    let mut pool = pool.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(found) = pool.get(text) {
        return found.as_ptr();
    }
    let leaked = Box::leak(CString::new(text).unwrap_or_default().into_boxed_c_str());
    let key = leaked.to_str().unwrap_or("");
    pool.insert(key, leaked);
    leaked.as_ptr()
}

/// The words CUI prints in calendars and date pickers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Strings {
    pub month: [String; 12],
    pub month_short: [String; 12],
    pub weekday: [String; 7],
    pub weekday_short: [String; 7],
    pub weekday_min: [String; 7],
    pub today: String,
}

fn owned<const N: usize>(list: [&str; N]) -> [String; N] {
    list.map(String::from)
}

impl Default for Strings {
    fn default() -> Self {
        Self {
            month: owned([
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
            ]),
            month_short: owned([
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ]),
            weekday: owned([
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
                "Sunday",
            ]),
            weekday_short: owned(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]),
            weekday_min: owned(["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]),
            today: String::from("Today"),
        }
    }
}

/// Keeps the C strings CUI points at alive for as long as the context lives.
pub(crate) struct StringsStore {
    // CString owns a heap buffer, so moving this Vec keeps the pointers valid.
    _owned: Vec<CString>,
    raw: Box<sys::cui_strings>,
}

impl StringsStore {
    fn new(strings: Strings) -> Self {
        let mut owned = Vec::new();
        let mut push = |text: &str| {
            let text = CString::new(text.replace('\0', "")).unwrap_or_default();
            let ptr = text.as_ptr();
            owned.push(text);
            ptr
        };

        let mut raw: sys::cui_strings = unsafe { std::mem::zeroed() };
        for (slot, text) in raw.month.iter_mut().zip(strings.month.iter()) {
            *slot = push(text);
        }
        for (slot, text) in raw.month_short.iter_mut().zip(strings.month_short.iter()) {
            *slot = push(text);
        }
        for (slot, text) in raw.weekday.iter_mut().zip(strings.weekday.iter()) {
            *slot = push(text);
        }
        for (slot, text) in raw
            .weekday_short
            .iter_mut()
            .zip(strings.weekday_short.iter())
        {
            *slot = push(text);
        }
        for (slot, text) in raw.weekday_min.iter_mut().zip(strings.weekday_min.iter()) {
            *slot = push(text);
        }
        raw.today = push(&strings.today);

        Self {
            _owned: owned,
            raw: Box::new(raw),
        }
    }

    pub(crate) fn ptr(&self) -> *const sys::cui_strings {
        &*self.raw
    }
}

impl Context {
    /// Replaces the words CUI prints. They stay alive until the next call.
    pub fn set_strings(&mut self, strings: Strings) {
        let store = StringsStore::new(strings);
        // The store outlives the call, so CUI can keep reading these pointers.
        unsafe { sys::cui_set_strings(self.raw, store.ptr()) };
        self.strings = Some(store);
    }

    /// The strings CUI is using, or `None` when the host never set any.
    pub fn strings(&self) -> Option<Strings> {
        let raw = unsafe { sys::cui_get_strings(self.raw) };
        if raw.is_null() {
            return None;
        }
        // SAFETY: CUI returns the pointer the host last passed to `set_strings`.
        let raw = unsafe { &*raw };
        let copy = |ptr: *const std::os::raw::c_char| -> String {
            if ptr.is_null() {
                String::new()
            } else {
                // Host-owned, valid as long as the store that set it.
                unsafe { std::ffi::CStr::from_ptr(ptr) }
                    .to_string_lossy()
                    .into_owned()
            }
        };
        Some(Strings {
            month: raw.month.map(copy),
            month_short: raw.month_short.map(copy),
            weekday: raw.weekday.map(copy),
            weekday_short: raw.weekday_short.map(copy),
            weekday_min: raw.weekday_min.map(copy),
            today: copy(raw.today),
        })
    }
}
