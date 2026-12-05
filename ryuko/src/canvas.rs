use std::any::Any;
use std::cell::RefCell;
use std::ffi::{c_void, CString};
use std::marker::PhantomData;
use std::mem;
use std::panic::{catch_unwind, AssertUnwindSafe};

use ryuko_sys as sys;

use crate::arena::PaintFn;
use crate::font::FontRole;
use crate::ui::{Rect, Size, Ui};

/// A theme token, as CUI's `cui_token`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Token {
    None = 0,
    Background,
    Surface,
    SurfaceRaised,
    SurfaceMuted,
    Foreground,
    TextSecondary,
    TextMuted,
    Border,
    BorderSubtle,
    BorderStrong,
    Accent,
    AccentStrong,
    AccentSubtle,
    AccentForeground,
    Success,
    Warning,
    Danger,
    Info,
    ControlOn,
    ControlGlyph,
    ControlTrack,
    ControlTrackHover,
    ControlThumb,
    ControlThumbOn,
    Hover,
    Active,
    Scrim,
    FocusRing,
    Series1,
    Series2,
    Series3,
    Series4,
    Series5,
    Series6,
}

impl Token {
    pub(crate) fn raw(self) -> sys::cui_token {
        self as i32
    }
}

/// A color: raw RGBA or a theme token.
#[derive(Clone, Copy, Debug)]
pub struct Color(pub(crate) sys::cui_color);

impl PartialEq for Color {
    fn eq(&self, other: &Self) -> bool {
        (self.0.r, self.0.g, self.0.b, self.0.a) == (other.0.r, other.0.g, other.0.b, other.0.a)
    }
}

impl Eq for Color {}

impl Color {
    pub const TRANSPARENT: Color = Color(sys::cui_color {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    });

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self(sys::cui_color { r, g, b, a: 255 })
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(sys::cui_color { r, g, b, a })
    }

    /// A semantic color that follows the theme and the accent.
    pub const fn token(token: Token) -> Self {
        // CUI marks token colors with the 0xC5, 0x1D signature.
        Self(sys::cui_color {
            r: token as u8,
            g: 0xC5,
            b: 0x1D,
            a: 0,
        })
    }

    pub fn r(&self) -> u8 {
        self.0.r
    }

    pub fn g(&self) -> u8 {
        self.0.g
    }

    pub fn b(&self) -> u8 {
        self.0.b
    }

    pub fn a(&self) -> u8 {
        self.0.a
    }

    /// Blends toward `other` by `t` in 0..=1 in OKLab, as `cui_mix`.
    /// Both colors must be resolved RGBA, not tokens.
    pub fn mix(self, other: Color, t: f32) -> Color {
        // Pure color math in CUI, no context or state.
        Color(unsafe { sys::cui_mix(self.0, other.0, t) })
    }

    /// Multiplies the alpha by `multiplier`, as `cui_alpha`.
    pub fn alpha(self, multiplier: f32) -> Color {
        // Pure color math in CUI, no context or state.
        Color(unsafe { sys::cui_alpha(self.0, multiplier) })
    }

    /// A color from OKLCH: lightness 0..=1, chroma, hue in degrees, alpha 0..=1.
    pub fn oklch(l: f32, c: f32, h_degrees: f32, alpha: f32) -> Color {
        // Pure color math in CUI, no context or state.
        Color(unsafe { sys::cui_oklch(l, c, h_degrees, alpha) })
    }
}

/// Options for `canvas`. Mirrors `cui_canvas_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CanvasOpts {
    focusable: bool,
    component_input: bool,
}

impl CanvasOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Tab stop; Enter or Space clicks it.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Requires `focusable`: the host routes keys instead of button activation.
    pub fn component_input(mut self, component_input: bool) -> Self {
        self.component_input = component_input;
        self
    }
}

/// What `canvas` reports about the pointer.
#[derive(Clone, Copy, Debug, Default)]
pub struct CanvasResult {
    /// The canvas rectangle from the previous frame.
    pub rect: Rect,
    pub hovered: bool,
    pub pressed: bool,
    pub clicked: bool,
    /// The pointer relative to the rectangle's top-left corner.
    pub mouse: (f32, f32),
}

impl From<sys::cui_canvas_result> for CanvasResult {
    fn from(raw: sys::cui_canvas_result) -> Self {
        Self {
            rect: raw.rect.into(),
            hovered: raw.hovered,
            pressed: raw.pressed,
            clicked: raw.clicked,
            mouse: (raw.mouse.x, raw.mouse.y),
        }
    }
}

/// The drawing surface handed to a `canvas` paint closure.
pub struct Canvas {
    raw: *mut sys::cui_ctx,
    rect: Rect,
    _not_send: PhantomData<*mut ()>,
}

impl Canvas {
    /// Where the canvas was laid out in the previous frame.
    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn fill_rect(&mut self, rect: Rect, radius: f32, color: Color) {
        unsafe { sys::cui_draw_rect(self.raw, rect.into(), corners(radius), color.0) };
    }

    pub fn stroke_rect(&mut self, rect: Rect, radius: f32, color: Color, width: f32) {
        let fill = Color::TRANSPARENT.0;
        unsafe {
            sys::cui_draw_rect_border(self.raw, rect.into(), corners(radius), fill, color.0, width)
        };
    }

    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), thickness: f32, color: Color) {
        let from = sys::cui_vec2 {
            x: from.0,
            y: from.1,
        };
        let to = sys::cui_vec2 { x: to.0, y: to.1 };
        unsafe { sys::cui_draw_line(self.raw, from, to, thickness, color.0) };
    }

    pub fn circle(&mut self, center: (f32, f32), radius: f32, color: Color) {
        let center = sys::cui_vec2 {
            x: center.0,
            y: center.1,
        };
        unsafe { sys::cui_draw_circle(self.raw, center, radius, color.0) };
    }

    /// Draws a Lucide icon centered in `rect`, by its CUI icon name.
    pub fn icon(&mut self, name: &str, rect: Rect, size: f32, color: Color) {
        let name = CString::new(name.replace('\0', "")).unwrap_or_default();
        unsafe { sys::cui_draw_icon(self.raw, name.as_ptr(), rect.into(), size, color.0) };
    }

    /// Draws a line of body text at `position` (the baseline start).
    pub fn text(&mut self, text: &str, position: (f32, f32), size: f32, color: Color) {
        self.text_font(text, position, size, color, FontRole::Body);
    }

    /// Draws a line of text in `font` at `position` (the baseline start).
    pub fn text_font(
        &mut self,
        text: &str,
        position: (f32, f32),
        size: f32,
        color: Color,
        font: FontRole,
    ) {
        let text = CString::new(text.replace('\0', "")).unwrap_or_default();
        let position = sys::cui_vec2 {
            x: position.0,
            y: position.1,
        };
        // Drawn into the vertex list now; the C string is not kept.
        unsafe {
            sys::cui_draw_text(
                self.raw,
                font.raw(),
                size,
                position,
                color.0,
                text.as_ptr(),
                text.as_bytes().len() as i32,
            );
        }
    }
}

pub(crate) fn corners(radius: f32) -> sys::cui_corners {
    sys::cui_corners {
        tl: radius,
        tr: radius,
        br: radius,
        bl: radius,
    }
}

impl<'a> Ui<'a> {
    /// A box of the given size that the closure paints. The closure runs when
    /// the frame renders, so it may be called after `canvas` returns.
    pub fn canvas<F: FnMut(&mut Canvas) + 'static>(
        &mut self,
        id: &str,
        width: Size,
        height: Size,
        opts: CanvasOpts,
        mut f: F,
    ) -> CanvasResult {
        let mut raw: sys::cui_canvas_opts = unsafe { mem::zeroed() };
        raw.focusable = opts.focusable;
        raw.component_input = opts.component_input;

        let paint: PaintFn = Box::new(move |raw_ctx, raw_rect| {
            let mut canvas = Canvas {
                raw: raw_ctx,
                rect: raw_rect.into(),
                _not_send: PhantomData,
            };
            f(&mut canvas);
        });
        let user = self.arena.add_paint(paint);
        let id = self.arena.cstr(id);

        let result = unsafe {
            if raw.focusable || raw.component_input {
                sys::cui_canvas_ex(
                    self.raw,
                    id,
                    width.raw(),
                    height.raw(),
                    Some(paint_trampoline),
                    user,
                    0,
                    &raw,
                )
            } else {
                // A zeroed options struct is what `cui_canvas` takes.
                sys::cui_canvas(
                    self.raw,
                    id,
                    width.raw(),
                    height.raw(),
                    Some(paint_trampoline),
                    user,
                    0,
                )
            }
        };
        result.into()
    }
}

/// Runs a boxed paint closure stored in the frame arena.
unsafe extern "C" fn paint_trampoline(
    ui: *mut sys::cui_ctx,
    rect: sys::cui_rect,
    user: *mut c_void,
) {
    let paint = &mut *(user as *mut PaintFn);
    // A panic must not unwind through C; it is re-raised after the frame.
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| paint(ui, rect))) {
        PANIC.with(|slot| *slot.borrow_mut() = Some(payload));
    }
}

thread_local! {
    static PANIC: RefCell<Option<Box<dyn Any + Send>>> = const { RefCell::new(None) };
}

/// Holds a panic caught in a C callback until the caller can re-raise it.
pub(crate) fn stash_panic(payload: Box<dyn Any + Send>) {
    PANIC.with(|slot| *slot.borrow_mut() = Some(payload));
}

/// Takes a panic caught in a C callback, to re-raise it.
pub(crate) fn take_panic() -> Option<Box<dyn Any + Send>> {
    PANIC.with(|slot| slot.borrow_mut().take())
}
