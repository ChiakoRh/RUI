//! Safe Rust API over [CUI](https://github.com/yappologistic/CUI).

mod app;
mod arena;
mod ui;

pub use app::{App, AppDesc, Context, MouseButton};
pub use ui::{BoxOpts, ButtonOpts, ButtonVariant, ControlSize, Rect, Size, Ui};

pub use rui_sys as sys;
