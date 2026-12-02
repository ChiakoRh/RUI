//! Raw bindings to CUI. Everything here is `unsafe` to call; use the `ryuko` crate.

#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
