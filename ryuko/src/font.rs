use std::ffi::{CStr, CString};

use ryuko_sys as sys;

use crate::ui::{Rect, Ui};

/// A font role, as CUI's `CUI_FONT_*`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FontRole {
    #[default]
    Body = 0,
    Medium = 1,
    Display = 2,
    Mono = 3,
    Icons = 4,
    /// OpenMono, the sixth embedded role.
    MonoOpen = 5,
}

impl FontRole {
    pub(crate) fn raw(self) -> sys::cui_font {
        self as i32
    }
}

/// A loaded font. `Font::NONE` is CUI's `-1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Font(pub(crate) sys::cui_font);

impl Font {
    pub const NONE: Font = Font(-1);

    pub fn is_none(self) -> bool {
        self.0 < 0
    }
}

/// What `measure_text` reports. Mirrors `cui_text_metrics`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextMetrics {
    pub width: f32,
    pub height: f32,
    pub ascent: f32,
    pub descent: f32,
    pub line_height: f32,
}

impl Ui<'_> {
    /// Loads a TrueType or OpenType file and returns a handle, or `Font::NONE`.
    pub fn load_font_file(&mut self, path: &str) -> Font {
        let path = self.arena.cstr(path);
        Font(unsafe { sys::cui_font_load_file(self.raw, path) })
    }

    /// Loads a font from memory. CUI copies the bytes, so the buffer can go.
    pub fn load_font_memory(&mut self, data: &[u8]) -> Font {
        let font = unsafe {
            sys::cui_font_load_memory(
                self.raw,
                data.as_ptr().cast(),
                data.len(),
                true, // copy: the slice does not outlive this call
            )
        };
        Font(font)
    }

    /// Makes `font` the one a role draws with.
    pub fn set_font_role(&mut self, role: FontRole, font: Font) {
        unsafe { sys::cui_font_set_role(self.raw, role.raw(), font.0) };
    }

    /// Falls back to `fallback` for glyphs `font` does not have.
    pub fn add_font_fallback(&mut self, font: Font, fallback: Font) {
        unsafe { sys::cui_font_add_fallback(self.raw, font.0, fallback.0) };
    }

    /// Measures one line of text in `role` at `size`, in points.
    pub fn measure_text(&self, text: &str, size: f32, role: FontRole) -> TextMetrics {
        let text = CString::new(text.replace('\0', "")).unwrap_or_default();
        // CUI only reads the text here and keeps no pointer to it.
        let raw = unsafe {
            sys::cui_measure_text(
                self.raw,
                role.raw(),
                size,
                text.as_ptr(),
                text.as_bytes().len() as i32,
            )
        };
        TextMetrics {
            width: raw.width,
            height: raw.height,
            ascent: raw.ascent,
            descent: raw.descent,
            line_height: raw.line_height,
        }
    }

    /// Loads the emoji face from a file. Returns `false` when it cannot.
    pub fn load_emoji_font_file(&mut self, path: &str) -> bool {
        let path = self.arena.cstr(path);
        unsafe { sys::cui_emoji_font_load_file(self.raw, path) }
    }

    /// Loads the emoji face from memory; CUI copies the bytes.
    pub fn load_emoji_font_memory(&mut self, data: &[u8]) -> bool {
        unsafe {
            sys::cui_emoji_font_load_memory(
                self.raw,
                data.as_ptr().cast(),
                data.len(),
                true, // copy: the slice does not outlive this call
            )
        }
    }

    /// Loads the host's emoji face. Returns `false` when it finds none.
    pub fn load_emoji_font_system(&mut self) -> bool {
        unsafe { sys::cui_emoji_font_load_system(self.raw) }
    }

    /// Draws one emoji, color or not, centered in `rect`.
    pub fn draw_emoji(&mut self, emoji: &str, rect: Rect) {
        let emoji = self.arena.cstr(emoji);
        // The arena copy is NUL-free, so its length is what CUI should read.
        let len = unsafe { CStr::from_ptr(emoji) }.to_bytes().len() as i32;
        unsafe { sys::cui_draw_emoji(self.raw, emoji, len, rect.into()) };
    }
}
