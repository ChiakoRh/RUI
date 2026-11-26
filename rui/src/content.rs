use std::ffi::CStr;
use std::mem;

use rui_sys as sys;

use crate::canvas::Color;
use crate::ui::{Size, Ui};

/// Options for `code_block`. Mirrors `cui_code_opts`.
#[derive(Clone, Debug, Default)]
pub struct CodeOpts {
    lang: Option<String>,
    title: Option<String>,
    line_numbers: bool,
    highlight_from: i32,
    highlight_to: i32,
    max_height: f32,
    size: f32,
    no_header: bool,
}

impl CodeOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// `"rust"`, `"c"`, `"js"`, `"json"`, `"shell"`, `"sql"`, `"text"`, and so on.
    pub fn lang(mut self, lang: impl Into<String>) -> Self {
        self.lang = Some(lang.into());
        self
    }

    /// Shown in the title bar, such as a file name.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    /// A 1-based line range to emphasize.
    pub fn highlight(mut self, from: i32, to: i32) -> Self {
        self.highlight_from = from;
        self.highlight_to = to;
        self
    }

    /// Scrolls beyond this height; `0.0` shows everything.
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height;
        self
    }

    /// Font size in points; `0.0` is 13.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// No title bar, even with a language.
    pub fn no_header(mut self, no_header: bool) -> Self {
        self.no_header = no_header;
        self
    }
}

/// Options for `markdown`. Mirrors `cui_markdown_opts`.
#[derive(Clone, Debug, Default)]
pub struct MarkdownOpts {
    width: Size,
    fit_content: bool,
    length: i32,
    size: f32,
    color: Option<Color>,
    streaming: bool,
    compact: bool,
}

impl MarkdownOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// As wide as the content needs, up to the space there is (chat bubbles).
    pub fn fit_content(mut self, fit_content: bool) -> Self {
        self.fit_content = fit_content;
        self
    }

    /// Bytes of text to show; `0` shows all of it.
    pub fn length(mut self, length: i32) -> Self {
        self.length = length;
        self
    }

    /// Body text size in points; `0.0` is the theme size.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Text is still arriving, as in an AI reply.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// Smaller headings and tighter spacing, for chat bubbles.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

/// What `markdown` reports about the last frame.
#[derive(Clone, Debug, Default)]
pub struct MarkdownResult {
    /// URL of the link clicked or activated this frame.
    pub link: Option<String>,
    /// URL of the link under the pointer.
    pub hovered_link: Option<String>,
    /// Byte offset of a toggled task box, or `-1`.
    pub task_offset: i32,
    /// The toggled task's 1-based line, or `0`.
    pub task_line: i32,
    /// The state the box was toggled to.
    pub task_checked: bool,
    /// Height of the view in the latest layout.
    pub height: f32,
}

/// Options for `json_view`. Mirrors `cui_json_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct JsonOpts {
    expand_depth: i32,
    max_height: f32,
}

impl JsonOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Levels of the tree that start open; `0` is the default 2.
    pub fn expand_depth(mut self, expand_depth: i32) -> Self {
        self.expand_depth = expand_depth;
        self
    }

    /// Taller content scrolls; `0.0` shows everything.
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height;
        self
    }
}

impl<'a> Ui<'a> {
    /// Syntax-highlighted code with an optional title bar and line numbers.
    pub fn code_block(&mut self, id: &str, code: &str, opts: CodeOpts) {
        let mut raw: sys::cui_code_opts = unsafe { mem::zeroed() };
        raw.lang = self.opt_str(opts.lang.as_deref());
        raw.title = self.opt_str(opts.title.as_deref());
        raw.line_numbers = opts.line_numbers;
        raw.highlight_from = opts.highlight_from;
        raw.highlight_to = opts.highlight_to;
        raw.max_height = opts.max_height;
        raw.size = opts.size;
        raw.no_header = opts.no_header;
        let id = self.arena.cstr(id);
        let code = self.arena.cstr(code);
        unsafe { sys::cui_code_block_ex(self.raw, id, code, &raw) };
    }

    /// Renders markdown as native content.
    pub fn markdown(&mut self, id: &str, text: &str, opts: MarkdownOpts) -> MarkdownResult {
        let mut raw: sys::cui_markdown_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.fit_content = opts.fit_content;
        raw.length = opts.length;
        raw.size = opts.size;
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        raw.streaming = opts.streaming;
        raw.compact = opts.compact;
        let id = self.arena.cstr(id);
        let text = self.arena.cstr(text);
        let result = unsafe { sys::cui_markdown_ex(self.raw, id, text, &raw) };
        MarkdownResult {
            link: cstr_option(result.link),
            hovered_link: cstr_option(result.hovered_link),
            task_offset: result.task_offset,
            task_line: result.task_line,
            task_checked: result.task_checked,
            height: result.height,
        }
    }

    /// A collapsible JSON tree; returns false when the text is not valid JSON.
    pub fn json_view(&mut self, id: &str, json: &str, opts: JsonOpts) -> bool {
        let mut raw: sys::cui_json_opts = unsafe { mem::zeroed() };
        raw.expand_depth = opts.expand_depth;
        raw.max_height = opts.max_height;
        let id = self.arena.cstr(id);
        let json = self.arena.cstr(json);
        unsafe { sys::cui_json_view_ex(self.raw, id, json, &raw) }
    }
}

/// Copies a frame-owned C string, or `None` for null.
fn cstr_option(ptr: *const std::ffi::c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    Some(
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned(),
    )
}
