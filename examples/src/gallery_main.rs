//! The `gallery` binary: renders one catalog demo to a PNG. The demo code and
//! the catalog live in `gallery.rs`, which is also the `ryuko_gallery` library
//! target the site's WebAssembly preview links against.

fn main() {
    ryuko_gallery::cli();
}
