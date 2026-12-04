use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::overlay::Placement;
use crate::ui::{Size, Ui, WellEvent};

/// Options for `control_tile`. Mirrors `cui_tile_opts`.
#[derive(Default)]
pub struct ControlTileOpts {
    icon: Option<String>,
    detail: Option<String>,
    color: Option<Color>,
    width: Option<Size>,
    wide: bool,
}

impl ControlTileOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The state line under the label; the default is "On" or "Off".
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Icon colour; the default follows the tone of the tile.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// Puts the icon beside the text instead of above it.
    pub fn wide(mut self, wide: bool) -> Self {
        self.wide = wide;
        self
    }
}

/// One action in a `speed_dial`. Mirrors `cui_speed_action`.
#[derive(Default)]
pub struct SpeedAction {
    icon: Option<String>,
    label: Option<String>,
}

impl SpeedAction {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            icon: None,
            label: Some(label.into()),
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// Options for `speed_dial`. Mirrors `cui_speed_dial_opts`.
#[derive(Default)]
pub struct SpeedDialOpts {
    icon: Option<String>,
    placement: Placement,
    tooltip: Option<String>,
}

impl SpeedDialOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Icon of the round button.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
}

/// Options for `palette_strip`. Mirrors `cui_palette_strip_opts`.
#[derive(Default)]
pub struct PaletteStripOpts {
    value: Option<String>,
    no_shuffle: bool,
    height: f32,
    plain: bool,
}

impl PaletteStripOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Text at the right of the label.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Drops the shuffle button.
    pub fn no_shuffle(mut self, no_shuffle: bool) -> Self {
        self.no_shuffle = no_shuffle;
        self
    }

    /// Height in points; `0.0` keeps the default of 32.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }
}

/// One choice in an `aspect_picker`. Mirrors `cui_aspect`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Aspect {
    pub w: i32,
    pub h: i32,
    label: Option<String>,
}

impl Aspect {
    pub fn new(w: i32, h: i32) -> Self {
        Self { w, h, label: None }
    }

    /// Overrides the "w:h" text drawn under the rectangle.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Options for `aspect_picker`. Mirrors `cui_aspect_picker_opts`.
#[derive(Default)]
pub struct AspectPickerOpts {
    ratios: Vec<Aspect>,
    custom: bool,
    custom_label: Option<String>,
    base: i32,
    value: Option<String>,
    plain: bool,
}

impl AspectPickerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The choices; the default set is 1:1, 4:5, 3:2, 16:9, 9:16 and 21:9.
    pub fn ratios(mut self, ratios: impl IntoIterator<Item = Aspect>) -> Self {
        self.ratios = ratios.into_iter().collect();
        self
    }

    /// Adds a dashed "Custom" choice; selecting it sets `index` to the choice count.
    pub fn custom(mut self, custom: bool) -> Self {
        self.custom = custom;
        self
    }

    /// Text of the custom choice; the default is "Custom".
    pub fn custom_label(mut self, label: impl Into<String>) -> Self {
        self.custom_label = Some(label.into());
        self
    }

    /// Short side in pixels used for the size beside the label; `0` keeps the
    /// default of 1080, negative hides the size.
    pub fn base(mut self, base: i32) -> Self {
        self.base = base;
        self
    }

    /// Text at the right of the label instead of the size.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }
}

/// Options for `option_action`. Mirrors `cui_option_action_opts`.
#[derive(Default)]
pub struct OptionActionOpts {
    tooltip: Option<String>,
    action_on: bool,
    action_disabled: bool,
    value: Option<String>,
    plain: bool,
}

impl OptionActionOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Shows the action button pressed.
    pub fn action_on(mut self, action_on: bool) -> Self {
        self.action_on = action_on;
        self
    }

    pub fn action_disabled(mut self, action_disabled: bool) -> Self {
        self.action_disabled = action_disabled;
        self
    }

    /// Text at the right of the label.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }
}

/// Options for `seed_field`. Mirrors `cui_seed_field_opts`.
#[derive(Default)]
pub struct SeedFieldOpts {
    value: Option<String>,
    random_text: Option<String>,
    fixed_text: Option<String>,
    plain: bool,
}

impl SeedFieldOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Text at the right of the label.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The mode word while unlocked; the default is "random".
    pub fn random_text(mut self, text: impl Into<String>) -> Self {
        self.random_text = Some(text.into());
        self
    }

    /// The mode word while locked; the default is "fixed".
    pub fn fixed_text(mut self, text: impl Into<String>) -> Self {
        self.fixed_text = Some(text.into());
        self
    }

    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }
}

impl Ui<'_> {
    /// A large toggle with an icon, a label and a state line.
    pub fn control_tile(&mut self, label: &str, on: &mut bool, opts: ControlTileOpts) -> bool {
        let mut raw: sys::cui_tile_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.detail = self.opt_str(opts.detail.as_deref());
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        raw.wide = opts.wide;
        let label = self.arena.cstr(label);
        // SAFETY: every string lives in the frame arena and `on` is the caller's.
        unsafe { sys::cui_control_tile_ex(self.raw, label, on, &raw) }
    }

    /// A round button that fans out `actions`; returns the chosen index.
    pub fn speed_dial(
        &mut self,
        id: &str,
        actions: &[SpeedAction],
        opts: SpeedDialOpts,
    ) -> Option<usize> {
        let mut raw_actions = Vec::with_capacity(actions.len());
        for action in actions {
            let mut entry: sys::cui_speed_action = unsafe { mem::zeroed() };
            entry.icon = self.opt_str(action.icon.as_deref());
            entry.label = self.opt_str(action.label.as_deref());
            raw_actions.push(entry);
        }
        let mut raw: sys::cui_speed_dial_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.placement = opts.placement.raw();
        raw.tooltip = self.opt_str(opts.tooltip.as_deref());
        let id = self.arena.cstr(id);
        // SAFETY: the actions and their strings live in the frame arena.
        let picked = unsafe {
            sys::cui_speed_dial_ex(
                self.raw,
                id,
                raw_actions.as_ptr(),
                raw_actions.len() as i32,
                &raw,
            )
        };
        usize::try_from(picked).ok()
    }

    /// A clock face; drag the hand to set the hour, then the minutes.
    pub fn time_dial(&mut self, id: &str, hour: &mut i32, minute: &mut i32, size: f32) -> bool {
        let id = self.arena.cstr(id);
        // SAFETY: the id lives in the frame arena and the two values are the caller's.
        unsafe { sys::cui_time_dial(self.raw, id, hour, minute, size) }
    }

    /// A joined row of colour swatches; a click locks one and shuffle recolours
    /// the unlocked ones. `seed` is the caller's shuffle state.
    pub fn palette_strip(
        &mut self,
        label: &str,
        colors: &mut [Color],
        locked: &mut [bool],
        seed: Option<&mut u32>,
        opts: PaletteStripOpts,
    ) -> WellEvent {
        let count = colors.len().min(locked.len());
        let mut raw_colors: Vec<sys::cui_color> = colors.iter().take(count).map(|c| c.0).collect();
        let mut raw: sys::cui_palette_strip_opts = unsafe { mem::zeroed() };
        raw.value = self.opt_str(opts.value.as_deref());
        raw.no_shuffle = opts.no_shuffle;
        raw.height = opts.height;
        raw.plain = opts.plain;
        if let Some(seed) = seed {
            raw.seed = seed;
        }
        let label = self.arena.cstr(label);
        // SAFETY: the arrays and strings outlive the call; the colours are copied back.
        let flags = unsafe {
            sys::cui_palette_strip_ex(
                self.raw,
                label,
                raw_colors.as_mut_ptr(),
                locked.as_mut_ptr(),
                count as i32,
                &raw,
            )
        };
        for (color, raw_color) in colors.iter_mut().zip(raw_colors) {
            color.0 = raw_color;
        }
        WellEvent::from_raw(flags)
    }

    /// Rectangles of their own proportions, one per choice.
    pub fn aspect_picker(&mut self, label: &str, index: &mut i32, opts: AspectPickerOpts) -> bool {
        let mut raw_ratios = Vec::with_capacity(opts.ratios.len());
        for aspect in &opts.ratios {
            let mut entry: sys::cui_aspect = unsafe { mem::zeroed() };
            entry.w = aspect.w;
            entry.h = aspect.h;
            entry.label = self.opt_str(aspect.label.as_deref());
            raw_ratios.push(entry);
        }
        let mut raw: sys::cui_aspect_picker_opts = unsafe { mem::zeroed() };
        if !raw_ratios.is_empty() {
            raw.ratios = raw_ratios.as_ptr();
            raw.count = raw_ratios.len() as i32;
        }
        raw.custom = opts.custom;
        raw.custom_label = self.opt_str(opts.custom_label.as_deref());
        raw.base = opts.base;
        raw.value = self.opt_str(opts.value.as_deref());
        raw.plain = opts.plain;
        let label = self.arena.cstr(label);
        // SAFETY: the choices and their labels live in the frame arena.
        unsafe { sys::cui_aspect_picker_ex(self.raw, label, index, &raw) }
    }

    /// A compact segmented choice and the icon button of the action it feeds.
    pub fn option_action(
        &mut self,
        label: &str,
        items: &[&str],
        index: &mut i32,
        icon: &str,
        opts: OptionActionOpts,
    ) -> WellEvent {
        let items = self.cstr_array(items);
        let mut raw: sys::cui_option_action_opts = unsafe { mem::zeroed() };
        raw.tooltip = self.opt_str(opts.tooltip.as_deref());
        raw.action_on = opts.action_on;
        raw.action_disabled = opts.action_disabled;
        raw.value = self.opt_str(opts.value.as_deref());
        raw.plain = opts.plain;
        let label = self.arena.cstr(label);
        let icon = self.arena.cstr(icon);
        // SAFETY: the items, label and icon live in the frame arena.
        let flags = unsafe {
            sys::cui_option_action_ex(
                self.raw,
                label,
                items.as_ptr(),
                items.len() as i32,
                index,
                icon,
                &raw,
            )
        };
        WellEvent::from_raw(flags)
    }

    /// A random seed with a dice to roll a new one and a lock to keep it.
    pub fn seed_field(
        &mut self,
        label: &str,
        seed: &mut u32,
        locked: &mut bool,
        opts: SeedFieldOpts,
    ) -> WellEvent {
        let mut raw: sys::cui_seed_field_opts = unsafe { mem::zeroed() };
        raw.value = self.opt_str(opts.value.as_deref());
        raw.random_text = self.opt_str(opts.random_text.as_deref());
        raw.fixed_text = self.opt_str(opts.fixed_text.as_deref());
        raw.plain = opts.plain;
        let label = self.arena.cstr(label);
        // SAFETY: every string lives in the frame arena and the seed and lock are the caller's.
        let flags = unsafe { sys::cui_seed_field_ex(self.raw, label, seed, locked, &raw) };
        WellEvent::from_raw(flags)
    }
}
