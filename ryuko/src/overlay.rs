use std::ffi::CStr;
use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::feedback::Tone;
use crate::nav::EndGuard;
use crate::ui::{ButtonVariant, Id, Size, Ui};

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
    pub(crate) fn raw(self) -> sys::cui_placement {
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

/// One step of a `tour`.
#[derive(Clone, Copy, Debug)]
pub struct TourStep<'a> {
    target: Id,
    title: Option<&'a str>,
    body: Option<&'a str>,
    placement: Placement,
}

impl<'a> TourStep<'a> {
    /// Points at a control; `Id::NONE` centers the card instead.
    pub fn new(target: Id) -> Self {
        Self {
            target,
            title: None,
            body: None,
            placement: Placement::Bottom,
        }
    }

    /// A card in the middle of the window.
    pub fn centered() -> Self {
        Self::new(Id::NONE)
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn body(mut self, body: &'a str) -> Self {
        self.body = Some(body);
        self
    }

    /// The card's side of the target; `Bottom` by default.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
}

/// What a `tour` did this frame. Mirrors the `CUI_TOUR_*` values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TourAction {
    #[default]
    None,
    Next,
    Back,
    Done,
    Skipped,
}

/// Options for `tour`. Mirrors `cui_tour_opts`.
#[derive(Clone, Debug, Default)]
pub struct TourOpts {
    width: f32,
    padding: f32,
    block_target: bool,
    next_label: Option<String>,
    back_label: Option<String>,
    done_label: Option<String>,
    count_format: Option<String>,
}

impl TourOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The card's width; `0.0` is 300.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Room around the target inside the spotlight; `0.0` is 6.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// The spotlighted control ignores the pointer too.
    pub fn block_target(mut self, block_target: bool) -> Self {
        self.block_target = block_target;
        self
    }

    pub fn next_label(mut self, label: impl Into<String>) -> Self {
        self.next_label = Some(label.into());
        self
    }

    pub fn back_label(mut self, label: impl Into<String>) -> Self {
        self.back_label = Some(label.into());
        self
    }

    pub fn done_label(mut self, label: impl Into<String>) -> Self {
        self.done_label = Some(label.into());
        self
    }

    /// The step count; `"%d of %d"` (step, then total) by default.
    pub fn count_format(mut self, format: impl Into<String>) -> Self {
        self.count_format = Some(format.into());
        self
    }
}

/// Options for `spotlight`. Mirrors `cui_spotlight_opts`.
#[derive(Clone, Debug, Default)]
pub struct SpotlightOpts {
    width: Size,
    height: Size,
    pad: f32,
    gap: f32,
    color: Option<Color>,
    beam: bool,
}

impl SpotlightOpts {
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

    pub fn pad(mut self, pad: f32) -> Self {
        self.pad = pad;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// A light travels around the card's edge all the time.
    pub fn beam(mut self, beam: bool) -> Self {
        self.beam = beam;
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

    /// A guided tour that spotlights one control per step.
    pub fn tour(
        &mut self,
        id: &str,
        steps: &[TourStep<'_>],
        step: &mut i32,
        opts: TourOpts,
    ) -> TourAction {
        let mut raw_steps = Vec::with_capacity(steps.len());
        for item in steps {
            let mut entry: sys::cui_tour_step = unsafe { mem::zeroed() };
            entry.target = item.target.0;
            entry.title = self.opt_str(item.title);
            entry.body = self.opt_str(item.body);
            entry.placement = item.placement.raw();
            raw_steps.push(entry);
        }
        let mut raw: sys::cui_tour_opts = unsafe { mem::zeroed() };
        raw.width = opts.width;
        raw.padding = opts.padding;
        raw.block_target = opts.block_target;
        raw.next_label = self.opt_str(opts.next_label.as_deref());
        raw.back_label = self.opt_str(opts.back_label.as_deref());
        raw.done_label = self.opt_str(opts.done_label.as_deref());
        raw.count_format = self.opt_str(opts.count_format.as_deref());
        let id = self.arena.cstr(id);
        let action = unsafe {
            sys::cui_tour_ex(
                self.raw,
                id,
                raw_steps.as_ptr(),
                raw_steps.len() as i32,
                step,
                &raw,
            )
        };
        match action {
            sys::CUI_TOUR_NEXT => TourAction::Next,
            sys::CUI_TOUR_BACK => TourAction::Back,
            sys::CUI_TOUR_DONE => TourAction::Done,
            sys::CUI_TOUR_SKIPPED => TourAction::Skipped,
            _ => TourAction::None,
        }
    }

    /// A raised card with a light travelling around its edge.
    pub fn spotlight<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: SpotlightOpts, f: F) {
        let mut raw: sys::cui_spotlight_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.pad = opts.pad;
        raw.gap = opts.gap;
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        raw.beam = opts.beam;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_spotlight_begin(self.raw, id, &raw) };
        let _guard = EndGuard(sys::cui_spotlight_end, self.raw);
        f(self);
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

    /// A small question anchored to the previous component; returns true when
    /// it is confirmed.
    pub fn confirm_popover(&mut self, id: &str, opts: ConfirmPopoverOpts) -> bool {
        let mut raw: sys::cui_confirm_popover_opts = unsafe { mem::zeroed() };
        raw.title = self.opt_str(opts.title.as_deref());
        raw.description = self.opt_str(opts.description.as_deref());
        raw.confirm_label = self.opt_str(opts.confirm_label.as_deref());
        raw.cancel_label = self.opt_str(opts.cancel_label.as_deref());
        raw.danger = opts.danger;
        raw.placement = opts.placement.raw();
        let id = self.arena.cstr(id);
        unsafe { sys::cui_confirm_popover_ex(self.raw, id, &raw) }
    }

    /// Rich content that appears when the pointer rests on the previous
    /// component and stays while it is over either.
    pub fn hover_card<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: HoverCardOpts, f: F) {
        let mut raw: sys::cui_hover_card_opts = unsafe { mem::zeroed() };
        raw.placement = opts.placement.raw();
        raw.width = opts.width;
        raw.delay = opts.delay;
        let id = self.arena.cstr(id);
        if !unsafe { sys::cui_hover_card_begin(self.raw, id, &raw) } {
            return;
        }
        let _guard = EndGuard(sys::cui_hover_card_end, self.raw);
        f(self);
    }

    /// A spotlight-style command palette; returns the chosen command index, or
    /// `-1`. Open it from a shortcut and pass `open`.
    pub fn command_palette(&mut self, open: &mut bool, commands: &[Command]) -> i32 {
        let raw: Vec<sys::cui_command> = commands
            .iter()
            .map(|command| sys::cui_command {
                title: self.arena.cstr(&command.title),
                icon: self.opt_str(command.icon.as_deref()),
                group: self.opt_str(command.group.as_deref()),
                shortcut: self.opt_str(command.shortcut.as_deref()),
            })
            .collect();
        unsafe { sys::cui_command_palette(self.raw, open, raw.as_ptr(), raw.len() as i32) }
    }

    /// The text typed into the palette's search field, or `""` while it is
    /// closed. Call it in the same id scope as `command_palette`.
    pub fn command_palette_query(&mut self) -> String {
        let text = unsafe { sys::cui_command_palette_query(self.raw) };
        if text.is_null() {
            return String::new();
        }
        // The palette's own string changes on its next call; copy it out.
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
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

/// One row of a `command_palette`. Mirrors `cui_command`.
#[derive(Clone, Debug, Default)]
pub struct Command {
    title: String,
    icon: Option<String>,
    group: Option<String>,
    shortcut: Option<String>,
}

impl Command {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The heading above a run of commands with the same group, shown while the
    /// search is empty.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }
}

/// Options for `confirm_popover`. Mirrors `cui_confirm_popover_opts`.
#[derive(Clone, Debug, Default)]
pub struct ConfirmPopoverOpts {
    title: Option<String>,
    description: Option<String>,
    confirm_label: Option<String>,
    cancel_label: Option<String>,
    danger: bool,
    placement: Placement,
}

impl ConfirmPopoverOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The question, such as "Delete this file?".
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// CUI defaults to "Confirm".
    pub fn confirm_label(mut self, confirm_label: impl Into<String>) -> Self {
        self.confirm_label = Some(confirm_label.into());
        self
    }

    /// CUI defaults to "Cancel".
    pub fn cancel_label(mut self, cancel_label: impl Into<String>) -> Self {
        self.cancel_label = Some(cancel_label.into());
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
}

/// Options for `hover_card`. Mirrors `cui_hover_card_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct HoverCardOpts {
    placement: Placement,
    width: f32,
    delay: f32,
}

impl HoverCardOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Seconds the pointer must rest before the card shows; CUI defaults to
    /// 0.45.
    pub fn delay(mut self, delay: f32) -> Self {
        self.delay = delay;
        self
    }
}
