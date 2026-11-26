use std::ffi::{c_char, CStr};
use std::mem;

use rui_sys as sys;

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
    pub fn checkbox(&mut self, label: &str, value: &mut bool, opts: CheckOpts) -> bool {
        let mut raw: sys::cui_check_opts = unsafe { mem::zeroed() };
        raw.description = self.opt_str(opts.description.as_deref());
        raw.disabled = opts.disabled;
        raw.indeterminate = opts.indeterminate;
        let label = self.arena.cstr(label);
        unsafe { sys::cui_checkbox_ex(self.raw, label, value, &raw) }
    }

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
}
