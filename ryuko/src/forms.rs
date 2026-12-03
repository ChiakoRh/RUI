use std::ffi::{c_char, CStr};
use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::font::FontRole;
use crate::input::{Key, KeyCombo, Mods};
use crate::nav::EndGuard;
use crate::ui::{ControlSize, Size, Ui};

/// Options for `checkbox`. Mirrors `cui_check_opts`.
#[derive(Clone, Debug, Default)]
pub struct CheckOpts {
    description: Option<String>,
    disabled: bool,
    indeterminate: bool,
}

impl CheckOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }
}

/// Options for `slider`. Mirrors `cui_slider_opts`.
#[derive(Clone, Debug, Default)]
pub struct SliderOpts {
    step: f32,
    show_value: bool,
    format: Option<String>,
    disabled: bool,
    width: Size,
}

impl SliderOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// `0.0` is continuous.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// printf format for the value, e.g. `"%.1f"`.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// Options for `histogram_slider`. Mirrors `cui_histogram_opts`.
#[derive(Clone, Debug, Default)]
pub struct HistogramOpts {
    height: f32,
    format: Option<String>,
}

impl HistogramOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Height of the bars in points; `0.0` uses 56.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// printf format for the range readout, e.g. `"%.0f"`.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }
}

/// Options for `input` and `textarea`. Mirrors `cui_input_opts`.
#[derive(Clone, Debug, Default)]
pub struct InputOpts {
    label: Option<String>,
    placeholder: Option<String>,
    hint: Option<String>,
    error: Option<String>,
    password: bool,
    disabled: bool,
    clearable: bool,
    read_only: bool,
    size: ControlSize,
    width: Size,
    height: f32,
}

impl InputOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Textarea height in points; negative fills the space.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// Options for `select`. Mirrors `cui_select_opts`.
#[derive(Clone, Debug, Default)]
pub struct SelectOpts {
    label: Option<String>,
    placeholder: Option<String>,
    searchable: bool,
    disabled: bool,
    width: Size,
}

impl SelectOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// What `input` and `textarea` report for one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputResult {
    pub changed: bool,
    pub submitted: bool,
    pub focused: bool,
    pub blurred: bool,
}

impl InputResult {
    fn from_flags(flags: i32) -> Self {
        Self {
            changed: flags & sys::CUI_CHANGED != 0,
            submitted: flags & sys::CUI_SUBMITTED != 0,
            focused: flags & sys::CUI_FOCUSED != 0,
            blurred: flags & sys::CUI_BLURRED != 0,
        }
    }
}

/// The text of an `input` or `textarea`: a NUL-terminated, fixed-capacity buffer.
pub struct TextBuffer {
    pub(crate) bytes: Vec<u8>,
}

impl TextBuffer {
    pub fn new(text: &str) -> Self {
        Self::with_capacity(text, 256)
    }

    /// `cap` is the whole buffer, including the terminating NUL.
    pub fn with_capacity(text: &str, cap: usize) -> Self {
        let cap = cap.max(2);
        // Fully zeroed: CUI may write anywhere below `cap`, and every byte read back is initialized.
        let mut bytes = vec![0u8; cap];
        let mut used = 0;
        for ch in text.chars() {
            let mut encoded = [0u8; 4];
            let encoded = ch.encode_utf8(&mut encoded).as_bytes();
            if used + encoded.len() >= cap {
                break;
            }
            bytes[used..used + encoded.len()].copy_from_slice(encoded);
            used += encoded.len();
        }
        Self { bytes }
    }

    pub fn as_str(&self) -> &str {
        // CUI keeps the buffer NUL-terminated; scan stops at the first NUL either way.
        match CStr::from_bytes_until_nul(&self.bytes) {
            Ok(text) => text.to_str().unwrap_or(""),
            Err(_) => "",
        }
    }

    pub fn set(&mut self, text: &str) {
        let cap = self.bytes.len();
        *self = Self::with_capacity(text, cap);
    }

    pub fn clear(&mut self) {
        self.bytes.fill(0);
    }

    /// The buffer for CUI to edit in place: NUL-terminated bytes and their capacity.
    pub(crate) fn raw(&mut self) -> (*mut std::ffi::c_char, usize) {
        (self.bytes.as_mut_ptr().cast(), self.bytes.len())
    }
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::new("")
    }
}

impl std::fmt::Debug for TextBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TextBuffer").field(&self.as_str()).finish()
    }
}

impl<'a> Ui<'a> {
    /// A checkbox with an optional description; returns true when it is toggled.
    pub fn checkbox(&mut self, label: &str, value: &mut bool, opts: CheckOpts) -> bool {
        let mut raw: sys::cui_check_opts = unsafe { mem::zeroed() };
        raw.description = self.opt_str(opts.description.as_deref());
        raw.disabled = opts.disabled;
        raw.indeterminate = opts.indeterminate;
        let label = self.arena.cstr(label);
        unsafe { sys::cui_checkbox_ex(self.raw, label, value, &raw) }
    }

    /// One radio in a group; writes `option` into `value` and returns true when
    /// this frame selects it.
    pub fn radio(&mut self, label: &str, value: &mut i32, option: i32, opts: CheckOpts) -> bool {
        let mut raw: sys::cui_check_opts = unsafe { mem::zeroed() };
        raw.description = self.opt_str(opts.description.as_deref());
        raw.disabled = opts.disabled;
        raw.indeterminate = opts.indeterminate;
        let label = self.arena.cstr(label);
        unsafe { sys::cui_radio_ex(self.raw, label, value, option, &raw) }
    }

    pub fn radio_group(&mut self, id: &str, items: &[&str], index: &mut i32) -> bool {
        let items = self.cstr_array(items);
        let id = self.arena.cstr(id);
        unsafe { sys::cui_radio_group(self.raw, id, items.as_ptr(), items.len() as i32, index) }
    }

    /// A slider over `min..=max`; returns true while the value is changing.
    pub fn slider(
        &mut self,
        label: &str,
        value: &mut f32,
        min: f32,
        max: f32,
        opts: SliderOpts,
    ) -> bool {
        let mut raw: sys::cui_slider_opts = unsafe { mem::zeroed() };
        raw.step = opts.step;
        raw.show_value = opts.show_value;
        raw.format = self.opt_str(opts.format.as_deref());
        raw.disabled = opts.disabled;
        raw.width = opts.width.raw();
        let label = self.arena.cstr(label);
        unsafe { sys::cui_slider_ex(self.raw, label, value, min, max, &raw) }
    }

    /// A range slider over a histogram of the values it filters; returns true on
    /// the frame the range changes.
    #[allow(clippy::too_many_arguments)] // mirrors the C signature: label, bins, lo, hi, min, max, opts
    pub fn histogram_slider(
        &mut self,
        label: &str,
        bins: &[f32],
        lo: &mut f32,
        hi: &mut f32,
        min: f32,
        max: f32,
        opts: HistogramOpts,
    ) -> bool {
        let mut raw: sys::cui_histogram_opts = unsafe { mem::zeroed() };
        raw.height = opts.height;
        raw.format = self.opt_str(opts.format.as_deref());
        let label = self.arena.cstr(label);
        unsafe {
            sys::cui_histogram_slider_ex(
                self.raw,
                label,
                bins.as_ptr(),
                bins.len() as i32,
                lo,
                hi,
                min,
                max,
                &raw,
            )
        }
    }

    /// A single-line text field. The caller owns the buffer; CUI edits it in
    /// place and the returned flags say what happened.
    pub fn input(&mut self, id: &str, buffer: &mut TextBuffer, opts: InputOpts) -> InputResult {
        let raw = self.input_opts(opts);
        let id = self.arena.cstr(id);
        let flags = unsafe {
            sys::cui_input_ex(
                self.raw,
                id,
                buffer.bytes.as_mut_ptr().cast::<c_char>(),
                buffer.bytes.len(),
                &raw,
            )
        };
        InputResult::from_flags(flags)
    }

    /// A multi-line text field with the same buffer contract as [`Ui::input`].
    pub fn textarea(&mut self, id: &str, buffer: &mut TextBuffer, opts: InputOpts) -> InputResult {
        let raw = self.input_opts(opts);
        let id = self.arena.cstr(id);
        let flags = unsafe {
            sys::cui_textarea_ex(
                self.raw,
                id,
                buffer.bytes.as_mut_ptr().cast::<c_char>(),
                buffer.bytes.len(),
                &raw,
            )
        };
        InputResult::from_flags(flags)
    }

    /// A dropdown over `items`; writes the chosen index into `index` and returns
    /// true when it changes.
    pub fn select(&mut self, id: &str, items: &[&str], index: &mut i32, opts: SelectOpts) -> bool {
        let mut raw: sys::cui_select_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.searchable = opts.searchable;
        raw.disabled = opts.disabled;
        raw.width = opts.width.raw();
        let items = self.cstr_array(items);
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_select_ex(
                self.raw,
                id,
                items.as_ptr(),
                items.len() as i32,
                index,
                &raw,
            )
        }
    }

    fn input_opts(&mut self, opts: InputOpts) -> sys::cui_input_opts {
        let mut raw: sys::cui_input_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.hint = self.opt_str(opts.hint.as_deref());
        raw.error = self.opt_str(opts.error.as_deref());
        raw.password = opts.password;
        raw.disabled = opts.disabled;
        raw.clearable = opts.clearable;
        raw.read_only = opts.read_only;
        raw.size = opts.size.raw();
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw
    }

    /// A bounded number field; returns true when the value changed.
    pub fn number(
        &mut self,
        id: &str,
        value: &mut f64,
        min: f64,
        max: f64,
        opts: NumberOpts,
    ) -> bool {
        let mut raw: sys::cui_number_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.step = opts.step;
        raw.decimals = opts.decimals;
        raw.disabled = opts.disabled;
        raw.width = opts.width.raw();
        raw.suffix = self.opt_str(opts.suffix.as_deref());
        let id = self.arena.cstr(id);
        unsafe { sys::cui_number_ex(self.raw, id, value, min, max, &raw) }
    }

    /// A date picker; returns true when the date changed.
    pub fn date_picker(&mut self, id: &str, value: &mut Date, opts: DateOpts) -> bool {
        let mut raw: sys::cui_date_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.width = opts.width.raw();
        let mut date: sys::cui_date = (*value).into();
        let id = self.arena.cstr(id);
        let changed = unsafe { sys::cui_date_picker_ex(self.raw, id, &mut date, &raw) };
        *value = date.into();
        changed
    }

    /// A month calendar; returns true when the selected day changed.
    pub fn calendar(&mut self, id: &str, value: &mut Date) -> bool {
        let mut date: sys::cui_date = (*value).into();
        let id = self.arena.cstr(id);
        let changed = unsafe { sys::cui_calendar(self.raw, id, &mut date) };
        *value = date.into();
        changed
    }

    /// A color swatch picker; returns true when the color changed.
    pub fn color_picker(&mut self, id: &str, value: &mut Color) -> bool {
        let mut raw = value.0;
        let id = self.arena.cstr(id);
        let changed = unsafe { sys::cui_color_picker(self.raw, id, &mut raw) };
        *value = Color(raw);
        changed
    }

    /// A password strength meter from 0 (weak) to 4 (strong).
    pub fn password_strength(&mut self, password: &str) -> i32 {
        let password = self.arena.cstr(password);
        unsafe { sys::cui_password_strength(self.raw, password) }
    }

    /// A field that records a key combination on click; Backspace clears it and
    /// Esc cancels. Returns true when the combination changed.
    pub fn shortcut_recorder(
        &mut self,
        id: &str,
        combo: &mut KeyCombo,
        opts: ShortcutRecorderOpts,
    ) -> bool {
        let mut raw: sys::cui_shortcut_recorder_opts = unsafe { mem::zeroed() };
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.width = opts.width.raw();
        let mut value = combo.raw();
        let id = self.arena.cstr(id);
        let changed = unsafe { sys::cui_shortcut_recorder_ex(self.raw, id, &mut value, &raw) };
        *combo = KeyCombo::new(Mods(value.mods), Key::from_raw(value.key));
        changed
    }

    /// A labeled swatch and hex value that opens the color picker; returns true
    /// when the color changed.
    pub fn prop_color(&mut self, label: &str, value: &mut Color, opts: PropOpts) -> bool {
        let raw = self.prop_opts_raw(opts);
        let mut color = value.0;
        let label = self.arena.cstr(label);
        let changed = unsafe { sys::cui_prop_color_ex(self.raw, label, &mut color, &raw) };
        *value = Color(color);
        changed
    }

    /// A labeled float row; returns true when it changed.
    pub fn prop_float(&mut self, label: &str, value: &mut f32, opts: PropOpts) -> bool {
        let raw = self.prop_opts_raw(opts);
        let label = self.arena.cstr(label);
        unsafe { sys::cui_prop_float_ex(self.raw, label, value, &raw) }
    }

    /// A labeled integer row; returns true when it changed.
    pub fn prop_int(&mut self, label: &str, value: &mut i32, opts: PropOpts) -> bool {
        let raw = self.prop_opts_raw(opts);
        let label = self.arena.cstr(label);
        unsafe { sys::cui_prop_int_ex(self.raw, label, value, &raw) }
    }

    /// A labeled toggle row, a switch by default; returns true when toggled.
    pub fn prop_bool(&mut self, label: &str, value: &mut bool, opts: PropOpts) -> bool {
        let raw = self.prop_opts_raw(opts);
        let label = self.arena.cstr(label);
        unsafe { sys::cui_prop_bool_ex(self.raw, label, value, &raw) }
    }

    /// A labeled text row edited in place; returns true when it changed.
    pub fn prop_text(&mut self, label: &str, value: &mut TextBuffer, opts: PropOpts) -> bool {
        let raw = self.prop_opts_raw(opts);
        let label = self.arena.cstr(label);
        let (ptr, cap) = value.raw();
        unsafe { sys::cui_prop_text_ex(self.raw, label, ptr, cap, &raw) }
    }

    /// A labeled dropdown over `items`; returns true when the index changed.
    pub fn prop_enum(
        &mut self,
        label: &str,
        items: &[&str],
        index: &mut i32,
        opts: PropOpts,
    ) -> bool {
        let raw = self.prop_opts_raw(opts);
        let items: Vec<*const c_char> = items.iter().map(|item| self.arena.cstr(item)).collect();
        let label = self.arena.cstr(label);
        unsafe {
            sys::cui_prop_enum_ex(
                self.raw,
                label,
                items.as_ptr(),
                items.len() as i32,
                index,
                &raw,
            )
        }
    }

    /// A labeled row of 2, 3 or 4 number fields; returns true when any changed.
    pub fn prop_vec<const N: usize>(
        &mut self,
        label: &str,
        value: &mut [f32; N],
        opts: PropOpts,
    ) -> bool {
        assert!((2..=4).contains(&N), "prop_vec needs 2, 3 or 4 components");
        let raw = self.prop_opts_raw(opts);
        let label = self.arena.cstr(label);
        unsafe { sys::cui_prop_vec_ex(self.raw, label, value.as_mut_ptr(), N as i32, &raw) }
    }

    fn prop_opts_raw(&mut self, opts: PropOpts) -> sys::cui_prop_opts {
        let mut raw: sys::cui_prop_opts = unsafe { mem::zeroed() };
        raw.min = opts.min;
        raw.max = opts.max;
        raw.step = opts.step;
        raw.format = self.opt_str(opts.format.as_deref());
        raw.suffix = self.opt_str(opts.suffix.as_deref());
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.tooltip = self.opt_str(opts.tooltip.as_deref());
        raw.disabled = opts.disabled;
        raw.checkbox = opts.checkbox;
        raw
    }

    /// A toggleable chip; returns true when it is clicked.
    pub fn chip(&mut self, label: &str, selected: &mut bool, opts: ChipOpts) -> bool {
        let mut raw: sys::cui_chip_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.disabled = opts.disabled;
        let label = self.arena.cstr(label);
        unsafe { sys::cui_chip_ex(self.raw, label, selected, &raw) }
    }

    /// An in-place editable label. The caller owns the buffer, as with
    /// [`Ui::input`].
    pub fn inline_edit(
        &mut self,
        id: &str,
        buffer: &mut TextBuffer,
        opts: InlineEditOpts,
    ) -> InputResult {
        let mut raw: sys::cui_inline_edit_opts = unsafe { mem::zeroed() };
        raw.font = opts.font.raw();
        raw.size = opts.size;
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.width = opts.width.raw();
        let id = self.arena.cstr(id);
        let flags = unsafe {
            sys::cui_inline_edit_ex(
                self.raw,
                id,
                buffer.bytes.as_mut_ptr().cast::<c_char>(),
                buffer.bytes.len(),
                &raw,
            )
        };
        InputResult::from_flags(flags)
    }

    /// A money field; returns true when the value changed.
    pub fn money_input(&mut self, id: &str, value: &mut f64, opts: MoneyOpts) -> bool {
        let mut raw: sys::cui_money_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.symbol = self.opt_str(opts.symbol.as_deref());
        raw.code = self.opt_str(opts.code.as_deref());
        raw.decimals = opts.decimals;
        raw.width = opts.width.raw();
        raw.hint = self.opt_str(opts.hint.as_deref());
        let id = self.arena.cstr(id);
        unsafe { sys::cui_money_input_ex(self.raw, id, value, &raw) }
    }

    /// A dropdown of checkboxes; `selected` holds one flag per item and is
    /// written in place.
    pub fn multi_select(
        &mut self,
        id: &str,
        items: &[&str],
        selected: &mut [bool],
        opts: MultiSelectOpts,
    ) -> bool {
        assert!(
            selected.len() >= items.len(),
            "multi_select needs one flag per item"
        );
        let count = items.len() as i32;
        let mut raw: sys::cui_multi_select_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.searchable = opts.searchable;
        raw.max_chips = opts.max_chips;
        raw.width = opts.width.raw();
        let icons = self.icon_array(opts.icons.as_deref(), items.len());
        raw.icons = if opts.icons.is_some() {
            icons.as_ptr()
        } else {
            std::ptr::null()
        };
        let items = self.cstr_array(items);
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_multi_select_ex(
                self.raw,
                id,
                items.as_ptr(),
                count,
                selected.as_mut_ptr(),
                &raw,
            )
        }
    }

    /// A one-time-code field with `length` boxes; returns true when every box is
    /// filled. The buffer must hold at least `length + 1` bytes.
    pub fn otp_input(&mut self, id: &str, buffer: &mut TextBuffer, length: i32) -> bool {
        assert!(
            buffer.bytes.len() > length.max(0) as usize,
            "otp_input needs length + 1 bytes in the buffer"
        );
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_otp_input(
                self.raw,
                id,
                buffer.bytes.as_mut_ptr().cast::<c_char>(),
                length,
            )
        }
    }

    /// A row of selectable cards; writes the chosen index into `index`.
    pub fn radio_cards(
        &mut self,
        id: &str,
        choices: &[Choice],
        index: &mut i32,
        opts: RadioCardsOpts,
    ) -> bool {
        let mut raw: sys::cui_radio_cards_opts = unsafe { mem::zeroed() };
        raw.columns = opts.columns;
        let raw_choices: Vec<sys::cui_choice> = choices
            .iter()
            .map(|choice| sys::cui_choice {
                title: self.arena.cstr(&choice.title),
                description: self.opt_str(choice.description.as_deref()),
                icon: self.opt_str(choice.icon.as_deref()),
                badge: self.opt_str(choice.badge.as_deref()),
            })
            .collect();
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_radio_cards_ex(
                self.raw,
                id,
                raw_choices.as_ptr(),
                raw_choices.len() as i32,
                index,
                &raw,
            )
        }
    }

    /// A star rating over `0..=max`; returns true when the value changed.
    pub fn rating(&mut self, id: &str, value: &mut i32, max: i32) -> bool {
        let id = self.arena.cstr(id);
        unsafe { sys::cui_rating(self.raw, id, value, max) }
    }

    /// A search field with a leading icon and a clear button.
    pub fn search(&mut self, id: &str, buffer: &mut TextBuffer, opts: InputOpts) -> InputResult {
        let raw = self.input_opts(opts);
        let id = self.arena.cstr(id);
        let flags = unsafe {
            sys::cui_search_ex(
                self.raw,
                id,
                buffer.bytes.as_mut_ptr().cast::<c_char>(),
                buffer.bytes.len(),
                &raw,
            )
        };
        InputResult::from_flags(flags)
    }

    /// A segmented control over `items`; writes the chosen index into `index`.
    pub fn segmented(
        &mut self,
        id: &str,
        items: &[&str],
        index: &mut i32,
        opts: SegmentedOpts,
    ) -> bool {
        let mut raw: sys::cui_segmented_opts = unsafe { mem::zeroed() };
        raw.size = opts.size.raw();
        raw.full_width = opts.full_width;
        let icons = self.icon_array(opts.icons.as_deref(), items.len());
        raw.icons = if opts.icons.is_some() {
            icons.as_ptr()
        } else {
            std::ptr::null()
        };
        let items = self.cstr_array(items);
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_segmented_ex(
                self.raw,
                id,
                items.as_ptr(),
                items.len() as i32,
                index,
                &raw,
            )
        }
    }

    /// A tag field. The tags live comma separated in `buffer`.
    pub fn tag_input(&mut self, id: &str, buffer: &mut TextBuffer, opts: TagOpts) -> bool {
        let mut raw: sys::cui_tag_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.max_tags = opts.max_tags;
        raw.width = opts.width.raw();
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_tag_input_ex(
                self.raw,
                id,
                buffer.bytes.as_mut_ptr().cast::<c_char>(),
                buffer.bytes.len(),
                &raw,
            )
        }
    }

    /// An hour and minute field; `hour` stays 0..23. Returns true when the time
    /// changed.
    pub fn time_picker(
        &mut self,
        id: &str,
        hour: &mut i32,
        minute: &mut i32,
        opts: TimeOpts,
    ) -> bool {
        let mut raw: sys::cui_time_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.twelve_hour = opts.twelve_hour;
        raw.minute_step = opts.minute_step;
        raw.width = opts.width.raw();
        let id = self.arena.cstr(id);
        unsafe { sys::cui_time_picker_ex(self.raw, id, hour, minute, &raw) }
    }

    /// A date range field; `end` is inclusive. Returns true when it changed.
    pub fn date_range_picker(
        &mut self,
        id: &str,
        range: &mut DateRange,
        opts: DateRangeOpts,
    ) -> bool {
        let mut raw: sys::cui_date_range_opts = unsafe { mem::zeroed() };
        raw.label = self.opt_str(opts.label.as_deref());
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.width = opts.width.raw();
        raw.no_presets = opts.no_presets;
        let mut value = sys::cui_date_range {
            start: range.start.into(),
            end: range.end.into(),
        };
        let id = self.arena.cstr(id);
        let changed = unsafe { sys::cui_date_range_picker_ex(self.raw, id, &mut value, &raw) };
        *range = DateRange {
            start: value.start.into(),
            end: value.end.into(),
        };
        changed
    }

    /// A drum of options that drags, scrolls or arrows through `items`; writes
    /// the chosen index into `index`.
    pub fn wheel_picker(
        &mut self,
        id: &str,
        items: &[&str],
        index: &mut i32,
        opts: WheelOpts,
    ) -> bool {
        let mut raw: sys::cui_wheel_opts = unsafe { mem::zeroed() };
        raw.rows = opts.rows;
        raw.width = opts.width.raw();
        raw.loop_ = opts.looping;
        raw.join_left = opts.join_left;
        raw.join_right = opts.join_right;
        let items = self.cstr_array(items);
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_wheel_picker_ex(
                self.raw,
                id,
                items.as_ptr(),
                items.len() as i32,
                index,
                &raw,
            )
        }
    }

    /// Builds a `count`-long icon pointer array; entries past the given icons
    /// are null so CUI never reads past the end.
    pub(crate) fn icon_array(
        &mut self,
        icons: Option<&[String]>,
        count: usize,
    ) -> Vec<*const c_char> {
        let mut pointers = vec![std::ptr::null(); count];
        if let Some(icons) = icons {
            for (slot, icon) in pointers.iter_mut().zip(icons) {
                *slot = self.arena.cstr(icon);
            }
        }
        pointers
    }
}

/// Options for `number`. Mirrors `cui_number_opts`.
#[derive(Clone, Debug, Default)]
pub struct NumberOpts {
    label: Option<String>,
    step: f64,
    decimals: i32,
    disabled: bool,
    width: Size,
    suffix: Option<String>,
}

impl NumberOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `0.0` is the default step.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Decimals shown for the accepted value; `0` is the default.
    pub fn decimals(mut self, decimals: i32) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Muted text after the value, such as "kg".
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }
}

/// Options for `date_picker`. Mirrors `cui_date_opts`.
#[derive(Clone, Debug, Default)]
pub struct DateOpts {
    label: Option<String>,
    placeholder: Option<String>,
    width: Size,
}

impl DateOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// A calendar date; month is 1 to 12.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Date {
    pub year: i32,
    pub month: i32,
    pub day: i32,
}

impl Date {
    pub fn new(year: i32, month: i32, day: i32) -> Self {
        Self { year, month, day }
    }

    pub fn today() -> Self {
        unsafe { sys::cui_date_today() }.into()
    }

    /// Days since 1970-01-01, as `cui_date_to_days`.
    pub fn to_days(self) -> i32 {
        unsafe { sys::cui_date_to_days(self.into()) }
    }

    /// The date `days` after 1970-01-01, as `cui_date_from_days`.
    pub fn from_days(days: i32) -> Self {
        unsafe { sys::cui_date_from_days(days) }.into()
    }
}

impl From<Date> for sys::cui_date {
    fn from(date: Date) -> Self {
        Self {
            year: date.year,
            month: date.month,
            day: date.day,
        }
    }
}

impl From<sys::cui_date> for Date {
    fn from(raw: sys::cui_date) -> Self {
        Self {
            year: raw.year,
            month: raw.month,
            day: raw.day,
        }
    }
}

/// Options for `prop_color`. Mirrors `cui_prop_opts`.
#[derive(Clone, Debug, Default)]
pub struct PropOpts {
    min: f32,
    max: f32,
    step: f32,
    format: Option<String>,
    suffix: Option<String>,
    placeholder: Option<String>,
    tooltip: Option<String>,
    disabled: bool,
    checkbox: bool,
}

impl PropOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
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

    pub fn checkbox(mut self, checkbox: bool) -> Self {
        self.checkbox = checkbox;
        self
    }
}

/// One row of a `kv_editor`. Mirrors `cui_kv_pair`; the strings are edited in
/// place and always NUL-terminated.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KvPair {
    key: [u8; 64],
    value: [u8; 256],
    pub enabled: bool,
    pub secret: bool,
}

impl Default for KvPair {
    fn default() -> Self {
        Self::new("", "")
    }
}

impl KvPair {
    /// A pair with a key and a value, both cut to fit and NUL-terminated.
    pub fn new(key: &str, value: &str) -> Self {
        let mut pair = Self {
            key: [0; 64],
            value: [0; 256],
            enabled: true,
            secret: false,
        };
        put(&mut pair.key, key);
        put(&mut pair.value, value);
        pair
    }

    pub fn key(&self) -> &str {
        text(&self.key)
    }

    pub fn value(&self) -> &str {
        text(&self.value)
    }
}

fn put(buf: &mut [u8], text: &str) {
    let bytes = text.as_bytes();
    let len = bytes.len().min(buf.len() - 1);
    buf[..len].copy_from_slice(&bytes[..len]);
    buf[len] = 0;
}

fn text(buf: &[u8]) -> &str {
    let end = buf.iter().position(|byte| *byte == 0).unwrap_or(buf.len());
    std::str::from_utf8(&buf[..end]).unwrap_or("")
}

/// Options for `kv_editor`. Mirrors `cui_kv_editor_opts`.
#[derive(Clone, Debug, Default)]
pub struct KvEditorOpts {
    key_placeholder: Option<String>,
    value_placeholder: Option<String>,
    no_toggles: bool,
    no_secrets: bool,
    read_only: bool,
    width: Size,
}

impl KvEditorOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn key_placeholder(mut self, text: impl Into<String>) -> Self {
        self.key_placeholder = Some(text.into());
        self
    }

    pub fn value_placeholder(mut self, text: impl Into<String>) -> Self {
        self.value_placeholder = Some(text.into());
        self
    }

    /// No checkboxes: every pair counts as on.
    pub fn no_toggles(mut self, no_toggles: bool) -> Self {
        self.no_toggles = no_toggles;
        self
    }

    /// No eye button on secret rows.
    pub fn no_secrets(mut self, no_secrets: bool) -> Self {
        self.no_secrets = no_secrets;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

impl Ui<'_> {
    /// A key-value editor with a row per pair, an add row and a remove button.
    /// `count` is how many pairs are in use; returns true when anything
    /// changed. `pairs.len()` is the capacity.
    pub fn kv_editor(
        &mut self,
        id: &str,
        pairs: &mut [KvPair],
        count: &mut i32,
        opts: KvEditorOpts,
    ) -> bool {
        assert!(
            *count >= 0 && *count as usize <= pairs.len(),
            "kv_editor needs count within the pair capacity"
        );
        let mut raw: sys::cui_kv_editor_opts = unsafe { mem::zeroed() };
        raw.key_placeholder = self.opt_str(opts.key_placeholder.as_deref());
        raw.value_placeholder = self.opt_str(opts.value_placeholder.as_deref());
        raw.no_toggles = opts.no_toggles;
        raw.no_secrets = opts.no_secrets;
        raw.read_only = opts.read_only;
        raw.width = opts.width.raw();
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_kv_editor_ex(
                self.raw,
                id,
                pairs.as_mut_ptr().cast(),
                count,
                pairs.len() as i32,
                &raw,
            )
        }
    }
}

/// Options for `inspector`. Mirrors `cui_inspector_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct InspectorOpts {
    width: Size,
    label_width: f32,
}

impl InspectorOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// The label column in points; CUI defaults to 38% of the width.
    pub fn label_width(mut self, label_width: f32) -> Self {
        self.label_width = label_width;
        self
    }
}

impl Ui<'_> {
    /// A two-column settings panel of `prop_*` rows. Split it with
    /// `inspector_group`.
    pub fn inspector<F: FnOnce(&mut Ui)>(&mut self, id: &str, opts: InspectorOpts, f: F) {
        let mut raw: sys::cui_inspector_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.label_width = opts.label_width;
        let id = self.arena.cstr(id);
        if !unsafe { sys::cui_inspector_begin_ex(self.raw, id, &raw) } {
            return;
        }
        let _guard = EndGuard(sys::cui_inspector_end, self.raw);
        f(self);
    }
}

/// Options for `chip`. Mirrors `cui_chip_opts`.
#[derive(Clone, Debug, Default)]
pub struct ChipOpts {
    icon: Option<String>,
    disabled: bool,
}

impl ChipOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Options for `inline_edit`. Mirrors `cui_inline_edit_opts`.
#[derive(Clone, Debug)]
pub struct InlineEditOpts {
    font: FontRole,
    size: f32,
    placeholder: Option<String>,
    width: Size,
}

impl Default for InlineEditOpts {
    fn default() -> Self {
        Self {
            font: FontRole::Medium,
            size: 0.0,
            placeholder: None,
            width: Size::Fit,
        }
    }
}

impl InlineEditOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn font(mut self, font: FontRole) -> Self {
        self.font = font;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// Options for `money_input`. Mirrors `cui_money_opts`.
#[derive(Clone, Debug, Default)]
pub struct MoneyOpts {
    label: Option<String>,
    symbol: Option<String>,
    code: Option<String>,
    decimals: i32,
    width: Size,
    hint: Option<String>,
}

impl MoneyOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The currency symbol before the amount; CUI defaults to `"$"`.
    pub fn symbol(mut self, symbol: impl Into<String>) -> Self {
        self.symbol = Some(symbol.into());
        self
    }

    /// The currency code after the amount, such as `"USD"`.
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    pub fn decimals(mut self, decimals: i32) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

/// Options for `multi_select`. Mirrors `cui_multi_select_opts`.
#[derive(Clone, Debug, Default)]
pub struct MultiSelectOpts {
    label: Option<String>,
    placeholder: Option<String>,
    icons: Option<Vec<String>>,
    searchable: bool,
    max_chips: i32,
    width: Size,
}

impl MultiSelectOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// One icon per item, in item order. Items past the end get no icon.
    pub fn icons(mut self, icons: &[&str]) -> Self {
        self.icons = Some(icons.iter().map(|icon| (*icon).to_string()).collect());
        self
    }

    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// Chips shown before the `+N`; CUI defaults to 3.
    pub fn max_chips(mut self, max_chips: i32) -> Self {
        self.max_chips = max_chips;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// One card in a `radio_cards` row. Mirrors `cui_choice`.
#[derive(Clone, Debug, Default)]
pub struct Choice {
    title: String,
    description: Option<String>,
    icon: Option<String>,
    badge: Option<String>,
}

impl Choice {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A small accent badge beside the title, such as `"Popular"`.
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// Options for `radio_cards`. Mirrors `cui_radio_cards_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RadioCardsOpts {
    columns: i32,
}

impl RadioCardsOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cards per row; `0` puts up to 3 in one row and more in 2 columns.
    pub fn columns(mut self, columns: i32) -> Self {
        self.columns = columns;
        self
    }
}

/// Options for `segmented`. Mirrors `cui_segmented_opts`.
#[derive(Clone, Debug, Default)]
pub struct SegmentedOpts {
    size: ControlSize,
    full_width: bool,
    icons: Option<Vec<String>>,
}

impl SegmentedOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// One icon per item, in item order. Items past the end get no icon.
    pub fn icons(mut self, icons: &[&str]) -> Self {
        self.icons = Some(icons.iter().map(|icon| (*icon).to_string()).collect());
        self
    }
}

/// Options for `tag_input`. Mirrors `cui_tag_opts`.
#[derive(Clone, Debug, Default)]
pub struct TagOpts {
    label: Option<String>,
    placeholder: Option<String>,
    max_tags: i32,
    width: Size,
}

impl TagOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The most tags the field holds; `0` means no limit.
    pub fn max_tags(mut self, max_tags: i32) -> Self {
        self.max_tags = max_tags;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// Options for `time_picker`. Mirrors `cui_time_opts`.
#[derive(Clone, Debug, Default)]
pub struct TimeOpts {
    label: Option<String>,
    twelve_hour: bool,
    minute_step: i32,
    width: Size,
}

impl TimeOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows 1 to 12 with AM and PM; the hour stays 0 to 23.
    pub fn twelve_hour(mut self, twelve_hour: bool) -> Self {
        self.twelve_hour = twelve_hour;
        self
    }

    /// Minutes between the entries of the minute column; CUI defaults to 5.
    pub fn minute_step(mut self, minute_step: i32) -> Self {
        self.minute_step = minute_step;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

/// A span of days; `end` is inclusive and a zero `start` means nothing is
/// chosen. Mirrors `cui_date_range`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateRange {
    pub start: Date,
    pub end: Date,
}

impl DateRange {
    pub fn new(start: Date, end: Date) -> Self {
        Self { start, end }
    }
}

/// Options for `date_range_picker`. Mirrors `cui_date_range_opts`.
#[derive(Clone, Debug, Default)]
pub struct DateRangeOpts {
    label: Option<String>,
    placeholder: Option<String>,
    width: Size,
    no_presets: bool,
}

impl DateRangeOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Hides the list of preset ranges beside the calendar.
    pub fn no_presets(mut self, no_presets: bool) -> Self {
        self.no_presets = no_presets;
        self
    }
}

/// Options for `wheel_picker`. Mirrors `cui_wheel_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WheelOpts {
    rows: i32,
    width: Size,
    looping: bool,
    join_left: bool,
    join_right: bool,
}

impl WheelOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Rows in view, made odd so the selected one sits in the middle; CUI
    /// defaults to 5.
    pub fn rows(mut self, rows: i32) -> Self {
        self.rows = rows;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// The items wrap around: after the last comes the first again.
    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }

    /// Squares off the left end of the selection band, to join a wheel there.
    pub fn join_left(mut self, join_left: bool) -> Self {
        self.join_left = join_left;
        self
    }

    /// Squares off the right end of the selection band, to join a wheel there.
    pub fn join_right(mut self, join_right: bool) -> Self {
        self.join_right = join_right;
        self
    }
}

/// Options for `shortcut_recorder`. Mirrors `cui_shortcut_recorder_opts`.
#[derive(Clone, Debug, Default)]
pub struct ShortcutRecorderOpts {
    placeholder: Option<String>,
    width: Size,
}

impl ShortcutRecorderOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}
