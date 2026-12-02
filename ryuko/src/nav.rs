use std::mem;

use ryuko_sys as sys;

use crate::feedback::Tone;
use crate::media::Texture;
use crate::overlay::Placement;
use crate::ui::{Size, Ui};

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

    /// One tree row without a table: indentation, chevron, icon and label.
    /// Returns true when `open` was toggled. Pass a null `open` for a leaf row.
    pub fn tree_cell(
        &mut self,
        label: &str,
        depth: i32,
        has_children: bool,
        open: Option<&mut bool>,
        icon: Option<&str>,
    ) -> bool {
        let label = self.arena.cstr(label);
        let icon = self.opt_str(icon);
        let mut value = open.as_deref().copied().unwrap_or(false);
        let ptr = if open.is_some() {
            &mut value
        } else {
            std::ptr::null_mut()
        };
        let toggled =
            unsafe { sys::cui_tree_cell(self.raw, label, depth, has_children, ptr, icon) };
        if let Some(open) = open {
            *open = value;
        }
        toggled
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

    /// Buttons drawn as one connected strip; put buttons inside.
    pub fn button_group<F: FnOnce(&mut Ui)>(&mut self, f: F) {
        unsafe { sys::cui_button_group_begin(self.raw) };
        let _guard = EndGuard(sys::cui_button_group_end, self.raw);
        f(self);
    }

    /// A deck where the top card can be flicked away left or right. Build
    /// `count` cards with `card_stack_item`; card `0` is the top. Returns `-1`
    /// or `1` on the frame the top card leaves, else `0`.
    pub fn card_stack<F: FnOnce(&mut Ui)>(
        &mut self,
        id: &str,
        count: i32,
        opts: CardStackOpts,
        f: F,
    ) -> i32 {
        let mut raw: sys::cui_card_stack_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.visible = opts.visible;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_card_stack_begin(self.raw, id, count, &raw) };
        let mut guard = ValueGuard(Some((self.raw, sys::cui_card_stack_end)));
        f(self);
        guard.0 = None;
        unsafe { sys::cui_card_stack_end(self.raw) }
    }

    /// One card of a `card_stack`; `depth` is its place in the deck.
    pub fn card_stack_item<F: FnOnce(&mut Ui)>(&mut self, depth: i32, f: F) {
        unsafe { sys::cui_card_stack_item_begin(self.raw, depth) };
        let _guard = EndGuard(sys::cui_card_stack_item_end, self.raw);
        f(self);
    }

    /// Slides you swipe, drag, scroll or page through; `index` is the shown
    /// slide. Build every slide with `carousel_slide`.
    pub fn carousel<F: FnOnce(&mut Ui)>(
        &mut self,
        id: &str,
        count: i32,
        index: &mut i32,
        opts: CarouselOpts,
        f: F,
    ) {
        let mut raw: sys::cui_carousel_opts = unsafe { mem::zeroed() };
        raw.height = opts.height;
        raw.auto_advance = opts.auto_advance;
        raw.gap = opts.gap;
        raw.no_arrows = opts.no_arrows;
        raw.no_dots = opts.no_dots;
        raw.loop_ = opts.looping;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_carousel_begin(self.raw, id, count, index, &raw) };
        let _guard = EndGuard(sys::cui_carousel_end, self.raw);
        f(self);
    }

    /// One slide of a `carousel`.
    pub fn carousel_slide<F: FnOnce(&mut Ui)>(&mut self, f: F) {
        unsafe { sys::cui_carousel_slide_begin(self.raw) };
        let _guard = EndGuard(sys::cui_carousel_slide_end, self.raw);
        f(self);
    }

    /// A row whose content slides sideways to reveal actions. Returns the
    /// chosen left action, `100 + i` for a right action, or `-1`.
    pub fn swipe_item<F: FnOnce(&mut Ui)>(
        &mut self,
        id: &str,
        left: &[SwipeAction],
        right: &[SwipeAction],
        f: F,
    ) -> i32 {
        let left_raw = self.swipe_actions(left);
        let right_raw = self.swipe_actions(right);
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_swipe_item_begin(
                self.raw,
                id,
                left_raw.as_ptr(),
                left_raw.len() as i32,
                right_raw.as_ptr(),
                right_raw.len() as i32,
            )
        };
        let mut guard = ValueGuard(Some((self.raw, sys::cui_swipe_item_end)));
        f(self);
        guard.0 = None;
        unsafe { sys::cui_swipe_item_end(self.raw) }
    }

    /// A table of contents for the scroll area `scroll_id`; returns the active
    /// index. Put `toc_anchor` at each heading inside that scroll area.
    pub fn toc(&mut self, scroll_id: &str, items: &[TocItem]) -> i32 {
        let raw: Vec<sys::cui_toc_item> = items
            .iter()
            .map(|item| sys::cui_toc_item {
                title: self.arena.cstr(&item.title),
                anchor: self.arena.cstr(&item.anchor),
                level: item.level,
            })
            .collect();
        let scroll_id = self.arena.cstr(scroll_id);
        unsafe { sys::cui_toc(self.raw, scroll_id, raw.as_ptr(), raw.len() as i32) }
    }

    /// Marks a heading as a `toc` destination.
    pub fn toc_anchor(&mut self, anchor: &str) {
        let anchor = self.arena.cstr(anchor);
        unsafe { sys::cui_toc_anchor(self.raw, anchor) };
    }

    /// An avatar, a name and a line of detail that opens a menu; put menu
    /// items inside. Returns true while the menu is open.
    pub fn user_menu<F: FnOnce(&mut Ui)>(&mut self, name: &str, opts: UserMenuOpts, f: F) -> bool {
        let mut raw: sys::cui_user_menu_opts = unsafe { mem::zeroed() };
        raw.detail = self.opt_str(opts.detail.as_deref());
        raw.status = self.opt_str(opts.status.as_deref());
        raw.avatar = opts.avatar.0;
        raw.compact = opts.compact;
        raw.placement = opts.placement.raw();
        raw.width = opts.width;
        let name = self.arena.cstr(name);
        if !unsafe { sys::cui_user_menu_begin(self.raw, name, &raw) } {
            return false;
        }
        let _guard = EndGuard(sys::cui_user_menu_end, self.raw);
        f(self);
        true
    }

    /// A dockspace: panels that split, tab and close. Build each panel with
    /// `dock_panel` inside.
    ///
    /// CUI only parses a layout line that starts with `dock1 `, whatever the
    /// dockspace id is, so `DockspaceOpts::layout` and `dock_save` use that
    /// prefix.
    pub fn dockspace<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: DockspaceOpts, f: F) {
        let mut raw: sys::cui_dockspace_opts = unsafe { mem::zeroed() };
        raw.layout = self.opt_str(opts.layout.as_deref());
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.min_panel_width = opts.min_panel_width;
        raw.min_panel_height = opts.min_panel_height;
        raw.shortcuts = opts.shortcuts;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_dockspace_begin_ex(self.raw, id, &raw) };
        let _guard = EndGuard(sys::cui_dockspace_end, self.raw);
        f(self);
    }

    /// One panel of a `dockspace`; the body is built only while it is open.
    /// Returns true when the body was built.
    pub fn dock_panel<F: FnOnce(&mut Ui)>(
        &mut self,
        title: &str,
        open: &mut bool,
        opts: DockPanelOpts,
        f: F,
    ) -> bool {
        let mut raw: sys::cui_dock_panel_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.dirty = opts.dirty;
        let title = self.arena.cstr(title);
        if !unsafe { sys::cui_dock_panel_begin_ex(self.raw, title, open, &raw) } {
            return false;
        }
        let _guard = EndGuard(sys::cui_dock_panel_end, self.raw);
        f(self);
        true
    }

    /// The dockspace layout as one line, or `None` when there is no layout.
    pub fn dock_save(&mut self, id: &str) -> Option<String> {
        let id = self.arena.cstr(id);
        let len = unsafe { sys::cui_dock_save(self.raw, id, std::ptr::null_mut(), 0) };
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len + 1];
        unsafe {
            sys::cui_dock_save(
                self.raw,
                id,
                buf.as_mut_ptr().cast::<std::os::raw::c_char>(),
                buf.len(),
            )
        };
        buf.truncate(len);
        Some(String::from_utf8_lossy(&buf).into_owned())
    }

    /// Replaces the dockspace layout; malformed text returns false and changes
    /// nothing.
    pub fn dock_load(&mut self, id: &str, text: &str) -> bool {
        let id = self.arena.cstr(id);
        let text = self.arena.cstr(text);
        unsafe { sys::cui_dock_load(self.raw, id, text) }
    }

    fn swipe_actions(&mut self, actions: &[SwipeAction]) -> Vec<sys::cui_swipe_action> {
        actions
            .iter()
            .map(|action| sys::cui_swipe_action {
                icon: self.arena.cstr(&action.icon),
                label: self.arena.cstr(&action.label),
                tone: action.tone.raw(),
            })
            .collect()
    }
}

/// Ends a `begin`/`end` pair that returns a value, unless it is disarmed.
struct ValueGuard(
    Option<(
        *mut sys::cui_ctx,
        unsafe extern "C" fn(*mut sys::cui_ctx) -> i32,
    )>,
);

impl Drop for ValueGuard {
    fn drop(&mut self) {
        if let Some((ctx, end)) = self.0 {
            unsafe { end(ctx) };
        }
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

/// Options for `card_stack`. Mirrors `cui_card_stack_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CardStackOpts {
    width: Size,
    height: f32,
    visible: i32,
}

impl CardStackOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// CUI defaults to fill.
    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Cards of the deck that show at once; CUI defaults to 3.
    pub fn visible(mut self, visible: i32) -> Self {
        self.visible = visible;
        self
    }
}

/// Options for `carousel`. Mirrors `cui_carousel_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CarouselOpts {
    height: f32,
    auto_advance: f32,
    gap: f32,
    no_arrows: bool,
    no_dots: bool,
    looping: bool,
}

impl CarouselOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Seconds on a slide before it moves on, paused while hovered; `0` turns
    /// it off.
    pub fn auto_advance(mut self, auto_advance: f32) -> Self {
        self.auto_advance = auto_advance;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Hides the arrows that show on hover.
    pub fn no_arrows(mut self, no_arrows: bool) -> Self {
        self.no_arrows = no_arrows;
        self
    }

    /// Hides the row of page dots.
    pub fn no_dots(mut self, no_dots: bool) -> Self {
        self.no_dots = no_dots;
        self
    }

    /// Past the last slide comes the first again, and back from the first the
    /// last.
    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }
}

/// One action behind a `swipe_item`. Mirrors `cui_swipe_action`.
#[derive(Clone, Debug)]
pub struct SwipeAction {
    icon: String,
    label: String,
    tone: Tone,
}

impl SwipeAction {
    pub fn new(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            label: label.into(),
            tone: Tone::Neutral,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// One entry of a `toc`. Mirrors `cui_toc_item`.
#[derive(Clone, Debug, Default)]
pub struct TocItem {
    title: String,
    anchor: String,
    level: i32,
}

impl TocItem {
    pub fn new(title: impl Into<String>, anchor: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            anchor: anchor.into(),
            level: 0,
        }
    }

    /// Indentation: `0` for a top level section, up to `4`.
    pub fn level(mut self, level: i32) -> Self {
        self.level = level;
        self
    }
}

/// Options for `user_menu`. Mirrors `cui_user_menu_opts`.
#[derive(Clone, Debug, Default)]
pub struct UserMenuOpts {
    detail: Option<String>,
    status: Option<String>,
    avatar: Texture,
    compact: bool,
    placement: Placement,
    width: f32,
}

impl UserMenuOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// A second line under the name, such as an email address.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Status dot on the avatar: `"online"`, `"busy"`, `"away"` or anything
    /// else for gray.
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// A picture instead of the name's initials.
    pub fn avatar(mut self, avatar: Texture) -> Self {
        self.avatar = avatar;
        self
    }

    /// Only the avatar as the button; the menu then opens below it.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

/// Options for `dockspace`. Mirrors `cui_dockspace_opts`.
#[derive(Clone, Debug, Default)]
pub struct DockspaceOpts {
    layout: Option<String>,
    width: Size,
    height: Size,
    min_panel_width: f32,
    min_panel_height: f32,
    shortcuts: bool,
}

impl DockspaceOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The first run layout, in the `dock_save` format.
    pub fn layout(mut self, layout: impl Into<String>) -> Self {
        self.layout = Some(layout.into());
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

    /// Splits stop here; CUI defaults to 120.
    pub fn min_panel_width(mut self, min_panel_width: f32) -> Self {
        self.min_panel_width = min_panel_width;
        self
    }

    /// CUI defaults to 96.
    pub fn min_panel_height(mut self, min_panel_height: f32) -> Self {
        self.min_panel_height = min_panel_height;
        self
    }

    /// `Ctrl+Tab`, `Ctrl+Shift+Tab` and `Ctrl+W` act on the focused leaf.
    pub fn shortcuts(mut self, shortcuts: bool) -> Self {
        self.shortcuts = shortcuts;
        self
    }
}

/// Options for `dock_panel`. Mirrors `cui_dock_panel_opts`.
#[derive(Clone, Debug, Default)]
pub struct DockPanelOpts {
    icon: Option<String>,
    dirty: bool,
}

impl DockPanelOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Unsaved changes: the tab shows a dot in place of its x.
    pub fn dirty(mut self, dirty: bool) -> Self {
        self.dirty = dirty;
        self
    }
}
