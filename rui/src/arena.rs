use std::ffi::{c_char, CString};

/// Keeps every string handed to CUI alive until the frame ends.
pub(crate) struct Arena {
    strings: Vec<CString>,
}

impl Arena {
    pub(crate) fn new() -> Self {
        Self {
            strings: Vec::new(),
        }
    }

    pub(crate) fn clear(&mut self) {
        self.strings.clear();
    }

    /// Interior NULs are dropped: C cannot see past them.
    pub(crate) fn cstr(&mut self, text: &str) -> *const c_char {
        let owned = CString::new(text.replace('\0', "")).unwrap_or_default();
        let ptr = owned.as_ptr();
        self.strings.push(owned);
        ptr
    }
}
