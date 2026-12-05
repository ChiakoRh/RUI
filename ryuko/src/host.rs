//! Host hooks: the renderer, the platform services and the raw input hook.
//!
//! CUI copies the interface structs it is given and keeps only the `user`
//! pointer, so each wrapper here owns its callbacks in one stable box while
//! the context is alive.

use std::ffi::{c_char, c_void, CStr, CString};
use std::mem;

use ryuko_sys as sys;

use crate::app::{InputEvent, InputRoute};
use crate::runtime::Cursor;
use crate::ui::Rect;

/// How a texture's bytes are laid out. Mirrors `cui_texture_format`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextureFormat {
    /// One byte per pixel; the alpha channel is always 255.
    #[default]
    Gray,
    /// Four bytes per pixel, straight alpha.
    Rgba,
}

type CreateTexture = Box<dyn FnMut(i32, i32, TextureFormat, &[u8]) -> usize>;
type UpdateTexture = Box<dyn FnMut(usize, i32, i32, i32, i32, &[u8], i32)>;
type DestroyTexture = Box<dyn FnMut(usize)>;

struct RendererHooks {
    create: CreateTexture,
    update: UpdateTexture,
    destroy: DestroyTexture,
}

/// A drawing backend. CUI calls it to build its font atlas and to hand over
/// the finished textures; the app draws the vertex and command buffers itself.
pub struct Renderer {
    hooks: Box<RendererHooks>,
}

impl Renderer {
    /// `create` allocates a texture and returns the handle the app draws
    /// with, `update` writes a sub-rectangle, `destroy` frees it.
    pub fn new<
        C: FnMut(i32, i32, TextureFormat, &[u8]) -> usize + 'static,
        U: FnMut(usize, i32, i32, i32, i32, &[u8], i32) + 'static,
        D: FnMut(usize) + 'static,
    >(
        create: C,
        update: U,
        destroy: D,
    ) -> Self {
        Self {
            hooks: Box::new(RendererHooks {
                create: Box::new(create),
                update: Box::new(update),
                destroy: Box::new(destroy),
            }),
        }
    }

    pub(crate) fn iface(&mut self) -> sys::cui_renderer_iface {
        sys::cui_renderer_iface {
            user: (&mut *self.hooks as *mut RendererHooks).cast(),
            texture_create: Some(create_texture),
            texture_update: Some(update_texture),
            texture_destroy: Some(destroy_texture),
        }
    }
}

unsafe extern "C" fn create_texture(
    user: *mut c_void,
    w: i32,
    h: i32,
    format: sys::cui_texture_format,
    pixels: *const c_void,
) -> sys::cui_texture {
    // `user` is the boxed hooks handed to CUI by `Context::set_renderer`.
    let hooks = unsafe { &mut *user.cast::<RendererHooks>() };
    let rgba = format == sys::cui_texture_format_CUI_TEXTURE_RGBA8;
    let len = (w.max(0) as usize) * (h.max(0) as usize) * if rgba { 4 } else { 1 };
    let pixels = if pixels.is_null() {
        // CUI allows a null pointer for a texture it fills later.
        &[][..]
    } else {
        // SAFETY: CUI passes `len` bytes of readable pixels.
        unsafe { std::slice::from_raw_parts(pixels.cast::<u8>(), len) }
    };
    (hooks.create)(
        w,
        h,
        if rgba {
            TextureFormat::Rgba
        } else {
            TextureFormat::Gray
        },
        pixels,
    )
}

unsafe extern "C" fn update_texture(
    user: *mut c_void,
    tex: sys::cui_texture,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    pixels: *const c_void,
    stride: i32,
) {
    let hooks = unsafe { &mut *user.cast::<RendererHooks>() };
    let len = (stride.max(0) as usize) * (h.max(0) as usize);
    // SAFETY: CUI passes `stride * h` bytes of readable pixels.
    let pixels = unsafe { std::slice::from_raw_parts(pixels.cast::<u8>(), len) };
    (hooks.update)(tex, x, y, w, h, pixels, stride);
}

unsafe extern "C" fn destroy_texture(user: *mut c_void, tex: sys::cui_texture) {
    let hooks = unsafe { &mut *user.cast::<RendererHooks>() };
    (hooks.destroy)(tex);
}

/// One of the three window buttons a custom title bar draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowButton {
    Minimize,
    #[default]
    Maximize,
    Restore,
    Close,
}

impl WindowButton {
    fn from_raw(raw: sys::cui_window_button) -> Self {
        match raw {
            sys::cui_window_button_CUI_WINDOW_BUTTON_MINIMIZE => WindowButton::Minimize,
            sys::cui_window_button_CUI_WINDOW_BUTTON_RESTORE => WindowButton::Restore,
            sys::cui_window_button_CUI_WINDOW_BUTTON_CLOSE => WindowButton::Close,
            _ => WindowButton::Maximize,
        }
    }
}

/// The state of a window that draws its own title bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowFrame {
    pub maximized: bool,
    pub resizable: bool,
}

/// Host callbacks, named so the `Platform` fields stay readable.
type ClipboardGet = Box<dyn Fn() -> String>;
type ClipboardSet = Box<dyn Fn(&str)>;
type CursorSet = Box<dyn Fn(Cursor)>;
type TextInputRectSet = Box<dyn Fn(Rect)>;
type WindowFrameGet = Box<dyn Fn() -> Option<WindowFrame>>;
type WindowButtonSet = Box<dyn Fn(WindowButton)>;

/// The services a window gives CUI: clipboard, cursor, IME placement and the
/// custom title bar. Every part is optional; CUI skips what is missing.
#[derive(Default)]
pub struct Platform {
    get_clipboard: Option<ClipboardGet>,
    set_clipboard: Option<ClipboardSet>,
    set_cursor: Option<CursorSet>,
    set_text_input_rect: Option<TextInputRectSet>,
    window_frame: Option<WindowFrameGet>,
    window_button: Option<WindowButtonSet>,
    // `get_clipboard` hands CUI a pointer that must stay valid until the next
    // call, so the last answer is kept here.
    clipboard: CString,
}

impl Platform {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clipboard<G: Fn() -> String + 'static, S: Fn(&str) + 'static>(
        mut self,
        get: G,
        set: S,
    ) -> Self {
        self.get_clipboard = Some(Box::new(get));
        self.set_clipboard = Some(Box::new(set));
        self
    }

    /// The pointer shape the window shows.
    pub fn cursor<F: Fn(Cursor) + 'static>(mut self, f: F) -> Self {
        self.set_cursor = Some(Box::new(f));
        self
    }

    /// Where the IME candidate window goes, in window points.
    pub fn text_input_rect<F: Fn(Rect) + 'static>(mut self, f: F) -> Self {
        self.set_text_input_rect = Some(Box::new(f));
        self
    }

    /// Report the window's state; returning `None` keeps the system title
    /// bar. With `Some`, `title_bar` draws its own window buttons and
    /// `title_bar_hit_test` answers the platform layer.
    pub fn window_frame<F: Fn() -> Option<WindowFrame> + 'static>(mut self, f: F) -> Self {
        self.window_frame = Some(Box::new(f));
        self
    }

    /// Carries out a click on one of `title_bar`'s window buttons.
    pub fn window_button<F: Fn(WindowButton) + 'static>(mut self, f: F) -> Self {
        self.window_button = Some(Box::new(f));
        self
    }

    pub(crate) fn iface(&mut self) -> sys::cui_platform_iface {
        let mut raw: sys::cui_platform_iface = unsafe { mem::zeroed() };
        raw.user = (self as *mut Platform).cast();
        raw.get_clipboard = self.get_clipboard.as_ref().map(|_| get_clipboard as _);
        raw.set_clipboard = self.set_clipboard.as_ref().map(|_| set_clipboard as _);
        raw.set_cursor = self.set_cursor.as_ref().map(|_| set_cursor as _);
        raw.set_text_input_rect = self
            .set_text_input_rect
            .as_ref()
            .map(|_| set_text_input_rect as _);
        raw.window_frame = self.window_frame.as_ref().map(|_| window_frame as _);
        raw.window_button = self.window_button.as_ref().map(|_| window_button as _);
        raw
    }
}

unsafe fn platform<'a>(user: *mut c_void) -> &'a mut Platform {
    // `user` is the boxed `Platform` handed to CUI by `Context::set_platform`.
    unsafe { &mut *user.cast::<Platform>() }
}

unsafe extern "C" fn get_clipboard(user: *mut c_void) -> *const c_char {
    let platform = unsafe { platform(user) };
    let text = platform
        .get_clipboard
        .as_ref()
        .map(|f| f())
        .unwrap_or_default();
    platform.clipboard = CString::new(text.replace('\0', "")).unwrap_or_default();
    platform.clipboard.as_ptr()
}

unsafe extern "C" fn set_clipboard(user: *mut c_void, utf8: *const c_char) {
    if utf8.is_null() {
        return;
    }
    let platform = unsafe { platform(user) };
    let text = unsafe { CStr::from_ptr(utf8) }.to_string_lossy();
    if let Some(f) = platform.set_clipboard.as_ref() {
        f(&text);
    }
}

unsafe extern "C" fn set_cursor(user: *mut c_void, cursor: sys::cui_cursor) {
    let platform = unsafe { platform(user) };
    if let Some(f) = platform.set_cursor.as_ref() {
        f(Cursor::from_raw(cursor));
    }
}

unsafe extern "C" fn set_text_input_rect(user: *mut c_void, caret: sys::cui_rect) {
    let platform = unsafe { platform(user) };
    if let Some(f) = platform.set_text_input_rect.as_ref() {
        f(caret.into());
    }
}

unsafe extern "C" fn window_frame(user: *mut c_void, frame: *mut sys::cui_window_frame) -> bool {
    let platform = unsafe { platform(user) };
    let Some(f) = platform.window_frame.as_ref() else {
        return false;
    };
    let Some(state) = f() else {
        return false;
    };
    if !frame.is_null() {
        // SAFETY: CUI passes a pointer to its own frame record to write.
        unsafe {
            (*frame).maximized = state.maximized;
            (*frame).resizable = state.resizable;
        }
    }
    true
}

unsafe extern "C" fn window_button(user: *mut c_void, button: sys::cui_window_button) {
    let platform = unsafe { platform(user) };
    if let Some(f) = platform.window_button.as_ref() {
        f(WindowButton::from_raw(button));
    }
}

/// A bookkept input hook for `Context::set_input_hook`.
pub(crate) type InputHook = Box<dyn FnMut(&InputRoute, &InputEvent) -> bool>;

/// The boxed hook plus its vtable, so one thin pointer can carry both.
pub(crate) struct HookSlot(pub(crate) InputHook);

pub(crate) unsafe extern "C" fn input_trampoline(
    raw: *mut sys::cui_ctx,
    event: *const sys::cui_input_event,
    user: *mut c_void,
) -> bool {
    // `user` points at the boxed slot owned by the context.
    let slot = unsafe { &mut *user.cast::<HookSlot>() };
    let raw_event = unsafe { &*event };
    let view = unsafe { InputEvent::from_raw(raw_event) };
    let route = InputRoute::new(raw);
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (slot.0)(&route, &view))) {
        Ok(handled) => handled,
        Err(payload) => {
            crate::canvas::stash_panic(payload);
            true
        }
    }
}
