//! Live component scenes for the Ryuko site.
//!
//! `ryuko-sys/web/host/web_host.c` owns the context, input and pixels; the
//! scenes themselves are the same ones the gallery binary and the screenshots
//! use, shared through the `ryuko-examples` library target. The page finds a
//! scene by catalog id and falls back to the PNG shot otherwise.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;
use std::sync::OnceLock;

use ryuko_gallery::{draw, DEMOS, State};

// The C shim in ryuko-sys owns the module's heap. Rust's default wasm allocator
// keeps a second heap from the same base, and the two overwrite each other once
// a scene allocates as much as the gallery state does. Use the shim's malloc.
struct ShimAlloc;

unsafe extern "C" {
    fn malloc(n: usize) -> *mut u8;
    fn free(p: *mut u8);
}

unsafe impl std::alloc::GlobalAlloc for ShimAlloc {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        if layout.align() <= 16 {
            return malloc(layout.size().max(1));
        }
        let extra = layout.align() + std::mem::size_of::<usize>();
        let base = malloc(layout.size() + extra);
        if base.is_null() {
            return base;
        }
        let aligned = (base as usize + std::mem::size_of::<usize>() + layout.align() - 1)
            & !(layout.align() - 1);
        (aligned as *mut usize).sub(1).write(base as usize);
        aligned as *mut u8
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        if layout.align() <= 16 {
            free(ptr);
        } else {
            let base = (ptr as *mut usize).sub(1).read();
            free(base as *mut u8);
        }
    }
}

#[global_allocator]
static ALLOC: ShimAlloc = ShimAlloc;

/// The gallery gives every demo this much room and crops the empty part. The
/// page does the same crop after the first paint.
const HEIGHT: f32 = 620.0;

// One state per catalog id: every demo id has a single scene, and several
// previews of it (light and dark side by side) can share the state. Keying by
// the context would grow without bound, because the host does not report when
// a context is freed. `State` holds raw pointers, so it stays thread local.
thread_local! {
    static STATE: RefCell<HashMap<usize, State>> = RefCell::new(HashMap::new());
}

fn with_state(index: usize, f: impl FnOnce(&mut State)) {
    STATE.with(|cell| {
        let mut map = cell.borrow_mut();
        f(map.entry(index).or_insert_with(State::new));
    });
}

fn cstrs() -> &'static [CString] {
    static NAMES_OWNED: OnceLock<Vec<CString>> = OnceLock::new();
    NAMES_OWNED.get_or_init(|| {
        DEMOS
            .iter()
            .map(|d| CString::new(d.id).unwrap_or_default())
            .collect()
    })
}

// The host owns the context and calls into this module only from the page's
// thread, so a single locked state is enough.
extern "C" {
    // Lives in web_host.o. Calling it forces the whole host object into the
    // link, which is where every inst_* export the page needs comes from.
    fn web_sizeof_vertex() -> i32;
}

#[no_mangle]
pub extern "C" fn web_content_count() -> i32 {
    let _ = unsafe { web_sizeof_vertex() };
    DEMOS.len() as i32
}

#[no_mangle]
pub extern "C" fn web_content_name(i: i32) -> *const std::os::raw::c_char {
    cstrs()
        .get(i as usize)
        .map_or(std::ptr::null(), |n| n.as_ptr())
}

#[no_mangle]
pub extern "C" fn web_content_width(i: i32) -> f32 {
    DEMOS.get(i as usize).map_or(0.0, |d| d.w as f32)
}

#[no_mangle]
pub extern "C" fn web_content_height(_i: i32) -> f32 {
    HEIGHT
}

#[no_mangle]
pub extern "C" fn web_content_accent(_i: i32) -> i32 {
    -1
}

#[no_mangle]
pub extern "C" fn web_content_theme(_i: i32) -> i32 {
    -1
}

#[no_mangle]
pub extern "C" fn web_content_warmup(_i: i32) -> i32 {
    2
}

#[no_mangle]
pub extern "C" fn web_content_input(_i: i32, _ctx: *mut ryuko::sys::cui_ctx, _f: i32) {}

#[no_mangle]
pub extern "C" fn web_content_build(i: i32, ctx: *mut ryuko::sys::cui_ctx, _f: i32) {
    let Some(demo) = DEMOS.get(i as usize) else {
        return;
    };
    with_state(i as usize, |state| unsafe {
        ryuko::with_raw_ui(ctx, |ui| draw(demo.id, ui, state));
    });
}
