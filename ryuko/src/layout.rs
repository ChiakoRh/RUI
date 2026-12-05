use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::ui::{Size, Ui};

/// Options for `card`. Mirrors `cui_card_opts`.
#[derive(Clone, Debug, Default)]
pub struct CardOpts {
    id: Option<String>,
    width: Size,
    height: Size,
    pad: f32,
    pad_x: f32,
    pad_y: f32,
    gap: f32,
    hoverable: bool,
    muted: bool,
    selected: bool,
}

impl CardOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    pub fn pad(mut self, pad: f32) -> Self {
        self.pad = pad;
        self
    }

    pub fn pad_xy(mut self, x: f32, y: f32) -> Self {
        self.pad_x = x;
        self.pad_y = y;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Lifts on hover and reports clicks from `card`.
    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.hoverable = hoverable;
        self
    }

    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// Options for `scroll`. Mirrors `cui_scroll_opts`.
#[derive(Clone, Debug, Default)]
pub struct ScrollOpts {
    id: Option<String>,
    width: Size,
    height: Size,
    horizontal: bool,
    pad: f32,
    gap: f32,
    fade_edges: bool,
    fade_color: Option<Color>,
}

impl ScrollOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    pub fn pad(mut self, pad: f32) -> Self {
        self.pad = pad;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn fade_edges(mut self, fade: bool) -> Self {
        self.fade_edges = fade;
        self
    }

    /// What the edge fade blends into; defaults to the nearest opaque box.
    pub fn fade_color(mut self, color: Color) -> Self {
        self.fade_color = Some(color);
        self
    }
}

/// Options for `split`. Mirrors `cui_split_opts`.
#[derive(Clone, Debug, Default)]
pub struct SplitOpts {
    vertical: bool,
    min_first: f32,
    min_second: f32,
    width: Size,
    height: Size,
}

impl SplitOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Side by side instead of stacked.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn min_first(mut self, min: f32) -> Self {
        self.min_first = min;
        self
    }

    pub fn min_second(mut self, min: f32) -> Self {
        self.min_second = min;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub enum TabsVariant {
    #[default]
    Underline,
    Pill,
}

/// Options for `tabs`. Mirrors `cui_tabs_opts`.
#[derive(Clone, Debug, Default)]
pub struct TabsOpts {
    variant: TabsVariant,
    full_width: bool,
}

impl TabsOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }
}

/// Options for `list_item`. Mirrors `cui_list_item_opts`.
#[derive(Clone, Debug, Default)]
pub struct ListItemOpts {
    icon: Option<String>,
    subtitle: Option<String>,
    trailing: Option<String>,
    selected: bool,
    avatar: Option<String>,
}

impl ListItemOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn trailing(mut self, trailing: impl Into<String>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// A name: shows that person's avatar instead of the icon.
    pub fn avatar(mut self, avatar: impl Into<String>) -> Self {
        self.avatar = Some(avatar.into());
        self
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub enum TextAlign {
    #[default]
    Start,
    Center,
    Right,
    Left,
    End,
}

impl TextAlign {
    pub(crate) fn raw(self) -> sys::cui_text_align {
        match self {
            TextAlign::Start => sys::cui_text_align_CUI_TEXT_START,
            TextAlign::Center => sys::cui_text_align_CUI_TEXT_CENTER,
            TextAlign::Right => sys::cui_text_align_CUI_TEXT_RIGHT,
            TextAlign::Left => sys::cui_text_align_CUI_TEXT_LEFT,
            TextAlign::End => sys::cui_text_align_CUI_TEXT_END,
        }
    }
}

/// One table column. Mirrors `cui_table_column`.
#[derive(Clone, Debug)]
pub struct Column {
    title: String,
    width: Size,
    align: TextAlign,
    sortable: bool,
    descending_first: bool,
}

impl Column {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            width: Size::Fill,
            align: TextAlign::Start,
            sortable: false,
            descending_first: false,
        }
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// The first click on this header sorts high to low: counts, sizes and
    /// dates are read that way.
    pub fn descending_first(mut self, descending_first: bool) -> Self {
        self.descending_first = descending_first;
        self
    }
}

/// Options for `table`. Mirrors `cui_table_opts`.
///
/// `cui_table_opts.sort` is not exposed yet: it is an in/out pointer to a sort
/// state that Rust would have to own across frames.
#[derive(Clone, Debug, Default)]
pub struct TableOpts {
    height: Size,
    striped: bool,
    compact: bool,
    selectable: bool,
}

impl TableOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Scrolls when set.
    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Rows at least 36 points tall instead of 44.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Rows take keyboard focus and show the hand cursor.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }
}

/// A table being built inside `Ui::table`.
pub struct Table<'a, 'b> {
    ui: &'a mut Ui<'b>,
}

impl<'a, 'b> Table<'a, 'b> {
    /// Starts a row and returns whether it was clicked.
    pub fn row<F: FnOnce(&mut Row)>(&mut self, selected: bool, f: F) -> bool {
        let clicked = unsafe { sys::cui_table_row(self.ui.raw, selected) };
        let mut row = Row { ui: self.ui };
        f(&mut row);
        clicked
    }

    /// Keeps row `row` (0 for the first `row` call) in view with the least
    /// movement, from the latest layout. Only a table with a height scrolls.
    pub fn reveal_row(&mut self, row: i32) {
        unsafe { sys::cui_table_reveal_row(self.ui.raw, row) };
    }
}

/// One table row being built inside `Table::row`.
pub struct Row<'a, 'b> {
    ui: &'a mut Ui<'b>,
}

impl<'a, 'b> Row<'a, 'b> {
    /// Next cell, with any widget inside.
    pub fn cell<F: FnOnce(&mut Ui)>(&mut self, f: F) {
        unsafe { sys::cui_table_cell(self.ui.raw) };
        f(self.ui);
    }

    /// Next cell, with plain text.
    pub fn text(&mut self, text: &str) {
        let text = self.ui.arena.cstr(text);
        unsafe { sys::cui_table_cell_text(self.ui.raw, text) };
    }

    /// Next cell, with text formatted in Rust. CUI's `cui_table_cell_textf`
    /// is variadic, so the formatting happens here and CUI receives the result.
    pub fn text_fmt(&mut self, args: std::fmt::Arguments<'_>) {
        let text = format!("{args}");
        let text = self.ui.arena.cstr(&text);
        unsafe { sys::cui_table_cell_textf(self.ui.raw, b"%s\0".as_ptr().cast(), text) };
    }
}

impl<'a> Ui<'a> {
    /// A bordered surface. Returns whether a `hoverable` card was clicked.
    pub fn card<F: FnOnce(&mut Ui)>(&mut self, opts: CardOpts, f: F) -> bool {
        let mut raw: sys::cui_card_opts = unsafe { mem::zeroed() };
        raw.id = self.opt_str(opts.id.as_deref());
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.pad = opts.pad;
        raw.pad_x = opts.pad_x;
        raw.pad_y = opts.pad_y;
        raw.gap = opts.gap;
        raw.hoverable = opts.hoverable;
        raw.muted = opts.muted;
        raw.selected = opts.selected;

        let clicked = unsafe { sys::cui_card_begin(self.raw, &raw) };
        let _guard = Guard::new(self.raw, sys::cui_card_end);
        f(self);
        clicked
    }

    /// A veil over the content built inside, such as a spoiler or a secret;
    /// returns true when it was revealed or covered again.
    pub fn veil<F: FnOnce(&mut Ui)>(
        &mut self,
        id: &str,
        revealed: &mut bool,
        opts: VeilOpts,
        f: F,
    ) -> bool {
        let mut raw: sys::cui_veil_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.hint = self.opt_str(opts.hint.as_deref());
        raw.toggle = opts.toggle;
        raw.radius = opts.radius;
        raw.color = opts.color.map_or(
            sys::cui_color {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            },
            |color| color.0,
        );
        raw.width = opts.width.raw();
        let id = self.arena.cstr(id);
        let changed = unsafe { sys::cui_veil_begin_ex(self.raw, id, revealed, &raw) };
        let _guard = Guard::new(self.raw, sys::cui_veil_end);
        f(self);
        changed
    }

    pub fn scroll<F: FnOnce(&mut Ui)>(&mut self, opts: ScrollOpts, f: F) {
        let mut raw: sys::cui_scroll_opts = unsafe { mem::zeroed() };
        raw.id = self.opt_str(opts.id.as_deref());
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.horizontal = opts.horizontal;
        raw.pad = opts.pad;
        raw.gap = opts.gap;
        raw.fade_edges = opts.fade_edges;
        if let Some(color) = opts.fade_color {
            raw.fade_color = color.0;
        }

        unsafe { sys::cui_scroll_begin(self.raw, &raw) };
        let _guard = Guard::new(self.raw, sys::cui_scroll_end);
        f(self);
    }

    /// Scrolls the area named `id` to `y` points.
    pub fn scroll_to(&mut self, id: &str, y: f32) {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_scroll_to(self.raw, id, y) };
    }

    /// Two panes with a draggable divider; `ratio` is the first pane's share in 0..1.
    pub fn split<F: FnOnce(&mut Ui), G: FnOnce(&mut Ui)>(
        &mut self,
        id: &str,
        ratio: &mut f32,
        opts: SplitOpts,
        first: F,
        second: G,
    ) {
        let mut raw: sys::cui_split_opts = unsafe { mem::zeroed() };
        raw.vertical = opts.vertical;
        raw.min_first = opts.min_first;
        raw.min_second = opts.min_second;
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        let id = self.arena.cstr(id);

        unsafe { sys::cui_split_begin(self.raw, id, ratio, &raw) };
        let _guard = Guard::new(self.raw, sys::cui_split_end);
        first(self);
        unsafe { sys::cui_split_next(self.raw) };
        second(self);
    }

    /// Returns whether the selection changed.
    pub fn tabs(&mut self, id: &str, items: &[&str], index: &mut i32, opts: TabsOpts) -> bool {
        let mut raw: sys::cui_tabs_opts = unsafe { mem::zeroed() };
        raw.variant = match opts.variant {
            TabsVariant::Underline => sys::cui_tabs_variant_CUI_TABS_UNDERLINE,
            TabsVariant::Pill => sys::cui_tabs_variant_CUI_TABS_PILL,
        };
        raw.full_width = opts.full_width;
        let items = self.cstr_array(items);
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_tabs_ex(
                self.raw,
                id,
                items.as_ptr(),
                items.len() as i32,
                index,
                &raw,
            )
        }
    }

    /// One row of a list; returns true when it is clicked.
    pub fn list_item(&mut self, title: &str, opts: ListItemOpts) -> bool {
        let mut raw: sys::cui_list_item_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.subtitle = self.opt_str(opts.subtitle.as_deref());
        raw.trailing = self.opt_str(opts.trailing.as_deref());
        raw.selected = opts.selected;
        raw.avatar = self.opt_str(opts.avatar.as_deref());
        let title = self.arena.cstr(title);
        unsafe { sys::cui_list_item_ex(self.raw, title, &raw) }
    }

    /// Builds only the visible rows; the closure runs for each index in the range.
    pub fn virtual_list<F: FnMut(&mut Ui, i32)>(
        &mut self,
        id: &str,
        count: i32,
        row_height: f32,
        height: Size,
        mut f: F,
    ) {
        let mut first = 0;
        let mut last = 0;
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_virtual_list_begin(
                self.raw,
                id,
                count,
                row_height,
                height.raw(),
                &mut first,
                &mut last,
            );
        }
        let _guard = Guard::new(self.raw, sys::cui_virtual_list_end);
        for index in first..last {
            f(self, index);
        }
    }

    /// A table with sortable-looking headers; rows and cells are built in the closure.
    pub fn table<F: FnOnce(&mut Table)>(
        &mut self,
        id: &str,
        columns: &[Column],
        opts: TableOpts,
        f: F,
    ) {
        let mut raw: sys::cui_table_opts = unsafe { mem::zeroed() };
        raw.height = opts.height.raw();
        raw.striped = opts.striped;
        raw.compact = opts.compact;
        raw.selectable = opts.selectable;

        let mut raw_columns = Vec::with_capacity(columns.len());
        for column in columns {
            raw_columns.push(sys::cui_table_column {
                title: self.arena.cstr(&column.title),
                width: column.width.raw(),
                align: column.align.raw(),
                sortable: column.sortable,
                descending_first: column.descending_first,
            });
        }

        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_table_begin_ex(
                self.raw,
                id,
                raw_columns.as_ptr(),
                raw_columns.len() as i32,
                &raw,
            );
        }
        let _guard = Guard::new(self.raw, sys::cui_table_end);
        let mut table = Table { ui: self };
        f(&mut table);
    }
}

/// Ends a CUI container on drop, so a panic cannot leave CUI unbalanced.
struct Guard {
    raw: *mut sys::cui_ctx,
    end: unsafe extern "C" fn(*mut sys::cui_ctx),
}

impl Guard {
    fn new(raw: *mut sys::cui_ctx, end: unsafe extern "C" fn(*mut sys::cui_ctx)) -> Self {
        Self { raw, end }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        unsafe { (self.end)(self.raw) };
    }
}

/// Options for `veil`. Mirrors `cui_veil_opts`.
#[derive(Clone, Debug, Default)]
pub struct VeilOpts {
    label: Option<String>,
    hint: Option<String>,
    toggle: bool,
    radius: f32,
    color: Option<Color>,
    width: Size,
}

impl VeilOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// A line in the middle of the veil, such as "Sensitive image".
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A smaller line under the label, such as "Click to show".
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// A click on the revealed content covers it again.
    pub fn toggle(mut self, toggle: bool) -> Self {
        self.toggle = toggle;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The veil's ground; CUI defaults to the muted surface.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// CUI defaults to the content's width.
    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}
