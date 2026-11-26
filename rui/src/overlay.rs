use std::mem;

use rui_sys as sys;

use crate::feedback::Tone;
use crate::nav::EndGuard;
use crate::ui::{ButtonVariant, Ui};

/// Where a popup opens relative to its anchor. Mirrors `cui_placement`.
#[derive(Clone, Copy, Debug, Default)]
pub enum Placement {
    #[default]
    BottomStart,
    Bottom,
    BottomEnd,
    TopStart,
    Top,
    TopEnd,
    RightStart,
    LeftStart,
    Right,
    Left,
}

impl Placement {
    fn raw(self) -> sys::cui_placement {
        match self {
            Placement::BottomStart => sys::cui_placement_CUI_PLACE_BOTTOM_START,
            Placement::Bottom => sys::cui_placement_CUI_PLACE_BOTTOM,
            Placement::BottomEnd => sys::cui_placement_CUI_PLACE_BOTTOM_END,
            Placement::TopStart => sys::cui_placement_CUI_PLACE_TOP_START,
            Placement::Top => sys::cui_placement_CUI_PLACE_TOP,
            Placement::TopEnd => sys::cui_placement_CUI_PLACE_TOP_END,
            Placement::RightStart => sys::cui_placement_CUI_PLACE_RIGHT_START,
            Placement::LeftStart => sys::cui_placement_CUI_PLACE_LEFT_START,
            Placement::Right => sys::cui_placement_CUI_PLACE_RIGHT,
            Placement::Left => sys::cui_placement_CUI_PLACE_LEFT,
        }
    }
}

/// The edge a sheet slides in from. Mirrors `cui_side`.
#[derive(Clone, Copy, Debug, Default)]
pub enum Side {
    #[default]
    Right,
    Left,
    Bottom,
    Top,
}

impl Side {
    fn raw(self) -> sys::cui_side {
        match self {
            Side::Right => sys::cui_side_CUI_SIDE_RIGHT,
            Side::Left => sys::cui_side_CUI_SIDE_LEFT,
            Side::Bottom => sys::cui_side_CUI_SIDE_BOTTOM,
            Side::Top => sys::cui_side_CUI_SIDE_TOP,
        }
    }
}

/// Options for `popover`. Mirrors `cui_popover_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PopoverOpts {
    placement: Placement,
    width: f32,
    pad: f32,
    gap: f32,
}

impl PopoverOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Width in points; `0.0` is the theme default.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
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
}

/// Options for `menu`. Mirrors `cui_menu_opts`.
#[derive(Clone, Debug, Default)]
pub struct MenuOpts {
    icon: Option<String>,
    variant: ButtonVariant,
    placement: Placement,
    width: f32,
    icon_only: bool,
}

impl MenuOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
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

    /// An icon button with the label as its tooltip.
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }
}

/// Options for `menu_item`. Mirrors `cui_menu_item_opts`.
#[derive(Clone, Debug, Default)]
pub struct MenuItemOpts {
    icon: Option<String>,
    shortcut: Option<String>,
    danger: bool,
    disabled: bool,
    checked: bool,
}

impl MenuItemOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A check mark at the right edge.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
}

/// Options for `sheet`. Mirrors `cui_sheet_opts`.
#[derive(Clone, Debug, Default)]
pub struct SheetOpts {
    side: Side,
    size: f32,
    description: Option<String>,
}

impl SheetOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Thickness in points; `0.0` is the default 400.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Options for `alert`. Mirrors `cui_alert_opts`.
#[derive(Clone, Debug, Default)]
pub struct AlertOpts {
    description: Option<String>,
    tone: Tone,
    icon: Option<String>,
    dismissible: bool,
}

impl AlertOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }
}

impl<'a> Ui<'a> {
    /// A popover anchored to the previous widget; the closure builds it while open.
    pub fn popover<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: PopoverOpts, f: F) -> bool {
        let mut raw: sys::cui_popover_opts = unsafe { mem::zeroed() };
        raw.placement = opts.placement.raw();
        raw.width = opts.width;
        raw.pad = opts.pad;
        raw.gap = opts.gap;
        let id = self.arena.cstr(id);
        if !unsafe { sys::cui_popover_begin(self.raw, id, &raw) } {
            return false;
        }
        let _guard = EndGuard(sys::cui_popover_end, self.raw);
        f(self);
        true
    }

    pub fn popover_open(&mut self, id: &str) {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_popover_open(self.raw, id) };
    }

    pub fn popover_close(&mut self, id: &str) {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_popover_close(self.raw, id) };
    }

    pub fn popover_toggle(&mut self, id: &str) {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_popover_toggle(self.raw, id) };
    }

    pub fn popover_is_open(&mut self, id: &str) -> bool {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_popover_is_open(self.raw, id) }
    }

    /// A button that opens a menu; the closure builds the items while open.
    pub fn menu<F: FnOnce(&mut Ui)>(&mut self, label: &str, opts: MenuOpts, f: F) -> bool {
        let mut raw: sys::cui_menu_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.variant = opts.variant.raw();
        raw.placement = opts.placement.raw();
        raw.width = opts.width;
        raw.icon_only = opts.icon_only;
        let label = self.arena.cstr(label);
        if !unsafe { sys::cui_menu_begin(self.raw, label, &raw) } {
            return false;
        }
        let _guard = EndGuard(sys::cui_menu_end, self.raw);
        f(self);
        true
    }

    /// A menu entry; returns true when chosen.
    pub fn menu_item(&mut self, label: &str, opts: MenuItemOpts) -> bool {
        let mut raw: sys::cui_menu_item_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.shortcut = self.opt_str(opts.shortcut.as_deref());
        raw.danger = opts.danger;
        raw.disabled = opts.disabled;
        raw.checked = opts.checked;
        let label = self.arena.cstr(label);
        unsafe { sys::cui_menu_item_ex(self.raw, label, &raw) }
    }

    pub fn menu_separator(&mut self) {
        unsafe { sys::cui_menu_separator(self.raw) };
    }

    pub fn menu_label(&mut self, text: &str) {
        let text = self.arena.cstr(text);
        unsafe { sys::cui_menu_label(self.raw, text) };
    }

    /// A context menu over the previous widget, opened by right click.
    pub fn context_menu<F: FnOnce(&mut Ui)>(&mut self, id: &str, f: F) -> bool {
        let id = self.arena.cstr(id);
        if !unsafe { sys::cui_context_menu_begin(self.raw, id) } {
            return false;
        }
        let _guard = EndGuard(sys::cui_context_menu_end, self.raw);
        f(self);
        true
    }

    /// A tooltip for the previous widget.
    pub fn tooltip(&mut self, text: &str) {
        let text = self.arena.cstr(text);
        unsafe { sys::cui_tooltip(self.raw, text) };
    }

    /// A panel sliding in from an edge, shown while `open` is true.
    pub fn sheet<F: FnOnce(&mut Ui)>(
        &mut self,
        title: &str,
        open: &mut bool,
        opts: SheetOpts,
        f: F,
    ) {
        let mut raw: sys::cui_sheet_opts = unsafe { mem::zeroed() };
        raw.side = opts.side.raw();
        raw.size = opts.size;
        raw.description = self.opt_str(opts.description.as_deref());
        let title = self.arena.cstr(title);
        if !unsafe { sys::cui_sheet_begin(self.raw, title, open, &raw) } {
            return;
        }
        let _guard = EndGuard(sys::cui_sheet_end, self.raw);
        f(self);
    }

    /// An inline alert; returns false once dismissed.
    pub fn alert(&mut self, title: &str, opts: AlertOpts) -> bool {
        let mut raw: sys::cui_alert_opts = unsafe { mem::zeroed() };
        raw.description = self.opt_str(opts.description.as_deref());
        raw.tone = opts.tone.raw();
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.dismissible = opts.dismissible;
        let title = self.arena.cstr(title);
        unsafe { sys::cui_alert_ex(self.raw, title, &raw) }
    }
}
