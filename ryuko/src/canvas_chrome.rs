use std::ffi::c_int;
use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::feedback::Tone;
use crate::font::Font;
use crate::nodes::NodeView;
use crate::plots::AxisUnits;
use crate::ui::{Size, Ui};

fn some_index(value: c_int) -> Option<usize> {
    usize::try_from(value).ok()
}

/// Options for `event_track`. Mirrors `cui_event_track_opts`.
#[derive(Default)]
pub struct EventTrackOpts {
    width: Option<Size>,
    step: f64,
    units: AxisUnits,
    format: Option<String>,
    label_step: f64,
    no_add: bool,
    no_remove: bool,
    no_axis: bool,
    min: f64,
    max: f64,
}

impl EventTrackOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// Events snap to multiples of this from `min`; `0.0` does not snap.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    pub fn units(mut self, units: AxisUnits) -> Self {
        self.units = units;
        self
    }

    /// Labels with `AxisUnits::Number`; the default is `"%g"`.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Spacing of the axis labels; `0.0` picks one that fits.
    pub fn label_step(mut self, label_step: f64) -> Self {
        self.label_step = label_step;
        self
    }

    /// Clicks and Enter do not add events.
    pub fn no_add(mut self, no_add: bool) -> Self {
        self.no_add = no_add;
        self
    }

    /// Double-clicks and Delete do not remove events.
    pub fn no_remove(mut self, no_remove: bool) -> Self {
        self.no_remove = no_remove;
        self
    }

    /// Hides the axis labels under the dots.
    pub fn no_axis(mut self, no_axis: bool) -> Self {
        self.no_axis = no_axis;
        self
    }

    /// The time range the track covers.
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }
}

/// What an event track did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventTrackResult {
    pub changed: bool,
    pub added: Option<usize>,
    pub removed: Option<usize>,
    pub selected: Option<usize>,
    pub dragging: bool,
}

/// Alignment of a text selection. Mirrors `cui_format_align`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FormatAlign {
    #[default]
    Left,
    Center,
    Right,
    Justify,
}

impl FormatAlign {
    fn raw(self) -> sys::cui_format_align {
        match self {
            FormatAlign::Left => sys::cui_format_align_CUI_FORMAT_ALIGN_LEFT,
            FormatAlign::Center => sys::cui_format_align_CUI_FORMAT_ALIGN_CENTER,
            FormatAlign::Right => sys::cui_format_align_CUI_FORMAT_ALIGN_RIGHT,
            FormatAlign::Justify => sys::cui_format_align_CUI_FORMAT_ALIGN_JUSTIFY,
        }
    }
}

/// List kind of a text selection. Mirrors `cui_format_list`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FormatList {
    #[default]
    None,
    Bullets,
    Numbers,
    Checks,
}

impl FormatList {
    fn raw(self) -> sys::cui_format_list {
        match self {
            FormatList::None => sys::cui_format_list_CUI_FORMAT_LIST_NONE,
            FormatList::Bullets => sys::cui_format_list_CUI_FORMAT_LIST_BULLETS,
            FormatList::Numbers => sys::cui_format_list_CUI_FORMAT_LIST_NUMBERS,
            FormatList::Checks => sys::cui_format_list_CUI_FORMAT_LIST_CHECKS,
        }
    }
}

/// The format of a text selection the format bar edits. Mirrors
/// `cui_text_format`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Format {
    pub color: Tone,
    pub bold: bool,
    pub underline: bool,
    pub link: bool,
    pub style: i32,
    pub size: f32,
    pub align: FormatAlign,
    pub list: FormatList,
}

impl Default for Format {
    fn default() -> Self {
        Self {
            color: Tone::Neutral,
            bold: false,
            underline: false,
            link: false,
            style: 0,
            size: 16.0,
            align: FormatAlign::Left,
            list: FormatList::None,
        }
    }
}

/// One text style of the style menu. Mirrors `cui_text_style`.
pub struct TextStyle {
    name: Option<String>,
    size: f32,
    preview_size: f32,
    font: Font,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            name: None,
            size: 0.0,
            preview_size: 0.0,
            font: Font::NONE,
        }
    }
}

impl TextStyle {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            size: 0.0,
            preview_size: 0.0,
            font: Font::NONE,
        }
    }

    /// The size it sets in the document, shown in the readout.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The size of its name in the menu, in points.
    pub fn preview_size(mut self, preview_size: f32) -> Self {
        self.preview_size = preview_size;
        self
    }

    pub fn font(mut self, font: Font) -> Self {
        self.font = font;
        self
    }
}

/// Options for `format_bar`. Mirrors `cui_format_bar_opts`.
#[derive(Default)]
pub struct FormatBarOpts {
    styles: Vec<TextStyle>,
    colors: Vec<Tone>,
    footer: Option<String>,
    footer_keys: Option<String>,
    delete_question: Option<String>,
    no_delete: bool,
    no_more: bool,
}

impl FormatBarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The styles of the menu; empty keeps Header, Title, Subtitle and Normal text.
    pub fn styles(mut self, styles: impl IntoIterator<Item = TextStyle>) -> Self {
        self.styles = styles.into_iter().collect();
        self
    }

    /// The colour grid; empty keeps eight tones, the text colour first.
    pub fn colors(mut self, colors: impl IntoIterator<Item = Tone>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// A muted line under the styles; the default is "Text options".
    pub fn footer(mut self, footer: impl Into<String>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Keycaps beside the footer; the default is "Ctrl Alt 0".
    pub fn footer_keys(mut self, keys: impl Into<String>) -> Self {
        self.footer_keys = Some(keys.into());
        self
    }

    pub fn delete_question(mut self, question: impl Into<String>) -> Self {
        self.delete_question = Some(question.into());
        self
    }

    pub fn no_delete(mut self, no_delete: bool) -> Self {
        self.no_delete = no_delete;
        self
    }

    pub fn no_more(mut self, no_more: bool) -> Self {
        self.no_more = no_more;
        self
    }
}

/// What the format bar did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormatEvent {
    pub changed: bool,
    pub link: bool,
    pub delete: bool,
    pub more: bool,
}

impl FormatEvent {
    fn from_raw(flags: c_int) -> Self {
        Self {
            changed: flags & sys::CUI_FORMAT_CHANGED != 0,
            link: flags & sys::CUI_FORMAT_LINK != 0,
            delete: flags & sys::CUI_FORMAT_DELETE != 0,
            more: flags & sys::CUI_FORMAT_MORE != 0,
        }
    }
}

/// A toggle on the canvas rail. Mirrors `cui_canvas_toggle`.
pub struct CanvasToggle<'a> {
    icon: Option<String>,
    label: Option<String>,
    on: &'a mut bool,
}

impl<'a> CanvasToggle<'a> {
    /// `on` is flipped on click and shown pressed while true.
    pub fn new(on: &'a mut bool) -> Self {
        Self {
            icon: None,
            label: None,
            on,
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The tooltip.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Options for `canvas_controls`. Mirrors `cui_canvas_controls_opts`.
#[derive(Default)]
pub struct CanvasControlsOpts<'a> {
    steps: Vec<f32>,
    content: Option<(f32, f32, f32, f32)>,
    toggles: Vec<CanvasToggle<'a>>,
    no_fit: bool,
    start_side: bool,
}

impl<'a> CanvasControlsOpts<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Zoom presets, ascending; empty keeps 25% to 400%.
    pub fn steps(mut self, steps: impl IntoIterator<Item = f32>) -> Self {
        self.steps = steps.into_iter().collect();
        self
    }

    /// The content's bounds in canvas points, as `(x, y, w, h)`, for fit.
    pub fn content(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.content = Some((x, y, w, h));
        self
    }

    pub fn toggles(mut self, toggles: impl IntoIterator<Item = CanvasToggle<'a>>) -> Self {
        self.toggles = toggles.into_iter().collect();
        self
    }

    /// Leaves out the fit button.
    pub fn no_fit(mut self, no_fit: bool) -> Self {
        self.no_fit = no_fit;
        self
    }

    /// Puts the rail at the start edge.
    pub fn start_side(mut self, start_side: bool) -> Self {
        self.start_side = start_side;
        self
    }
}

/// What the canvas rail did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CanvasEvent {
    pub zoomed: bool,
    pub fit: bool,
    pub toggled: bool,
}

impl CanvasEvent {
    fn from_raw(flags: c_int) -> Self {
        Self {
            zoomed: flags & sys::CUI_CANVAS_ZOOMED != 0,
            fit: flags & sys::CUI_CANVAS_FIT != 0,
            toggled: flags & sys::CUI_CANVAS_TOGGLED != 0,
        }
    }
}

/// Options for `selection_ring`. Mirrors `cui_selection_ring_opts`.
#[derive(Default)]
pub struct SelectionRingOpts {
    name: Option<String>,
    radius: f32,
}

impl SelectionRingOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// A small flag at the top end corner.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Corner radius; `0.0` follows the component's corners.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

/// One action of a selection bar. Mirrors `cui_selection_action`.
pub struct SelectionAction {
    icon: Option<String>,
    label: Option<String>,
    tone: Tone,
}

impl SelectionAction {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            icon: None,
            label: Some(label.into()),
            tone: Tone::Neutral,
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// `Tone::Danger` for a destructive action.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// Options for `selection_bar`. Mirrors `cui_selection_bar_opts`.
#[derive(Default)]
pub struct SelectionBarOpts {
    count_format: Option<String>,
    no_escape: bool,
}

impl SelectionBarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The default is `"%d selected"`.
    pub fn count_format(mut self, format: impl Into<String>) -> Self {
        self.count_format = Some(format.into());
        self
    }

    /// Esc no longer clears the selection.
    pub fn no_escape(mut self, no_escape: bool) -> Self {
        self.no_escape = no_escape;
        self
    }
}

/// What a selection bar reported this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectionBarResult {
    pub action: Option<usize>,
    pub cleared: bool,
}

impl Ui<'_> {
    /// Moments on a time axis that drag along it; the track keeps `times` sorted
    /// and never grows it past its length.
    pub fn event_track(
        &mut self,
        id: &str,
        times: &mut [f64],
        count: &mut usize,
        selected: Option<&mut i32>,
        opts: EventTrackOpts,
    ) -> EventTrackResult {
        let mut raw: sys::cui_event_track_opts = unsafe { mem::zeroed() };
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        raw.step = opts.step;
        raw.units = opts.units.raw();
        raw.format = self.opt_str(opts.format.as_deref());
        raw.label_step = opts.label_step;
        raw.no_add = opts.no_add;
        raw.no_remove = opts.no_remove;
        raw.no_axis = opts.no_axis;
        if let Some(selected) = selected {
            raw.selected = selected;
        }
        let mut count_raw = *count as c_int;
        let id = self.arena.cstr(id);
        // SAFETY: the times array is the caller's and `selected` outlives the call.
        let result = unsafe {
            sys::cui_event_track_ex(
                self.raw,
                id,
                times.as_mut_ptr(),
                &mut count_raw,
                times.len() as c_int,
                opts.min,
                opts.max,
                &raw,
            )
        };
        *count = count_raw.max(0) as usize;
        EventTrackResult {
            changed: result.changed,
            added: some_index(result.added),
            removed: some_index(result.removed),
            selected: some_index(result.selected),
            dragging: result.dragging,
        }
    }

    /// A floating bar that edits the format of a text selection.
    pub fn format_bar(
        &mut self,
        id: &str,
        format: &mut Format,
        opts: FormatBarOpts,
    ) -> FormatEvent {
        let mut raw: sys::cui_format_bar_opts = unsafe { mem::zeroed() };
        let mut styles = Vec::with_capacity(opts.styles.len());
        for style in &opts.styles {
            let mut entry: sys::cui_text_style = unsafe { mem::zeroed() };
            entry.name = self.opt_str(style.name.as_deref());
            entry.size = style.size;
            entry.preview_size = style.preview_size;
            entry.font = style.font.0;
            styles.push(entry);
        }
        if !styles.is_empty() {
            raw.styles = styles.as_ptr();
            raw.style_count = styles.len() as c_int;
        }
        let colors: Vec<sys::cui_tone> = opts.colors.iter().map(|tone| tone.raw()).collect();
        if !colors.is_empty() {
            raw.colors = colors.as_ptr();
            raw.color_count = colors.len() as c_int;
        }
        raw.footer = self.opt_str(opts.footer.as_deref());
        raw.footer_keys = self.opt_str(opts.footer_keys.as_deref());
        raw.delete_question = self.opt_str(opts.delete_question.as_deref());
        raw.no_delete = opts.no_delete;
        raw.no_more = opts.no_more;
        let mut value = sys::cui_text_format {
            color: format.color.raw(),
            bold: format.bold,
            underline: format.underline,
            link: format.link,
            style: format.style,
            size: format.size,
            align: format.align.raw(),
            list: format.list.raw(),
        };
        let id = self.arena.cstr(id);
        // SAFETY: the styles, colours and strings live in the frame arena.
        let flags = unsafe { sys::cui_format_bar_ex(self.raw, id, &mut value, &raw) };
        format.color = tone_from_raw(value.color);
        format.bold = value.bold;
        format.underline = value.underline;
        format.link = value.link;
        format.style = value.style;
        format.size = value.size;
        format.align = align_from_raw(value.align);
        format.list = list_from_raw(value.list);
        FormatEvent::from_raw(flags)
    }

    /// A floating rail of zoom controls over the previous component.
    pub fn canvas_controls(
        &mut self,
        id: &str,
        view: &mut NodeView,
        mut opts: CanvasControlsOpts<'_>,
    ) -> CanvasEvent {
        let mut raw: sys::cui_canvas_controls_opts = unsafe { mem::zeroed() };
        if !opts.steps.is_empty() {
            raw.steps = opts.steps.as_ptr();
            raw.step_count = opts.steps.len() as c_int;
        }
        if let Some((x, y, w, h)) = opts.content {
            raw.content = sys::cui_rect { x, y, w, h };
        }
        let mut toggles = Vec::with_capacity(opts.toggles.len());
        for toggle in &mut opts.toggles {
            let mut entry: sys::cui_canvas_toggle = unsafe { mem::zeroed() };
            entry.icon = self.opt_str(toggle.icon.as_deref());
            entry.label = self.opt_str(toggle.label.as_deref());
            entry.on = toggle.on;
            toggles.push(entry);
        }
        if !toggles.is_empty() {
            raw.toggles = toggles.as_ptr();
            raw.toggle_count = toggles.len() as c_int;
        }
        raw.no_fit = opts.no_fit;
        raw.start_side = opts.start_side;
        let mut raw_view = sys::cui_node_view {
            x: view.x,
            y: view.y,
            zoom: view.zoom,
        };
        let id = self.arena.cstr(id);
        // SAFETY: the steps, toggles and their strings live in the frame arena.
        let flags = unsafe { sys::cui_canvas_controls_ex(self.raw, id, &mut raw_view, &raw) };
        view.x = raw_view.x;
        view.y = raw_view.y;
        view.zoom = raw_view.zoom;
        CanvasEvent::from_raw(flags)
    }

    /// A ring in someone's colour around the previous component.
    pub fn selection_ring(&mut self, color: Color, opts: SelectionRingOpts) {
        let mut raw: sys::cui_selection_ring_opts = unsafe { mem::zeroed() };
        raw.name = self.opt_str(opts.name.as_deref());
        raw.radius = opts.radius;
        // SAFETY: the name lives in the frame arena.
        unsafe { sys::cui_selection_ring_ex(self.raw, color.0, &raw) };
    }

    /// A floating bar under the previous component while something is selected.
    pub fn selection_bar(
        &mut self,
        id: &str,
        count: i32,
        actions: &[SelectionAction],
        selected: Option<&mut [bool]>,
        opts: SelectionBarOpts,
    ) -> SelectionBarResult {
        let mut raw: sys::cui_selection_bar_opts = unsafe { mem::zeroed() };
        raw.count_format = self.opt_str(opts.count_format.as_deref());
        raw.no_escape = opts.no_escape;
        let mut raw_actions = Vec::with_capacity(actions.len());
        for action in actions {
            let mut entry: sys::cui_selection_action = unsafe { mem::zeroed() };
            entry.icon = self.opt_str(action.icon.as_deref());
            entry.label = self.opt_str(action.label.as_deref());
            entry.tone = action.tone.raw();
            raw_actions.push(entry);
        }
        if let Some(selected) = selected {
            raw.selected = selected.as_mut_ptr();
            raw.item_count = selected.len() as c_int;
        }
        let id = self.arena.cstr(id);
        // SAFETY: the actions and their strings live in the frame arena.
        let picked = unsafe {
            sys::cui_selection_bar_ex(
                self.raw,
                id,
                count,
                raw_actions.as_ptr(),
                raw_actions.len() as c_int,
                &raw,
            )
        };
        SelectionBarResult {
            action: some_index(picked),
            cleared: picked == sys::CUI_SELECTION_CLEARED,
        }
    }
}

fn tone_from_raw(value: sys::cui_tone) -> Tone {
    match value {
        sys::cui_tone_CUI_TONE_INFO => Tone::Info,
        sys::cui_tone_CUI_TONE_SUCCESS => Tone::Success,
        sys::cui_tone_CUI_TONE_WARNING => Tone::Warning,
        sys::cui_tone_CUI_TONE_DANGER => Tone::Danger,
        sys::cui_tone_CUI_TONE_VIOLET => Tone::Violet,
        sys::cui_tone_CUI_TONE_TEAL => Tone::Teal,
        sys::cui_tone_CUI_TONE_ROSE => Tone::Rose,
        sys::cui_tone_CUI_TONE_ACCENT => Tone::Accent,
        _ => Tone::Neutral,
    }
}

fn align_from_raw(value: sys::cui_format_align) -> FormatAlign {
    match value {
        sys::cui_format_align_CUI_FORMAT_ALIGN_CENTER => FormatAlign::Center,
        sys::cui_format_align_CUI_FORMAT_ALIGN_RIGHT => FormatAlign::Right,
        sys::cui_format_align_CUI_FORMAT_ALIGN_JUSTIFY => FormatAlign::Justify,
        _ => FormatAlign::Left,
    }
}

fn list_from_raw(value: sys::cui_format_list) -> FormatList {
    match value {
        sys::cui_format_list_CUI_FORMAT_LIST_BULLETS => FormatList::Bullets,
        sys::cui_format_list_CUI_FORMAT_LIST_NUMBERS => FormatList::Numbers,
        sys::cui_format_list_CUI_FORMAT_LIST_CHECKS => FormatList::Checks,
        _ => FormatList::None,
    }
}
