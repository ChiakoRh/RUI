//! Regular expressions and the regex tester widget.

use std::ffi::CStr;
use std::mem;

use ryuko_sys as sys;

use crate::forms::TextBuffer;
use crate::ui::{Size, Ui};

/// Ignore case.
pub const REGEX_ICASE: i32 = 1;
/// `^` and `$` match at every line.
pub const REGEX_MULTILINE: i32 = 2;
/// `.` matches a newline too.
pub const REGEX_DOTALL: i32 = 4;

/// One capture group of a match; `start` and `end` are byte offsets, or
/// `None` when the group took no part.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegexGroup {
    pub start: Option<i32>,
    pub end: Option<i32>,
    /// The `(?<name> )` name, `""` when unnamed.
    pub name: String,
}

/// A match from `regex_search`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegexMatch {
    /// Byte offsets of the whole match.
    pub start: i32,
    pub end: i32,
    /// Capture groups, one per `(` that captures.
    pub groups: Vec<RegexGroup>,
}

/// Why `regex_search` did not answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegexError {
    /// The pattern does not parse.
    Invalid(String),
    /// Matching would take too long (catastrophic backtracking).
    TooComplex(String),
}

impl std::fmt::Display for RegexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegexError::Invalid(message) => write!(f, "invalid pattern: {message}"),
            RegexError::TooComplex(message) => write!(f, "pattern too complex: {message}"),
        }
    }
}

impl std::error::Error for RegexError {}

/// Finds the first match at or after byte offset `from`. `flags` is a bitwise
/// or of `REGEX_ICASE`, `REGEX_MULTILINE` and `REGEX_DOTALL`. The same engine
/// that powers `regex_tester`, without lookaround or backreferences.
pub fn regex_search(
    pattern: &str,
    flags: i32,
    text: &str,
    from: usize,
) -> Result<Option<RegexMatch>, RegexError> {
    let pattern = std::ffi::CString::new(pattern.replace('\0', "")).unwrap_or_default();
    let mut raw: sys::cui_regex_match = unsafe { mem::zeroed() };
    let mut error: *const std::os::raw::c_char = std::ptr::null();
    let found = unsafe {
        sys::cui_regex_search(
            pattern.as_ptr(),
            flags,
            text.as_ptr().cast(),
            text.len().min(i32::MAX as usize) as i32,
            from.min(i32::MAX as usize) as i32,
            &mut raw,
            &mut error,
        )
    };
    if found < 0 {
        let message = if error.is_null() {
            String::new()
        } else {
            // CUI owns the message; copy it before anything else can touch it.
            unsafe { CStr::from_ptr(error) }
                .to_string_lossy()
                .into_owned()
        };
        return Err(if found == -1 {
            RegexError::Invalid(message)
        } else {
            RegexError::TooComplex(message)
        });
    }
    if found == 0 {
        return Ok(None);
    }
    let count = raw.groups.max(0).min(sys::CUI_REGEX_GROUPS as i32) as usize;
    let mut groups = Vec::with_capacity(count);
    for index in 0..count {
        let start = raw.group_start[index];
        let end = raw.group_end[index];
        let name = unsafe { CStr::from_ptr(raw.group_name[index].as_ptr()) }
            .to_string_lossy()
            .into_owned();
        groups.push(RegexGroup {
            start: (start >= 0).then_some(start),
            end: (end >= 0).then_some(end),
            name,
        });
    }
    Ok(Some(RegexMatch {
        start: raw.start,
        end: raw.end,
        groups,
    }))
}

/// Options for `regex_tester`. Mirrors `cui_regex_tester_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RegexTesterOpts {
    width: Size,
    height: f32,
}

impl RegexTesterOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Height of the test text.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// What the tester found this frame. Mirrors `cui_regex_tester_result`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegexTesterResult {
    /// The pattern is valid and matching finished in time.
    pub valid: bool,
    /// Matches found in the test text.
    pub matches: i32,
    /// Why, when `valid` is false.
    pub error: Option<String>,
}

impl Ui<'_> {
    /// A pattern field with flags over a test text; both buffers are edited in
    /// place and `flags` keeps the checkboxes between frames.
    pub fn regex_tester(
        &mut self,
        id: &str,
        pattern: &mut TextBuffer,
        text: &mut TextBuffer,
        flags: &mut i32,
        opts: RegexTesterOpts,
    ) -> RegexTesterResult {
        let mut raw: sys::cui_regex_tester_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.flags = flags;
        let id = self.arena.cstr(id);
        let (pattern_text, pattern_cap) = pattern.raw();
        let (test_text, test_cap) = text.raw();
        let out = unsafe {
            sys::cui_regex_tester_ex(
                self.raw,
                id,
                pattern_text,
                pattern_cap,
                test_text,
                test_cap,
                &raw,
            )
        };
        let error = if out.error.is_null() {
            None
        } else {
            // CUI's message lives in frame or static storage; copy it now.
            Some(
                unsafe { CStr::from_ptr(out.error) }
                    .to_string_lossy()
                    .into_owned(),
            )
        };
        RegexTesterResult {
            valid: out.valid,
            matches: out.matches,
            error,
        }
    }
}
