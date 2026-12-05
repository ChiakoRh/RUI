use std::ffi::CStr;

use ryuko_sys as sys;

use crate::canvas::{Color, Token};
use crate::feedback::Tone;
use crate::ui::Ui;

/// Light or dark, as CUI's `cui_theme_mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ThemeMode {
    #[default]
    Light = 0,
    Dark = 1,
}

impl ThemeMode {
    pub(crate) fn raw(self) -> sys::cui_theme_mode {
        match self {
            ThemeMode::Light => sys::cui_theme_mode_CUI_THEME_LIGHT,
            ThemeMode::Dark => sys::cui_theme_mode_CUI_THEME_DARK,
        }
    }

    pub(crate) fn from_raw(raw: sys::cui_theme_mode) -> Self {
        if raw == sys::cui_theme_mode_CUI_THEME_DARK {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        }
    }
}

/// The accent color, as CUI's `cui_accent`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Accent {
    #[default]
    Neutral = 0,
    Violet,
    Blue,
    Green,
    Amber,
    Orange,
    Coral,
    Rose,
}

impl Accent {
    pub const ALL: [Accent; 8] = [
        Accent::Neutral,
        Accent::Violet,
        Accent::Blue,
        Accent::Green,
        Accent::Amber,
        Accent::Orange,
        Accent::Coral,
        Accent::Rose,
    ];

    /// The name CUI shows, such as `"violet"`.
    pub fn name(self) -> &'static str {
        // CUI returns a pointer to a string literal, so it lives forever.
        let ptr = unsafe { sys::cui_accent_name(self.raw()) };
        if ptr.is_null() {
            return "neutral";
        }
        // Same literal: valid UTF-8 and `'static`.
        unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("neutral")
    }

    pub(crate) fn raw(self) -> sys::cui_accent {
        match self {
            Accent::Neutral => sys::cui_accent_CUI_ACCENT_NEUTRAL,
            Accent::Violet => sys::cui_accent_CUI_ACCENT_VIOLET,
            Accent::Blue => sys::cui_accent_CUI_ACCENT_BLUE,
            Accent::Green => sys::cui_accent_CUI_ACCENT_GREEN,
            Accent::Amber => sys::cui_accent_CUI_ACCENT_AMBER,
            Accent::Orange => sys::cui_accent_CUI_ACCENT_ORANGE,
            Accent::Coral => sys::cui_accent_CUI_ACCENT_CORAL,
            Accent::Rose => sys::cui_accent_CUI_ACCENT_ROSE,
        }
    }

    pub(crate) fn from_raw(raw: sys::cui_accent) -> Self {
        Self::ALL
            .into_iter()
            .find(|accent| accent.raw() == raw)
            .unwrap_or(Accent::Neutral)
    }
}

/// What a `theme_switcher` offers. `System` follows the host and changes no mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    #[default]
    Light,
    Dark,
    System,
}

impl Ui<'_> {
    /// Switches the running theme; the change applies from the next frame.
    pub fn set_theme(&mut self, mode: ThemeMode) {
        unsafe { sys::cui_set_theme(self.raw, mode.raw()) };
    }

    /// The active theme, for reading and customizing. Changes made here apply
    /// from the next frame.
    pub fn theme(&mut self) -> Theme<'_> {
        let raw = unsafe { sys::cui_theme_get(self.raw) };
        assert!(!raw.is_null(), "cui_theme_get returned null");
        // The theme lives inside the context and is valid for as long as it is.
        Theme {
            raw: unsafe { &mut *raw },
        }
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

    /// An icon button that flips between light and dark. Returns `true` on the
    /// click that changed the mode.
    pub fn theme_toggle(&mut self) -> bool {
        unsafe { sys::cui_theme_toggle(self.raw) }
    }

    /// A segmented control for light, dark and, with `with_system`, system.
    /// Returns `true` when the user picked another option.
    pub fn theme_switcher(&mut self, choice: &mut ThemeChoice, with_system: bool) -> bool {
        let mut raw = match *choice {
            ThemeChoice::Light => 0,
            ThemeChoice::Dark => 1,
            ThemeChoice::System => 2,
        };
        let changed = unsafe { sys::cui_theme_switcher(self.raw, &mut raw, with_system) };
        // CUI writes the choice back whether or not it changed.
        *choice = match raw {
            0 => ThemeChoice::Light,
            1 => ThemeChoice::Dark,
            _ => ThemeChoice::System,
        };
        changed
    }

    /// The color a token stands for right now.
    pub fn token_color(&self, token: Token) -> Color {
        Color(unsafe { sys::cui_token_color(self.raw, token.raw()) })
    }

    /// Turns a token color into its RGBA value; other colors pass through.
    /// Resolve before `Color::mix` or `Color::alpha`, which do plain RGBA math.
    pub fn resolve(&self, color: Color) -> Color {
        Color(unsafe { sys::cui_color_of(self.raw, color.0) })
    }
}

/// The active theme. Read a value or change it; CUI applies changes next frame.
pub struct Theme<'a> {
    raw: &'a mut sys::cui_theme,
}

impl Theme<'_> {
    /// One of the 35 semantic colors.
    pub fn color(&self, token: Token) -> Color {
        Color(self.raw.colors[token.raw() as usize])
    }

    pub fn set_color(&mut self, token: Token, color: Color) {
        self.raw.colors[token.raw() as usize] = color.0;
    }

    /// The color of a semantic tone.
    pub fn tone(&self, tone: Tone) -> Color {
        Color(match tone {
            Tone::Neutral => self.raw.colors[sys::cui_token_CUI_TOKEN_SURFACE as usize],
            Tone::Info => self.raw.tone_sky,
            Tone::Success => self.raw.tone_green,
            Tone::Warning => self.raw.tone_amber,
            Tone::Danger => self.raw.tone_rose,
            Tone::Violet => self.raw.tone_violet,
            Tone::Teal => self.raw.tone_teal,
            Tone::Rose => self.raw.tone_rose,
            Tone::Accent => self.raw.colors[sys::cui_token_CUI_TOKEN_ACCENT as usize],
        })
    }

    pub fn radius_control(&self) -> f32 {
        self.raw.radius_control
    }

    pub fn set_radius_control(&mut self, radius: f32) {
        self.raw.radius_control = radius;
    }

    pub fn radius_panel(&self) -> f32 {
        self.raw.radius_panel
    }

    pub fn set_radius_panel(&mut self, radius: f32) {
        self.raw.radius_panel = radius;
    }

    pub fn radius_surface(&self) -> f32 {
        self.raw.radius_surface
    }

    pub fn set_radius_surface(&mut self, radius: f32) {
        self.raw.radius_surface = radius;
    }

    /// Height of a small control; `md` and `lg` follow the same pattern.
    pub fn control_height(&self, size: crate::ui::ControlSize) -> f32 {
        match size {
            crate::ui::ControlSize::Sm => self.raw.control_sm,
            crate::ui::ControlSize::Md => self.raw.control_md,
            crate::ui::ControlSize::Lg => self.raw.control_lg,
        }
    }

    /// Body text size; `xs`, `sm` and `lg` are the other three steps.
    pub fn text_size(&self, step: TextStep) -> f32 {
        match step {
            TextStep::Xs => self.raw.text_xs,
            TextStep::Sm => self.raw.text_sm,
            TextStep::Body => self.raw.text_body,
            TextStep::Lg => self.raw.text_lg,
        }
    }

    pub fn set_text_size(&mut self, step: TextStep, size: f32) {
        match step {
            TextStep::Xs => self.raw.text_xs = size,
            TextStep::Sm => self.raw.text_sm = size,
            TextStep::Body => self.raw.text_body = size,
            TextStep::Lg => self.raw.text_lg = size,
        }
    }

    /// Heading size, `1` being `h1` (default 36).
    pub fn heading(&self, level: usize) -> f32 {
        self.raw.heading[level.saturating_sub(1).min(3)]
    }

    pub fn set_heading(&mut self, level: usize, size: f32) {
        self.raw.heading[level.saturating_sub(1).min(3)] = size;
    }

    /// `1` is normal motion, `0` reduced, above `1` slow motion.
    pub fn motion(&self) -> f32 {
        self.raw.motion
    }

    pub fn set_motion(&mut self, motion: f32) {
        self.raw.motion = motion;
    }

    /// The user's text scale, default `1`.
    pub fn font_scale(&self) -> f32 {
        self.raw.font_scale
    }

    pub fn set_font_scale(&mut self, scale: f32) {
        self.raw.font_scale = scale;
    }
}

/// One of the four text-size steps in a `Theme`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextStep {
    Xs,
    Sm,
    #[default]
    Body,
    Lg,
}
