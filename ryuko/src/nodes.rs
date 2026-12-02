//! The node editor: draggable nodes with pins, joined by links.

use std::mem;

use ryuko_sys as sys;

use crate::nav::EndGuard;
use crate::ui::{Size, Ui};

/// Where the canvas sits and how far it is zoomed. Kept by the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeView {
    /// The canvas origin, in points from the editor's left edge.
    pub x: f32,
    pub y: f32,
    /// The scale; `0` means 1.
    pub zoom: f32,
}

/// Options for `node_editor`. Mirrors `cui_node_editor_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct NodeEditorOpts {
    width: Size,
    height: Size,
    min_zoom: f32,
    max_zoom: f32,
    no_grid: bool,
    minimap: bool,
}

impl NodeEditorOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Default: fill the width, 440 points tall.
    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    /// Default `0.25 .. 2`.
    pub fn zoom_range(mut self, min_zoom: f32, max_zoom: f32) -> Self {
        self.min_zoom = min_zoom;
        self.max_zoom = max_zoom;
        self
    }

    pub fn no_grid(mut self, no_grid: bool) -> Self {
        self.no_grid = no_grid;
        self
    }

    /// An overview of the graph in the bottom right corner.
    pub fn minimap(mut self, minimap: bool) -> Self {
        self.minimap = minimap;
        self
    }
}

/// Options for `node`. Mirrors `cui_node_opts`.
#[derive(Clone, Debug, Default)]
pub struct NodeOpts {
    width: f32,
    icon: Option<String>,
}

impl NodeOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Default 184 points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// Options for `node_input` and `node_output`. Mirrors `cui_pin_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PinOpts {
    kind: i32,
}

impl PinOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// `0` links to any pin; another number links only to pins of that type
    /// and picks their color.
    pub fn kind(mut self, kind: i32) -> Self {
        self.kind = kind;
        self
    }
}

/// What the user did in a `node_editor` this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeEvent {
    /// A link was dragged from an output pin to an input pin.
    LinkCreated {
        from_pin: i32,
        to_pin: i32,
    },
    LinkRemoved {
        link_id: i32,
    },
    NodeDeleted {
        node_id: i32,
    },
}

impl Ui<'_> {
    /// A node editor on a canvas that pans and zooms. Build nodes with `node`
    /// inside, then draw the links with `node_link`; returns this frame's
    /// events.
    pub fn node_editor<F: FnOnce(&mut Ui)>(
        &mut self,
        id: &str,
        view: &mut NodeView,
        opts: NodeEditorOpts,
        f: F,
    ) -> Vec<NodeEvent> {
        let mut raw: sys::cui_node_editor_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.min_zoom = opts.min_zoom;
        raw.max_zoom = opts.max_zoom;
        raw.no_grid = opts.no_grid;
        raw.minimap = opts.minimap;
        let mut raw_view = sys::cui_node_view {
            x: view.x,
            y: view.y,
            zoom: view.zoom,
        };
        let id = self.arena.cstr(id);
        if !unsafe { sys::cui_node_editor_begin_ex(self.raw, id, &mut raw_view, &raw) } {
            return Vec::new();
        }
        view.x = raw_view.x;
        view.y = raw_view.y;
        view.zoom = raw_view.zoom;

        f(self);
        let events = self.node_events();
        drop(EndGuard(sys::cui_node_editor_end, self.raw));
        events
    }

    /// One node at canvas position `(x, y)`, moved in place while dragged.
    /// Returns true while it is selected.
    pub fn node<F: FnOnce(&mut Ui)>(
        &mut self,
        node_id: i32,
        x: &mut f32,
        y: &mut f32,
        title: &str,
        opts: NodeOpts,
        f: F,
    ) -> bool {
        let mut raw: sys::cui_node_opts = unsafe { mem::zeroed() };
        raw.width = opts.width;
        raw.icon = self.opt_str(opts.icon.as_deref());
        let title = self.arena.cstr(title);
        let selected = unsafe { sys::cui_node_begin_ex(self.raw, node_id, x, y, title, &raw) };
        let guard = EndGuard(sys::cui_node_end, self.raw);
        f(self);
        drop(guard);
        selected
    }

    /// A row with a pin on the left. Returns true when the pin has a link.
    pub fn node_input(&mut self, pin_id: i32, label: &str, opts: PinOpts) -> bool {
        self.pin(pin_id, label, opts, true)
    }

    /// A row with a pin on the right. Returns true when the pin has a link.
    pub fn node_output(&mut self, pin_id: i32, label: &str, opts: PinOpts) -> bool {
        self.pin(pin_id, label, opts, false)
    }

    fn pin(&mut self, pin_id: i32, label: &str, opts: PinOpts, input: bool) -> bool {
        let mut raw: sys::cui_pin_opts = unsafe { mem::zeroed() };
        raw.type_ = opts.kind;
        let label = self.arena.cstr(label);
        unsafe {
            if input {
                sys::cui_node_input_ex(self.raw, pin_id, label, &raw)
            } else {
                sys::cui_node_output_ex(self.raw, pin_id, label, &raw)
            }
        }
    }

    /// A row for ordinary components, laid out at 100% and scaled with the
    /// view.
    pub fn node_content<F: FnOnce(&mut Ui)>(&mut self, f: F) {
        unsafe { sys::cui_node_content_begin(self.raw) };
        let guard = EndGuard(sys::cui_node_content_end, self.raw);
        f(self);
        drop(guard);
    }

    /// A link from an output pin to an input pin. Returns true while it is
    /// selected. Call it after the nodes.
    pub fn node_link(&mut self, link_id: i32, from_pin: i32, to_pin: i32) -> bool {
        unsafe { sys::cui_node_link(self.raw, link_id, from_pin, to_pin) }
    }

    /// The events of the editor that is open right now, one per call.
    fn node_events(&mut self) -> Vec<NodeEvent> {
        let mut events = Vec::new();
        let mut from = 0i32;
        let mut to = 0i32;
        while unsafe { sys::cui_node_link_created(self.raw, &mut from, &mut to) } {
            events.push(NodeEvent::LinkCreated {
                from_pin: from,
                to_pin: to,
            });
        }
        let mut id = 0i32;
        while unsafe { sys::cui_node_link_removed(self.raw, &mut id) } {
            events.push(NodeEvent::LinkRemoved { link_id: id });
        }
        while unsafe { sys::cui_node_deleted(self.raw, &mut id) } {
            events.push(NodeEvent::NodeDeleted { node_id: id });
        }
        events
    }
}
