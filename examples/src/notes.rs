//! A notes window: a list on the left, an editor on the right.

use ryuko::{App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant, InputOpts, Size, TextBuffer, Token};

struct Note {
    title: TextBuffer,
    body: TextBuffer,
}

fn main() {
    let mut app = App::new(AppDesc::new("Ryuko Notes").size(900, 620));

    let mut notes = vec![
        Note { title: TextBuffer::new("Release 0.3.0"), body: TextBuffer::new("Ship the docs set, the OpenMono role and the file layer.\n\nThen cut the release.") },
        Note { title: TextBuffer::new("Frame model"), body: TextBuffer::new("State lives in Rust. The closure rebuilds the screen every frame.\n\nNo diffing, no bindings to keep in sync.") },
        Note { title: TextBuffer::new("Arena"), body: TextBuffer::new("Every string passed to C is copied into the frame arena and dropped at the end of the frame.") },
    ];
    let mut selected = 0usize;

    while app.frame(|ui| {
        let edge = ui.token_color(Token::Border);
        ui.row(
            BoxOpts::new().width(Size::Fill).height(Size::Fill).gap(0.0),
            |ui| {
                ui.column(
                    BoxOpts::new()
                        .width(Size::Px(260.0))
                        .height(Size::Fill)
                        .pad(16.0)
                        .gap(6.0)
                        .border(1.0, edge),
                    |ui| {
                        ui.heading("Notes", 2);
                        ui.gap(8.0);
                        if ui.button(
                            "New note",
                            ButtonOpts::new().variant(ButtonVariant::Primary),
                        ) {
                            notes.push(Note {
                                title: TextBuffer::new("Untitled"),
                                body: TextBuffer::new(""),
                            });
                            selected = notes.len() - 1;
                        }
                        ui.gap(6.0);
                        for (index, note) in notes.iter().enumerate() {
                            let opts = if index == selected {
                                ButtonOpts::new()
                                    .variant(ButtonVariant::Secondary)
                                    .full_width(true)
                            } else {
                                ButtonOpts::new()
                                    .variant(ButtonVariant::Ghost)
                                    .full_width(true)
                            };
                            if ui.button(note.title.as_str(), opts) {
                                selected = index;
                            }
                        }
                    },
                );

                ui.column(
                    BoxOpts::new()
                        .width(Size::Grow(1.0))
                        .height(Size::Fill)
                        .pad(24.0)
                        .gap(12.0),
                    |ui| {
                        let note = &mut notes[selected];
                        ui.input("title", &mut note.title, InputOpts::new().label("Title"));
                        ui.textarea(
                            "body",
                            &mut note.body,
                            InputOpts::new().label("Note").height(380.0),
                        );
                        ui.row(BoxOpts::new().gap(8.0), |ui| {
                            ui.button("Save", ButtonOpts::new().variant(ButtonVariant::Primary));
                            ui.button("Share", ButtonOpts::new().variant(ButtonVariant::Outline));
                            ui.spacer();
                            ui.muted("Saved a moment ago");
                        });
                    },
                );
            },
        );
    }) {}
}
