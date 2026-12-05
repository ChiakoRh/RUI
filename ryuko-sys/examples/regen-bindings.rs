//! Regenerates `src/bindings.rs` from the vendored CUI headers.
//!
//! ```sh
//! cargo run -p ryuko-sys --example regen-bindings
//! ```
//!
//! Run it only when `upstream/cui` moves; the result is committed so that a
//! normal build never needs `bindgen` or `libclang`.

use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let include = manifest.join("upstream/cui/include");
    let out = manifest.join("src/bindings.rs");

    let bindings = bindgen::Builder::default()
        .header(include.join("cui/cui.h").to_string_lossy())
        .header(include.join("cui/cui_app.h").to_string_lossy())
        .header(include.join("cui/cui_render.h").to_string_lossy())
        .clang_arg(format!("-I{}", include.display()))
        .allowlist_function("cui_.*")
        .allowlist_type("cui_.*")
        .allowlist_var("CUI_.*")
        .allowlist_var("cui_.*")
        .generate_comments(false)
        .layout_tests(true)
        .derive_default(false)
        .generate()
        .expect("bindgen could not parse the CUI headers");

    bindings
        .write_to_file(&out)
        .expect("could not write src/bindings.rs");

    // The layout checks encode 64-bit sizes; the browser build has 32-bit
    // pointers and would fail to const-evaluate them. One file serves both.
    let text = std::fs::read_to_string(&out).expect("could not read src/bindings.rs");
    let text = text.replace(
        "\nconst _: () = {",
        "\n#[cfg(not(target_arch = \"wasm32\"))]\nconst _: () = {",
    );
    std::fs::write(&out, text).expect("could not rewrite src/bindings.rs");
    println!("wrote {}", out.display());
}
