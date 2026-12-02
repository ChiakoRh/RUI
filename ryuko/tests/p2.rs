use ryuko::{
    BoxOpts, ChipOpts, Choice, Context, Date, DateRange, DateRangeOpts, InlineEditOpts, MoneyOpts,
    MultiSelectOpts, PropOpts, RadioCardsOpts, SegmentedOpts, TagOpts, TextBuffer, TimeOpts,
    WheelOpts,
};

#[test]
fn p2_forms_render_and_keep_their_state() {
    let mut ctx = Context::headless(720, 900);
    ctx.set_reduced_motion(true);

    let mut chip = true;
    let mut label = TextBuffer::new("Rename me");
    let mut money = 1299.5;
    let mut picked = [true, false, false];
    let mut otp = TextBuffer::with_capacity("", 7);
    let mut card = 0;
    let mut rating = 3;
    let mut query = TextBuffer::new("");
    let mut segment = 1;
    let mut tags = TextBuffer::new("rust, ui");
    let mut hour = 14;
    let mut minute = 30;
    let mut range = DateRange::new(Date::new(2026, 11, 1), Date::new(2026, 11, 28));
    let mut month = 10;
    let mut color = ryuko::Color::rgb(80, 120, 200);
    let mut group = true;

    let choices = [
        Choice::new("Starter").description("One seat"),
        Choice::new("Team")
            .description("Ten seats")
            .badge("Popular"),
    ];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(16.0).gap(10.0), |ui| {
                ui.chip("Beta", &mut chip, ChipOpts::new());
                ui.inline_edit("name", &mut label, InlineEditOpts::new());
                ui.money_input("price", &mut money, MoneyOpts::new().code("USD"));
                ui.multi_select(
                    "tags",
                    &["Rust", "CUI", "GUI"],
                    &mut picked,
                    MultiSelectOpts::new().searchable(true),
                );
                ui.otp_input("otp", &mut otp, 6);
                ui.radio_cards("plan", &choices, &mut card, RadioCardsOpts::new());
                ui.rating("rating", &mut rating, 5);
                ui.search("q", &mut query, ryuko::InputOpts::new());
                ui.segmented("seg", &["Day", "Week"], &mut segment, SegmentedOpts::new());
                ui.tag_input("tags-in", &mut tags, TagOpts::new());
                ui.time_picker("time", &mut hour, &mut minute, TimeOpts::new());
                ui.date_range_picker("range", &mut range, DateRangeOpts::new());
                ui.wheel_picker(
                    "month",
                    &[
                        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                        "Nov", "Dec",
                    ],
                    &mut month,
                    WheelOpts::new(),
                );
                ui.prop_color("Accent", &mut color, PropOpts::new());
                ui.inspector_group("Transform", &mut group);
                ui.text("rows of the group");
            });
        });
    }

    assert!(chip, "no input must not toggle the chip");
    assert_eq!(label.as_str(), "Rename me");
    assert_eq!(money, 1299.5);
    assert_eq!(picked, [true, false, false]);
    assert_eq!(otp.as_str(), "");
    assert_eq!(card, 0);
    assert_eq!(rating, 3);
    assert_eq!(segment, 1);
    assert_eq!(tags.as_str(), "rust, ui");
    assert_eq!((hour, minute), (14, 30));
    assert_eq!(range.start, Date::new(2026, 11, 1));
    assert_eq!(range.end, Date::new(2026, 11, 28));
    assert_eq!(month, 10);
    assert!(group, "the group stays open without input");

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
#[should_panic(expected = "one flag per item")]
fn multi_select_needs_a_flag_per_item() {
    let mut ctx = Context::headless(200, 200);
    let mut picked = [false; 1];
    ctx.frame(1.0 / 60.0, |ui| {
        ui.multi_select("m", &["A", "B"], &mut picked, MultiSelectOpts::new());
    });
}

#[test]
#[should_panic(expected = "length + 1")]
fn otp_input_needs_room_for_the_terminator() {
    let mut ctx = Context::headless(200, 200);
    let mut code = TextBuffer::with_capacity("", 4);
    ctx.frame(1.0 / 60.0, |ui| {
        ui.otp_input("otp", &mut code, 6);
    });
}

#[test]
fn p2_actions_and_recorders_render() {
    let mut ctx = Context::headless(720, 500);
    ctx.set_reduced_motion(true);

    let mut toggles = [true, false, false];
    let mut fired = false;
    let mut held = false;
    let mut copied = false;
    let mut split = -1;
    let mut open = false;
    let mut combo = ryuko::KeyCombo::new(ryuko::Mods::CTRL, ryuko::Key::S);
    let commands = [
        ryuko::Command::new("Save").group("File").shortcut("Ctrl S"),
        ryuko::Command::new("Open").group("File"),
    ];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(12.0).gap(8.0), |ui| {
                ui.toggle_group(
                    "toggles",
                    &["Bold", "Italic", "Underline"],
                    &mut toggles,
                    ryuko::ToggleGroupOpts::new().exclusive(true),
                );
                fired |= ui.confirm_button("Delete project", ryuko::ConfirmOpts::new());
                held |= ui.hold_button("Erase disk", ryuko::HoldOpts::new());
                copied |= ui.copy_button("copy", "ryuko");
                split = ui.split_button(
                    "Deploy",
                    &["Preview", "Production"],
                    ryuko::SplitButtonOpts::new(),
                );
                assert_eq!(ui.command_palette(&mut open, &commands), -1);
                let score = ui.password_strength("correct horse battery staple");
                assert!((0..=4).contains(&score), "score out of range: {score}");
                assert!(!ui.shortcut_recorder(
                    "rec",
                    &mut combo,
                    ryuko::ShortcutRecorderOpts::new()
                ));
            });
        });
    }

    assert_eq!(toggles, [true, false, false], "no input must not toggle");
    assert!(!fired && !held && !copied, "nothing fires without input");
    assert_eq!(split, -1, "no menu item is chosen without input");
    assert!(!open, "a closed palette stays closed");
    assert_eq!(
        combo,
        ryuko::KeyCombo::new(ryuko::Mods::CTRL, ryuko::Key::S)
    );
    assert_eq!(ryuko::Key::from_raw(0), ryuko::Key::None);
    assert_eq!(ryuko::Key::from_raw(-1), ryuko::Key::None);
    assert_eq!(ryuko::Key::from_raw(68), ryuko::Key::None);
    assert_eq!(
        ryuko::Key::from_raw(ryuko::Key::F12 as i32),
        ryuko::Key::F12
    );
}
