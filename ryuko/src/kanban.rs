//! Kanban board: columns of cards you drag between and within.

use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::nav::EndGuard;
use crate::ui::Ui;

/// Options for `kanban_column`. Mirrors `cui_kanban_column_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct KanbanColumnOpts {
    dot: Option<Color>,
    limit: i32,
    width: f32,
}

impl KanbanColumnOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// A small dot of this color before the title.
    pub fn dot(mut self, dot: Color) -> Self {
        self.dot = Some(dot);
        self
    }

    /// Work in progress limit: the count reads "3 / 5" and turns red above it.
    pub fn limit(mut self, limit: i32) -> Self {
        self.limit = limit;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

/// Where a dropped card went. The card itself is not moved; update your data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KanbanMove {
    /// The `card_id` of the card that was dropped.
    pub card: i32,
    /// Index of the column it came from, in the order the columns were begun.
    pub from_column: i32,
    /// Index of the column it was dropped in.
    pub to_column: i32,
    /// Its position in that column, counted with the dragged card left out.
    pub to_index: i32,
}

/// Ends the board on drop so a panic cannot leave CUI unbalanced.
struct BoardGuard {
    raw: *mut sys::cui_ctx,
    out: *mut sys::cui_kanban_move,
    ended: bool,
}

impl BoardGuard {
    fn end(mut self) -> bool {
        self.ended = true;
        unsafe { sys::cui_kanban_end(self.raw, self.out) }
    }
}

impl Drop for BoardGuard {
    fn drop(&mut self) {
        if !self.ended {
            // The caller never asked for a move; still close the board.
            unsafe { sys::cui_kanban_end(self.raw, self.out) };
        }
    }
}

impl Ui<'_> {
    /// A board of columns. Returns where a card was dropped, if one was.
    pub fn kanban<F: FnOnce(&mut Ui)>(&mut self, id: &str, f: F) -> Option<KanbanMove> {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_kanban_begin(self.raw, id) };
        let mut moved: sys::cui_kanban_move = unsafe { mem::zeroed() };
        let guard = BoardGuard {
            raw: self.raw,
            out: &mut moved as *mut sys::cui_kanban_move,
            ended: false,
        };
        f(self);
        if !guard.end() {
            return None;
        }
        Some(KanbanMove {
            card: moved.card,
            from_column: moved.from_column,
            to_column: moved.to_column,
            to_index: moved.to_index,
        })
    }

    /// One column of the board. Returns true when its "+" was clicked.
    pub fn kanban_column<F: FnOnce(&mut Ui)>(
        &mut self,
        title: &str,
        card_count: i32,
        opts: KanbanColumnOpts,
        f: F,
    ) -> bool {
        let mut raw: sys::cui_kanban_column_opts = unsafe { mem::zeroed() };
        if let Some(dot) = opts.dot {
            raw.dot = dot.0;
        }
        raw.limit = opts.limit;
        raw.width = opts.width;
        let title = self.arena.cstr(title);
        let added = unsafe { sys::cui_kanban_column_begin_ex(self.raw, title, card_count, &raw) };
        let _guard = EndGuard(sys::cui_kanban_column_end, self.raw);
        f(self);
        added
    }

    /// One card. Returns true when it was clicked.
    pub fn kanban_card<F: FnOnce(&mut Ui)>(&mut self, card_id: i32, f: F) -> bool {
        let clicked = unsafe { sys::cui_kanban_card_begin(self.raw, card_id) };
        let _guard = EndGuard(sys::cui_kanban_card_end, self.raw);
        f(self);
        clicked
    }
}
