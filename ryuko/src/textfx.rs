use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::font::FontRole;
use crate::ui::{Size, Ui};

/// Shared options of the text effects. Mirrors `cui_text_fx_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TextFxOpts {
    font: FontRole,
    size: f32,
    color: Option<Color>,
    width: Size,
    nowrap: bool,
    speed: f32,
    delay: f32,
    caret: bool,
}

impl TextFxOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn font(mut self, font: FontRole) -> Self {
        self.font = font;
        self
    }

    /// Point size; `0.0` keeps the theme's body size.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Keeps the text on one line instead of wrapping it.
    pub fn nowrap(mut self, nowrap: bool) -> Self {
        self.nowrap = nowrap;
        self
    }

    /// Shimmer: sweeps per second. Typewriter: characters per second.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Seconds before the effect starts.
    pub fn delay(mut self, delay: f32) -> Self {
        self.delay = delay;
        self
    }

    /// Typewriter: a blinking caret while typing.
    pub fn caret(mut self, caret: bool) -> Self {
        self.caret = caret;
        self
    }

    fn raw(&self) -> sys::cui_text_fx_opts {
        let mut raw: sys::cui_text_fx_opts = unsafe { mem::zeroed() };
        raw.font = self.font.raw();
        raw.size = self.size;
        if let Some(color) = self.color {
            raw.color = color.0;
        }
        raw.width = self.width.raw();
        raw.nowrap = self.nowrap;
        raw.speed = self.speed;
        raw.delay = self.delay;
        raw.caret = self.caret;
        raw
    }
}

/// Options for `gradient_text`. Mirrors `cui_gradient_text_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct GradientTextOpts {
    font: FontRole,
    size: f32,
    from: Option<Color>,
    to: Option<Color>,
    animate: bool,
    width: Size,
}

impl GradientTextOpts {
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

    /// Color at the left edge; the default is the accent, or the text color
    /// under the neutral accent.
    pub fn from(mut self, from: Color) -> Self {
        self.from = Some(from);
        self
    }

    /// Color at the right edge; the default blends `from` toward the
    /// foreground color.
    pub fn to(mut self, to: Color) -> Self {
        self.to = Some(to);
        self
    }

    /// The gradient drifts along the text.
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }
}

impl Ui<'_> {
    /// Text with a highlight sweeping across it, for "Thinking..." states.
    pub fn shimmer_text(&mut self, text: &str, opts: TextFxOpts) {
        let raw = opts.raw();
        let text = self.arena.cstr(text);
        unsafe { sys::cui_shimmer_text_ex(self.raw, text, &raw) };
    }

    /// Types the text out. When the text grows (streamed tokens) it carries on;
    /// other changes start over. Returns true once complete.
    pub fn typewriter(&mut self, id: &str, text: &str, opts: TextFxOpts) -> bool {
        let raw = opts.raw();
        let id = self.arena.cstr(id);
        let text = self.arena.cstr(text);
        unsafe { sys::cui_typewriter_ex(self.raw, id, text, &raw) }
    }

    /// Words fade and rise into place one after another, again whenever the
    /// text changes.
    pub fn text_reveal(&mut self, id: &str, text: &str, opts: TextFxOpts) {
        let raw = opts.raw();
        let id = self.arena.cstr(id);
        let text = self.arena.cstr(text);
        unsafe { sys::cui_text_reveal_ex(self.raw, id, text, &raw) };
    }

    /// One word at a time; the next rolls up into place and the width follows.
    pub fn word_rotate(&mut self, id: &str, words: &[&str], interval: f32, opts: TextFxOpts) {
        let raw = opts.raw();
        let mut raw_words = Vec::with_capacity(words.len());
        for word in words {
            raw_words.push(self.arena.cstr(word));
        }
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_word_rotate_ex(
                self.raw,
                id,
                raw_words.as_ptr(),
                raw_words.len() as i32,
                interval,
                &raw,
            )
        };
    }

    /// A figure whose changed digits roll into place, up when the value rises
    /// and down when it falls. Pass the formatted text, e.g. `"$64,210"`.
    pub fn number_roll(&mut self, id: &str, text: &str, opts: TextFxOpts) {
        let raw = opts.raw();
        let id = self.arena.cstr(id);
        let text = self.arena.cstr(text);
        unsafe { sys::cui_number_roll_ex(self.raw, id, text, &raw) };
    }

    /// Text painted with a gradient from one color to another.
    pub fn gradient_text(&mut self, text: &str, opts: GradientTextOpts) {
        let mut raw: sys::cui_gradient_text_opts = unsafe { mem::zeroed() };
        raw.font = opts.font.raw();
        raw.size = opts.size;
        if let Some(from) = opts.from {
            raw.from = from.0;
        }
        if let Some(to) = opts.to {
            raw.to = to.0;
        }
        raw.animate = opts.animate;
        raw.width = opts.width.raw();
        let text = self.arena.cstr(text);
        unsafe { sys::cui_gradient_text_ex(self.raw, text, &raw) };
    }
}
