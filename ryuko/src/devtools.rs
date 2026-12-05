//! Developer-tool widgets: the terminal, the log view and the hex view.

use std::ffi::CString;
use std::mem;

use ryuko_sys as sys;

use crate::feedback::Tone;
use crate::ui::{Size, Ui};

// The FFI crate's variadic wrapper around `cui_log_appendv`; stable Rust
// cannot build a C va_list itself. It takes a format exactly like CUI's
// `cui_log_append`.
unsafe extern "C" {
    fn ryuko_log_appendv(
        buf: *mut sys::cui_log_buffer,
        level: i32,
        fmt: *const std::os::raw::c_char,
        ...
    );
}

/// A terminal's scrollback and input line. Allocate it once and keep it.
pub struct Terminal {
    raw: sys::cui_terminal_buffer,
    // The C struct points into these two buffers; they are never resized.
    _text: Vec<u8>,
    _lines: Vec<sys::cui_terminal_line>,
}

impl Terminal {
    /// A terminal with `text_cap` bytes of scrollback across `line_cap` lines.
    pub fn new(text_cap: usize, line_cap: usize) -> Self {
        let mut text = vec![0u8; text_cap.max(2)];
        let mut lines = vec![unsafe { mem::zeroed::<sys::cui_terminal_line>() }; line_cap.max(1)];
        let mut raw = unsafe { mem::zeroed::<sys::cui_terminal_buffer>() };
        unsafe {
            sys::cui_terminal_init(
                &mut raw,
                text.as_mut_ptr().cast(),
                text.len(),
                lines.as_mut_ptr(),
                lines.len() as i32,
            )
        };
        Self {
            raw,
            _text: text,
            _lines: lines,
        }
    }

    /// Add output. ANSI color sequences are understood; `\n` starts a line.
    pub fn write(&mut self, data: &str) {
        // CUI wants an i32 length; a longer write is split.
        for chunk in data.as_bytes().chunks(i32::MAX as usize) {
            unsafe {
                sys::cui_terminal_write(&mut self.raw, chunk.as_ptr().cast(), chunk.len() as i32)
            };
        }
    }

    /// Add output formatted in Rust. CUI's `cui_terminal_printf` is variadic;
    /// the string is formatted here and passed through as a single `%s`.
    pub fn printf(&mut self, args: std::fmt::Arguments<'_>) {
        let text = CString::new(format!("{args}").replace('\0', "")).unwrap_or_default();
        unsafe { sys::cui_terminal_printf(&mut self.raw, b"%s\0".as_ptr().cast(), text.as_ptr()) };
    }

    /// Add one line, with the newline.
    pub fn writeln(&mut self, data: &str) {
        self.write(data);
        self.write("\n");
    }

    pub fn clear(&mut self) {
        unsafe { sys::cui_terminal_clear(&mut self.raw) };
    }
}

/// Options for `terminal`. Mirrors `cui_terminal_opts`.
#[derive(Clone, Debug, Default)]
pub struct TerminalOpts {
    width: Size,
    height: f32,
    size: f32,
    prompt: Option<String>,
    no_input: bool,
}

impl TerminalOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Height in points, default 320; a negative value fills the space.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Font size in points, default 13.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The input prompt, default `"$ "`.
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// Output only, no input line.
    pub fn no_input(mut self, no_input: bool) -> Self {
        self.no_input = no_input;
        self
    }
}

/// What the terminal reported this frame. Mirrors `cui_terminal_result`, with
/// the frame-borrowed command copied out.
#[derive(Clone, Debug, Default)]
pub struct TerminalResult {
    /// The line entered with Enter, already echoed.
    pub command: Option<String>,
    /// Ctrl+C was pressed with nothing selected.
    pub interrupt: bool,
}

impl Ui<'_> {
    /// A terminal: scrollback, selection, history and an input line. Write with
    /// `Terminal::write` or `Terminal::printf` between frames.
    pub fn terminal(
        &mut self,
        id: &str,
        terminal: &mut Terminal,
        opts: TerminalOpts,
    ) -> TerminalResult {
        let mut raw: sys::cui_terminal_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.size = opts.size;
        raw.prompt = self.opt_str(opts.prompt.as_deref());
        raw.no_input = opts.no_input;
        let id = self.arena.cstr(id);
        let result = unsafe { sys::cui_terminal_ex(self.raw, id, &mut terminal.raw, &raw) };
        let command = if result.command.is_null() {
            None
        } else {
            Some(
                unsafe { std::ffi::CStr::from_ptr(result.command) }
                    .to_string_lossy()
                    .into_owned(),
            )
        };
        TerminalResult {
            command,
            interrupt: result.interrupt,
        }
    }
}

/// A line's severity in a `Log`. Mirrors `cui_log_level`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LogLevel {
    #[default]
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    fn raw(self) -> sys::cui_log_level {
        match self {
            LogLevel::Trace => sys::cui_log_level_CUI_LOG_TRACE,
            LogLevel::Debug => sys::cui_log_level_CUI_LOG_DEBUG,
            LogLevel::Info => sys::cui_log_level_CUI_LOG_INFO,
            LogLevel::Warn => sys::cui_log_level_CUI_LOG_WARN,
            LogLevel::Error => sys::cui_log_level_CUI_LOG_ERROR,
        }
    }

    fn from_raw(level: u8) -> Self {
        match level {
            1 => LogLevel::Debug,
            2 => LogLevel::Info,
            3 => LogLevel::Warn,
            4 => LogLevel::Error,
            _ => LogLevel::Trace,
        }
    }
}

/// A ring of log lines. Allocate it once and keep it.
pub struct Log {
    raw: sys::cui_log_buffer,
    // The C struct points into these two buffers; they are never resized.
    _lines: Vec<sys::cui_log_line>,
    _text: Vec<u8>,
}

impl Log {
    /// A log with `text_cap` bytes of text across `line_cap` lines; the oldest
    /// lines are dropped when either is full.
    pub fn new(text_cap: usize, line_cap: usize) -> Self {
        let mut text = vec![0u8; text_cap.max(2)];
        let mut lines = vec![unsafe { mem::zeroed::<sys::cui_log_line>() }; line_cap.max(1)];
        let mut raw = unsafe { mem::zeroed::<sys::cui_log_buffer>() };
        unsafe {
            sys::cui_log_init(
                &mut raw,
                lines.as_mut_ptr(),
                lines.len() as i32,
                text.as_mut_ptr().cast(),
                text.len(),
            )
        };
        Self {
            raw,
            _lines: lines,
            _text: text,
        }
    }

    /// The timestamp given to lines appended from now on.
    pub fn set_time(&mut self, seconds: f64) {
        self.raw.now = seconds;
    }

    /// One line, stamped with the current time. Long lines are cut to fit.
    pub fn append(&mut self, level: LogLevel, text: &str) {
        let text = CString::new(text.replace('\0', "")).unwrap_or_default();
        unsafe {
            ryuko_log_appendv(
                &mut self.raw,
                level.raw(),
                b"%s\0".as_ptr().cast(),
                text.as_ptr(),
            )
        };
    }

    /// One line, formatted in Rust and passed through CUI's `cui_log_append`.
    /// `append` is the same without the extra format step.
    pub fn append_fmt(&mut self, level: LogLevel, args: std::fmt::Arguments<'_>) {
        let text = CString::new(format!("{args}").replace('\0', "")).unwrap_or_default();
        unsafe {
            sys::cui_log_append(
                &mut self.raw,
                level.raw(),
                b"%s\0".as_ptr().cast(),
                text.as_ptr(),
            )
        };
    }

    /// One line with a time of your choosing, bypassing the buffer clock.
    pub fn append_at(&mut self, level: LogLevel, seconds: f64, text: &str) {
        let bytes = text.as_bytes();
        unsafe {
            sys::cui_log_append_text(
                &mut self.raw,
                level.raw(),
                seconds,
                bytes.as_ptr().cast(),
                bytes.len().min(i32::MAX as usize) as i32,
            )
        };
    }

    pub fn clear(&mut self) {
        unsafe { sys::cui_log_clear(&mut self.raw) };
    }

    /// How many lines are in the buffer now.
    pub fn len(&self) -> usize {
        self.raw.count.max(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Line `i`, `0` being the oldest.
    pub fn get(&self, i: usize) -> Option<(LogLevel, &str)> {
        if i >= self.len() {
            return None;
        }
        let mut text = std::ptr::null();
        let line = unsafe { sys::cui_log_get(&self.raw, i as i32, &mut text) };
        if line.is_null() || text.is_null() {
            return None;
        }
        let level = LogLevel::from_raw(unsafe { (*line).level });
        let text = unsafe { std::ffi::CStr::from_ptr(text) }.to_str().ok()?;
        Some((level, text))
    }
}

/// Options for `log_view`. Mirrors `cui_log_view_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LogViewOpts {
    width: Size,
    height: f32,
    timestamps: bool,
    no_toolbar: bool,
    size: f32,
}

impl LogViewOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Height in points, default 320; a negative value fills the space.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Show each line's time as `HH:MM:SS.mmm`.
    pub fn timestamps(mut self, timestamps: bool) -> Self {
        self.timestamps = timestamps;
        self
    }

    /// Just the lines, without the filter and search toolbar.
    pub fn no_toolbar(mut self, no_toolbar: bool) -> Self {
        self.no_toolbar = no_toolbar;
        self
    }

    /// Font size in points, default 12.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl Ui<'_> {
    /// A log console with level filters, search, follow and copy. Append with
    /// `Log::append`.
    pub fn log_view(&mut self, id: &str, log: &mut Log, opts: LogViewOpts) {
        let mut raw: sys::cui_log_view_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.timestamps = opts.timestamps;
        raw.no_toolbar = opts.no_toolbar;
        raw.size = opts.size;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_log_view_ex(self.raw, id, &mut log.raw, &raw) };
    }
}

/// The selected bytes of a `hex_view`. Mirrors `cui_hex_selection`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HexSelection {
    /// Offset of the first selected byte.
    pub start: usize,
    /// Bytes selected; `0` means nothing is selected.
    pub length: usize,
    /// The byte the keys move from; one end of the selection.
    pub cursor: usize,
}

/// A highlighted byte range of a `hex_view`. Mirrors `cui_hex_range`.
#[derive(Clone, Debug)]
pub struct HexRange {
    offset: usize,
    length: usize,
    tone: Tone,
    label: Option<String>,
}

impl HexRange {
    pub fn new(offset: usize, length: usize) -> Self {
        Self {
            offset,
            length,
            tone: Tone::Neutral,
            label: None,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The tooltip shown when a byte of the range is hovered.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Options for `hex_view`. Mirrors `cui_hex_view_opts`.
#[derive(Clone, Debug, Default)]
pub struct HexViewOpts {
    width: Size,
    height: f32,
    base: u64,
    bytes_per_row: i32,
    no_ascii: bool,
    no_header: bool,
    size: f32,
}

impl HexViewOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Height in points, default the rows up to 320; negative fills the space.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The address shown for byte `0`.
    pub fn base(mut self, base: u64) -> Self {
        self.base = base;
        self
    }

    /// 8, 16 (default) or 32.
    pub fn bytes_per_row(mut self, bytes_per_row: i32) -> Self {
        self.bytes_per_row = bytes_per_row;
        self
    }

    pub fn no_ascii(mut self, no_ascii: bool) -> Self {
        self.no_ascii = no_ascii;
        self
    }

    pub fn no_header(mut self, no_header: bool) -> Self {
        self.no_header = no_header;
        self
    }

    /// Font size in points, default 12.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

/// What a `hex_view` reported this frame. Mirrors `cui_hex_result`.
#[derive(Clone, Copy, Debug, Default)]
pub struct HexResult {
    pub selection: HexSelection,
    pub selection_changed: bool,
    /// Bytes were overwritten in an editable view.
    pub edited: bool,
    pub edit_offset: usize,
    pub edit_length: usize,
    /// The byte under the pointer, or `-1`.
    pub hovered: i64,
    /// Ctrl+C put the selection on the clipboard.
    pub copied: bool,
}

impl Ui<'_> {
    /// A read-only hex dump with selection, copy and highlighted ranges.
    pub fn hex_view(
        &mut self,
        id: &str,
        data: &[u8],
        selection: &mut HexSelection,
        opts: HexViewOpts,
        ranges: &[HexRange],
    ) -> HexResult {
        self.hex_view_raw(
            id,
            data.as_ptr(),
            std::ptr::null_mut(),
            data.len(),
            selection,
            opts,
            ranges,
        )
    }

    /// An editable hex dump: typing hex digits overwrites bytes in place.
    pub fn hex_view_edit(
        &mut self,
        id: &str,
        data: &mut [u8],
        selection: &mut HexSelection,
        opts: HexViewOpts,
        ranges: &[HexRange],
    ) -> HexResult {
        let ptr = data.as_mut_ptr();
        self.hex_view_raw(id, ptr, ptr, data.len(), selection, opts, ranges)
    }

    /// Move the cursor of a `hex_view` to `offset` on its next frame.
    pub fn hex_view_goto(&mut self, id: &str, offset: usize) {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_hex_view_goto(self.raw, id, offset) };
    }

    #[allow(clippy::too_many_arguments)]
    fn hex_view_raw(
        &mut self,
        id: &str,
        data: *const u8,
        edit: *mut u8,
        size: usize,
        selection: &mut HexSelection,
        opts: HexViewOpts,
        ranges: &[HexRange],
    ) -> HexResult {
        let ranges: Vec<sys::cui_hex_range> = ranges
            .iter()
            .map(|range| sys::cui_hex_range {
                offset: range.offset,
                length: range.length,
                tone: range.tone.raw(),
                label: self.opt_str(range.label.as_deref()),
            })
            .collect();
        let mut raw: sys::cui_hex_view_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.base = opts.base;
        raw.bytes_per_row = opts.bytes_per_row;
        raw.no_ascii = opts.no_ascii;
        raw.no_header = opts.no_header;
        raw.size = opts.size;
        raw.edit = edit;
        raw.ranges = ranges.as_ptr();
        raw.range_count = ranges.len() as i32;
        let mut sel = sys::cui_hex_selection {
            start: selection.start,
            length: selection.length,
            cursor: selection.cursor,
        };
        let id = self.arena.cstr(id);
        let result = unsafe { sys::cui_hex_view_ex(self.raw, id, data, size, &mut sel, &raw) };
        selection.start = sel.start;
        selection.length = sel.length;
        selection.cursor = sel.cursor;
        HexResult {
            selection: *selection,
            selection_changed: result.selection_changed,
            edited: result.edited,
            edit_offset: result.edit_offset,
            edit_length: result.edit_length,
            hovered: result.hovered,
            copied: result.copied,
        }
    }
}
