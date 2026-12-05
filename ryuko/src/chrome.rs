use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::feedback::Tone;
use crate::nav::EndGuard;
use crate::ui::{Size, Ui};

/// Options for `menu_bar`. Mirrors `cui_menu_bar_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuBarOpts {
    no_border: bool,
}

impl MenuBarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn no_border(mut self, no_border: bool) -> Self {
        self.no_border = no_border;
        self
    }
}

/// Options for `menu_bar_menu`. Mirrors `cui_menu_bar_menu_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuBarMenuOpts {
    mnemonic: char,
    width: f32,
    disabled: bool,
}

impl MenuBarMenuOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The letter that opens the menu with Alt; `'\0'` uses the first letter.
    pub fn mnemonic(mut self, mnemonic: char) -> Self {
        self.mnemonic = mnemonic;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The toolbar look. Mirrors `cui_toolbar_style`.
#[derive(Clone, Copy, Debug, Default)]
pub enum ToolbarStyle {
    #[default]
    Plain,
    Grouped,
    Floating,
}

impl ToolbarStyle {
    fn raw(self) -> sys::cui_toolbar_style {
        match self {
            ToolbarStyle::Plain => sys::cui_toolbar_style_CUI_TOOLBAR_PLAIN,
            ToolbarStyle::Grouped => sys::cui_toolbar_style_CUI_TOOLBAR_GROUPED,
            ToolbarStyle::Floating => sys::cui_toolbar_style_CUI_TOOLBAR_FLOATING,
        }
    }
}

/// Options for `toolbar`. Mirrors `cui_toolbar_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolbarOpts {
    no_border: bool,
    style: ToolbarStyle,
}

impl ToolbarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn no_border(mut self, no_border: bool) -> Self {
        self.no_border = no_border;
        self
    }

    pub fn style(mut self, style: ToolbarStyle) -> Self {
        self.style = style;
        self
    }
}

/// Options for a toolbar button. Mirrors `cui_tool_opts`.
#[derive(Clone, Debug, Default)]
pub struct ToolOpts {
    label: Option<String>,
    tooltip: Option<String>,
    shortcut: Option<String>,
    disabled: bool,
    tone: Tone,
    flyout: bool,
}

impl ToolOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Text on the button; the icon may be empty.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The name of an icon-only button.
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The icon and label color.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The corner mark that says the button opens more options.
    pub fn flyout(mut self, flyout: bool) -> Self {
        self.flyout = flyout;
        self
    }
}

/// Options for `status_bar`. Mirrors `cui_status_bar_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct StatusBarOpts {
    no_border: bool,
}

impl StatusBarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn no_border(mut self, no_border: bool) -> Self {
        self.no_border = no_border;
        self
    }
}

/// Options for a status bar item. Mirrors `cui_status_item_opts`.
#[derive(Clone, Debug, Default)]
pub struct StatusItemOpts {
    icon: Option<String>,
    tone: Tone,
    tooltip: Option<String>,
    disabled: bool,
}

impl StatusItemOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Options for `status_progress`. Mirrors `cui_status_progress_opts`.
#[derive(Clone, Debug, Default)]
pub struct StatusProgressOpts {
    label: Option<String>,
    indeterminate: bool,
    width: f32,
}

impl StatusProgressOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

/// Options for `dock`. Mirrors `cui_dock_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DockOpts {
    size: f32,
    magnify: f32,
}

impl DockOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How much the icon under the pointer grows; `0.0` is 1.55.
    pub fn magnify(mut self, magnify: f32) -> Self {
        self.magnify = magnify;
        self
    }
}

/// Options for `dock_item`. Mirrors `cui_dock_item_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DockItemOpts {
    color: Option<Color>,
    running: bool,
    badge: i32,
}

impl DockItemOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// A small dot under the icon.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// A count badge; `0` hides it.
    pub fn badge(mut self, badge: i32) -> Self {
        self.badge = badge;
        self
    }
}

/// One editor-style document tab.
#[derive(Clone, Debug)]
pub struct DocTab {
    title: String,
    icon: Option<String>,
    tooltip: Option<String>,
    dirty: bool,
}

impl DocTab {
    /// The title is the tab's identity; add `"##key"` to tell two tabs with one name apart.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            tooltip: None,
            dirty: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Unsaved changes: a dot in place of the close button.
    pub fn dirty(mut self, dirty: bool) -> Self {
        self.dirty = dirty;
        self
    }
}

/// Options for `doc_tabs`. Mirrors `cui_doc_tabs_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DocTabsOpts {
    shortcuts: bool,
    no_close: bool,
    no_reorder: bool,
}

impl DocTabsOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+PageUp/Down and Ctrl+W work from anywhere.
    pub fn shortcuts(mut self, shortcuts: bool) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    pub fn no_close(mut self, no_close: bool) -> Self {
        self.no_close = no_close;
        self
    }

    pub fn no_reorder(mut self, no_reorder: bool) -> Self {
        self.no_reorder = no_reorder;
        self
    }
}

/// What `doc_tabs` reports this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct DocTabsResult {
    /// The selection changed.
    pub changed: bool,
    /// Tab to close, or `-1`.
    pub close: i32,
    /// Move the tab at `move_from` to `move_to`, or `-1` for neither.
    pub move_from: i32,
    pub move_to: i32,
}

/// One item of a `tab_bar`.
#[derive(Clone, Debug, Default)]
pub struct TabBarItem {
    icon: Option<String>,
    label: Option<String>,
    badge: i32,
}

impl TabBarItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            icon: None,
            label: Some(label.into()),
            badge: 0,
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A count on the icon; `0` hides it.
    pub fn badge(mut self, badge: i32) -> Self {
        self.badge = badge;
        self
    }
}

/// Options for `tab_bar`. Mirrors `cui_tab_bar_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TabBarOpts {
    width: Size,
    labels_on_selected_only: bool,
}

impl TabBarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Only the selected tab shows its label.
    pub fn labels_on_selected_only(mut self, labels_on_selected_only: bool) -> Self {
        self.labels_on_selected_only = labels_on_selected_only;
        self
    }
}

/// Options for `title_bar`. Mirrors `cui_title_bar_opts`.
#[derive(Clone, Debug, Default)]
pub struct TitleBarOpts {
    icon: Option<String>,
    title: Option<String>,
    no_border: bool,
    no_window_buttons: bool,
}

impl TitleBarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// An icon before the title, in the accent color.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The app's or the document's name.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn no_border(mut self, no_border: bool) -> Self {
        self.no_border = no_border;
        self
    }

    /// A segment over a sidebar; the window buttons are in another one.
    pub fn no_window_buttons(mut self, no_window_buttons: bool) -> Self {
        self.no_window_buttons = no_window_buttons;
        self
    }
}

/// What a custom title bar has under a window point. Mirrors
/// `cui_title_bar_hit`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleBarHit {
    /// A control, a popup, or no title bar at all.
    #[default]
    None,
    /// The bar's empty space or its title; the platform moves the window.
    Caption,
    /// The maximize button, where Windows 11 offers its snap layouts.
    Maximize,
}

impl<'a> Ui<'a> {
    /// A title bar for a window that draws its own. The bar is 40 points high;
    /// use `ControlSize::Sm` for the controls inside it. A segment over a
    /// sidebar takes `no_window_buttons`.
    pub fn title_bar<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: TitleBarOpts, f: F) {
        let mut raw: sys::cui_title_bar_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.title = self.opt_str(opts.title.as_deref());
        raw.no_border = opts.no_border;
        raw.no_window_buttons = opts.no_window_buttons;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_title_bar_begin(self.raw, id, &raw) };
        let guard = EndGuard(sys::cui_title_bar_end, self.raw);
        f(self);
        drop(guard);
    }

    /// What the last frame's `title_bar` has at `(x, y)` in window points.
    /// Only a platform layer whose `window_frame` hook returns true sees
    /// anything but `TitleBarHit::None`.
    pub fn title_bar_hit_test(&self, x: f32, y: f32) -> TitleBarHit {
        match unsafe { sys::cui_title_bar_hit_test(self.raw, x, y) } {
            sys::cui_title_bar_hit_CUI_TITLE_BAR_CAPTION => TitleBarHit::Caption,
            sys::cui_title_bar_hit_CUI_TITLE_BAR_MAXIMIZE => TitleBarHit::Maximize,
            _ => TitleBarHit::None,
        }
    }

    /// A File / Edit / View bar along the top of a window.
    pub fn menu_bar<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: MenuBarOpts, f: F) {
        let mut raw: sys::cui_menu_bar_opts = unsafe { mem::zeroed() };
        raw.no_border = opts.no_border;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_menu_bar_begin(self.raw, id, &raw) };
        let _guard = EndGuard(sys::cui_menu_bar_end, self.raw);
        f(self);
    }

    /// One menu of the bar; build its items inside.
    pub fn menu_bar_menu<F: FnOnce(&mut Ui)>(&mut self, label: &str, opts: MenuBarMenuOpts, f: F) {
        let mut raw: sys::cui_menu_bar_menu_opts = unsafe { mem::zeroed() };
        raw.mnemonic = opts.mnemonic as u8 as i8;
        raw.width = opts.width;
        raw.disabled = opts.disabled;
        let label = self.arena.cstr(label);
        if !unsafe { sys::cui_menu_bar_menu_begin(self.raw, label, &raw) } {
            return;
        }
        let _guard = EndGuard(sys::cui_menu_bar_menu_end, self.raw);
        f(self);
    }

    /// A row of compact tool buttons.
    pub fn toolbar<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: ToolbarOpts, f: F) {
        let mut raw: sys::cui_toolbar_opts = unsafe { mem::zeroed() };
        raw.no_border = opts.no_border;
        raw.style = opts.style.raw();
        let id = self.arena.cstr(id);
        unsafe { sys::cui_toolbar_begin(self.raw, id, &raw) };
        let _guard = EndGuard(sys::cui_toolbar_end, self.raw);
        f(self);
    }

    /// A toolbar button; returns true when clicked.
    pub fn toolbar_button(&mut self, icon: &str, opts: ToolOpts) -> bool {
        let (icon, raw) = self.tool(icon, opts);
        unsafe { sys::cui_toolbar_button_ex(self.raw, icon, &raw) }
    }

    /// A toolbar toggle; CUI flips `value` on click and returns true then.
    pub fn toolbar_toggle(&mut self, icon: &str, value: &mut bool, opts: ToolOpts) -> bool {
        let (icon, mut raw) = self.tool(icon, opts);
        raw.toggle = value;
        unsafe { sys::cui_toolbar_button_ex(self.raw, icon, &raw) }
    }

    /// The filled main action at the end of a grouped toolbar.
    pub fn toolbar_primary(&mut self, icon: &str, opts: ToolOpts) -> bool {
        let (icon, raw) = self.tool(icon, opts);
        unsafe { sys::cui_toolbar_primary_ex(self.raw, icon, &raw) }
    }

    pub fn toolbar_separator(&mut self) {
        unsafe { sys::cui_toolbar_separator(self.raw) };
    }

    /// Pushes the following items to the right.
    pub fn toolbar_spacer(&mut self) {
        unsafe { sys::cui_toolbar_spacer(self.raw) };
    }

    /// A group of items, drawn as a raised well in the grouped style.
    pub fn toolbar_group<F: FnOnce(&mut Ui)>(&mut self, f: F) {
        unsafe { sys::cui_toolbar_group_begin(self.raw) };
        let _guard = EndGuard(sys::cui_toolbar_group_end, self.raw);
        f(self);
    }

    /// An inset set of icons of which one is on; returns true when `index` changed.
    pub fn toolbar_radio(
        &mut self,
        id: &str,
        icons: &[&str],
        index: &mut i32,
        labels: &[&str],
    ) -> bool {
        let mut raw: sys::cui_toolbar_radio_opts = unsafe { mem::zeroed() };
        let labels = self.cstr_array(labels);
        if !labels.is_empty() {
            raw.labels = labels.as_ptr();
        }
        let icons = self.cstr_array(icons);
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_toolbar_radio_ex(
                self.raw,
                id,
                icons.as_ptr(),
                icons.len() as i32,
                index,
                &raw,
            )
        }
    }

    /// A small picker that steps through its choices on each click.
    pub fn toolbar_cycle(
        &mut self,
        id: &str,
        items: &[&str],
        index: &mut i32,
        opts: ToolOpts,
    ) -> bool {
        let raw = self.tool_opts(opts);
        let items = self.cstr_array(items);
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_toolbar_cycle_ex(
                self.raw,
                id,
                items.as_ptr(),
                items.len() as i32,
                index,
                &raw,
            )
        }
    }

    /// A thin bar along the bottom of a window.
    pub fn status_bar<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: StatusBarOpts, f: F) {
        let mut raw: sys::cui_status_bar_opts = unsafe { mem::zeroed() };
        raw.no_border = opts.no_border;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_status_bar_begin(self.raw, id, &raw) };
        let _guard = EndGuard(sys::cui_status_bar_end, self.raw);
        f(self);
    }

    /// A status message; `tone` colors its icon.
    pub fn status_text(&mut self, text: &str, opts: StatusItemOpts) {
        let raw = self.status_item_opts(opts);
        let text = self.arena.cstr(text);
        unsafe { sys::cui_status_bar_text_ex(self.raw, text, &raw) };
    }

    /// A small clickable status item; returns true when clicked.
    pub fn status_item(&mut self, label: &str, opts: StatusItemOpts) -> bool {
        let raw = self.status_item_opts(opts);
        let label = self.arena.cstr(label);
        unsafe { sys::cui_status_bar_item_ex(self.raw, label, &raw) }
    }

    /// A small progress bar, `value` from 0 to 1.
    pub fn status_progress(&mut self, value: f32, opts: StatusProgressOpts) {
        let mut raw: sys::cui_status_progress_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.indeterminate = opts.indeterminate;
        raw.width = opts.width;
        unsafe { sys::cui_status_bar_progress_ex(self.raw, value, &raw) };
    }

    /// Sends the rest of the status items to the right edge.
    pub fn status_spacer(&mut self) {
        unsafe { sys::cui_status_bar_spacer(self.raw) };
    }

    /// A row of icons that grow as the pointer passes.
    pub fn dock<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: DockOpts, f: F) {
        let mut raw: sys::cui_dock_opts = unsafe { mem::zeroed() };
        raw.size = opts.size;
        raw.magnify = opts.magnify;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_dock_begin(self.raw, id, &raw) };
        let _guard = EndGuard(sys::cui_dock_end, self.raw);
        f(self);
    }

    /// A dock item; returns true when clicked.
    pub fn dock_item(&mut self, icon: &str, label: &str, opts: DockItemOpts) -> bool {
        let mut raw: sys::cui_dock_item_opts = unsafe { mem::zeroed() };
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        raw.running = opts.running;
        raw.badge = opts.badge;
        let icon = self.arena.cstr(icon);
        let label = self.arena.cstr(label);
        unsafe { sys::cui_dock_item_ex(self.raw, icon, label, &raw) }
    }

    pub fn dock_separator(&mut self) {
        unsafe { sys::cui_dock_separator(self.raw) };
    }

    /// Editor-style document tabs; the component reports closes and moves, you apply them.
    pub fn doc_tabs(
        &mut self,
        id: &str,
        tabs: &[DocTab],
        selected: &mut i32,
        opts: DocTabsOpts,
    ) -> DocTabsResult {
        let mut raw_tabs = Vec::with_capacity(tabs.len());
        for tab in tabs {
            let mut entry: sys::cui_doc_tab = unsafe { mem::zeroed() };
            entry.title = self.arena.cstr(&tab.title);
            entry.icon = self.opt_str(tab.icon.as_deref());
            entry.tooltip = self.opt_str(tab.tooltip.as_deref());
            entry.dirty = tab.dirty;
            raw_tabs.push(entry);
        }
        let mut raw: sys::cui_doc_tabs_opts = unsafe { mem::zeroed() };
        raw.shortcuts = opts.shortcuts;
        raw.no_close = opts.no_close;
        raw.no_reorder = opts.no_reorder;
        let id = self.arena.cstr(id);
        let result = unsafe {
            sys::cui_doc_tabs_ex(
                self.raw,
                id,
                raw_tabs.as_ptr(),
                raw_tabs.len() as i32,
                selected,
                &raw,
            )
        };
        DocTabsResult {
            changed: result.changed,
            close: result.close,
            move_from: result.move_from,
            move_to: result.move_to,
        }
    }

    /// A bottom tab bar for compact layouts; returns true when `selected` changed.
    pub fn tab_bar(
        &mut self,
        id: &str,
        items: &[TabBarItem],
        selected: &mut i32,
        opts: TabBarOpts,
    ) -> bool {
        let mut raw_items = Vec::with_capacity(items.len());
        for item in items {
            let mut entry: sys::cui_tab_bar_item = unsafe { mem::zeroed() };
            entry.icon = self.opt_str(item.icon.as_deref());
            entry.label = self.opt_str(item.label.as_deref());
            entry.badge = item.badge;
            raw_items.push(entry);
        }
        let mut raw: sys::cui_tab_bar_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.labels_on_selected_only = opts.labels_on_selected_only;
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_tab_bar_ex(
                self.raw,
                id,
                raw_items.as_ptr(),
                raw_items.len() as i32,
                selected,
                &raw,
            )
        }
    }

    /// A dial that shows a value in the middle.
    pub fn progress_ring(&mut self, label: &str, value: f32, size: f32) {
        let label = self.arena.cstr(label);
        unsafe { sys::cui_progress_ring(self.raw, label, value, size) };
    }

    /// A usage bar: `used` of `total`, with a unit.
    pub fn meter(&mut self, label: &str, used: f32, total: f32, unit: &str) {
        let label = self.arena.cstr(label);
        let unit = self.arena.cstr(unit);
        unsafe { sys::cui_meter(self.raw, label, used, total, unit) };
    }

    fn tool_opts(&mut self, opts: ToolOpts) -> sys::cui_tool_opts {
        let mut raw: sys::cui_tool_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.tooltip = self.opt_str(opts.tooltip.as_deref());
        raw.shortcut = self.opt_str(opts.shortcut.as_deref());
        raw.disabled = opts.disabled;
        raw.tone = opts.tone.raw();
        raw.flyout = opts.flyout;
        raw
    }

    fn tool(
        &mut self,
        icon: &str,
        opts: ToolOpts,
    ) -> (*const std::ffi::c_char, sys::cui_tool_opts) {
        let raw = self.tool_opts(opts);
        let icon = self.opt_str(Some(icon));
        (icon, raw)
    }

    fn status_item_opts(&mut self, opts: StatusItemOpts) -> sys::cui_status_item_opts {
        let mut raw: sys::cui_status_item_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.tone = opts.tone.raw();
        raw.tooltip = self.opt_str(opts.tooltip.as_deref());
        raw.disabled = opts.disabled;
        raw
    }
}
