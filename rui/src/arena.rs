use std::ffi::{c_char, c_void, CString};

use rui_sys as sys;

/// A canvas paint closure kept alive until the frame that renders it ends.
pub(crate) type PaintFn = Box<dyn FnMut(*mut sys::cui_ctx, sys::cui_rect)>;

/// Keeps every string and paint closure handed to CUI alive until the frame ends.
pub(crate) struct Arena {
    strings: Vec<CString>,
    // The outer box gives each closure a stable address across Vec growth.
    #[allow(clippy::vec_box)]
    paints: Vec<Box<PaintFn>>,
}

impl Arena {
    pub(crate) fn new() -> Self {
        Self {
            strings: Vec::new(),
            paints: Vec::new(),
        }
    }

    pub(crate) fn clear(&mut self) {
        self.strings.clear();
        self.paints.clear();
    }

    /// Interior NULs are dropped: C cannot see past them.
    pub(crate) fn cstr(&mut self, text: &str) -> *const c_char {
        let owned = CString::new(text.replace('\0', "")).unwrap_or_default();
        let ptr = owned.as_ptr();
        self.strings.push(owned);
        ptr
    }

    /// Returns a pointer CUI can hand back to the paint trampoline.
    pub(crate) fn add_paint(&mut self, paint: PaintFn) -> *mut c_void {
        let slot = Box::new(paint);
        // The box lives on the heap, so this address survives the Vec growing.
        let ptr = (&*slot as *const PaintFn as *mut PaintFn).cast::<c_void>();
        self.paints.push(slot);
        ptr
    }
}
