//! Safe Rust API over [CUI](https://github.com/yappologistic/CUI).

mod app;
mod arena;
mod feedback;
mod forms;
mod layout;
mod ui;

pub use app::{App, AppDesc, Context, MouseButton};
pub use feedback::{BadgeOpts, DialogOpts, ProgressOpts, ToastOpts, Tone};
pub use forms::{CheckOpts, InputOpts, InputResult, SelectOpts, SliderOpts, TextBuffer};
pub use layout::{
    CardOpts, Column, ListItemOpts, Row, ScrollOpts, SplitOpts, Table, TableOpts, TabsOpts,
    TabsVariant, TextAlign,
};
pub use ui::{BoxOpts, ButtonOpts, ButtonVariant, ControlSize, Rect, Size, Ui};

pub use rui_sys as sys;
