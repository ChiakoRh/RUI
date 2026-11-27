use std::ffi::{c_char, CStr};
use std::mem;

use rui_sys as sys;

use crate::canvas::Color;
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
    bytes: Vec<u8>,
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
