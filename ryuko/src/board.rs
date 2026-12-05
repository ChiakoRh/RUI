//! Board: free-standing items on a panning, zooming canvas, joined by links.
//!
//! A board is the free-form sibling of the node editor: you own each item's
//! rectangle and every link, and the board only moves, resizes and reports.

use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::feedback::Tone;
use crate::forms::TextBuffer;
use crate::nav::EndGuard;
use crate::nodes::NodeView;
use crate::ui::{Rect, Size, Ui};

/// Options for `board`. Mirrors `cui_board_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoardOpts {
    width: Option<Size>,
    height: Option<Size>,
    min_zoom: f32,
    max_zoom: f32,
    snap: f32,
    no_grid: bool,
    minimap: bool,
    drag_selects: bool,
    read_only: bool,
    no_connect: bool,
}

impl BoardOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Default: fill the width.
    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// Default: 480 points tall.
    pub fn height(mut self, height: Size) -> Self {
        self.height = Some(height);
        self
    }

    /// Default `0.1 .. 4`.
    pub fn zoom_range(mut self, min_zoom: f32, max_zoom: f32) -> Self {
        self.min_zoom = min_zoom;
        self.max_zoom = max_zoom;
        self
    }

    /// Moved and resized items land on this grid step when dropped; `0` is off.
    pub fn snap(mut self, snap: f32) -> Self {
        self.snap = snap;
        self
    }

    pub fn no_grid(mut self, no_grid: bool) -> Self {
        self.no_grid = no_grid;
        self
    }

    /// An overview in the bottom right corner.
    pub fn minimap(mut self, minimap: bool) -> Self {
        self.minimap = minimap;
        self
    }

    /// Dragging the empty canvas draws a marquee; Shift and drag pans.
    pub fn drag_selects(mut self, drag_selects: bool) -> Self {
        self.drag_selects = drag_selects;
        self
    }

    /// Pan, zoom and select only.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// No handles on the items, so no lines are made from the board.
    pub fn no_connect(mut self, no_connect: bool) -> Self {
        self.no_connect = no_connect;
        self
    }
}

/// Options for a board item. Mirrors `cui_board_item_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoardItemOpts {
    fill: Option<Color>,
    tone: Tone,
    border: Option<Color>,
    border_width: f32,
    radius: f32,
    pad: f32,
    min_width: f32,
    min_height: f32,
    fixed_size: bool,
    locked: bool,
}

impl BoardItemOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Background; unset uses `tone`.
    pub fn fill(mut self, fill: Color) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Background as a light tint of a theme tone when `fill` is unset.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn border(mut self, border: Color) -> Self {
        self.border = Some(border);
        self
    }

    /// Default 1; negative for none.
    pub fn border_width(mut self, border_width: f32) -> Self {
        self.border_width = border_width;
        self
    }

    /// Default the theme's control radius; negative is a pill.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// Space around the content, default 12.
    pub fn pad(mut self, pad: f32) -> Self {
        self.pad = pad;
        self
    }

    /// Resizing stops here; default 64 x 32.
    pub fn min_size(mut self, width: f32, height: f32) -> Self {
        self.min_width = width;
        self.min_height = height;
        self
    }

    pub fn fixed_size(mut self, fixed_size: bool) -> Self {
        self.fixed_size = fixed_size;
        self
    }

    /// Cannot be moved, resized or deleted; it can still be selected.
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }
}

/// How a link reaches its items. Mirrors `cui_board_path`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoardPath {
    #[default]
    Curve,
    Straight,
    Elbow,
}

impl BoardPath {
    fn raw(self) -> sys::cui_board_path {
        match self {
            BoardPath::Curve => sys::cui_board_path_CUI_BOARD_CURVE,
            BoardPath::Straight => sys::cui_board_path_CUI_BOARD_STRAIGHT,
            BoardPath::Elbow => sys::cui_board_path_CUI_BOARD_ELBOW,
        }
    }
}

/// The stroke of a link. Mirrors `cui_board_dash`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoardDash {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

impl BoardDash {
    fn raw(self) -> sys::cui_board_dash {
        match self {
            BoardDash::Solid => sys::cui_board_dash_CUI_BOARD_SOLID,
            BoardDash::Dashed => sys::cui_board_dash_CUI_BOARD_DASHED,
            BoardDash::Dotted => sys::cui_board_dash_CUI_BOARD_DOTTED,
        }
    }
}

/// What sits at one end of a link. Mirrors `cui_board_cap`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoardCap {
    #[default]
    None,
    Arrow,
    Dot,
}

impl BoardCap {
    fn raw(self) -> sys::cui_board_cap {
        match self {
            BoardCap::None => sys::cui_board_cap_CUI_BOARD_CAP_NONE,
            BoardCap::Arrow => sys::cui_board_cap_CUI_BOARD_CAP_ARROW,
            BoardCap::Dot => sys::cui_board_cap_CUI_BOARD_CAP_DOT,
        }
    }
}

/// Options for a board link. Mirrors `cui_board_link_opts`.
#[derive(Clone, Debug, Default)]
pub struct BoardLinkOpts {
    path: BoardPath,
    dash: BoardDash,
    start_cap: BoardCap,
    end_cap: BoardCap,
    label: Option<String>,
    width: f32,
    color: Option<Color>,
    tone: Tone,
}

impl BoardLinkOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn path(mut self, path: BoardPath) -> Self {
        self.path = path;
        self
    }

    pub fn dash(mut self, dash: BoardDash) -> Self {
        self.dash = dash;
        self
    }

    pub fn caps(mut self, start: BoardCap, end: BoardCap) -> Self {
        self.start_cap = start;
        self.end_cap = end;
        self
    }

    /// Text in a pill halfway along the line.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Points at 100%; default 1.5.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// What the user did on a board. Reported once, in the frame after the action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoardEvent {
    /// An item was deleted; its links go with it.
    ItemDeleted {
        item: i32,
    },
    LinkRemoved {
        link: i32,
    },
    /// An editable link label was changed and kept.
    LabelChanged {
        link: i32,
    },
    /// A line was pulled from one item and dropped on another.
    LinkCreated {
        from: i32,
        to: i32,
    },
    /// A line was pulled from an item and dropped on empty canvas at `(x, y)`.
    LinkDropped {
        from: i32,
        x: f32,
        y: f32,
    },
    /// An item was double-clicked or pressed with Enter; `None` is empty canvas.
    Activated {
        item: Option<i32>,
        x: f32,
        y: f32,
    },
}

/// What a board's context menu was opened on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoardTarget {
    pub item: Option<i32>,
    pub link: Option<i32>,
    /// The canvas point, in board points.
    pub x: f32,
    pub y: f32,
}

/// A board being built inside `Ui::board`.
pub struct Board<'a, 'b> {
    ui: &'a mut Ui<'b>,
}

impl<'b> Board<'_, 'b> {
    /// An item at `rect` in canvas points, moved and resized in place.
    /// Returns true when it is in view and its content was built.
    pub fn item<F: FnOnce(&mut Ui)>(
        &mut self,
        id: i32,
        rect: &mut Rect,
        opts: BoardItemOpts,
        f: F,
    ) -> bool {
        let mut raw: sys::cui_board_item_opts = unsafe { mem::zeroed() };
        raw.fill = opts.fill.map_or(raw.fill, |color| color.0);
        raw.tone = opts.tone.raw();
        raw.border = opts.border.map_or(raw.border, |color| color.0);
        raw.border_width = opts.border_width;
        raw.radius = opts.radius;
        raw.pad = opts.pad;
        raw.min_width = opts.min_width;
        raw.min_height = opts.min_height;
        raw.fixed_size = opts.fixed_size;
        raw.locked = opts.locked;
        let mut r = sys::cui_rect {
            x: rect.x,
            y: rect.y,
            w: rect.w,
            h: rect.h,
        };
        // CUI writes the moved or resized rectangle back through this pointer.
        let shown = unsafe { sys::cui_board_item_begin_ex(self.ui.raw, id, &mut r, &raw) };
        *rect = Rect::from(r);
        if !shown {
            return false;
        }
        let guard = EndGuard(sys::cui_board_item_end, self.ui.raw);
        f(self.ui);
        drop(guard);
        true
    }

    /// A line between two items, drawn under them. Returns true while it is
    /// selected. `label_edit` makes the label editable in place.
    pub fn link(
        &mut self,
        id: i32,
        from: i32,
        to: i32,
        opts: BoardLinkOpts,
        label_edit: Option<&mut TextBuffer>,
    ) -> bool {
        let mut raw: sys::cui_board_link_opts = unsafe { mem::zeroed() };
        raw.path = opts.path.raw();
        raw.dash = opts.dash.raw();
        raw.start_cap = opts.start_cap.raw();
        raw.end_cap = opts.end_cap.raw();
        if let Some(label) = opts.label.as_deref() {
            raw.label = self.ui.arena.cstr(label);
        }
        if let Some(buffer) = label_edit {
            let (text, cap) = buffer.raw();
            raw.label_edit = text;
            raw.label_cap = cap;
        }
        raw.width = opts.width;
        raw.color = opts.color.map_or(raw.color, |color| color.0);
        raw.tone = opts.tone.raw();
        unsafe { sys::cui_board_link_ex(self.ui.raw, id, from, to, &raw) }
    }

    /// True while `item` is one of the selected items.
    pub fn selected(&self, item: i32) -> bool {
        unsafe { sys::cui_board_selected(self.ui.raw, item) }
    }

    /// The UI under the board, for building item content or links.
    pub fn ui(&mut self) -> &mut Ui<'b> {
        self.ui
    }
}

impl Ui<'_> {
    /// A board that pans and zooms. `view` keeps its origin and zoom between
    /// frames, and each item's rectangle is updated in place. The events of
    /// this frame are handed to `f` before any item is built, so removing a
    /// deleted item keeps it out of the frame.
    pub fn board<F: FnOnce(&mut Board, &[BoardEvent])>(
        &mut self,
        id: &str,
        view: &mut NodeView,
        opts: BoardOpts,
        f: F,
    ) -> bool {
        let mut raw: sys::cui_board_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.unwrap_or_default().raw();
        raw.height = opts.height.unwrap_or_default().raw();
        raw.min_zoom = opts.min_zoom;
        raw.max_zoom = opts.max_zoom;
        raw.snap = opts.snap;
        raw.no_grid = opts.no_grid;
        raw.minimap = opts.minimap;
        raw.drag_selects = opts.drag_selects;
        raw.read_only = opts.read_only;
        raw.no_connect = opts.no_connect;
        let mut raw_view = sys::cui_node_view {
            x: view.x,
            y: view.y,
            zoom: view.zoom,
        };
        let id = self.arena.cstr(id);
        // Boards do not nest: a second begin in the same frame returns false.
        if !unsafe { sys::cui_board_begin_ex(self.raw, id, &mut raw_view, &raw) } {
            return false;
        }
        view.x = raw_view.x;
        view.y = raw_view.y;
        view.zoom = raw_view.zoom;

        let events = self.board_events();
        // The guard is created before the closure runs, so a panic still ends
        // the board and leaves CUI balanced.
        let guard = EndGuard(sys::cui_board_end, self.raw);
        {
            let mut board = Board { ui: self };
            f(&mut board, &events);
        }
        drop(guard);
        true
    }

    /// The board's context menu, after `board`. Returns false while no menu is
    /// open; when it is, `f` fills it and the menu ends on drop.
    pub fn board_menu<F: FnOnce(&mut Ui, BoardTarget)>(&mut self, id: &str, f: F) -> bool {
        let mut target: sys::cui_board_target = unsafe { mem::zeroed() };
        let id = self.arena.cstr(id);
        if !unsafe { sys::cui_board_menu_begin(self.raw, id, &mut target) } {
            return false;
        }
        let guard = EndGuard(sys::cui_board_menu_end, self.raw);
        f(
            self,
            BoardTarget {
                item: (target.item >= 0).then_some(target.item),
                link: (target.link >= 0).then_some(target.link),
                x: target.x,
                y: target.y,
            },
        );
        drop(guard);
        true
    }

    fn board_events(&mut self) -> Vec<BoardEvent> {
        let mut events = Vec::new();
        let mut id = 0i32;
        let mut other = 0i32;
        while unsafe { sys::cui_board_item_deleted(self.raw, &mut id) } {
            events.push(BoardEvent::ItemDeleted { item: id });
        }
        while unsafe { sys::cui_board_link_removed(self.raw, &mut id) } {
            events.push(BoardEvent::LinkRemoved { link: id });
        }
        while unsafe { sys::cui_board_label_changed(self.raw, &mut id) } {
            events.push(BoardEvent::LabelChanged { link: id });
        }
        while unsafe { sys::cui_board_link_created(self.raw, &mut id, &mut other) } {
            events.push(BoardEvent::LinkCreated {
                from: id,
                to: other,
            });
        }
        let (mut x, mut y) = (0.0f32, 0.0f32);
        while unsafe { sys::cui_board_link_dropped(self.raw, &mut id, &mut x, &mut y) } {
            events.push(BoardEvent::LinkDropped { from: id, x, y });
        }
        while unsafe { sys::cui_board_activated(self.raw, &mut id, &mut x, &mut y) } {
            events.push(BoardEvent::Activated {
                item: (id >= 0).then_some(id),
                x,
                y,
            });
        }
        events
    }
}
