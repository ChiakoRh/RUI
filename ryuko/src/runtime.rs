//! Identity, state, focus, raw drawing, scrolling, clipboard and frame timing.

use std::ffi::CStr;
use std::mem::{align_of, size_of};
use std::ptr;

use ryuko_sys as sys;

use crate::canvas::{corners, Color};
use crate::font::FontRole;
use crate::input::{Key, KeyCombo, Mods};
use crate::media::Texture;
use crate::ui::{Id, Rect, Ui};

fn points(list: &[(f32, f32)]) -> Vec<sys::cui_vec2> {
    list.iter().map(|&(x, y)| sys::cui_vec2 { x, y }).collect()
}

fn vec2(p: (f32, f32)) -> sys::cui_vec2 {
    sys::cui_vec2 { x: p.0, y: p.1 }
}

/// Frees a `state_box` value when CUI drops the slot or the context goes.
unsafe extern "C" fn drop_box<T>(_ui: *mut sys::cui_ctx, data: *mut std::ffi::c_void) {
    if data.is_null() {
        return;
    }
    // `data` is the slot itself; the boxed value is the pointer stored in it.
    let value = unsafe { *(data.cast::<*mut T>()) };
    if !value.is_null() {
        // SAFETY: `value` came from `Box::into_raw` for this slot.
        drop(unsafe { Box::from_raw(value) });
    }
}

/// Runs `pop` when it drops, so a panic cannot leave CUI unbalanced.
struct Scope {
    raw: *mut sys::cui_ctx,
    pop: fn(*mut sys::cui_ctx),
}

impl Scope {
    fn new(raw: *mut sys::cui_ctx, pop: fn(*mut sys::cui_ctx)) -> Self {
        Self { raw, pop }
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        (self.pop)(self.raw);
    }
}

impl<'a> Ui<'a> {
    // ---- identity -------------------------------------------------------

    /// The id CUI derives from `text` right now.
    pub fn make_id(&self, text: &str) -> Id {
        let owned = std::ffi::CString::new(text.replace('\0', "")).unwrap_or_default();
        // CUI hashes the bytes and keeps no pointer.
        Id(unsafe { sys::cui_make_id(self.raw, owned.as_ptr()) })
    }

    /// Runs `f` with `text` pushed on the id stack.
    pub fn with_id<F: FnOnce(&mut Ui)>(&mut self, text: &str, f: F) {
        let ptr = self.arena.cstr(text);
        unsafe { sys::cui_push_id(self.raw, ptr) };
        let _guard = Scope::new(self.raw, |raw| unsafe { sys::cui_pop_id(raw) });
        f(self);
    }

    /// Runs `f` with an integer pushed on the id stack, for list rows.
    pub fn with_id_int<F: FnOnce(&mut Ui)>(&mut self, value: i32, f: F) {
        unsafe { sys::cui_push_id_int(self.raw, value) };
        let _guard = Scope::new(self.raw, |raw| unsafe { sys::cui_pop_id(raw) });
        f(self);
    }

    /// The rectangle a widget had in the previous frame.
    pub fn rect_of(&self, id: Id) -> Rect {
        Rect::from(unsafe { sys::cui_get_rect(self.raw, id.0) })
    }

    /// True when the pointer was over the last widget drawn.
    pub fn last_hovered(&self) -> bool {
        unsafe { sys::cui_last_hovered(self.raw) }
    }

    // ---- state and animation --------------------------------------------

    /// Persistent per-id storage. CUI zeroes a new slot; `T::default()` is
    /// written once so a type with a non-zero default starts correct.
    ///
    /// `T` must not contain references, and its alignment must fit a C
    /// allocation (16 bytes covers every normal type).
    pub fn state<T: Copy + Default + 'static>(&mut self, id: &str) -> &mut T {
        if align_of::<T>() > 16 {
            panic!("state type needs more than 16-byte alignment");
        }
        let key = self.make_id(id).0 | 1;
        // A separate slot records whether the value was written yet.
        let flag =
            unsafe { sys::cui_state(self.raw, key ^ 0x5EED_5EED, size_of::<u32>()) } as *mut u32;
        let slot = unsafe { sys::cui_state(self.raw, key, size_of::<T>()) } as *mut T;
        // SAFETY: both pointers come from CUI's zeroed, C-allocated slots, which
        // outlive the frame and are aligned for any normal type.
        unsafe {
            if *flag == 0 {
                ptr::write(slot, T::default());
                *flag = 1;
            }
            &mut *slot
        }
    }

    /// Persistent storage for a type that owns resources, such as a texture
    /// handle or a boxed table. The value is built once, kept between frames,
    /// and dropped when CUI frees the slot or destroys the context. It is the
    /// `state` slot with `cui_state_on_free` set to the drop.
    pub fn state_box<T: Default + 'static>(&mut self, id: &str) -> &mut T {
        if align_of::<*mut T>() > 16 {
            panic!("state type needs more than 16-byte alignment");
        }
        let key = self.make_id(id).0 | 1;
        let slot = unsafe { sys::cui_state(self.raw, key, size_of::<*mut T>()) } as *mut *mut T;
        // SAFETY: `slot` is a zeroed, C-allocated pointer slot that outlives
        // the frame; the value behind it is owned until CUI runs the free hook.
        unsafe {
            if (*slot).is_null() {
                *slot = Box::into_raw(Box::new(T::default()));
                sys::cui_state_on_free(self.raw, key, Some(drop_box::<T>));
            }
            &mut **slot
        }
    }

    /// Eases toward `target` and returns the value for this frame.
    pub fn animate(&mut self, id: &str, target: f32) -> f32 {
        let id = self.make_id(id);
        unsafe { sys::cui_animate(self.raw, id.0, target) }
    }

    /// A spring toward `target`; `bounce` above 0 overshoots.
    pub fn animate_spring(&mut self, id: &str, target: f32, duration: f32, bounce: f32) -> f32 {
        let id = self.make_id(id);
        unsafe { sys::cui_animate_spring(self.raw, id.0, target, duration, bounce) }
    }

    // ---- focus and disabled ---------------------------------------------

    /// Asks for keyboard focus on `id` next frame.
    pub fn request_focus(&mut self, id: Id) {
        unsafe { sys::cui_request_component_focus(self.raw, id.0) };
    }

    /// True when `id` owns keyboard input this frame.
    pub fn has_input(&self, id: Id) -> bool {
        unsafe { sys::cui_component_has_input(self.raw, id.0) }
    }

    /// The id that owns keyboard input this frame.
    pub fn focused_id(&self) -> Id {
        Id(unsafe { sys::cui_focused_id(self.raw) })
    }

    /// Requests keyboard focus for the control named `id`; it takes effect
    /// when that control is next built. An unknown or disabled control leaves
    /// the current focus alone.
    pub fn focus(&mut self, id: &str) {
        let id = self.make_id(id);
        unsafe { sys::cui_focus_id(self.raw, id.0) };
    }

    pub fn focus_id(&mut self, id: Id) {
        unsafe { sys::cui_focus_id(self.raw, id.0) };
    }

    /// Clears keyboard focus.
    pub fn clear_focus(&mut self) {
        unsafe { sys::cui_focus_id(self.raw, 0) };
    }

    /// Copies `text` into CUI's frame arena and borrows it for the rest of the
    /// frame. The borrow cannot leave the frame closure, so the pointer stays
    /// valid while it is reachable.
    pub fn frame_strdup(&mut self, text: &str) -> Option<&str> {
        let text = self.arena.cstr(text);
        let copy = unsafe { sys::cui_frame_strdup(self.raw, text) };
        if copy.is_null() {
            return None;
        }
        // CUI owns the copy until the next frame begins.
        unsafe { CStr::from_ptr(copy) }.to_str().ok()
    }

    /// Zeroed memory from CUI's frame arena, borrowed for the rest of the
    /// frame. Useful for data a deferred canvas paint will read.
    pub fn frame_alloc(&mut self, size: usize) -> Option<&mut [u8]> {
        let ptr = unsafe { sys::cui_frame_alloc(self.raw, size) };
        if ptr.is_null() {
            return None;
        }
        // CUI zeroes it and keeps it until the next frame begins.
        Some(unsafe { std::slice::from_raw_parts_mut(ptr.cast::<u8>(), size) })
    }

    /// True when `id` should draw its focus ring (keyboard, not pointer).
    pub fn focus_visible(&self, id: Id) -> bool {
        unsafe { sys::cui_focus_visible(self.raw, id.0) }
    }

    /// Runs `f` with a focus scope pushed.
    pub fn with_focus_scope<F: FnOnce(&mut Ui)>(&mut self, id: Id, active: bool, f: F) {
        unsafe { sys::cui_push_focus_scope(self.raw, id.0, active) };
        let _guard = Scope::new(self.raw, |raw| unsafe { sys::cui_pop_focus_scope(raw) });
        f(self);
    }

    /// True inside a disabled scope.
    pub fn is_disabled(&self) -> bool {
        unsafe { sys::cui_is_disabled(self.raw) }
    }

    /// Runs `f` with every widget inside it disabled.
    pub fn disabled<F: FnOnce(&mut Ui)>(&mut self, disabled: bool, f: F) {
        unsafe { sys::cui_push_disabled(self.raw, disabled) };
        let _guard = Scope::new(self.raw, |raw| unsafe { sys::cui_pop_disabled(raw) });
        f(self);
    }

    // ---- raw drawing -----------------------------------------------------

    pub fn draw_rect(&mut self, rect: Rect, radius: f32, fill: Color) {
        unsafe { sys::cui_draw_rect(self.raw, rect.into(), corners(radius), fill.0) };
    }

    pub fn draw_rect_border(
        &mut self,
        rect: Rect,
        radius: f32,
        fill: Color,
        border: Color,
        width: f32,
    ) {
        unsafe {
            sys::cui_draw_rect_border(
                self.raw,
                rect.into(),
                corners(radius),
                fill.0,
                border.0,
                width,
            )
        };
    }

    pub fn draw_rect_gradient(&mut self, rect: Rect, radius: f32, top: Color, bottom: Color) {
        unsafe {
            sys::cui_draw_rect_gradient(self.raw, rect.into(), corners(radius), top.0, bottom.0)
        };
    }

    pub fn draw_shadow(
        &mut self,
        rect: Rect,
        radius: f32,
        blur: f32,
        spread: f32,
        offset: (f32, f32),
        color: Color,
    ) {
        unsafe {
            sys::cui_draw_shadow(
                self.raw,
                rect.into(),
                corners(radius),
                blur,
                spread,
                vec2(offset),
                color.0,
            )
        };
    }

    pub fn draw_line(&mut self, from: (f32, f32), to: (f32, f32), thickness: f32, color: Color) {
        unsafe { sys::cui_draw_line(self.raw, vec2(from), vec2(to), thickness, color.0) };
    }

    pub fn draw_polyline(
        &mut self,
        list: &[(f32, f32)],
        thickness: f32,
        color: Color,
        closed: bool,
    ) {
        let list = points(list);
        // CUI emits the vertices now and keeps no pointer.
        unsafe {
            sys::cui_draw_polyline(
                self.raw,
                list.as_ptr(),
                list.len() as i32,
                thickness,
                color.0,
                closed,
            )
        };
    }

    pub fn draw_polygon(&mut self, list: &[(f32, f32)], color: Color) {
        let list = points(list);
        unsafe { sys::cui_draw_polygon(self.raw, list.as_ptr(), list.len() as i32, color.0) };
    }

    pub fn draw_circle(&mut self, center: (f32, f32), radius: f32, color: Color) {
        unsafe { sys::cui_draw_circle(self.raw, vec2(center), radius, color.0) };
    }

    /// An arc from `from_deg` to `to_deg`, clockwise from three o'clock.
    pub fn draw_arc(
        &mut self,
        center: (f32, f32),
        radius: f32,
        from_deg: f32,
        to_deg: f32,
        thickness: f32,
        color: Color,
    ) {
        unsafe {
            sys::cui_draw_arc(
                self.raw,
                vec2(center),
                radius,
                from_deg,
                to_deg,
                thickness,
                color.0,
            )
        };
    }

    /// Draws one line at `position`, the top-left of the text box.
    pub fn draw_text(
        &mut self,
        text: &str,
        position: (f32, f32),
        size: f32,
        role: FontRole,
        color: Color,
    ) {
        let text = std::ffi::CString::new(text.replace('\0', "")).unwrap_or_default();
        // Drawn now; the C string is not kept.
        unsafe {
            sys::cui_draw_text(
                self.raw,
                role.raw(),
                size,
                vec2(position),
                color.0,
                text.as_ptr(),
                text.as_bytes().len() as i32,
            )
        };
    }

    pub fn draw_icon(&mut self, name: &str, rect: Rect, size: f32, color: Color) {
        let name = self.arena.cstr(name);
        unsafe { sys::cui_draw_icon(self.raw, name, rect.into(), size, color.0) };
    }

    pub fn draw_image(&mut self, texture: Texture, rect: Rect, uv: Rect, radius: f32, tint: Color) {
        unsafe {
            sys::cui_draw_image(
                self.raw,
                texture.0,
                rect.into(),
                uv.into(),
                corners(radius),
                tint.0,
            )
        };
    }

    /// Clips everything `f` draws to `rect`.
    pub fn clip<F: FnOnce(&mut Ui)>(&mut self, rect: Rect, f: F) {
        unsafe { sys::cui_push_clip(self.raw, rect.into()) };
        let _guard = Scope::new(self.raw, |raw| unsafe { sys::cui_pop_clip(raw) });
        f(self);
    }

    // ---- scrolling -------------------------------------------------------

    /// Scrolls `scroll_id` the least that shows `row`.
    pub fn scroll_reveal(&mut self, scroll_id: &str, row: Id) {
        let scroll_id = self.arena.cstr(scroll_id);
        unsafe { sys::cui_scroll_reveal(self.raw, scroll_id, row.0) };
    }

    /// Claims wheel input over `rect` for `id`.
    pub fn wheel_region(&mut self, id: Id, rect: Rect) {
        unsafe { sys::cui_wheel_region(self.raw, id.0, rect.into()) };
    }

    /// The wheel movement aimed at `id` this frame, in lines, or `None`.
    pub fn wheel_take(&mut self, id: Id) -> Option<(f32, f32)> {
        let mut delta = sys::cui_vec2 { x: 0.0, y: 0.0 };
        let taken = unsafe { sys::cui_wheel_take(self.raw, id.0, &mut delta) };
        taken.then_some((delta.x, delta.y))
    }

    // ---- clipboard -------------------------------------------------------

    pub fn set_clipboard(&mut self, text: &str) {
        let text = self.arena.cstr(text);
        unsafe { sys::cui_set_clipboard_text(self.raw, text) };
    }

    /// The host clipboard, empty when the platform has none.
    pub fn clipboard(&self) -> String {
        let ptr = unsafe { sys::cui_get_clipboard_text(self.raw) };
        if ptr.is_null() {
            return String::new();
        }
        // The host owns the buffer; copied before it can change.
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }

    // ---- time and frame --------------------------------------------------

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

    /// True when something changed since the last frame.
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

    // ---- host queries ----------------------------------------------------

    pub fn viewport_size(&self) -> (f32, f32) {
        let size = unsafe { sys::cui_viewport_size(self.raw) };
        (size.x, size.y)
    }

    pub fn dpi_scale(&self) -> f32 {
        unsafe { sys::cui_dpi_scale(self.raw) }
    }

    pub fn mouse_pos(&self) -> (f32, f32) {
        let pos = unsafe { sys::cui_mouse_pos(self.raw) };
        (pos.x, pos.y)
    }

    pub fn mouse_down(&self, button: crate::MouseButton) -> bool {
        unsafe { sys::cui_mouse_down(self.raw, button.raw()) }
    }

    pub fn mouse_clicked(&self, button: crate::MouseButton) -> bool {
        unsafe { sys::cui_mouse_clicked(self.raw, button.raw()) }
    }

    pub fn touch_count(&self) -> i32 {
        unsafe { sys::cui_touch_count(self.raw) }
    }

    pub fn touch_down(&self, finger: i32) -> bool {
        unsafe { sys::cui_touch_down(self.raw, finger) }
    }

    pub fn touch_pressed(&self, finger: i32) -> bool {
        unsafe { sys::cui_touch_pressed(self.raw, finger) }
    }

    pub fn touch_released(&self, finger: i32) -> bool {
        unsafe { sys::cui_touch_released(self.raw, finger) }
    }

    pub fn touch_pos(&self, finger: i32) -> (f32, f32) {
        let pos = unsafe { sys::cui_touch_pos(self.raw, finger) };
        (pos.x, pos.y)
    }

    pub fn key_pressed(&self, key: Key) -> bool {
        unsafe { sys::cui_key_pressed(self.raw, key.raw()) }
    }

    /// The combination as CUI prints it, such as `"Ctrl Shift K"`.
    pub fn shortcut_label(&mut self, combo: KeyCombo) -> String {
        let ptr = unsafe { sys::cui_shortcut_label(self.raw, combo.raw()) };
        if ptr.is_null() {
            return String::new();
        }
        // CUI formats it into frame memory, so copy it out now.
        unsafe { std::ffi::CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }

    pub fn key_down(&self, key: Key) -> bool {
        unsafe { sys::cui_key_down(self.raw, key.raw()) }
    }

    /// Held state eligible for default actions.
    pub fn key_action_down(&self, key: Key) -> bool {
        unsafe { sys::cui_key_action_down(self.raw, key.raw()) }
    }

    pub fn key_mods(&self) -> Mods {
        Mods(unsafe { sys::cui_key_mods(self.raw) })
    }

    /// True while a key repeats after being held.
    pub fn input_repeated(&self) -> bool {
        unsafe { sys::cui_input_repeated(self.raw) }
    }

    /// True when `mods` and `key` are pressed, as `cui_shortcut`.
    pub fn shortcut(&self, mods: Mods, key: Key) -> bool {
        unsafe { sys::cui_shortcut(self.raw, mods.0, key.raw()) }
    }

    pub fn window_focused(&self) -> bool {
        unsafe { sys::cui_window_focused(self.raw) }
    }

    pub fn wants_keyboard(&self) -> bool {
        unsafe { sys::cui_wants_keyboard(self.raw) }
    }

    pub fn wants_mouse(&self) -> bool {
        unsafe { sys::cui_wants_mouse(self.raw) }
    }

    pub fn file_drag_active(&self) -> bool {
        unsafe { sys::cui_file_drag_active(self.raw) }
    }

    pub fn dropped_file_count(&self) -> i32 {
        unsafe { sys::cui_dropped_file_count(self.raw) }
    }

    pub fn dropped_file(&self, index: i32) -> String {
        let ptr = unsafe { sys::cui_dropped_file(self.raw, index) };
        if ptr.is_null() {
            return String::new();
        }
        // The host owns the buffer; copied before the next frame.
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }

    pub fn set_cursor(&mut self, cursor: Cursor) {
        unsafe { sys::cui_set_cursor(self.raw, cursor.raw()) };
    }

    pub fn cursor(&self) -> Cursor {
        Cursor::from_raw(unsafe { sys::cui_get_cursor(self.raw) })
    }
}

/// A pointer cursor, as CUI's `cui_cursor`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Cursor {
    #[default]
    Arrow = 0,
    Hand,
    Text,
    ResizeEw,
    ResizeNs,
    Move,
    NotAllowed,
}

impl Cursor {
    pub(crate) fn raw(self) -> sys::cui_cursor {
        self as i32
    }

    pub(crate) fn from_raw(raw: sys::cui_cursor) -> Self {
        match raw {
            1 => Cursor::Hand,
            2 => Cursor::Text,
            3 => Cursor::ResizeEw,
            4 => Cursor::ResizeNs,
            5 => Cursor::Move,
            6 => Cursor::NotAllowed,
            _ => Cursor::Arrow,
        }
    }
}
