use std::ffi::CStr;
use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::ui::{Size, Ui};

/// One kind of row in a `diff_view`, after folding. Mirrors `cui_diff_row_kind`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffRowKind {
    #[default]
    Same,
    Removed,
    Added,
    /// Split mode: a removed line beside the added line that replaced it.
    Changed,
    /// Hidden unchanged lines.
    Fold,
}

impl DiffRowKind {
    fn from_raw(kind: sys::cui_diff_row_kind) -> Self {
        match kind {
            sys::cui_diff_row_kind_CUI_DIFF_ROW_REMOVED => DiffRowKind::Removed,
            sys::cui_diff_row_kind_CUI_DIFF_ROW_ADDED => DiffRowKind::Added,
            sys::cui_diff_row_kind_CUI_DIFF_ROW_CHANGED => DiffRowKind::Changed,
            sys::cui_diff_row_kind_CUI_DIFF_ROW_FOLD => DiffRowKind::Fold,
            _ => DiffRowKind::Same,
        }
    }
}

/// One row of a `diff_view`. Mirrors `cui_diff_row`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffRow {
    pub kind: DiffRowKind,
    /// Zero based, `-1` for none.
    pub old_line: i32,
    pub new_line: i32,
    /// The change the row belongs to, or `-1`.
    pub change: i32,
    /// Fold rows: the lines hidden.
    pub hidden: i32,
}

/// One change block of `diff_compute`. Mirrors `cui_diff_hunk`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffHunk {
    pub old_start: i32,
    pub old_count: i32,
    pub new_start: i32,
    pub new_count: i32,
}

/// The totals of `diff_compute`. Mirrors `cui_diff_stats`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffStats {
    pub added: i32,
    pub removed: i32,
    pub hunks: i32,
    pub old_lines: i32,
    pub new_lines: i32,
    /// The search hit its limit: correct, maybe not the shortest.
    pub approximate: bool,
}

/// A byte range of a line marked by `diff_words`. Mirrors `cui_diff_range`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffRange {
    pub start: i32,
    /// A length of `-1` reads up to the terminator.
    pub length: i32,
}

/// The diff without a view: up to `hunks.len()` change blocks, the count CUI
/// reported and the totals.
pub fn diff_compute(
    old: &str,
    new: &str,
    ignore_eol: bool,
    hunks: &mut [DiffHunk],
) -> (usize, DiffStats) {
    let flags = if ignore_eol {
        sys::CUI_DIFF_IGNORE_EOL as u32
    } else {
        0
    };
    let mut raw_hunks: Vec<sys::cui_diff_hunk> = vec![unsafe { mem::zeroed() }; hunks.len()];
    let mut stats: sys::cui_diff_stats = unsafe { mem::zeroed() };
    let count = unsafe {
        sys::cui_diff_compute(
            old.as_ptr().cast(),
            old.len(),
            new.as_ptr().cast(),
            new.len(),
            flags,
            raw_hunks.as_mut_ptr(),
            raw_hunks.len() as i32,
            &mut stats,
        )
    };
    let count = count.max(0) as usize;
    for (hunk, raw) in hunks.iter_mut().zip(&raw_hunks) {
        *hunk = DiffHunk {
            old_start: raw.old_start,
            old_count: raw.old_count,
            new_start: raw.new_start,
            new_count: raw.new_count,
        };
    }
    (
        count.min(hunks.len()),
        DiffStats {
            added: stats.added,
            removed: stats.removed,
            hunks: stats.hunks,
            old_lines: stats.old_lines,
            new_lines: stats.new_lines,
            approximate: stats.approximate,
        },
    )
}

/// The changed word ranges of one line, as `(old, new)` byte ranges. `None`
/// when the lines have too little in common for marks to help, or one is over
/// 2000 bytes.
pub fn diff_words(old: &str, new: &str) -> Option<(Vec<DiffRange>, Vec<DiffRange>)> {
    // CUI writes at most one range per two bytes; one per byte is safe.
    let cap = old.len().max(new.len()) + 8;
    let mut old_ranges = vec![unsafe { mem::zeroed::<sys::cui_diff_range>() }; cap];
    let mut new_ranges = vec![unsafe { mem::zeroed::<sys::cui_diff_range>() }; cap];
    let mut old_count = 0i32;
    let mut new_count = 0i32;
    let useful = unsafe {
        sys::cui_diff_words(
            old.as_ptr().cast(),
            old.len() as i32,
            new.as_ptr().cast(),
            new.len() as i32,
            old_ranges.as_mut_ptr(),
            &mut old_count,
            new_ranges.as_mut_ptr(),
            &mut new_count,
            cap as i32,
        )
    };
    if !useful {
        return None;
    }
    let take = |ranges: &[sys::cui_diff_range], count: i32| {
        ranges
            .iter()
            .take(count.max(0) as usize)
            .map(|range| DiffRange {
                start: range.start,
                length: range.length,
            })
            .collect()
    };
    Some((take(&old_ranges, old_count), take(&new_ranges, new_count)))
}

impl Ui<'_> {
    /// The rows a `diff_view` shows after folding. Call it in the same id scope
    /// as the view; returns how many rows there are, `0` before the view's
    /// first frame.
    pub fn diff_view_rows(&mut self, id: &str, first: usize, rows: &mut [DiffRow]) -> usize {
        let mut raw: Vec<sys::cui_diff_row> = vec![unsafe { mem::zeroed() }; rows.len()];
        let id = self.arena.cstr(id);
        let count = unsafe {
            sys::cui_diff_view_rows(
                self.raw,
                id,
                raw.as_mut_ptr(),
                first as i32,
                raw.len() as i32,
            )
        };
        let count = count.max(0) as usize;
        for (row, raw) in rows.iter_mut().zip(&raw) {
            *row = DiffRow {
                kind: DiffRowKind::from_raw(raw.kind),
                old_line: raw.old_line,
                new_line: raw.new_line,
                change: raw.change,
                hidden: raw.hidden,
            };
        }
        count
    }
}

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

impl MarkdownResult {
    pub(crate) fn from_raw(result: sys::cui_markdown_result) -> Self {
        Self {
            link: cstr_option(result.link),
            hovered_link: cstr_option(result.hovered_link),
            task_offset: result.task_offset,
            task_line: result.task_line,
            task_checked: result.task_checked,
            height: result.height,
        }
    }
}

/// Writes a reported task toggle into `text` ('x' or ' ' between its brackets).
/// Returns false when nothing was toggled or `text` no longer has a box there.
pub fn markdown_apply_task(text: &mut String, result: &MarkdownResult) -> bool {
    let mut bytes = text.as_bytes().to_vec();
    bytes.push(0);
    let mut raw: sys::cui_markdown_result = unsafe { mem::zeroed() };
    raw.task_offset = result.task_offset;
    raw.task_line = result.task_line;
    raw.task_checked = result.task_checked;
    let applied = unsafe { sys::cui_markdown_apply_task(bytes.as_mut_ptr().cast(), &raw) };
    // CUI flips one byte in place, so the length does not change.
    if applied {
        if let Ok(edited) = std::str::from_utf8(&bytes[..text.len()]) {
            text.replace_range(.., edited);
        }
    }
    applied
}

/// How a diff lays out its two sides. Mirrors `cui_diff_mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffMode {
    /// Old and new side by side; falls back to inline when narrow.
    #[default]
    Split,
    /// One column with `-` and `+` rows.
    Inline,
}

impl DiffMode {
    fn raw(self) -> sys::cui_diff_mode {
        match self {
            DiffMode::Split => sys::cui_diff_mode_CUI_DIFF_SPLIT,
            DiffMode::Inline => sys::cui_diff_mode_CUI_DIFF_INLINE,
        }
    }

    fn from_raw(raw: sys::cui_diff_mode) -> Self {
        if raw == sys::cui_diff_mode_CUI_DIFF_INLINE {
            DiffMode::Inline
        } else {
            DiffMode::Split
        }
    }
}

/// Options for `diff_view`. Mirrors `cui_diff_opts`.
#[derive(Clone, Debug, Default)]
pub struct DiffOpts {
    mode: DiffMode,
    language: Option<String>,
    old_title: Option<String>,
    new_title: Option<String>,
    context: i32,
    no_fold: bool,
    ignore_eol: bool,
    split_min_width: f32,
    width: Size,
    height: f32,
    size: f32,
}

impl DiffOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mode(mut self, mode: DiffMode) -> Self {
        self.mode = mode;
        self
    }

    /// Syntax colors, as `code_block`: `"c"`, `"js"`, `"python"`, and so on.
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// A header above the old side, such as a file name.
    pub fn old_title(mut self, title: impl Into<String>) -> Self {
        self.old_title = Some(title.into());
        self
    }

    /// A header above the new side.
    pub fn new_title(mut self, title: impl Into<String>) -> Self {
        self.new_title = Some(title.into());
        self
    }

    /// Unchanged lines kept beside each change; `0` is the default 3.
    pub fn context(mut self, context: i32) -> Self {
        self.context = context;
        self
    }

    /// Show every unchanged line instead of folding them.
    pub fn no_fold(mut self, no_fold: bool) -> Self {
        self.no_fold = no_fold;
        self
    }

    /// `"\r\n"` equals `"\n"`, and a missing final newline does not count.
    pub fn ignore_eol(mut self, ignore_eol: bool) -> Self {
        self.ignore_eol = ignore_eol;
        self
    }

    /// Below this width a split diff shows inline; `0.0` is 560.
    pub fn split_min_width(mut self, split_min_width: f32) -> Self {
        self.split_min_width = split_min_width;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// `0.0` fits the rows up to 420; a negative value fills the space.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Font size in points; `0.0` is 12.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

/// What `diff_view` reports about the last frame. Mirrors `cui_diff_result`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DiffResult {
    /// Added lines.
    pub added: i32,
    /// Removed lines.
    pub removed: i32,
    /// Change blocks, not counting context.
    pub changes: i32,
    /// The selected change, or `-1`.
    pub current: i32,
    /// The selection changed this frame, by keys, a click or `current`.
    pub current_changed: bool,
    /// What is shown; inline when split did not fit.
    pub mode: DiffMode,
    /// Folded rows shown.
    pub folds: i32,
    /// Unchanged lines those folds hide.
    pub hidden: i32,
    /// A text changed and was diffed this frame.
    pub recomputed: bool,
    /// The search hit its limit: correct, maybe not the shortest.
    pub approximate: bool,
}

/// A byte range highlighted in a `code_editor`, sorted by `start`. Mirrors
/// `cui_text_mark`; color `0` is the accent, `1` to `6` the series colors.
#[derive(Clone, Copy, Debug, Default)]
pub struct TextMark {
    pub start: i32,
    pub end: i32,
    pub color: i32,
}

/// Options for `code_editor`. Mirrors `cui_code_editor_opts`.
#[derive(Clone, Debug, Default)]
pub struct CodeEditorOpts {
    lang: Option<String>,
    width: Size,
    height: f32,
    size: f32,
    tab_size: i32,
    use_tabs: bool,
    read_only: bool,
    no_line_numbers: bool,
    autofocus: bool,
    placeholder: Option<String>,
    marks: Vec<TextMark>,
}

impl CodeEditorOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// `"rust"`, `"c"`, `"js"`, `"json"`, `"shell"`, `"sql"`; `"text"` for none.
    pub fn lang(mut self, lang: impl Into<String>) -> Self {
        self.lang = Some(lang.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// `0.0` is 320; a negative value fills the space.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Font size in points; `0.0` is 13.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Columns per indentation level; `0` is the default 4.
    pub fn tab_size(mut self, tab_size: i32) -> Self {
        self.tab_size = tab_size;
        self
    }

    /// Indent with tab characters instead of spaces.
    pub fn use_tabs(mut self, use_tabs: bool) -> Self {
        self.use_tabs = use_tabs;
        self
    }

    /// Selection, copy and find stay; edits are refused.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn no_line_numbers(mut self, no_line_numbers: bool) -> Self {
        self.no_line_numbers = no_line_numbers;
        self
    }

    pub fn autofocus(mut self, autofocus: bool) -> Self {
        self.autofocus = autofocus;
        self
    }

    /// Shown while the text is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Byte ranges to highlight, sorted by `start`.
    pub fn marks(mut self, marks: &[TextMark]) -> Self {
        self.marks = marks.to_vec();
        self
    }
}

/// What `code_editor` reports about the last frame. Mirrors
/// `cui_code_editor_result`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CodeEditorResult {
    /// The text changed this frame.
    pub changed: bool,
    /// An edit did not fit in the capacity and was dropped whole.
    pub refused: bool,
    /// The editor or its find bar has the keyboard.
    pub focused: bool,
    /// Caret byte offset.
    pub cursor: i32,
    /// The other end of the selection, byte offset.
    pub anchor: i32,
    /// The caret's line, 1 based.
    pub line: i32,
    /// The caret's column, 1 based.
    pub column: i32,
    pub line_count: i32,
    /// Bytes of text.
    pub length: i32,
    /// The bracket beside the caret, byte offset, or `-1`.
    pub bracket: i32,
    /// Its partner, byte offset, or `-1`.
    pub bracket_match: i32,
    /// With the find bar open: matches.
    pub find_matches: i32,
    /// Which match is selected, 1 based, `0` for none.
    pub find_index: i32,
}

/// The node selected in a `json_view`: its dotted path and its value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JsonSelection {
    /// For example `items[2].name`; `""` is the root.
    pub path: String,
    /// A string's text without quotes, a number, `true`, `false`, `null`, or
    /// the JSON text of an object or array.
    pub value: String,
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
        MarkdownResult::from_raw(result)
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

    /// The node a click selected in `json_view`, if any. Call it in the same
    /// id scope as the viewer; before that call it answers the last frame.
    pub fn json_selected(&mut self, id: &str) -> Option<JsonSelection> {
        let id = self.arena.cstr(id);
        let path = unsafe { sys::cui_json_view_selected_path(self.raw, id) };
        if path.is_null() {
            return None;
        }
        // Both strings belong to the viewer and change on its next call, so
        // copy the path before asking for the value.
        let path = unsafe { CStr::from_ptr(path) }
            .to_string_lossy()
            .into_owned();
        let value = unsafe { sys::cui_json_view_selected_value(self.raw, id) };
        let value = if value.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(value) }
                .to_string_lossy()
                .into_owned()
        };
        Some(JsonSelection { path, value })
    }

    /// Editable, syntax-highlighted code. The buffer is edited in place; check
    /// `changed` before acting on it.
    pub fn code_editor(
        &mut self,
        id: &str,
        buffer: &mut crate::forms::TextBuffer,
        opts: CodeEditorOpts,
    ) -> CodeEditorResult {
        let mut raw: sys::cui_code_editor_opts = unsafe { mem::zeroed() };
        raw.lang = self.opt_str(opts.lang.as_deref());
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.size = opts.size;
        raw.tab_size = opts.tab_size;
        raw.use_tabs = opts.use_tabs;
        raw.read_only = opts.read_only;
        raw.no_line_numbers = opts.no_line_numbers;
        raw.autofocus = opts.autofocus;
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        let marks: Vec<sys::cui_text_mark> = opts
            .marks
            .iter()
            .map(|mark| sys::cui_text_mark {
                start: mark.start,
                end: mark.end,
                color: mark.color,
            })
            .collect();
        if !marks.is_empty() {
            raw.marks = marks.as_ptr();
            raw.mark_count = marks.len() as i32;
        }
        let id = self.arena.cstr(id);
        let (buf, cap) = buffer.raw();
        let result = unsafe { sys::cui_code_editor_ex(self.raw, id, buf, cap, &raw) };
        CodeEditorResult {
            changed: result.changed,
            refused: result.refused,
            focused: result.focused,
            cursor: result.cursor,
            anchor: result.anchor,
            line: result.line,
            column: result.column,
            line_count: result.line_count,
            length: result.length,
            bracket: result.bracket,
            bracket_match: result.bracket_match,
            find_matches: result.find_matches,
            find_index: result.find_index,
        }
    }

    /// On the editor's next frame: put the caret at a 1-based line and column,
    /// focus it and scroll there.
    pub fn code_editor_goto(&mut self, id: &str, line: i32, column: i32) {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_code_editor_goto(self.raw, id, line, column) };
    }

    /// On the next frame: select bytes `anchor..cursor`, focus and scroll there.
    pub fn code_editor_select(&mut self, id: &str, anchor: i32, cursor: i32) {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_code_editor_select(self.raw, id, anchor, cursor) };
    }

    /// Opens the editor's find bar with `query`, or closes it with `None`.
    pub fn code_editor_find(&mut self, id: &str, query: Option<&str>) {
        let id = self.arena.cstr(id);
        let query = self.opt_str(query);
        unsafe { sys::cui_code_editor_find(self.raw, id, query) };
    }

    /// A before/after diff with folding and change navigation. `current` is the
    /// selected change, `-1` for none; set it to scroll to a change.
    pub fn diff_view(
        &mut self,
        id: &str,
        old_text: &str,
        new_text: &str,
        current: &mut i32,
        opts: DiffOpts,
    ) -> DiffResult {
        let mut raw: sys::cui_diff_opts = unsafe { mem::zeroed() };
        raw.mode = opts.mode.raw();
        raw.language = self.opt_str(opts.language.as_deref());
        raw.old_title = self.opt_str(opts.old_title.as_deref());
        raw.new_title = self.opt_str(opts.new_title.as_deref());
        raw.current = current;
        raw.context = opts.context;
        raw.no_fold = opts.no_fold;
        raw.ignore_eol = opts.ignore_eol;
        raw.split_min_width = opts.split_min_width;
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.size = opts.size;
        let id = self.arena.cstr(id);
        let old_text = self.arena.cstr(old_text);
        let new_text = self.arena.cstr(new_text);
        let result = unsafe { sys::cui_diff_view_ex(self.raw, id, old_text, new_text, &raw) };
        DiffResult {
            added: result.added,
            removed: result.removed,
            changes: result.changes,
            current: result.current,
            current_changed: result.current_changed,
            mode: DiffMode::from_raw(result.mode),
            folds: result.folds,
            hidden: result.hidden,
            recomputed: result.recomputed,
            approximate: result.approximate,
        }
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
