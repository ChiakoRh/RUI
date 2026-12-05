//! Raw bindings to CUI. Everything here is `unsafe` to call; use the `ryuko` crate.

#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]

// One set of bindings serves every target: C types and pointer sizes follow
// the Rust target automatically, and the layout tests only run under `cargo
// test` on the host.
include!("bindings.rs");
