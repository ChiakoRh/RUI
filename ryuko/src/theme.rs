use std::ffi::CStr;

use ryuko_sys as sys;

use crate::canvas::{Color, Token};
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
