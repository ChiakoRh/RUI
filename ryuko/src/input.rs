//! Keys and modifier bits, as CUI's `cui_key` and `cui_mod`.

use ryuko_sys as sys;

/// A physical key, as CUI's `cui_key`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Key {
    #[default]
    None = 0,
    Tab,
    Enter,
    Escape,
    Backspace,
    Delete,
    Space,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    Num0,
    Num1,
    Num2,
    Num3,
    Num4,
    Num5,
    Num6,
    Num7,
    Num8,
    Num9,
    Minus,
    Equal,
    Comma,
    Period,
    Slash,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
}

/// Every key in discriminant order, so `Key::from_raw` can go backwards.
const ALL_KEYS: [Key; 68] = [
    Key::None,
    Key::Tab,
    Key::Enter,
    Key::Escape,
    Key::Backspace,
    Key::Delete,
    Key::Space,
    Key::Left,
    Key::Right,
    Key::Up,
    Key::Down,
    Key::Home,
    Key::End,
    Key::PageUp,
    Key::PageDown,
    Key::A,
    Key::B,
    Key::C,
    Key::D,
    Key::E,
    Key::F,
    Key::G,
    Key::H,
    Key::I,
    Key::J,
    Key::K,
    Key::L,
    Key::M,
    Key::N,
    Key::O,
    Key::P,
    Key::Q,
    Key::R,
    Key::S,
    Key::T,
    Key::U,
    Key::V,
    Key::W,
    Key::X,
    Key::Y,
    Key::Z,
    Key::Num0,
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
    Key::Minus,
    Key::Equal,
    Key::Comma,
    Key::Period,
    Key::Slash,
    Key::F1,
    Key::F2,
    Key::F3,
    Key::F4,
    Key::F5,
    Key::F6,
    Key::F7,
    Key::F8,
    Key::F9,
    Key::F10,
    Key::F11,
    Key::F12,
];

impl Key {
    pub(crate) fn raw(self) -> sys::cui_key {
        self as i32
    }

    /// The key with this `cui_key` value; `Key::None` when it is out of range.
    pub fn from_raw(raw: i32) -> Self {
        ALL_KEYS.get(raw as usize).copied().unwrap_or(Key::None)
    }

    /// The name CUI prints, such as `"Enter"` or `"K"`.
    pub fn name(self) -> &'static str {
        let ptr = unsafe { sys::cui_key_name(self.raw()) };
        if ptr.is_null() {
            return "";
        }
        // CUI returns a string literal, so it lives forever.
        unsafe { std::ffi::CStr::from_ptr(ptr) }
            .to_str()
            .unwrap_or("")
    }
}

/// Modifier bits, as CUI's `cui_mod`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods(pub i32);

impl Mods {
    pub const NONE: Mods = Mods(0);
    pub const SHIFT: Mods = Mods(1);
    pub const CTRL: Mods = Mods(2);
    pub const ALT: Mods = Mods(4);
    pub const SUPER: Mods = Mods(8);
    /// Command on macOS, Ctrl elsewhere, as `CUI_MOD_PRIMARY`.
    #[cfg(target_os = "macos")]
    pub const PRIMARY: Mods = Mods::SUPER;
    /// Command on macOS, Ctrl elsewhere, as `CUI_MOD_PRIMARY`.
    #[cfg(not(target_os = "macos"))]
    pub const PRIMARY: Mods = Mods::CTRL;

    pub fn bits(self) -> i32 {
        self.0
    }

    /// True when every bit in `other` is set.
    pub fn contains(self, other: Mods) -> bool {
        self.0 & other.0 == other.0
    }
}

impl std::ops::BitOr for Mods {
    type Output = Mods;
    fn bitor(self, rhs: Mods) -> Mods {
        Mods(self.0 | rhs.0)
    }
}

/// A key with its modifiers, as CUI's `cui_key_combo`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyCombo {
    pub mods: Mods,
    pub key: Key,
}

impl KeyCombo {
    pub fn new(mods: Mods, key: Key) -> Self {
        Self { mods, key }
    }

    pub(crate) fn raw(self) -> sys::cui_key_combo {
        sys::cui_key_combo {
            mods: self.mods.bits(),
            key: self.key.raw(),
        }
    }
}
