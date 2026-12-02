use std::ffi::{c_char, c_void, CString};

use ryuko_sys as sys;

/// A canvas paint closure kept alive until the frame that renders it ends.
pub(crate) type PaintFn = Box<dyn FnMut(*mut sys::cui_ctx, sys::cui_rect)>;

/// A pointer array owned by the arena; valid until the frame ends.
#[derive(Clone, Copy)]
pub(crate) struct CStrArray {
    ptr: *const *const c_char,
    len: usize,
}

impl CStrArray {
    pub(crate) fn as_ptr(&self) -> *const *const c_char {
        self.ptr
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// Keeps every string and paint closure handed to CUI alive until the frame ends.
pub(crate) struct Arena {
    strings: Vec<CString>,
    // CUI copies some option structs but not the arrays they point at.
    arrays: Vec<Box<[*const c_char]>>,
    // The outer box gives each closure a stable address across Vec growth.
    #[allow(clippy::vec_box)]
    paints: Vec<Box<PaintFn>>,
}

impl Arena {
    pub(crate) fn new() -> Self {
        Self {
            strings: Vec::new(),
            arrays: Vec::new(),
            paints: Vec::new(),
        }
    }

    pub(crate) fn clear(&mut self) {
        self.strings.clear();
        self.arrays.clear();
        self.paints.clear();
    }

    /// Stores a pointer array and returns a view of it.
    pub(crate) fn array(&mut self, pointers: Vec<*const c_char>) -> CStrArray {
        let len = pointers.len();
        if len == 0 {
            return CStrArray {
                ptr: std::ptr::null(),
                len: 0,
            };
        }
        let boxed = pointers.into_boxed_slice();
        let ptr = boxed.as_ptr();
        self.arrays.push(boxed);
        CStrArray { ptr, len }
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
