use std::ffi::CString;
use std::mem;

use rui_sys as sys;

use crate::arena::Arena;
use crate::theme::{Accent, ThemeMode};
use crate::ui::Ui;

/// Window settings. Mirrors `cui_app_desc`.
pub struct AppDesc {
    title: String,
    width: i32,
    height: i32,
    fixed_size: bool,
}

impl AppDesc {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            width: 1080,
            height: 720,
            fixed_size: false,
        }
    }

    pub fn size(mut self, width: i32, height: i32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn fixed_size(mut self, fixed: bool) -> Self {
        self.fixed_size = fixed;
        self
    }
}

/// A windowed app: owns the window, the GL context and the CUI context.
pub struct App {
    raw: *mut sys::cui_app,
    arena: Arena,
}

impl App {
    pub fn new(desc: AppDesc) -> Self {
        let title = CString::new(desc.title.replace('\0', "")).unwrap_or_default();
        let mut raw: sys::cui_app_desc = unsafe { mem::zeroed() };
        raw.title = title.as_ptr();
        raw.width = desc.width;
        raw.height = desc.height;
        raw.fixed_size = desc.fixed_size;

        // CUI copies the title while creating the window.
        let app = unsafe { sys::cui_app_create(&raw) };
        assert!(!app.is_null(), "cui_app_create failed");

        Self {
            raw: app,
            arena: Arena::new(),
        }
    }

    /// Renders the previous frame and starts the next one. Returns `false` once
    /// the window has closed, so `while app.frame(|ui| ...) {}` runs the app.
    pub fn frame<F: FnOnce(&mut Ui)>(&mut self, f: F) -> bool {
        if !unsafe { sys::cui_app_frame(self.raw) } {
            return false;
        }
        // The previous frame's canvas paint closures ran inside that call.
        if let Some(payload) = crate::canvas::take_panic() {
            std::panic::resume_unwind(payload);
        }
        self.arena.clear();
        let ctx = unsafe { sys::cui_app_ui(self.raw) };
        let mut ui = Ui::new(ctx, &mut self.arena);
        f(&mut ui);
        true
    }

    pub fn quit(&mut self) {
        unsafe { sys::cui_app_quit(self.raw) };
    }

    pub fn set_title(&mut self, title: &str) {
        let title = CString::new(title.replace('\0', "")).unwrap_or_default();
        unsafe { sys::cui_app_set_title(self.raw, title.as_ptr()) };
    }

    fn ctx(&self) -> *mut sys::cui_ctx {
        unsafe { sys::cui_app_ui(self.raw) }
    }

    pub fn set_theme(&mut self, mode: ThemeMode) {
        unsafe { sys::cui_set_theme(self.ctx(), mode.raw()) };
    }

    pub fn theme_mode(&self) -> ThemeMode {
        ThemeMode::from_raw(unsafe { sys::cui_get_theme_mode(self.ctx()) })
    }

    pub fn set_accent(&mut self, accent: Accent) {
        unsafe { sys::cui_set_accent(self.ctx(), accent.raw()) };
    }

    pub fn accent(&self) -> Accent {
        Accent::from_raw(unsafe { sys::cui_get_accent(self.ctx()) })
    }
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe { sys::cui_app_destroy(self.raw) };
    }
}

#[derive(Clone, Copy, Debug)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// A headless CUI context with the software renderer: tests and snapshots.
pub struct Context {
    raw: *mut sys::cui_ctx,
    sw: *mut sys::cui_sw_renderer,
    width: i32,
    height: i32,
    arena: Arena,
}

impl Context {
    pub fn headless(width: i32, height: i32) -> Self {
        let sw = unsafe { sys::cui_sw_create() };
        assert!(!sw.is_null(), "cui_sw_create failed");

        let mut desc: sys::cui_ctx_desc = unsafe { mem::zeroed() };
        desc.renderer = unsafe { sys::cui_sw_iface(sw) };
        let raw = unsafe { sys::cui_create(&desc) };
        assert!(!raw.is_null(), "cui_create failed");

        unsafe { sys::cui_set_viewport(raw, width as f32, height as f32, 1.0) };

        Self {
            raw,
            sw,
            width,
            height,
            arena: Arena::new(),
        }
    }

    /// Runs one complete frame. `dt` is in seconds.
    pub fn frame<F: FnOnce(&mut Ui)>(&mut self, dt: f32, f: F) {
        unsafe { sys::cui_begin_frame(self.raw, dt) };
        // Ends the frame even if the closure panics.
        let guard = FrameGuard(self.raw);
        self.arena.clear();
        {
            let mut ui = Ui::new(self.raw, &mut self.arena);
            f(&mut ui);
        }
        drop(guard);
        // A panic in a canvas paint closure cannot unwind through C; re-raise it here.
        if let Some(payload) = crate::canvas::take_panic() {
            std::panic::resume_unwind(payload);
        }
    }

    pub fn set_reduced_motion(&mut self, reduced: bool) {
        unsafe { sys::cui_set_reduced_motion(self.raw, reduced) };
    }

    pub fn set_theme(&mut self, mode: ThemeMode) {
        unsafe { sys::cui_set_theme(self.raw, mode.raw()) };
    }

    pub fn theme_mode(&self) -> ThemeMode {
        ThemeMode::from_raw(unsafe { sys::cui_get_theme_mode(self.raw) })
    }

    pub fn set_accent(&mut self, accent: Accent) {
        unsafe { sys::cui_set_accent(self.raw, accent.raw()) };
    }

    pub fn accent(&self) -> Accent {
        Accent::from_raw(unsafe { sys::cui_get_accent(self.raw) })
    }

    pub fn mouse_move(&mut self, x: f32, y: f32) {
        unsafe { sys::cui_input_mouse_move(self.raw, x, y) };
    }

    pub fn mouse_button(&mut self, button: MouseButton, down: bool) {
        let button = match button {
            MouseButton::Left => sys::cui_mouse_button_CUI_MOUSE_LEFT,
            MouseButton::Right => sys::cui_mouse_button_CUI_MOUSE_RIGHT,
            MouseButton::Middle => sys::cui_mouse_button_CUI_MOUSE_MIDDLE,
        };
        unsafe { sys::cui_input_mouse_button(self.raw, button, down) };
    }

    /// Types into the focused text field.
    pub fn type_text(&mut self, text: &str) {
        let text = CString::new(text.replace('\0', "")).unwrap_or_default();
        unsafe { sys::cui_input_text(self.raw, text.as_ptr()) };
    }

    /// `(vertex_count, command_count)` of the last finished frame.
    pub fn draw_counts(&self) -> (i32, i32) {
        let data = unsafe { sys::cui_get_draw_data(self.raw) };
        if data.is_null() {
            return (0, 0);
        }
        // Valid until the next frame begins.
        unsafe { ((*data).vertex_count, (*data).command_count) }
    }

    /// Renders the last finished frame to RGBA8 pixels.
    pub fn render_rgba(&self) -> Vec<u8> {
        let mut pixels = vec![0u8; (self.width * self.height * 4) as usize];
        let data = unsafe { sys::cui_get_draw_data(self.raw) };
        unsafe {
            sys::cui_sw_render(
                self.sw,
                data,
                pixels.as_mut_ptr().cast(),
                self.width,
                self.height,
                self.width * 4,
                sys::cui_sw_format_CUI_SW_RGBA,
            );
        }
        pixels
    }

    pub fn write_png(&self, path: &str) -> bool {
        let path = CString::new(path.replace('\0', "")).unwrap_or_default();
        let pixels = self.render_rgba();
        unsafe {
            sys::cui_write_png(
                path.as_ptr(),
                pixels.as_ptr().cast(),
                self.width,
                self.height,
                self.width * 4,
            )
        }
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // Textures go through the renderer, so the context dies first.
        unsafe { sys::cui_destroy(self.raw) };
        unsafe { sys::cui_sw_destroy(self.sw) };
    }
}

struct FrameGuard(*mut sys::cui_ctx);

impl Drop for FrameGuard {
    fn drop(&mut self) {
        unsafe { sys::cui_end_frame(self.0) };
    }
}
