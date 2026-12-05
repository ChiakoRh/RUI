//! The gallery's `run` is one very large match, and the demos nest inside it.
//! The default 1 MB wasm stack overflows on the first frame, so raise it before
//! the cdylib is linked.

fn main() {
    println!("cargo:rustc-link-arg=-z");
    println!("cargo:rustc-link-arg=stack-size=8388608");
}
