use std::ffi::c_int;
use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::ui::{Size, Ui};

/// Options for `signature_pad`. Mirrors `cui_signature_opts`.
pub struct SignatureOpts {
    width: Option<Size>,
    height: f32,
    placeholder: Option<String>,
    ink: Option<Color>,
}

impl Default for SignatureOpts {
    fn default() -> Self {
        Self {
            width: None,
            height: 0.0,
            placeholder: None,
            ink: None,
        }
    }
}

impl SignatureOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Width of the pad; the default is a full row.
    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// Height of the pad in points; `0.0` keeps the default of 180.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Hint drawn while the pad is empty; the default is "Sign here".
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Stroke colour; the default is the foreground colour.
    pub fn ink(mut self, ink: Color) -> Self {
        self.ink = Some(ink);
        self
    }
}

/// The strokes kept by a signature pad: the points in recording order, and the
/// index one past the last point of each stroke.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignaturePoints {
    pub points: Vec<[f32; 2]>,
    pub stroke_ends: Vec<usize>,
}

impl Ui<'_> {
    /// A signature pad. Returns `true` when a stroke moved or the pad was cleared.
    pub fn signature_pad(&mut self, id: &str, opts: SignatureOpts) -> bool {
        let mut raw: sys::cui_signature_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.unwrap_or(Size::Fill).raw();
        raw.height = opts.height;
        if let Some(color) = opts.ink {
            raw.ink = color.0;
        }
        if let Some(placeholder) = opts.placeholder.as_deref() {
            raw.placeholder = self.arena.cstr(placeholder);
        }
        let id = self.arena.cstr(id);
        // SAFETY: the id and the placeholder live in the frame arena, and raw
        // only holds fields copied from opts.
        unsafe { sys::cui_signature_pad_ex(self.raw, id, &raw) }
    }

    /// The strokes recorded by `signature_pad` with this id.
    pub fn signature_points(&mut self, id: &str) -> SignaturePoints {
        let mut points: *const sys::cui_vec2 = std::ptr::null();
        let mut ends: *const c_int = std::ptr::null();
        let mut count: c_int = 0;
        let id = self.arena.cstr(id);
        // SAFETY: the out-pointers are valid for the call, and CUI's buffers are
        // copied before the next frame can reuse them.
        let len =
            unsafe { sys::cui_signature_points(self.raw, id, &mut points, &mut ends, &mut count) };
        let mut out = SignaturePoints::default();
        if len > 0 && !points.is_null() {
            // SAFETY: CUI reports `len` points behind the pointer.
            let slice = unsafe { std::slice::from_raw_parts(points, len as usize) };
            out.points = slice.iter().map(|p| [p.x, p.y]).collect();
        }
        if count > 0 && !ends.is_null() {
            // SAFETY: CUI reports `count` stroke ends behind the pointer.
            let slice = unsafe { std::slice::from_raw_parts(ends, count as usize) };
            out.stroke_ends = slice.iter().map(|&e| e as usize).collect();
        }
        out
    }

    /// Drops every stroke recorded by the pad with this id.
    pub fn signature_clear(&mut self, id: &str) {
        let id = self.arena.cstr(id);
        // SAFETY: the id lives in the frame arena.
        unsafe { sys::cui_signature_clear(self.raw, id) };
    }
}
