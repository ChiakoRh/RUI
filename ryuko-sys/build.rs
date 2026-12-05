use std::env;
use std::path::{Path, PathBuf};

const CORE_SOURCES: &[&str] = &[
    "src/cui_core.c",
    "src/cui_theme.c",
    "src/cui_draw.c",
    "src/cui_text.c",
    "src/cui_layout.c",
    "src/cui_widgets.c",
    "src/cui_controls.c",
    "src/cui_textedit.c",
    "src/cui_overlay.c",
    "src/cui_data.c",
    "src/cui_charts.c",
    "src/cui_extras.c",
    "src/cui_actions.c",
    "src/cui_pickers.c",
    "src/cui_disclosure.c",
    "src/cui_loading.c",
    "src/cui_grid.c",
    "src/cui_treetable.c",
    "src/cui_code.c",
    "src/cui_markdown.c",
    "src/cui_editor.c",
    "src/cui_diff.c",
    "src/cui_tools.c",
    "src/cui_hex.c",
    "src/cui_social.c",
    "src/cui_media.c",
    "src/cui_planning.c",
    "src/cui_chrome.c",
    "src/cui_dock.c",
    "src/cui_viz.c",
    "src/cui_motion.c",
    "src/cui_ai.c",
    "src/cui_voice.c",
    "src/cui_image.c",
    "src/cui_nodes.c",
    "src/cui_flame.c",
    "src/cui_curves.c",
    "src/cui_timeline.c",
    "src/cui_dials.c",
    "src/cui_month.c",
    "src/cui_strings.c",
    "src/cui_devtools.c",
    "src/cui_graph.c",
    "src/cui_devpanels.c",
    "src/cui_regex.c",
    "src/cui_devviews.c",
    "src/cui_instrument.c",
    "src/cui_canvas.c",
    "src/cui_tour.c",
    "src/cui_photo.c",
    "src/cui_creative.c",
    "src/cui_files.c",
    "src/cui_terminal.c",
    "src/cui_emoji.c",
    "src/render/cui_render_sw.c",
    "src/render/cui_render_gl.c",
    "src/cui_font_data.c",
    "src/cui_inflate.c",
];

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let cui = manifest.join("upstream/cui");
    let target = env::var("TARGET").unwrap();
    let is_msvc = target.contains("msvc");
    let is_windows = target.contains("windows");
    let is_apple = target.contains("apple");
    let is_linux = target.contains("linux");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", cui.join("include").display());
    println!("cargo:rerun-if-changed={}", cui.join("src").display());
    println!("cargo:rerun-if-changed=glue");

    if target.starts_with("wasm32") {
        build_wasm(&manifest, &cui);
        return;
    }

    let mut build = cc::Build::new();
    build
        .include(cui.join("include"))
        .include(cui.join("src"))
        .include(cui.join("third_party"))
        .warnings(false);

    // MSVC has no -std:c99 and warns about it; its C mode is C89 plus the C99
    // features CUI uses.
    if !is_msvc {
        build.std("c99");
    }

    for source in CORE_SOURCES {
        build.file(cui.join(source));
    }
    build.file(manifest.join("glue/glue.c"));

    if env::var_os("CARGO_FEATURE_TEXT_SHAPING").is_some() {
        build.define("CUI_TEXT_SHAPING", None);
        build.file(cui.join("src/cui_bidi.c"));
        build.file(cui.join("src/cui_shape.c"));
    }

    if is_msvc {
        build
            .flag_if_supported("/utf-8")
            .flag_if_supported("/Gy")
            .flag_if_supported("/Gw")
            .define("_CRT_SECURE_NO_WARNINGS", None);
    } else {
        build
            .flag_if_supported("-ffunction-sections")
            .flag_if_supported("-fdata-sections");
    }

    build_app_layer(&mut build, &cui, &target, is_windows, is_apple, is_linux);

    build.compile("cui");
}

fn build_wasm(manifest: &Path, cui: &Path) {
    let shim = manifest.join("web/shim");
    let host = manifest.join("web/host");

    let mut build = cc::Build::new();
    build
        .compiler("clang")
        .include(cui.join("include"))
        .include(cui.join("src"))
        .include(shim.join("include"))
        .include(&host)
        .warnings(false)
        .flag("--target=wasm32")
        .flag("-mbulk-memory")
        .flag("-mnontrapping-fptoint")
        .flag("-msign-ext")
        .flag("-msimd128")
        .flag("-fno-stack-protector")
        .flag("-fno-exceptions")
        .flag("-ffunction-sections")
        .flag("-fdata-sections")
        .std("c99");

    println!("cargo:rerun-if-changed={}", shim.display());
    println!("cargo:rerun-if-changed={}", host.display());

    for source in CORE_SOURCES {
        // The GL renderer needs a GL loader; the browser path paints with the
        // software renderer and copies the pixels to a canvas.
        if *source == "src/render/cui_render_gl.c" {
            continue;
        }
        build.file(cui.join(source));
    }
    if env::var_os("CARGO_FEATURE_TEXT_SHAPING").is_some() {
        build.define("CUI_TEXT_SHAPING", None);
        build.file(cui.join("src/cui_bidi.c"));
        build.file(cui.join("src/cui_shape.c"));
    }
    build.file(shim.join("libc.c"));
    build.file(host.join("web_host.c"));
    build.file(manifest.join("glue/glue.c"));
    build.compile("cui");

    // The shim provides the libc CUI expects; Rust's std brings its own
    // allocator, so at most one definition wins instead of failing the link.
    println!("cargo:rustc-link-arg=--allow-multiple-definition");
}

fn build_app_layer(
    build: &mut cc::Build,
    cui: &Path,
    target: &str,
    is_windows: bool,
    is_apple: bool,
    is_linux: bool,
) {
    build.file(cui.join("src/platform/cui_app.c"));
    build.file(cui.join("src/platform/cui_dialogs.c"));

    if is_windows {
        build.file(cui.join("src/platform/cui_app_win32.c"));
        for lib in [
            "user32", "gdi32", "opengl32", "shell32", "imm32", "dwmapi", "comdlg32", "ole32",
            "advapi32",
        ] {
            println!("cargo:rustc-link-lib={lib}");
        }
    } else if is_apple {
        build.file(cui.join("src/platform/cui_app_cocoa.m"));
        build.flag_if_supported("-fobjc-arc");
        for framework in ["Cocoa", "QuartzCore", "OpenGL"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    } else if is_linux {
        build.file(cui.join("src/platform/cui_app_x11.c"));
        for lib in ["X11", "dl", "m", "pthread"] {
            println!("cargo:rustc-link-lib={lib}");
        }
    } else {
        panic!("ryuko-sys: unsupported target '{target}' (supported: Windows, Linux, macOS)");
    }
}
