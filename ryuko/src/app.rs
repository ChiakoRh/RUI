use std::ffi::{c_void, CString};
use std::mem;
use std::panic::{catch_unwind, AssertUnwindSafe};

use ryuko_sys as sys;

use crate::arena::Arena;
use crate::input::{Key, Mods};
use crate::runtime::Cursor;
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

impl MouseButton {
    pub(crate) fn raw(self) -> sys::cui_mouse_button {
        match self {
            MouseButton::Left => sys::cui_mouse_button_CUI_MOUSE_LEFT,
            MouseButton::Right => sys::cui_mouse_button_CUI_MOUSE_RIGHT,
            MouseButton::Middle => sys::cui_mouse_button_CUI_MOUSE_MIDDLE,
        }
    }
}

/// A headless CUI context with the software renderer: tests and snapshots.
/// What kind of captured event CUI is routing. Mirrors `cui_input_event_kind`,
/// reduced to the kinds `dispatch_input` delivers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputEventKind {
    #[default]
    Key,
    Text,
    Focus,
}

impl InputEventKind {
    pub(crate) fn raw(self) -> sys::cui_input_event_kind {
        match self {
            InputEventKind::Key => sys::cui_input_event_kind_CUI_INPUT_KEY,
            InputEventKind::Text => sys::cui_input_event_kind_CUI_INPUT_TEXT,
            InputEventKind::Focus => sys::cui_input_event_kind_CUI_INPUT_FOCUS,
        }
    }
}

/// One captured event for `Context::dispatch_input`. Mirrors `cui_input_event`,
/// reduced to the fields the routed kinds use.
#[derive(Clone, Debug, Default)]
pub struct InputEvent {
    pub kind: InputEventKind,
    pub key: Key,
    pub mods: Mods,
    pub down: bool,
    pub focused: bool,
    /// Committed text; copied into the dispatch call.
    pub text: String,
}

impl InputEvent {
    /// A key going down or up with its modifiers.
    pub fn key(key: Key, down: bool, mods: Mods) -> Self {
        Self {
            kind: InputEventKind::Key,
            key,
            mods,
            down,
            ..Self::default()
        }
    }

    /// Committed text, which a handled key does not suppress.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            kind: InputEventKind::Text,
            text: text.into(),
            ..Self::default()
        }
    }

    /// The window gaining or losing focus.
    pub fn focus(focused: bool) -> Self {
        Self {
            kind: InputEventKind::Focus,
            focused,
            ..Self::default()
        }
    }

    /// Copies one of CUI's input events, including the text it points at.
    pub(crate) unsafe fn from_raw(raw: &sys::cui_input_event) -> Self {
        let text = if raw.text.is_null() {
            String::new()
        } else {
            // SAFETY: CUI's event text is NUL terminated and borrowed for the call.
            unsafe { std::ffi::CStr::from_ptr(raw.text) }
                .to_string_lossy()
                .into_owned()
        };
        Self {
            kind: match raw.kind {
                sys::cui_input_event_kind_CUI_INPUT_TEXT => InputEventKind::Text,
                sys::cui_input_event_kind_CUI_INPUT_FOCUS => InputEventKind::Focus,
                _ => InputEventKind::Key,
            },
            key: Key::from_raw(raw.key),
            mods: Mods(raw.mods),
            down: raw.down,
            focused: raw.focused,
            text,
        }
    }
}

/// What a route may ask about the dispatch. Only valid inside the callback.
pub struct InputRoute {
    raw: *mut sys::cui_ctx,
}

impl InputRoute {
    pub(crate) fn new(raw: *mut sys::cui_ctx) -> Self {
        Self { raw }
    }

    /// Whether this key-down repeats a physically held key.
    pub fn repeated(&self) -> bool {
        unsafe { sys::cui_input_repeated(self.raw) }
    }

    /// Whether `key` is held and still eligible for default actions.
    pub fn key_action_down(&self, key: Key) -> bool {
        unsafe { sys::cui_key_action_down(self.raw, key.raw()) }
    }
}

// A panic must not unwind through C. The slot is drained by `dispatch_input`.
pub(crate) unsafe extern "C" fn trampoline<F>(
    raw: *mut sys::cui_ctx,
    user: *mut c_void,
    event: *const sys::cui_input_event,
) -> bool
where
    F: FnMut(&InputRoute, &InputEvent) -> bool,
{
    // `user` is the pointer `dispatch_input` took from its own local, which
    // outlives the call.
    let route_fn = unsafe { &mut *(user as *mut F) };
    let raw_event = unsafe { &*event };
    let text = if raw_event.text.is_null() {
        String::new()
    } else {
        unsafe { std::ffi::CStr::from_ptr(raw_event.text) }
            .to_string_lossy()
            .into_owned()
    };
    let view = InputEvent {
        kind: match raw_event.kind {
            sys::cui_input_event_kind_CUI_INPUT_TEXT => InputEventKind::Text,
            sys::cui_input_event_kind_CUI_INPUT_FOCUS => InputEventKind::Focus,
            _ => InputEventKind::Key,
        },
        key: Key::from_raw(raw_event.key),
        mods: Mods(raw_event.mods),
        down: raw_event.down,
        focused: raw_event.focused,
        text,
    };
    let route = InputRoute { raw };
    match catch_unwind(AssertUnwindSafe(|| route_fn(&route, &view))) {
        Ok(handled) => handled,
        Err(payload) => {
            crate::canvas::stash_panic(payload);
            true
        }
    }
}

pub struct Context {
    pub(crate) raw: *mut sys::cui_ctx,
    sw: *mut sys::cui_sw_renderer,
    width: i32,
    height: i32,
    arena: Arena,
    pub(crate) strings: Option<crate::strings::StringsStore>,
    input_hook: Option<Box<crate::host::HookSlot>>,
    renderer: Option<Box<crate::host::Renderer>>,
    platform: Option<Box<crate::host::Platform>>,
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
            strings: None,
            input_hook: None,
            renderer: None,
            platform: None,
        }
    }

    /// Installs the app's drawing backend. The software renderer from
    /// `headless` is replaced; draw the frame's vertices and commands yourself.
    pub fn set_renderer(&mut self, renderer: crate::host::Renderer) {
        let mut renderer = Box::new(renderer);
        let iface = renderer.iface();
        unsafe { sys::cui_set_renderer(self.raw, &iface) };
        // CUI copied the interface and released the old backend; only now may
        // the previous callbacks go.
        self.renderer = Some(renderer);
    }

    /// Gives CUI the window's clipboard, cursor, IME and title-bar services.
    pub fn set_platform(&mut self, platform: crate::host::Platform) {
        let mut platform = Box::new(platform);
        let iface = platform.iface();
        unsafe { sys::cui_set_platform(self.raw, &iface) };
        self.platform = Some(platform);
    }

    /// Takes every input event before CUI routes it. Returning true means the
    /// hook handled it, so no component acts on it. `None` removes the hook.
    /// Do not call this from inside the hook.
    pub fn set_input_hook<F: FnMut(&InputRoute, &InputEvent) -> bool + 'static>(
        &mut self,
        hook: Option<F>,
    ) {
        self.input_hook =
            hook.map(|f| Box::new(crate::host::HookSlot(Box::new(f) as crate::host::InputHook)));
        let user = match self.input_hook.as_mut() {
            Some(slot) => (&mut **slot as *mut crate::host::HookSlot).cast(),
            None => std::ptr::null_mut(),
        };
        let hook = self
            .input_hook
            .as_ref()
            .map(|_| crate::host::input_trampoline as _);
        unsafe { sys::cui_set_input_hook(self.raw, hook, user) };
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

    /// Pixel-per-point scale. With `scale` above 1 the context keeps its pixel
    /// size and lays out in `width / scale` logical points.
    pub fn set_scale(&mut self, scale: f32) {
        let scale = if scale > 0.0 { scale } else { 1.0 };
        // CUI takes the logical size and the scale; the renderer works in pixels.
        let width = self.width as f32 / scale;
        let height = self.height as f32 / scale;
        unsafe { sys::cui_set_viewport(self.raw, width, height, scale) };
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
        unsafe { sys::cui_input_mouse_button(self.raw, button.raw(), down) };
    }

    /// Types into the focused text field.
    pub fn type_text(&mut self, text: &str) {
        let text = CString::new(text.replace('\0', "")).unwrap_or_default();
        unsafe { sys::cui_input_text(self.raw, text.as_ptr()) };
    }

    /// Reports a physical key going down or up, with its modifiers.
    pub fn input_key(&mut self, key: Key, down: bool, mods: Mods) {
        unsafe { sys::cui_input_key(self.raw, key.raw(), down, mods.bits()) };
    }

    /// Wheel movement in lines; positive `dy` scrolls up.
    pub fn input_scroll(&mut self, dx: f32, dy: f32) {
        unsafe { sys::cui_input_scroll(self.raw, dx, dy) };
    }

    /// Tells CUI the window gained or lost focus.
    pub fn input_focus(&mut self, focused: bool) {
        unsafe { sys::cui_input_focus(self.raw, focused) };
    }

    /// The pointer left the window.
    pub fn mouse_leave(&mut self) {
        unsafe { sys::cui_input_mouse_leave(self.raw) };
    }

    pub fn input_touch(&mut self, finger: i32, down: bool, x: f32, y: f32) {
        unsafe { sys::cui_input_touch(self.raw, finger, down, x, y) };
    }

    pub fn input_touch_move(&mut self, finger: i32, x: f32, y: f32) {
        unsafe { sys::cui_input_touch_move(self.raw, finger, x, y) };
    }

    /// A system gesture took the finger.
    pub fn input_touch_cancel(&mut self, finger: i32) {
        unsafe { sys::cui_input_touch_cancel(self.raw, finger) };
    }

    pub fn input_file_hover(&mut self, hovering: bool, x: f32, y: f32) {
        unsafe { sys::cui_input_file_hover(self.raw, hovering, x, y) };
    }

    /// Files dropped on the window. The paths are copied before the call ends.
    pub fn input_file_drop(&mut self, paths: &[&str], x: f32, y: f32) {
        let owned: Vec<CString> = paths
            .iter()
            .map(|path| CString::new(path.replace('\0', "")).unwrap_or_default())
            .collect();
        let pointers: Vec<*const std::os::raw::c_char> =
            owned.iter().map(|path| path.as_ptr()).collect();
        unsafe {
            sys::cui_input_file_drop(self.raw, pointers.as_ptr(), pointers.len() as i32, x, y)
        };
    }

    /// Seconds since the context started.
    pub fn time(&self) -> f64 {
        unsafe { sys::cui_time(self.raw) }
    }

    pub fn delta_time(&self) -> f32 {
        unsafe { sys::cui_delta_time(self.raw) }
    }

    pub fn frame_count(&self) -> u64 {
        unsafe { sys::cui_frame_count(self.raw) }
    }

    pub fn needs_redraw(&self) -> bool {
        unsafe { sys::cui_needs_redraw(self.raw) }
    }

    /// Seconds until the next timer wants a frame.
    pub fn next_wakeup(&self) -> f32 {
        unsafe { sys::cui_next_wakeup(self.raw) }
    }

    pub fn request_redraw(&mut self) {
        unsafe { sys::cui_request_redraw(self.raw) };
    }

    pub fn request_wakeup(&mut self, seconds: f32) {
        unsafe { sys::cui_request_wakeup(self.raw, seconds) };
    }

    pub fn viewport_size(&self) -> (f32, f32) {
        let size = unsafe { sys::cui_viewport_size(self.raw) };
        (size.x, size.y)
    }

    pub fn dpi_scale(&self) -> f32 {
        unsafe { sys::cui_dpi_scale(self.raw) }
    }

    pub fn set_cursor(&mut self, cursor: Cursor) {
        unsafe { sys::cui_set_cursor(self.raw, cursor.raw()) };
    }

    pub fn cursor(&self) -> Cursor {
        Cursor::from_raw(unsafe { sys::cui_get_cursor(self.raw) })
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

    /// Renders the last frame and writes it as a PNG.
    pub fn write_png(&self, path: &str) -> bool {
        let pixels = self.render_rgba();
        self.write_png_rgba(path, self.width, self.height, &pixels)
    }

    /// Writes RGBA8 pixels as a PNG; `stride` is bytes per row, so a cropped
    /// buffer works. Returns `false` when the file cannot be written.
    pub fn write_png_rgba(&self, path: &str, width: i32, height: i32, pixels: &[u8]) -> bool {
        if width <= 0 || height <= 0 || pixels.len() < (width * height * 4) as usize {
            return false;
        }
        let path = CString::new(path.replace('\0', "")).unwrap_or_default();
        unsafe {
            sys::cui_write_png(
                path.as_ptr(),
                pixels.as_ptr().cast(),
                width,
                height,
                width * 4,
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
