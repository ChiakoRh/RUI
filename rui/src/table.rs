//! Data grid, filter bar and table cells, as CUI's `cui_data_grid_*`.

use std::mem;

use rui_sys as sys;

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
