//! A todo window: add, finish and filter a list.

use ryuko::{
    App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant, CheckOpts, InputOpts, SegmentedOpts, Size,
    TextBuffer,
};

struct Todo {
    text: String,
    done: bool,
}

fn main() {
    let mut app = App::new(AppDesc::new("Ryuko Todo").size(560, 640));

    let mut draft = TextBuffer::new("");
    let mut filter = 0i32;
    let mut todos = vec![
        Todo {
            text: "Write the file guide".into(),
            done: true,
        },
        Todo {
            text: "Add the OpenMono role".into(),
            done: true,
        },
        Todo {
            text: "Render the settings window".into(),
            done: false,
        },
        Todo {
            text: "Publish 0.3.0".into(),
            done: false,
        },
    ];

    while app.frame(|ui| {
        ui.column(
            BoxOpts::new()
                .width(Size::Fill)
                .height(Size::Fill)
                .pad(24.0)
                .gap(14.0),
            |ui| {
                ui.heading("Today", 1);
                ui.muted(&format!(
                    "{} open, {} done",
                    todos.iter().filter(|t| !t.done).count(),
                    todos.iter().filter(|t| t.done).count()
                ));

                ui.row(BoxOpts::new().width(Size::Fill).gap(8.0), |ui| {
                    ui.input(
                        "new",
                        &mut draft,
                        InputOpts::new().placeholder("What needs doing?"),
                    );
                    let add = ui.button("Add", ButtonOpts::new().variant(ButtonVariant::Primary));
                    if add && !draft.as_str().trim().is_empty() {
                        todos.push(Todo {
                            text: draft.as_str().trim().to_owned(),
                            done: false,
                        });
                        draft.clear();
                    }
                });

                ui.segmented(
                    "filter",
                    &["All", "Open", "Done"],
                    &mut filter,
                    SegmentedOpts::new(),
                );

                ui.scroll(
                    ryuko::ScrollOpts::new().height(Size::Grow(1.0)).gap(6.0),
                    |ui| {
                        for todo in todos.iter_mut() {
                            let show = match filter {
                                1 => !todo.done,
                                2 => todo.done,
                                _ => true,
                            };
                            if !show {
                                continue;
                            }
                            ui.row(BoxOpts::new().width(Size::Fill).gap(8.0), |ui| {
                                ui.checkbox(&todo.text, &mut todo.done, CheckOpts::new());
                            });
                        }
                    },
                );

                if !todos.iter().any(|t| t.done) {
                    ui.muted("Nothing finished yet.");
                }
            },
        );
    }) {}
}
