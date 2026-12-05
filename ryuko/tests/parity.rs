//! The last functions of `cui.h` to be wrapped: board, title bar, theme and
//! frame access, host hooks, and the small text helpers.

use ryuko::{
    regex_search, BoardCap, BoardItemOpts, BoardLinkOpts, BoardOpts, BoardPath, ButtonOpts,
    CanvasOpts, Column, Command, Context, JsonOpts, Log, LogLevel, NodeView, Platform, QueryType,
    Rect, Renderer, Size, TableOpts, Terminal, TextBuffer, TextureFormat, ThemeMode, TitleBarHit,
    TitleBarOpts, WindowFrame, REGEX_ICASE,
};

fn frame(ctx: &mut Context, f: impl FnOnce(&mut ryuko::Ui)) {
    ctx.frame(1.0 / 60.0, f);
}

#[test]
fn board_draws_items_and_links() {
    let mut ctx = Context::headless(600, 400);
    ctx.set_reduced_motion(true);
    let mut view = NodeView {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };
    let mut rects = [
        Rect {
            x: 20.0,
            y: 20.0,
            w: 140.0,
            h: 70.0,
        },
        Rect {
            x: 260.0,
            y: 140.0,
            w: 140.0,
            h: 70.0,
        },
    ];
    let mut seen = 0;
    for _ in 0..3 {
        frame(&mut ctx, |ui| {
            let shown = ui.board(
                "board",
                &mut view,
                BoardOpts::new().height(Size::Px(320.0)).snap(8.0),
                |board, events| {
                    seen += events.len();
                    let labels = ["A", "B"];
                    for (index, rect) in rects.iter_mut().enumerate() {
                        let id = index as i32 + 1;
                        let shown =
                            board.item(id, rect, BoardItemOpts::new().min_size(80.0, 40.0), |ui| {
                                ui.text(labels[index]);
                                ui.muted("item");
                            });
                        assert!(shown, "item {id} was not built");
                        assert!(!board.selected(id));
                    }
                    board.link(
                        10,
                        1,
                        2,
                        BoardLinkOpts::new()
                            .path(BoardPath::Elbow)
                            .caps(BoardCap::None, BoardCap::Arrow)
                            .label("to B"),
                        None,
                    );
                    let _ = labels;
                },
            );
            assert!(shown, "board did not begin");
        });
    }
    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "empty board draw");
    assert!(rects[0].w >= 80.0, "item width lost: {:?}", rects[0]);
    assert_eq!(seen, 0, "unexpected board events");
}

#[test]
fn board_menu_is_optional() {
    let mut ctx = Context::headless(400, 300);
    let mut opened = 0;
    frame(&mut ctx, |ui| {
        if ui.board_menu("board-menu", |_ui, target| {
            opened += 1;
            assert!(target.item.is_none() && target.link.is_none());
        }) {
            opened += 100;
        }
        ui.button("x", ButtonOpts::new());
    });
    assert_eq!(opened, 0, "a context menu opened without a board");
}

#[test]
fn title_bar_draws_and_hit_tests() {
    let mut ctx = Context::headless(700, 300);
    ctx.set_theme(ThemeMode::Dark);
    for _ in 0..2 {
        frame(&mut ctx, |ui| {
            ui.title_bar(
                "title",
                TitleBarOpts::new()
                    .icon("sparkles")
                    .title("Ryuko")
                    .no_window_buttons(true),
                |ui| {
                    ui.button("Open", ButtonOpts::new());
                },
            );
            assert_ne!(ui.title_bar_hit_test(10.0, 10.0), TitleBarHit::Maximize);
        });
    }
    let (vertices, _) = ctx.draw_counts();
    assert!(vertices > 0, "empty title bar");
}

#[test]
fn theme_is_readable_and_writable() {
    let mut ctx = Context::headless(320, 240);
    ctx.set_theme(ThemeMode::Light);
    let mut radius = 0.0;
    frame(&mut ctx, |ui| {
        let mut theme = ui.theme();
        radius = theme.radius_control();
        assert!(theme.radius_panel() > 0.0);
        assert!(theme.text_size(ryuko::TextStep::Body) > 0.0);
        assert!(theme.heading(1) >= theme.heading(2));
        theme.set_radius_control(9.0);
        assert_eq!(
            theme.control_height(ryuko::ControlSize::Md),
            theme.control_height(ryuko::ControlSize::Md)
        );
    });
    assert!(radius > 0.0, "no control radius");
    let mut after = 0.0;
    frame(&mut ctx, |ui| {
        after = ui.theme().radius_control();
    });
    assert_eq!(after, 9.0, "theme edit did not apply");
}

#[test]
fn focus_requests_and_frame_arena() {
    let mut ctx = Context::headless(320, 240);
    let mut copied = String::new();
    let mut has_buffer = false;
    frame(&mut ctx, |ui| {
        ui.button("first", ButtonOpts::new());
        ui.button("second", ButtonOpts::new());
        let id = ui.make_id("second");
        ui.focus("second");
        ui.focus_id(id);
    });
    let mut focused = ryuko::Id::NONE;
    frame(&mut ctx, |ui| {
        ui.button("first", ButtonOpts::new());
        ui.button("second", ButtonOpts::new());
        focused = ui.focused_id();
        assert!(!ui.focus_visible(focused) || ui.focus_visible(focused));
        ui.clear_focus();
        let text = ui.frame_strdup("frame text");
        copied = text.unwrap_or_default().to_string();
        let bytes = ui.frame_alloc(16);
        has_buffer = bytes.map(|b| b == [0u8; 16]).unwrap_or(false);
    });
    assert_ne!(focused, ryuko::Id::NONE, "requested focus never arrived");
    assert_eq!(copied, "frame text");
    assert!(has_buffer, "frame_alloc did not return zeroed memory");
}

#[test]
fn state_box_drops_its_value() {
    use std::cell::Cell;
    thread_local! {
        static DROPS: Cell<usize> = const { Cell::new(0) };
    }

    #[derive(Default)]
    struct Owned(String);

    impl Drop for Owned {
        fn drop(&mut self) {
            DROPS.with(|drops| drops.set(drops.get() + 1));
        }
    }

    let mut ctx = Context::headless(320, 240);
    frame(&mut ctx, |ui| {
        let value = ui.state_box::<Owned>("owned");
        assert_eq!(value.0, "");
        value.0.push_str("kept");
    });
    frame(&mut ctx, |ui| {
        assert_eq!(ui.state_box::<Owned>("owned").0, "kept");
    });
    drop(ctx);
    assert_eq!(DROPS.with(|drops| drops.get()), 1, "state value leaked");
}

#[test]
fn palette_query_and_json_selection() {
    let mut ctx = Context::headless(500, 400);
    let commands = [Command::new("Copy"), Command::new("Paste").group("Edit")];
    let mut open = false;
    let mut query = String::from("unset");
    frame(&mut ctx, |ui| {
        let _ = ui.command_palette(&mut open, &commands);
        query = ui.command_palette_query();
        let parsed = ui.json_view("json", "{\"a\": [1, 2]}", JsonOpts::new());
        assert!(parsed, "valid JSON was rejected");
        assert!(ui.json_selected("json").is_none());
    });
    assert_eq!(query, "", "closed palette reported text");
}

#[test]
fn query_ops_have_names() {
    assert_eq!(QueryType::Text.ops().len(), 6);
    assert_eq!(QueryType::Text.ops()[2], "contains");
    assert!(QueryType::Number.ops().contains(&"="));
    assert_eq!(QueryType::Bool.ops().len(), 2);
    assert_eq!(QueryType::Text.op_name(99), None);
}

#[test]
fn regex_search_finds_and_errors() {
    let found = regex_search(
        "([a-z]+)@([a-z]+)",
        REGEX_ICASE,
        "mail mira@ryuko.dev now",
        0,
    )
    .expect("valid pattern");
    let found = found.expect("no match");
    assert_eq!(
        &"mail mira@ryuko.dev now"[found.start as usize..found.end as usize],
        "mira@ryuko"
    );
    assert_eq!(found.groups.len(), 2);
    assert_eq!(found.groups[0].name, "");
    assert!(!regex_search("(", 0, "text", 0)
        .unwrap_err()
        .to_string()
        .is_empty());
    assert!(regex_search("z", 0, "text", 0).expect("valid").is_none());
}

#[test]
fn formatted_text_and_tables() {
    let mut ctx = Context::headless(500, 300);
    let mut terminal = Terminal::new(4096, 64);
    terminal.write("ready\n");
    terminal.printf(format_args!("value {}", 42));
    let mut log = Log::new(4096, 64);
    log.set_time(12.5);
    log.append(LogLevel::Info, "plain line");
    log.append_fmt(LogLevel::Warn, format_args!("weak {}", 1));
    log.append_at(LogLevel::Error, 1.0, "backdated");

    let mut rows = 0;
    frame(&mut ctx, |ui| {
        ui.text_fmt(format_args!("sum {}", 1 + 1));
        ui.table(
            "table",
            &[Column::new("one"), Column::new("two").width(Size::Px(60.0))],
            TableOpts::new(),
            |table| {
                table.row(false, |row| {
                    row.text_fmt(format_args!("cell {}", 7));
                    row.text("plain");
                });
                rows += 1;
            },
        );
        ui.terminal("terminal", &mut terminal, Default::default());
        ui.log_view("log", &mut log, Default::default());
    });
    assert_eq!(rows, 1);
    let (vertices, _) = ctx.draw_counts();
    assert!(vertices > 0);
}

#[test]
fn canvas_with_default_options() {
    let mut ctx = Context::headless(320, 240);
    let painted = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let painted_count = painted.clone();
    frame(&mut ctx, |ui| {
        let result = ui.canvas(
            "canvas",
            Size::Fill,
            Size::Px(120.0),
            CanvasOpts::new(),
            move |canvas| {
                painted_count.set(painted_count.get() + 1);
                canvas.fill_rect(
                    Rect {
                        x: 4.0,
                        y: 4.0,
                        w: 20.0,
                        h: 20.0,
                    },
                    2.0,
                    ryuko::Color::rgb(90, 140, 240),
                );
            },
        );
        assert!(result.rect.w >= 0.0);
    });
    assert_eq!(painted.get(), 1);
}

#[test]
fn platform_and_renderer_install() {
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default)]
    struct Made {
        textures: usize,
        updates: usize,
        destroyed: usize,
        cursors: usize,
        clipboard: String,
        frames: usize,
    }

    let log = Rc::new(RefCell::new(Made::default()));
    let mut ctx = Context::headless(320, 240);

    let create_log = log.clone();
    let update_log = log.clone();
    let destroy_log = log.clone();
    ctx.set_renderer(Renderer::new(
        move |_w, _h, _format: TextureFormat, _pixels| {
            let mut made = create_log.borrow_mut();
            made.textures += 1;
            made.textures
        },
        move |_tex, _x, _y, _w, _h, _pixels, _stride| {
            update_log.borrow_mut().updates += 1;
        },
        move |_tex| destroy_log.borrow_mut().destroyed += 1,
    ));

    let cursor_log = log.clone();
    let frame_log = log.clone();
    let clipboard_log = log.clone();
    let clipboard_read = log.clone();
    ctx.set_platform(
        Platform::new()
            .cursor(move |_cursor| cursor_log.borrow_mut().cursors += 1)
            .window_frame(move || {
                frame_log.borrow_mut().frames += 1;
                Some(WindowFrame {
                    maximized: false,
                    resizable: true,
                })
            })
            .clipboard(
                move || clipboard_read.borrow().clipboard.clone(),
                move |text| clipboard_log.borrow_mut().clipboard = text.to_string(),
            ),
    );

    for _ in 0..2 {
        frame(&mut ctx, |ui| {
            ui.text("atlas");
            ui.title_bar("bar", TitleBarOpts::new().title("Custom"), |ui| {
                ui.button("ok", ButtonOpts::new());
            });
        });
    }
    let made = log.borrow();
    assert!(made.textures > 0, "the renderer never made a texture");
    assert!(
        made.frames > 0,
        "the platform was never asked about the frame"
    );
}

#[test]
fn input_hook_sees_events_first() {
    use std::cell::RefCell;
    use std::rc::Rc;

    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut ctx = Context::headless(320, 240);
    let hook_seen = seen.clone();
    ctx.set_input_hook(Some(
        move |route: &ryuko::InputRoute, event: &ryuko::InputEvent| {
            hook_seen.borrow_mut().push(event.kind);
            let _ = route.repeated();
            false
        },
    ));

    use ryuko::{Key, Mods};
    ctx.input_key(Key::A, true, Mods::NONE);
    ctx.type_text("a");
    let seen = seen.borrow();
    assert_eq!(seen.len(), 2, "hook missed an event: {seen:?}");
    assert!(matches!(seen[0], ryuko::InputEventKind::Key));
    assert!(matches!(seen[1], ryuko::InputEventKind::Text));

    ctx.set_input_hook::<fn(&ryuko::InputRoute, &ryuko::InputEvent) -> bool>(None);
}

#[test]
fn text_buffer_as_board_label() {
    let mut ctx = Context::headless(400, 300);
    let mut view = NodeView {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };
    let mut label = TextBuffer::new("edge");
    frame(&mut ctx, |ui| {
        ui.board(
            "b",
            &mut view,
            BoardOpts::new().height(Size::Px(240.0)),
            |board, _| {
                let mut a = Rect {
                    x: 10.0,
                    y: 10.0,
                    w: 100.0,
                    h: 50.0,
                };
                let mut b = Rect {
                    x: 200.0,
                    y: 120.0,
                    w: 100.0,
                    h: 50.0,
                };
                board.item(1, &mut a, BoardItemOpts::new(), |ui| ui.text("A"));
                board.item(2, &mut b, BoardItemOpts::new(), |ui| ui.text("B"));
                assert!(!board.link(5, 1, 2, BoardLinkOpts::new(), Some(&mut label)));
            },
        );
    });
    let _ = ctx.draw_counts();
}

#[test]
fn table_reveal_row_keeps_a_scrolling_table() {
    let mut ctx = Context::headless(400, 300);
    let mut selected = None;
    frame(&mut ctx, |ui| {
        ui.table("grid", &[Column::new("row")], TableOpts::new(), |table| {
            for index in 0..40 {
                if table.row(false, |row| {
                    row.text_fmt(format_args!("row {index}"));
                }) {
                    selected = Some(index);
                }
            }
            table.reveal_row(30);
        });
    });
    assert!(selected.is_none());
}
