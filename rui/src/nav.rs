use std::mem;

use rui_sys as sys;

use crate::ui::Ui;

/// Options for `nav_item`. Mirrors `cui_nav_opts`.
#[derive(Clone, Debug, Default)]
pub struct NavOpts {
    icon: Option<String>,
    badge: Option<String>,
    selected: bool,
    group: Option<String>,
}

impl NavOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Small text at the right edge, such as a count.
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// The current page: medium weight text, and the group's highlight glides to it.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Items with the same group share one gliding highlight.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }
}

/// Options for `tree_node`. Mirrors `cui_tree_opts`.
#[derive(Clone, Debug, Default)]
pub struct TreeOpts {
    icon: Option<String>,
    leaf: bool,
    selected: bool,
}

impl TreeOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A node without children: no chevron, and `open` is left alone.
    pub fn leaf(mut self, leaf: bool) -> Self {
        self.leaf = leaf;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl<'a> Ui<'a> {
    /// A sidebar navigation item; returns true when clicked.
    pub fn nav_item(&mut self, label: &str, opts: NavOpts) -> bool {
        let mut raw: sys::cui_nav_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.badge = self.opt_str(opts.badge.as_deref());
        raw.selected = opts.selected;
        raw.group = self.opt_str(opts.group.as_deref());
        let label = self.arena.cstr(label);
        unsafe { sys::cui_nav_item_ex(self.raw, label, &raw) }
    }

    pub fn nav_section(&mut self, title: &str) {
        let title = self.arena.cstr(title);
        unsafe { sys::cui_nav_section(self.raw, title) };
    }

    /// Ancestor links; returns the clicked index.
    pub fn breadcrumb(&mut self, items: &[&str]) -> Option<usize> {
        let pointers = self.cstr_array(items);
        let clicked =
            unsafe { sys::cui_breadcrumb(self.raw, pointers.as_ptr(), pointers.len() as i32) };
        (clicked >= 0).then_some(clicked as usize)
    }

    /// Page buttons, `page` is zero based; returns true when it changed.
    pub fn pagination(&mut self, id: &str, page: &mut i32, page_count: i32) -> bool {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_pagination(self.raw, id, page, page_count) }
    }

    /// Process steps, with `current` highlighted.
    pub fn stepper(&mut self, steps: &[&str], current: i32) {
        let pointers = self.cstr_array(steps);
        unsafe { sys::cui_stepper(self.raw, pointers.as_ptr(), pointers.len() as i32, current) };
    }

    /// A disclosure section, shown while `open` is true.
    pub fn accordion<F: FnOnce(&mut Ui)>(&mut self, title: &str, open: &mut bool, f: F) {
        let title = self.arena.cstr(title);
        if !unsafe { sys::cui_accordion_begin(self.raw, title, open) } {
            return;
        }
        let _guard = EndGuard(sys::cui_accordion_end, self.raw);
        f(self);
    }

    /// A folding section header for a property panel; the rows that follow it
    /// belong to the group. Returns true while the group is open or animating.
    pub fn inspector_group(&mut self, title: &str, open: &mut bool) -> bool {
        let title = self.arena.cstr(title);
        unsafe { sys::cui_inspector_group(self.raw, title, open) }
    }

    /// A tree node whose children are built while `open` is true.
    pub fn tree_node<F: FnOnce(&mut Ui)>(
        &mut self,
        label: &str,
        open: &mut bool,
        opts: TreeOpts,
        f: F,
    ) {
        let mut raw: sys::cui_tree_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.leaf = opts.leaf;
        raw.selected = opts.selected;
        let label = self.arena.cstr(label);
        if !unsafe { sys::cui_tree_begin(self.raw, label, open, &raw) } {
            return;
        }
        let _guard = EndGuard(sys::cui_tree_end, self.raw);
        f(self);
    }

    /// Whether the node created by the last `tree_node` was clicked.
    pub fn tree_clicked(&self) -> bool {
        unsafe { sys::cui_tree_clicked(self.raw) }
    }

    /// A list the pointer can drag into a new order. Draw `order[position]` inside;
    /// returns true on the frame the order changes.
    pub fn reorder<F: FnMut(&mut Ui, i32)>(
        &mut self,
        id: &str,
        order: &mut [i32],
        mut f: F,
    ) -> bool {
        let id = self.arena.cstr(id);
        let count = order.len() as i32;
        unsafe { sys::cui_reorder_begin(self.raw, id, order.as_mut_ptr(), count) };
        let mut outer = OpenGuard(self.raw, true);
        for position in 0..count {
            unsafe { sys::cui_reorder_item_begin(self.raw, position) };
            let _item = EndGuard(sys::cui_reorder_item_end, self.raw);
            f(self, position);
        }
        outer.1 = false;
        unsafe { sys::cui_reorder_end(self.raw) }
    }
}

/// Ends a `begin`/`end` pair that returns a value, unless the flag is cleared first.
struct OpenGuard(*mut sys::cui_ctx, bool);

impl Drop for OpenGuard {
    fn drop(&mut self) {
        if self.1 {
            unsafe { sys::cui_reorder_end(self.0) };
        }
    }
}

/// Ends a container on drop, so a panic cannot leave CUI unbalanced.
pub(crate) struct EndGuard(
    pub(crate) unsafe extern "C" fn(*mut sys::cui_ctx),
    pub(crate) *mut sys::cui_ctx,
);

impl Drop for EndGuard {
    fn drop(&mut self) {
        unsafe { (self.0)(self.1) };
    }
}
