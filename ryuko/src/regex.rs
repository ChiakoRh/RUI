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
