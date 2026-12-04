//! A mail window: folders, a message list and a reading pane.

use ryuko::{
    App, AppDesc, AvatarOpts, BadgeOpts, BoxOpts, ButtonOpts, ButtonVariant, InputOpts,
    ListItemOpts, Size, TextBuffer, Token, Ui,
};

struct Message {
    from: &'static str,
    subject: &'static str,
    preview: &'static str,
    time: &'static str,
    unread: bool,
    body: &'static str,
}

fn main() {
    let mut app = App::new(AppDesc::new("Ryuko Mail").size(1120, 720));

    let messages = [
        Message {
            from: "Grace Hopper",
            subject: "The release is green",
            preview: "All targets pass on Windows and the site rebuilt.",
            time: "09:42",
            unread: true,
            body: "The docs set is in and the site picked up all 12 guides.\n\nI checked the file pickers and the canvas text in every role. Nothing looks off in either theme.",
        },
        Message {
            from: "Alan Turing",
            subject: "On the frame arena",
            preview: "One copy per string is enough if the frame owns it.",
            time: "08:15",
            unread: true,
            body: "The arena is the right call. Keep the pointer inside the frame and drop it at the end; the caller never sees it.",
        },
        Message {
            from: "Ada Lovelace",
            subject: "Notes on the settings window",
            preview: "The tabs read well. The accent row could use a label.",
            time: "Yesterday",
            unread: false,
            body: "The density select is clear. Add a heading above the accent row so the swatches have context, and the page is done.",
        },
        Message {
            from: "Build bot",
            subject: "Nightly passed",
            preview: "clippy, test and fmt are clean.",
            time: "Yesterday",
            unread: false,
            body: "cargo fmt --all, cargo clippy -D warnings and cargo test --workspace all passed.",
        },
    ];
    let mut selected = 0usize;
    let mut reply = TextBuffer::new("");
    let mut search = TextBuffer::new("");

    while app.frame(|ui| {
        let edge = ui.token_color(Token::Border);
        ui.row(
            BoxOpts::new().width(Size::Fill).height(Size::Fill).gap(0.0),
            |ui| {
                folders(ui, edge);
                message_list(ui, edge, &messages, &mut selected, &mut search);
                reading_pane(ui, &messages[selected], &mut reply);
            },
        );
    }) {}
}

fn folders(ui: &mut Ui, edge: ryuko::Color) {
    ui.column(
        BoxOpts::new()
            .width(Size::Px(180.0))
            .height(Size::Fill)
            .pad(14.0)
            .gap(4.0)
            .border(1.0, edge),
        |ui| {
            ui.heading("Mail", 2);
            ui.gap(8.0);
            if ui.button(
                "Compose",
                ButtonOpts::new()
                    .variant(ButtonVariant::Primary)
                    .full_width(true),
            ) {
                // open a composer
            }
            ui.gap(8.0);
            for (label, active) in [
                ("Inbox", true),
                ("Starred", false),
                ("Sent", false),
                ("Drafts", false),
                ("Archive", false),
                ("Trash", false),
            ] {
                let opts = if active {
                    ButtonOpts::new()
                        .variant(ButtonVariant::Secondary)
                        .full_width(true)
                } else {
                    ButtonOpts::new()
                        .variant(ButtonVariant::Ghost)
                        .full_width(true)
                };
                ui.button(label, opts);
            }
            ui.spacer();
            ui.muted("Synced just now");
        },
    );
}

fn message_list(
    ui: &mut Ui,
    edge: ryuko::Color,
    messages: &[Message],
    selected: &mut usize,
    search: &mut TextBuffer,
) {
    ui.column(
        BoxOpts::new()
            .width(Size::Px(340.0))
            .height(Size::Fill)
            .pad(12.0)
            .gap(4.0)
            .border(1.0, edge),
        |ui| {
            ui.row(BoxOpts::new().width(Size::Fill).gap(6.0), |ui| {
                ui.input(
                    "search",
                    search,
                    InputOpts::new().placeholder("Search mail"),
                );
            });
            ui.gap(6.0);
            for (index, message) in messages.iter().enumerate() {
                let opts = ListItemOpts::new()
                    .subtitle(message.preview)
                    .trailing(message.time)
                    .avatar(message.from)
                    .selected(index == *selected);
                if ui.list_item(message.subject, opts) {
                    *selected = index;
                }
                if message.unread {
                    ui.badge("Unread", BadgeOpts::new());
                }
            }
        },
    );
}

fn reading_pane(ui: &mut Ui, message: &Message, reply: &mut TextBuffer) {
    ui.column(
        BoxOpts::new()
            .width(Size::Grow(1.0))
            .height(Size::Fill)
            .pad(24.0)
            .gap(14.0),
        |ui| {
            ui.heading(message.subject, 2);
            ui.row(BoxOpts::new().width(Size::Fill).gap(10.0), |ui| {
                ui.avatar(message.from, AvatarOpts::new().size(38.0));
                ui.column(BoxOpts::new().width(Size::Grow(1.0)).gap(2.0), |ui| {
                    ui.text(message.from);
                    ui.muted(message.time);
                });
                ui.button("Reply", ButtonOpts::new().variant(ButtonVariant::Outline));
                ui.button("Forward", ButtonOpts::new().variant(ButtonVariant::Ghost));
            });
            ui.text(message.body);
            ui.spacer();
            ui.textarea(
                "reply",
                reply,
                InputOpts::new().placeholder("Write a reply").height(120.0),
            );
            ui.row(BoxOpts::new().width(Size::Fill).gap(8.0), |ui| {
                ui.button("Send", ButtonOpts::new().variant(ButtonVariant::Primary));
                ui.button(
                    "Save draft",
                    ButtonOpts::new().variant(ButtonVariant::Ghost),
                );
            });
        },
    );
}
