use std::ffi::{c_char, c_void, CString};
use std::marker::PhantomData;
use std::mem;

use ryuko_sys as sys;

use crate::app::{trampoline, InputEvent, InputRoute};
use crate::arena::Arena;
use crate::canvas::Color;

/// A logical size, as CUI's `cui_size`.
#[derive(Clone, Copy, Debug, Default)]
pub enum Size {
    #[default]
    Fit,
    Fill,
    Grow(f32),
    Px(f32),
    Pct(f32),
}

impl Size {
    pub(crate) fn raw(self) -> sys::cui_size {
        let (kind, value) = match self {
            Size::Fit => (sys::cui_size_kind_CUI_SIZE_FIT, 0.0),
            Size::Fill => (sys::cui_size_kind_CUI_SIZE_GROW, 1.0),
            Size::Grow(w) => (sys::cui_size_kind_CUI_SIZE_GROW, w),
            Size::Px(v) => (sys::cui_size_kind_CUI_SIZE_FIXED, v),
            Size::Pct(p) => (sys::cui_size_kind_CUI_SIZE_PERCENT, p),
        };
        sys::cui_size { kind, value }
    }
}

/// Options for `column`, `row` and `boxed`. Mirrors `cui_box`.
pub struct BoxOpts {
    pub(crate) raw: sys::cui_box,
    id: Option<String>,
}

impl Default for BoxOpts {
    fn default() -> Self {
        // Zero is CUI's "every field optional" default for option structs.
        Self {
            raw: unsafe { mem::zeroed() },
            id: None,
        }
    }
}

impl BoxOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.raw.gap = gap;
        self
    }

    pub fn pad(mut self, pad: f32) -> Self {
        self.raw.pad = pad;
        self
    }

    pub fn pad_xy(mut self, x: f32, y: f32) -> Self {
        self.raw.pad_x = x;
        self.raw.pad_y = y;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.raw.width = width.raw();
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.raw.height = height.raw();
        self
    }

    /// Paints the box; zero alpha leaves it transparent.
    pub fn bg(mut self, color: Color) -> Self {
        self.raw.bg = color.0;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.raw.radius = radius;
        self
    }

    /// A one-pixel border in `color` when `width` is above zero.
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.raw.border = width;
        self.raw.border_color = color.0;
        self
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Secondary,
    Primary,
    Outline,
    Ghost,
    Danger,
    Link,
}

#[derive(Clone, Copy, Debug, Default)]
pub enum ControlSize {
    #[default]
    Md,
    Sm,
    Lg,
}

impl ControlSize {
    pub(crate) fn raw(self) -> sys::cui_control_size {
        match self {
            ControlSize::Md => sys::cui_control_size_CUI_SIZE_MD,
            ControlSize::Sm => sys::cui_control_size_CUI_SIZE_SM,
            ControlSize::Lg => sys::cui_control_size_CUI_SIZE_LG,
        }
    }
}

/// What a well reported: the value changed, or its tool button was pressed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WellEvent {
    pub changed: bool,
    pub action: bool,
}

impl WellEvent {
    pub(crate) fn from_raw(flags: i32) -> Self {
        Self {
            changed: flags & sys::CUI_WELL_CHANGED != 0,
            action: flags & sys::CUI_WELL_ACTION != 0,
        }
    }

    pub fn is_empty(self) -> bool {
        self == Self::default()
    }
}

/// Options for `button`. Mirrors `cui_button_opts`.
pub struct ButtonOpts {
    pub(crate) raw: sys::cui_button_opts,
    icon: Option<String>,
    icon_right: Option<String>,
    tooltip: Option<String>,
    shortcut: Option<String>,
}

impl Default for ButtonOpts {
    fn default() -> Self {
        Self {
            raw: unsafe { mem::zeroed() },
            icon: None,
            icon_right: None,
            tooltip: None,
            shortcut: None,
        }
    }
}

impl ButtonVariant {
    pub(crate) fn raw(self) -> sys::cui_button_variant {
        match self {
            ButtonVariant::Default => sys::cui_button_variant_CUI_BUTTON_DEFAULT,
            ButtonVariant::Secondary => sys::cui_button_variant_CUI_BUTTON_SECONDARY,
            ButtonVariant::Primary => sys::cui_button_variant_CUI_BUTTON_PRIMARY,
            ButtonVariant::Outline => sys::cui_button_variant_CUI_BUTTON_OUTLINE,
            ButtonVariant::Ghost => sys::cui_button_variant_CUI_BUTTON_GHOST,
            ButtonVariant::Danger => sys::cui_button_variant_CUI_BUTTON_DANGER,
            ButtonVariant::Link => sys::cui_button_variant_CUI_BUTTON_LINK,
        }
    }
}

impl ButtonOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.raw.variant = variant.raw();
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.raw.size = size.raw();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.raw.disabled = disabled;
        self
    }

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.raw.full_width = full_width;
        self
    }

    /// A leading icon, such as `icons::PLUS`.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A trailing icon.
    pub fn icon_right(mut self, icon: impl Into<String>) -> Self {
        self.icon_right = Some(icon.into());
        self
    }

    /// A spinner in place of the label; clicks are ignored while it spins.
    pub fn loading(mut self, loading: bool) -> Self {
        self.raw.loading = loading;
        self
    }

    /// The toggled look, for a button that stays on.
    pub fn selected(mut self, selected: bool) -> Self {
        self.raw.selected = selected;
        self
    }

    /// A name for an icon-only button, shown on hover.
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// The chord shown inside the tooltip, such as `"Ctrl S"`.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.raw.width = width.raw();
        self
    }

    /// Text and icon color; unset uses the theme.
    pub fn color(mut self, color: Color) -> Self {
        self.raw.color = color.0;
        self
    }
}

/// A widget rectangle in logical points.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn center(self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

impl From<sys::cui_rect> for Rect {
    fn from(raw: sys::cui_rect) -> Self {
        Self {
            x: raw.x,
            y: raw.y,
            w: raw.w,
            h: raw.h,
        }
    }
}

/// A widget id, from `Ui::last_id`. `Id::NONE` is no widget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Id(pub u32);

impl Id {
    pub const NONE: Id = Id(0);
}

impl From<Rect> for sys::cui_rect {
    fn from(rect: Rect) -> Self {
        Self {
            x: rect.x,
            y: rect.y,
            w: rect.w,
            h: rect.h,
        }
    }
}

/// The widgets of one frame. Borrowed from `App` or `Context`; cannot escape it.
pub struct Ui<'a> {
    pub(crate) raw: *mut sys::cui_ctx,
    pub(crate) arena: &'a mut Arena,
    _not_send: PhantomData<*mut ()>,
}

impl<'a> Ui<'a> {
    pub(crate) fn new(raw: *mut sys::cui_ctx, arena: &'a mut Arena) -> Self {
        Self {
            raw,
            arena,
            _not_send: PhantomData,
        }
    }

    /// Routes one captured key, text or focus event to `route`, before any
    /// widget of this frame is built. `route` returns true to claim the event
    /// and stop CUI's default action; false lets the defaults run, including Tab
    /// traversal. Call it first in the frame; do not build UI inside `route`.
    pub fn dispatch_input<F>(&self, event: InputEvent, mut route: F)
    where
        F: FnMut(&InputRoute, &InputEvent) -> bool,
    {
        let text = CString::new(event.text.replace('\0', "")).unwrap_or_default();
        let raw = sys::cui_input_event {
            kind: event.kind.raw(),
            position: sys::cui_vec2 { x: 0.0, y: 0.0 },
            delta: sys::cui_vec2 { x: 0.0, y: 0.0 },
            button: 0,
            key: event.key.raw(),
            mods: event.mods.bits(),
            finger: 0,
            down: event.down,
            focused: event.focused,
            text: text.as_ptr(),
        };
        let user = (&mut route as *mut F).cast::<c_void>();
        unsafe { sys::cui_dispatch_input(self.raw, &raw, Some(trampoline::<F>), user) };
        // A panic in the route cannot unwind through C; re-raise it here.
        if let Some(payload) = crate::canvas::take_panic() {
            std::panic::resume_unwind(payload);
        }
    }

    fn container<F>(
        &mut self,
        mut opts: BoxOpts,
        begin: impl FnOnce(*mut sys::cui_ctx, *const sys::cui_box),
        f: F,
    ) where
        F: FnOnce(&mut Ui),
    {
        if let Some(id) = opts.id.as_deref() {
            opts.raw.id = self.arena.cstr(id);
        }
        begin(self.raw, &opts.raw);
        // Ends the container even if the closure panics.
        let _guard = ContainerGuard(self.raw);
        f(self);
    }

    pub fn column<F: FnOnce(&mut Ui)>(&mut self, opts: BoxOpts, f: F) {
        self.container(
            opts,
            |ui, o| unsafe {
                sys::cui_column_begin(ui, o);
            },
            f,
        );
    }

    pub fn row<F: FnOnce(&mut Ui)>(&mut self, opts: BoxOpts, f: F) {
        self.container(
            opts,
            |ui, o| unsafe {
                sys::cui_row_begin(ui, o);
            },
            f,
        );
    }

    pub fn boxed<F: FnOnce(&mut Ui)>(&mut self, opts: BoxOpts, f: F) {
        self.container(
            opts,
            |ui, o| unsafe {
                sys::cui_box_begin(ui, o);
            },
            f,
        );
    }

    pub fn text(&mut self, text: &str) {
        let ptr = self.arena.cstr(text);
        let opts: sys::cui_text_opts = unsafe { mem::zeroed() };
        // The text is copied by CUI, but the arena keeps it alive regardless.
        unsafe { sys::cui_text_ex(self.raw, ptr, &opts) };
    }

    /// Body text formatted in Rust, passed through CUI's variadic
    /// `cui_textf` as one `%s`. `text(&format!(..))` is the shorter form.
    pub fn text_fmt(&mut self, args: std::fmt::Arguments<'_>) {
        let text = format!("{args}");
        let ptr = self.arena.cstr(&text);
        unsafe { sys::cui_textf(self.raw, b"%s\0".as_ptr().cast(), ptr) };
    }

    /// Body text in the secondary color.
    pub fn secondary(&mut self, text: &str) {
        let ptr = self.arena.cstr(text);
        unsafe { sys::cui_secondary(self.raw, ptr) };
    }

    /// Small text in the muted color, for hints under a control.
    pub fn muted(&mut self, text: &str) {
        let ptr = self.arena.cstr(text);
        unsafe { sys::cui_muted(self.raw, ptr) };
    }

    /// Medium-weight text, for labels above a control.
    pub fn label(&mut self, text: &str) {
        let ptr = self.arena.cstr(text);
        unsafe { sys::cui_label(self.raw, ptr) };
    }

    /// Inline code, in the mono face on a muted surface.
    pub fn code(&mut self, text: &str) {
        let ptr = self.arena.cstr(text);
        unsafe { sys::cui_code(self.raw, ptr) };
    }

    /// A keycap or a chord, such as `"Ctrl K"`.
    pub fn kbd(&mut self, keys: &str) {
        let ptr = self.arena.cstr(keys);
        unsafe { sys::cui_kbd(self.raw, ptr) };
    }

    /// A link. Returns `true` on the click; the host opens it.
    pub fn link(&mut self, text: &str) -> bool {
        let ptr = self.arena.cstr(text);
        unsafe { sys::cui_link(self.raw, ptr) }
    }

    /// Flexible space that pushes what follows to the far edge.
    pub fn spacer(&mut self) {
        unsafe { sys::cui_spacer(self.raw) };
    }

    /// Fixed space between two widgets.
    pub fn gap(&mut self, size: f32) {
        unsafe { sys::cui_gap(self.raw, size) };
    }

    pub fn heading(&mut self, text: &str, level: u8) {
        let ptr = self.arena.cstr(text);
        unsafe { sys::cui_heading(self.raw, ptr, level.clamp(1, 4) as i32) };
    }

    /// A button; returns true on the frame it is clicked.
    pub fn button(&mut self, label: &str, opts: ButtonOpts) -> bool {
        let raw = self.fill_button_opts(&opts);
        let ptr = self.arena.cstr(label);
        unsafe { sys::cui_button_ex(self.raw, ptr, &raw) }
    }

    /// A square button with only an icon; give it a tooltip so it has a name.
    pub fn icon_button(&mut self, icon: &str, opts: ButtonOpts) -> bool {
        let raw = self.fill_button_opts(&opts);
        let ptr = self.arena.cstr(icon);
        unsafe { sys::cui_icon_button_ex(self.raw, ptr, &raw) }
    }

    /// The corner mark on the previous component that says it opens a flyout.
    pub fn flyout_mark(&mut self) {
        unsafe { sys::cui_flyout_mark(self.raw) };
    }

    /// A row of toggles over `values`; returns true when one changed.
    pub fn toggle_group(
        &mut self,
        id: &str,
        labels: &[&str],
        values: &mut [bool],
        opts: ToggleGroupOpts,
    ) -> bool {
        assert!(
            values.len() >= labels.len(),
            "toggle_group needs one flag per label"
        );
        let mut raw: sys::cui_toggle_group_opts = unsafe { mem::zeroed() };
        raw.exclusive = opts.exclusive;
        raw.icon_only = opts.icon_only;
        raw.size = opts.size.raw();
        let icons = self.icon_array(opts.icons.as_deref(), labels.len());
        raw.icons = if opts.icons.is_some() {
            icons.as_ptr()
        } else {
            std::ptr::null()
        };
        let labels = self.cstr_array(labels);
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_toggle_group_ex(
                self.raw,
                id,
                labels.as_ptr(),
                labels.len() as i32,
                values.as_mut_ptr(),
                &raw,
            )
        }
    }

    /// A destructive button that arms on the first click and fires on the
    /// second; returns true once.
    pub fn confirm_button(&mut self, label: &str, opts: ConfirmOpts) -> bool {
        let mut raw: sys::cui_confirm_opts = unsafe { mem::zeroed() };
        raw.confirm_label = self.opt_str(opts.confirm_label.as_deref());
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.variant = opts.variant.raw();
        raw.size = opts.size.raw();
        raw.timeout = opts.timeout;
        let label = self.arena.cstr(label);
        unsafe { sys::cui_confirm_button_ex(self.raw, label, &raw) }
    }

    /// An icon button that copies `text` and confirms with a check; returns
    /// true when the copy happened.
    pub fn copy_button(&mut self, id: &str, text: &str) -> bool {
        let id = self.arena.cstr(id);
        let text = self.arena.cstr(text);
        unsafe { sys::cui_copy_button(self.raw, id, text) }
    }

    /// A button that fills while held and fires when full; returns true once.
    pub fn hold_button(&mut self, label: &str, opts: HoldOpts) -> bool {
        let mut raw: sys::cui_hold_opts = unsafe { mem::zeroed() };
        raw.duration = opts.duration;
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.variant = opts.variant.raw();
        let label = self.arena.cstr(label);
        unsafe { sys::cui_hold_button_ex(self.raw, label, &raw) }
    }

    /// A primary action with a menu beside it; returns the chosen menu item, or
    /// `-1` when nothing was chosen.
    pub fn split_button(&mut self, label: &str, items: &[&str], opts: SplitButtonOpts) -> i32 {
        let mut raw: sys::cui_split_button_opts = unsafe { mem::zeroed() };
        raw.variant = opts.variant.raw();
        raw.size = opts.size.raw();
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.disabled = opts.disabled;
        let icons = self.icon_array(opts.item_icons.as_deref(), items.len());
        raw.item_icons = if opts.item_icons.is_some() {
            icons.as_ptr()
        } else {
            std::ptr::null()
        };
        let items = self.cstr_array(items);
        let label = self.arena.cstr(label);
        unsafe {
            sys::cui_split_button_ex(self.raw, label, items.as_ptr(), items.len() as i32, &raw)
        }
    }

    /// A switch with a label; returns true when it is toggled.
    pub fn switch(&mut self, label: &str, value: &mut bool) -> bool {
        let ptr = self.arena.cstr(label);
        let opts: sys::cui_check_opts = unsafe { mem::zeroed() };
        unsafe { sys::cui_switch_ex(self.raw, ptr, value, &opts) }
    }

    /// A Lucide icon as a widget, sized by `size`.
    pub fn icon(&mut self, name: &str, size: f32, color: Color) {
        let ptr = self.arena.cstr(name);
        unsafe { sys::cui_icon(self.raw, ptr, size, color.0) };
    }

    /// Rectangle of the last widget, for hit testing and tests.
    pub fn last_rect(&self) -> Rect {
        let r = unsafe { sys::cui_last_rect(self.raw) };
        Rect {
            x: r.x,
            y: r.y,
            w: r.w,
            h: r.h,
        }
    }

    /// Id of the last widget, for `tour` targets and `scroll_to`.
    pub fn last_id(&self) -> Id {
        Id(unsafe { sys::cui_last_id(self.raw) })
    }

    pub(crate) fn opt_str(&mut self, text: Option<&str>) -> *const c_char {
        match text {
            Some(text) => self.arena.cstr(text),
            None => std::ptr::null(),
        }
    }

    pub(crate) fn cstr_array(&mut self, items: &[&str]) -> crate::arena::CStrArray {
        let pointers = items.iter().map(|item| self.arena.cstr(item)).collect();
        self.arena.array(pointers)
    }

    /// Copies the option struct and points its strings into the frame arena.
    fn fill_button_opts(&mut self, opts: &ButtonOpts) -> sys::cui_button_opts {
        let mut raw = opts.raw;
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.icon_right = self.opt_str(opts.icon_right.as_deref());
        raw.tooltip = self.opt_str(opts.tooltip.as_deref());
        raw.shortcut = self.opt_str(opts.shortcut.as_deref());
        raw
    }
}

struct ContainerGuard(*mut sys::cui_ctx);

impl Drop for ContainerGuard {
    fn drop(&mut self) {
        // One call ends box, row and column alike.
        unsafe { sys::cui_box_end(self.0) };
    }
}

/// Options for `toggle_group`. Mirrors `cui_toggle_group_opts`.
#[derive(Clone, Debug, Default)]
pub struct ToggleGroupOpts {
    icons: Option<Vec<String>>,
    exclusive: bool,
    icon_only: bool,
    size: ControlSize,
}

impl ToggleGroupOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// One icon per label, in label order. Labels past the end get no icon.
    pub fn icons(mut self, icons: &[&str]) -> Self {
        self.icons = Some(icons.iter().map(|icon| (*icon).to_string()).collect());
        self
    }

    /// Clicking an item turns it on and every other one off, like radio
    /// buttons.
    pub fn exclusive(mut self, exclusive: bool) -> Self {
        self.exclusive = exclusive;
        self
    }

    /// Items that have an icon show only the icon, with the label as tooltip.
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

/// Options for `confirm_button`. Mirrors `cui_confirm_opts`.
#[derive(Clone, Debug, Default)]
pub struct ConfirmOpts {
    confirm_label: Option<String>,
    icon: Option<String>,
    variant: ButtonVariant,
    size: ControlSize,
    timeout: f32,
}

impl ConfirmOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The label the button morphs into; CUI defaults to "Click to confirm".
    pub fn confirm_label(mut self, confirm_label: impl Into<String>) -> Self {
        self.confirm_label = Some(confirm_label.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The resting look; CUI defaults to secondary.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Seconds before it disarms; CUI defaults to 3.
    pub fn timeout(mut self, timeout: f32) -> Self {
        self.timeout = timeout;
        self
    }
}

/// Options for `hold_button`. Mirrors `cui_hold_opts`.
#[derive(Clone, Debug, Default)]
pub struct HoldOpts {
    duration: f32,
    icon: Option<String>,
    variant: ButtonVariant,
}

impl HoldOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Seconds the button must be held; CUI defaults to 1.2.
    pub fn duration(mut self, duration: f32) -> Self {
        self.duration = duration;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// Options for `split_button`. Mirrors `cui_split_button_opts`.
#[derive(Clone, Debug, Default)]
pub struct SplitButtonOpts {
    variant: ButtonVariant,
    size: ControlSize,
    icon: Option<String>,
    item_icons: Option<Vec<String>>,
    disabled: bool,
}

impl SplitButtonOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// CUI defaults to primary.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// One icon per menu item, in item order. Items past the end get none.
    pub fn item_icons(mut self, icons: &[&str]) -> Self {
        self.item_icons = Some(icons.iter().map(|icon| (*icon).to_string()).collect());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
