use ryuko::{
    BoxOpts, Color, Context, Cursor, Date, FontRole, Id, Key, Mods, Rect, ScrollOpts, Strings,
};

#[test]
fn ids_are_stable_and_scoped() {
    let mut ctx = Context::headless(200, 120);
    let mut plain = Id::NONE;
    let mut scoped = Id::NONE;
    let mut again = Id::NONE;
    ctx.frame(1.0 / 60.0, |ui| {
        plain = ui.make_id("row");
        ui.with_id("list", |ui| {
            scoped = ui.make_id("row");
        });
        again = ui.make_id("row");
    });
    assert_eq!(plain, again, "the id stack must be balanced");
    assert_ne!(plain, scoped, "a scope should change the id");
}

#[test]
fn state_persists_between_frames() {
    let mut ctx = Context::headless(200, 120);
    let mut counts = Vec::new();
    let mut defaults = Vec::new();
    for _ in 0..3 {
        ctx.frame(1.0 / 60.0, |ui| {
            let value = ui.state::<u32>("counter");
            *value += 1;
            counts.push(*value);
            defaults.push(*ui.state::<f32>("untouched"));
        });
    }
    assert_eq!(counts, vec![1, 2, 3], "state did not persist");
    assert_eq!(defaults, vec![0.0, 0.0, 0.0], "the default was not kept");
}

#[test]
fn animate_starts_at_the_target() {
    let mut ctx = Context::headless(200, 120);
    let mut first = f32::NAN;
    let mut later = f32::NAN;
    ctx.frame(1.0 / 60.0, |ui| first = ui.animate("fade", 1.0));
    for _ in 0..30 {
        ctx.frame(1.0 / 60.0, |ui| later = ui.animate("fade", 1.0));
    }
    assert_eq!(first, 1.0, "a fresh spring starts at its target");
    assert!((later - 1.0).abs() < 0.01, "settled at {later}");
}

#[test]
fn focus_and_disabled_scopes_balance() {
    let mut ctx = Context::headless(200, 120);
    let mut inside = true;
    let mut after = false;
    ctx.frame(1.0 / 60.0, |ui| {
        let scope = ui.make_id("panel");
        ui.with_focus_scope(scope, true, |ui| {
            ui.disabled(true, |ui| inside = ui.is_disabled());
        });
        after = ui.is_disabled();
    });
    assert!(inside, "disabled scope should report disabled");
    assert!(!after, "the scope must be popped");
}

#[test]
fn raw_drawing_and_clipping_reach_the_vertex_list() {
    let mut ctx = Context::headless(240, 180);
    ctx.set_reduced_motion(true);
    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let accent = ui.token_color(ryuko::Token::Accent);
            ui.column(BoxOpts::new().pad(10.0), |ui| {
                ui.draw_rect(
                    Rect {
                        x: 8.0,
                        y: 8.0,
                        w: 40.0,
                        h: 24.0,
                    },
                    6.0,
                    accent,
                );
                ui.draw_rect_border(
                    Rect {
                        x: 52.0,
                        y: 8.0,
                        w: 40.0,
                        h: 24.0,
                    },
                    6.0,
                    Color::TRANSPARENT,
                    accent,
                    1.5,
                );
                ui.draw_rect_gradient(
                    Rect {
                        x: 8.0,
                        y: 40.0,
                        w: 84.0,
                        h: 20.0,
                    },
                    4.0,
                    accent,
                    Color::TRANSPARENT,
                );
                ui.draw_shadow(
                    Rect {
                        x: 8.0,
                        y: 68.0,
                        w: 40.0,
                        h: 20.0,
                    },
                    4.0,
                    8.0,
                    0.0,
                    (0.0, 2.0),
                    Color::rgba(0, 0, 0, 64),
                );
                ui.draw_line((8.0, 96.0), (92.0, 96.0), 1.0, accent);
                ui.draw_polyline(
                    &[(8.0, 104.0), (30.0, 120.0), (52.0, 104.0)],
                    1.0,
                    accent,
                    false,
                );
                ui.draw_polygon(&[(60.0, 104.0), (80.0, 104.0), (70.0, 120.0)], accent);
                ui.draw_circle((20.0, 140.0), 8.0, accent);
                ui.draw_arc((50.0, 140.0), 8.0, 0.0, 180.0, 2.0, accent);
                ui.draw_text("draw", (8.0, 156.0), 12.0, FontRole::Body, accent);
                ui.draw_icon(
                    "star",
                    Rect {
                        x: 60.0,
                        y: 148.0,
                        w: 16.0,
                        h: 16.0,
                    },
                    16.0,
                    accent,
                );
                ui.clip(
                    Rect {
                        x: 0.0,
                        y: 0.0,
                        w: 120.0,
                        h: 60.0,
                    },
                    |ui| {
                        ui.draw_rect(
                            Rect {
                                x: 0.0,
                                y: 0.0,
                                w: 200.0,
                                h: 200.0,
                            },
                            0.0,
                            accent,
                        );
                    },
                );
            });
        });
    }
    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "{vertices} vertices");
}

#[test]
fn scroll_area_renders() {
    let mut ctx = Context::headless(200, 120);
    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.scroll(
                ScrollOpts::new().id("list").height(ryuko::Size::Px(80.0)),
                |ui| {
                    for row in 0..20 {
                        ui.text(&format!("row {row}"));
                    }
                },
            );
        });
    }
    let (vertices, _) = ctx.draw_counts();
    assert!(vertices > 0);
}

#[test]
fn clipboard_and_time_are_readable() {
    let mut ctx = Context::headless(200, 120);
    ctx.frame(1.0 / 60.0, |ui| {
        ui.set_clipboard("hello");
        // The headless platform has no clipboard, so this is empty, not a crash.
        let _ = ui.clipboard();
        assert!(ui.time() >= 0.0);
        assert!(ui.delta_time() >= 0.0);
        assert!(ui.frame_count() >= 1);
    });
    assert!(ctx.time() >= 0.0);
    // -1 means nothing is waiting for a frame.
    assert!(!ctx.next_wakeup().is_nan());
    ctx.request_redraw();
    ctx.request_wakeup(0.5);
}

#[test]
fn keys_and_modifiers_reach_cui() {
    let mut ctx = Context::headless(200, 120);
    ctx.frame(1.0 / 60.0, |_| {});
    ctx.input_key(Key::K, true, Mods::PRIMARY);
    let mut down = false;
    let mut chord = false;
    ctx.frame(1.0 / 60.0, |ui| {
        down = ui.key_down(Key::K);
        chord = ui.shortcut(Mods::PRIMARY, Key::K);
    });
    assert!(down, "K should be down");
    assert!(chord, "the primary-K chord should fire");
    assert_eq!(Key::Enter.name(), "Enter");
    assert!(Mods::PRIMARY | Mods::SHIFT != Mods::NONE);
}

#[test]
fn dates_round_trip_through_days() {
    let date = Date::new(2026, 11, 27);
    let days = date.to_days();
    assert_eq!(Date::from_days(days), date);
    assert_eq!(Date::new(1970, 1, 1).to_days(), 0);
}

#[test]
fn strings_round_trip() {
    let mut ctx = Context::headless(200, 120);
    assert!(ctx.strings().is_none(), "nothing set yet");

    let custom = Strings {
        today: String::from("امروز"),
        ..Strings::default()
    };
    ctx.set_strings(custom.clone());

    let read = ctx.strings().expect("strings were set");
    assert_eq!(read, custom);
    assert_eq!(read.month[0], "January");
}

#[test]
fn cursor_round_trips() {
    let mut ctx = Context::headless(200, 120);
    ctx.set_cursor(Cursor::Hand);
    assert_eq!(ctx.cursor(), Cursor::Hand);
}
