//! Data grid, filter bar and table cells, as CUI's `cui_data_grid_*`.

use std::cmp::Ordering;
use std::ffi::c_void;
use std::mem;
use std::panic::{catch_unwind, AssertUnwindSafe};

use ryuko_sys as sys;

use crate::forms::TextBuffer;
use crate::layout::TextAlign;
use crate::nav::EndGuard;
use crate::ui::{Size, Ui};

/// One column of a `data_grid`. Mirrors `cui_grid_column`.
#[derive(Clone, Debug, Default)]
pub struct GridColumn {
    title: String,
    width: f32,
    align: TextAlign,
    sortable: bool,
    fixed: bool,
    priority: i32,
    descending_first: bool,
}

impl GridColumn {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    /// Initial width in points; CUI defaults to 150.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// A click on the header updates `GridState::sort`.
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// The first click on this header sorts high to low.
    pub fn descending_first(mut self, descending_first: bool) -> Self {
        self.descending_first = descending_first;
        self
    }

    /// The column cannot be resized.
    pub fn fixed(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    /// `0` is always shown; when the grid is too narrow, the highest number
    /// hides first.
    pub fn priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }
}

/// The sorted column and direction, as `cui_table_sort`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridSort {
    pub column: i32,
    pub descending: bool,
}

/// What the grid remembers between frames.
#[derive(Clone, Debug, Default)]
pub struct GridState {
    /// One flag per row; passed when `GridOpts::selectable` is set.
    pub selected: Vec<bool>,
    pub sort: GridSort,
    /// The keyboard row, `-1` for none.
    pub cursor: i32,
    /// The row a Shift range starts from, `-1` for none.
    pub anchor: i32,
}

impl GridState {
    /// A state with `rows` unselected rows and no cursor.
    pub fn new(rows: usize) -> Self {
        Self {
            selected: vec![false; rows],
            cursor: -1,
            anchor: -1,
            ..Self::default()
        }
    }
}

/// Options for `data_grid`. Mirrors `cui_grid_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct GridOpts {
    width: Size,
    height: Size,
    row_height: f32,
    striped: bool,
    selectable: bool,
    hide_checkboxes: bool,
}

impl GridOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    /// Row height in points; CUI defaults to 40.
    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Rows carry a checkbox and take `GridState::selected`.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// With `selectable`: rows still select, but no checkbox column.
    pub fn hide_checkboxes(mut self, hide_checkboxes: bool) -> Self {
        self.hide_checkboxes = hide_checkboxes;
        self
    }
}

/// One filter chip of a `filter_bar`. Mirrors `cui_filter_field`.
#[derive(Clone, Debug, Default)]
pub struct FilterField {
    name: String,
    icon: Option<String>,
    options: Vec<String>,
}

impl FilterField {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The values behind the chip; at most 32, one bit each.
    pub fn options(mut self, options: &[&str]) -> Self {
        self.options = options.iter().map(|option| (*option).to_string()).collect();
        self
    }
}

/// A row of a `tree_table`: one node of a flat array linked by index. Mirrors
/// `cui_tree_node`; `-1` means none.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeNode {
    pub parent: i32,
    pub first_child: i32,
    pub next_sibling: i32,
    pub flags: u32,
}

impl TreeNode {
    /// A node with no parent, no children and no next sibling.
    pub fn new() -> Self {
        Self {
            parent: -1,
            first_child: -1,
            next_sibling: -1,
            flags: 0,
        }
    }

    fn flag(mut self, bit: u32, on: bool) -> Self {
        if on {
            self.flags |= bit;
        } else {
            self.flags &= !bit;
        }
        self
    }

    /// Expanded; the table toggles it when the chevron is clicked.
    pub fn open(self, open: bool) -> Self {
        self.flag(1 << 1, open)
    }

    /// The table sets and clears this as the selection moves.
    pub fn selected(self, selected: bool) -> Self {
        self.flag(1 << 2, selected)
    }

    /// Children are pending: an open node shows a spinner row until cleared.
    pub fn loading(self, loading: bool) -> Self {
        self.flag(1 << 3, loading)
    }

    pub fn is_open(self) -> bool {
        self.flags & (1 << 1) != 0
    }

    pub fn is_selected(self) -> bool {
        self.flags & (1 << 2) != 0
    }

    pub fn is_loading(self) -> bool {
        self.flags & (1 << 3) != 0
    }
}

/// Where a dropped node goes, next to `TreeEvents::drop_target`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropWhere {
    Before,
    Inside,
    #[default]
    After,
}

/// Moves nodes, each with its subtree, before, into or after `target`, keeping
/// their order, and relinks them. Returns the new first top level node. A
/// target among the moved nodes moves nothing.
pub fn tree_move(
    nodes: &mut [TreeNode],
    root: i32,
    moving: &[i32],
    target: i32,
    where_: DropWhere,
) -> i32 {
    let where_ = match where_ {
        DropWhere::Before => sys::CUI_TREE_DROP_BEFORE,
        DropWhere::Inside => sys::CUI_TREE_DROP_INSIDE,
        DropWhere::After => sys::CUI_TREE_DROP_AFTER,
    };
    unsafe {
        sys::cui_tree_move(
            nodes.as_mut_ptr().cast(),
            nodes.len() as i32,
            root,
            moving.as_ptr(),
            moving.len() as i32,
            target,
            where_,
        )
    }
}

/// Sorts every level of the tree with `cmp`, which gets two node indices and
/// looks at whatever the caller keeps beside the nodes. Returns the new first
/// top level node.
pub fn tree_sort<F>(nodes: &mut [TreeNode], root: i32, cmp: F) -> i32
where
    F: Fn(i32, i32) -> Ordering,
{
    // The comparator is not allowed to panic across the C call.
    unsafe extern "C" fn trampoline<F: Fn(i32, i32) -> Ordering>(
        user: *mut c_void,
        a: i32,
        b: i32,
    ) -> i32 {
        // `user` is the pointer `tree_sort` took from its own local, which
        // outlives the call.
        let cmp = unsafe { &*(user as *const F) };
        match catch_unwind(AssertUnwindSafe(|| cmp(a, b))) {
            Ok(Ordering::Less) => -1,
            Ok(Ordering::Greater) => 1,
            _ => 0,
        }
    }
    let mut cmp = cmp;
    let user = (&mut cmp as *mut F).cast::<c_void>();
    unsafe {
        sys::cui_tree_sort(
            nodes.as_mut_ptr().cast(),
            nodes.len() as i32,
            root,
            Some(trampoline::<F>),
            user,
        )
    }
}

/// What happened in a `tree_table` this frame. The C pointers are copied, so
/// the event outlives the frame.
#[derive(Clone, Debug, Default)]
pub struct TreeEvents {
    /// The node chosen with Enter or a double click, else `-1`.
    pub activated: i32,
    pub expanded: i32,
    pub collapsed: i32,
    /// Nodes whose children must be loaded now; each already carries `loading`.
    pub load: Vec<i32>,
    pub selection_changed: bool,
    /// Re-sort every sibling list.
    pub sort_changed: bool,
    /// Nodes dropped this frame, in tree order.
    pub dropped: Vec<i32>,
    pub drop_target: i32,
    pub drop_where: DropWhere,
}

/// Options for `tree_table`. Mirrors `cui_tree_table_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TreeTableOpts {
    width: Size,
    height: Size,
    row_height: f32,
    root: i32,
    guides: bool,
    draggable: bool,
}

impl TreeTableOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    /// Row height in points; CUI defaults to 32.
    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    /// The first top-level node; CUI defaults to `0`.
    pub fn root(mut self, root: i32) -> Self {
        self.root = root;
        self
    }

    /// Quiet vertical lines for each indentation level.
    pub fn guides(mut self, guides: bool) -> Self {
        self.guides = guides;
        self
    }

    /// Rows drag to move nodes; the drop arrives in `TreeEvents`.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }
}

/// What the tree remembers between frames.
#[derive(Clone, Debug, Default)]
pub struct TreeTableState {
    /// The keyboard node, `-1` for none.
    pub cursor: i32,
    pub sort: GridSort,
}

impl TreeTableState {
    pub fn new() -> Self {
        Self {
            cursor: -1,
            ..Self::default()
        }
    }
}

impl Ui<'_> {
    /// A scrollable table whose first column is a tree. The closure runs once
    /// per visible node with its index and depth; start each row with
    /// `tree_table_name`, then add `grid_cell*` cells. Returns what happened.
    ///
    /// `cui_tree_table_opts` also has type-ahead `label` and a `can_drop` veto
    /// callback; both are C function pointers and are not exposed yet.
    pub fn tree_table<F: FnMut(&mut Ui, i32, i32)>(
        &mut self,
        id: &str,
        columns: &[GridColumn],
        nodes: &mut [TreeNode],
        state: &mut TreeTableState,
        opts: TreeTableOpts,
        mut f: F,
    ) -> TreeEvents {
        let columns: Vec<sys::cui_grid_column> = columns
            .iter()
            .map(|column| sys::cui_grid_column {
                title: self.arena.cstr(&column.title),
                width: column.width,
                align: column.align.raw(),
                sortable: column.sortable,
                fixed: column.fixed,
                priority: column.priority,
                descending_first: column.descending_first,
            })
            .collect();
        let mut raw: sys::cui_tree_table_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.row_height = opts.row_height;
        raw.root = opts.root;
        raw.guides = opts.guides;
        raw.draggable = opts.draggable;
        raw.cursor = &mut state.cursor;
        let mut sort = sys::cui_table_sort {
            column: state.sort.column,
            descending: state.sort.descending,
        };
        if columns.iter().any(|column| column.sortable) {
            raw.sort = &mut sort;
        }
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_tree_table_begin_ex(
                self.raw,
                id,
                columns.as_ptr(),
                columns.len() as i32,
                nodes.as_mut_ptr().cast(),
                nodes.len() as i32,
                &raw,
            )
        };
        loop {
            let node = unsafe { sys::cui_tree_table_row(self.raw) };
            if node < 0 {
                break;
            }
            let depth = unsafe { sys::cui_tree_table_depth(self.raw) };
            f(self, node, depth);
        }
        let events = unsafe { sys::cui_tree_table_end(self.raw) };
        state.sort = GridSort {
            column: sort.column,
            descending: sort.descending,
        };
        let copy = |ptr: *const i32, count: i32| -> Vec<i32> {
            if ptr.is_null() || count <= 0 {
                Vec::new()
            } else {
                unsafe { std::slice::from_raw_parts(ptr, count as usize) }.to_vec()
            }
        };
        TreeEvents {
            activated: events.activated,
            expanded: events.expanded,
            collapsed: events.collapsed,
            load: copy(events.load, events.load_count),
            selection_changed: events.selection_changed,
            sort_changed: events.sort_changed,
            dropped: copy(events.dropped, events.drop_count),
            drop_target: events.drop_target,
            drop_where: match events.drop_where {
                0 => DropWhere::Before,
                1 => DropWhere::Inside,
                _ => DropWhere::After,
            },
        }
    }

    /// The first cell of the current tree row: indentation, chevron, icon and
    /// name.
    pub fn tree_table_name(&mut self, label: &str, icon: Option<&str>) {
        let label = self.arena.cstr(label);
        let icon = self.opt_str(icon);
        unsafe { sys::cui_tree_table_name(self.raw, label, icon) };
    }

    /// The context menu of a `tree_table`, after it ended. Returns true when
    /// the menu was open; `node` is the node it was opened for.
    pub fn tree_table_menu<F: FnOnce(&mut Ui)>(&mut self, id: &str, node: &mut i32, f: F) -> bool {
        let id = self.arena.cstr(id);
        if !unsafe { sys::cui_tree_table_menu_begin(self.raw, id, node) } {
            return false;
        }
        let _guard = EndGuard(sys::cui_tree_table_menu_end, self.raw);
        f(self);
        true
    }
}

impl Ui<'_> {
    /// A scrollable data grid with resizable columns. The closure runs once per
    /// visible row with its index and whether it was clicked; build the row's
    /// cells with `grid_cell`, `grid_cell_text` or `grid_cell_edit`.
    pub fn data_grid<F: FnMut(&mut Ui, i32, bool)>(
        &mut self,
        id: &str,
        columns: &[GridColumn],
        rows: i32,
        state: &mut GridState,
        opts: GridOpts,
        mut f: F,
    ) {
        assert!(
            !opts.selectable || state.selected.len() >= rows as usize,
            "data_grid with selectable needs one flag per row"
        );
        let columns: Vec<sys::cui_grid_column> = columns
            .iter()
            .map(|column| sys::cui_grid_column {
                title: self.arena.cstr(&column.title),
                width: column.width,
                align: column.align.raw(),
                sortable: column.sortable,
                fixed: column.fixed,
                priority: column.priority,
                descending_first: column.descending_first,
            })
            .collect();
        let mut raw: sys::cui_grid_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.row_height = opts.row_height;
        raw.striped = opts.striped;
        raw.hide_checkboxes = opts.hide_checkboxes;
        let mut sort = sys::cui_table_sort {
            column: state.sort.column,
            descending: state.sort.descending,
        };
        if columns.iter().any(|column| column.sortable) {
            raw.sort = &mut sort;
        }
        if opts.selectable {
            raw.selected = state.selected.as_mut_ptr();
            raw.cursor = &mut state.cursor;
            raw.anchor = &mut state.anchor;
        }
        let mut first = 0;
        let mut last = 0;
        let id = self.arena.cstr(id);
        let shown = unsafe {
            sys::cui_data_grid_begin_ex(
                self.raw,
                id,
                columns.as_ptr(),
                columns.len() as i32,
                rows,
                &mut first,
                &mut last,
                &raw,
            )
        };
        if !shown {
            return;
        }
        let _guard = EndGuard(sys::cui_data_grid_end, self.raw);
        for row in first..last {
            let clicked = unsafe { sys::cui_data_grid_row(self.raw, row) };
            f(self, row, clicked);
        }
        state.sort = GridSort {
            column: sort.column,
            descending: sort.descending,
        };
    }

    /// The next cell of the current row; build any component inside.
    pub fn grid_cell<F: FnOnce(&mut Ui)>(&mut self, f: F) {
        unsafe { sys::cui_data_grid_cell(self.raw) };
        f(self);
    }

    /// The next cell of the current row, filled with text.
    pub fn grid_cell_text(&mut self, text: &str) {
        let text = self.arena.cstr(text);
        unsafe { sys::cui_data_grid_cell_text(self.raw, text) };
    }

    /// The next cell as text you can edit in place; returns true when
    /// committed. Esc restores `buffer`.
    pub fn grid_cell_edit(&mut self, buffer: &mut TextBuffer) -> bool {
        let (ptr, cap) = buffer.raw();
        unsafe { sys::cui_data_grid_cell_edit(self.raw, ptr, cap) }
    }

    /// Editable text inside the current cell, after an avatar for example.
    pub fn grid_edit(&mut self, buffer: &mut TextBuffer) -> bool {
        let (ptr, cap) = buffer.raw();
        unsafe { sys::cui_data_grid_edit(self.raw, ptr, cap) }
    }

    /// A row of filter chips with a search field; returns true when anything
    /// changed. `selected` holds one 32-bit mask per field.
    pub fn filter_bar(
        &mut self,
        id: &str,
        fields: &[FilterField],
        selected: &mut [u32],
        search: &mut TextBuffer,
    ) -> bool {
        assert!(
            selected.len() >= fields.len(),
            "filter_bar needs one mask per field"
        );
        let options: Vec<Vec<*const std::ffi::c_char>> = fields
            .iter()
            .map(|field| {
                field
                    .options
                    .iter()
                    .map(|option| self.arena.cstr(option))
                    .collect()
            })
            .collect();
        let raw: Vec<sys::cui_filter_field> = fields
            .iter()
            .zip(&options)
            .map(|(field, options)| sys::cui_filter_field {
                name: self.arena.cstr(&field.name),
                icon: self.opt_str(field.icon.as_deref()),
                options: options.as_ptr(),
                option_count: options.len() as i32,
            })
            .collect();
        let (search_ptr, search_cap) = search.raw();
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_filter_bar(
                self.raw,
                id,
                raw.as_ptr(),
                raw.len() as i32,
                selected.as_mut_ptr(),
                search_ptr,
                search_cap,
            )
        }
    }
}
