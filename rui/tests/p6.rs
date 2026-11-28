use rui::{
    BoxOpts, Context, HexRange, HexSelection, HexViewOpts, Log, LogLevel, LogViewOpts, Terminal,
    TerminalOpts, Tone,
};

#[test]
fn p6_terminal_renders_written_output() {
    let mut ctx = Context::headless(640, 360);
    ctx.set_reduced_motion(true);

    let mut terminal = Terminal::new(8192, 128);
    terminal.writeln("$ cargo test");
    terminal.writeln("running 11 tests");
    terminal.write("\x1b[32mok\x1b[0m 11 passed\n");

    let mut command = None;
    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let result = ui.terminal(
                "term",
                &mut terminal,
                TerminalOpts::new().height(280.0).prompt("$ "),
            );
            command = result.command;
            assert!(!result.interrupt, "no input must not interrupt");
        });
    }

    assert_eq!(command, None, "no input must not run a command");

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
fn p6_terminal_clear_keeps_the_widget_usable() {
    let mut ctx = Context::headless(400, 240);
    let mut terminal = Terminal::new(4096, 64);
    terminal.writeln("first");
    terminal.clear();
    terminal.writeln("after clear");

    ctx.frame(1.0 / 60.0, |ui| {
        ui.terminal("t", &mut terminal, TerminalOpts::new().no_input(true));
    });

    let (vertices, _) = ctx.draw_counts();
    assert!(vertices > 0);
}

#[test]
fn p6_log_view_keeps_appended_lines() {
    let mut ctx = Context::headless(560, 320);
    let mut log = Log::new(4096, 64);
    log.set_time(12.5);
    log.append(LogLevel::Info, "server started");
    log.append(LogLevel::Warn, "slow query: 812 ms");
    log.append(LogLevel::Error, "connection reset");

    assert_eq!(log.len(), 3);
    assert_eq!(log.get(0), Some((LogLevel::Info, "server started")));
    assert_eq!(log.get(2).map(|(level, _)| level), Some(LogLevel::Error));
    assert_eq!(log.get(3), None);

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.log_view(
                "log",
                &mut log,
                LogViewOpts::new().height(240.0).timestamps(true),
            );
        });
    }

    assert_eq!(log.len(), 3, "drawing must not add lines");
    let (vertices, _) = ctx.draw_counts();
    assert!(vertices > 0);

    log.clear();
    assert!(log.is_empty());
}

#[test]
fn p6_hex_view_selects_nothing_without_input() {
    let mut ctx = Context::headless(560, 260);
    let data: Vec<u8> = (0..=255u8).collect();
    let mut selection = HexSelection::default();
    let ranges = [
        HexRange::new(0, 8).label("PNG signature"),
        HexRange::new(8, 4).tone(Tone::Info),
    ];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let result = ui.hex_view(
                "hex",
                &data,
                &mut selection,
                HexViewOpts::new()
                    .height(200.0)
                    .bytes_per_row(16)
                    .base(0x1000),
                &ranges,
            );
            assert!(!result.selection_changed, "no input must not select");
            assert!(!result.edited, "a read-only view cannot edit");
            assert!(!result.copied);
        });
    }

    assert_eq!(selection.length, 0);
    assert_eq!(selection.start, 0);
}

#[test]
fn p6_hex_view_edit_reports_offsets() {
    let mut ctx = Context::headless(560, 260);
    let mut data = vec![0u8; 32];
    let mut selection = HexSelection::default();

    ctx.frame(1.0 / 60.0, |ui| {
        let result = ui.hex_view_edit(
            "hex",
            &mut data,
            &mut selection,
            HexViewOpts::new().height(160.0),
            &[],
        );
        assert!(!result.edited);
        assert_eq!(result.edit_length, 0);
    });

    ui_hex_goto(&mut ctx);
}

fn ui_hex_goto(ctx: &mut Context) {
    ctx.frame(1.0 / 60.0, |ui| {
        ui.hex_view_goto("hex", 16);
        let _ = ui.hex_view_edit(
            "hex",
            &mut [0u8; 8],
            &mut HexSelection::default(),
            HexViewOpts::new(),
            &[],
        );
    });
}

#[test]
fn p6_terminal_output_only_has_no_prompt() {
    let mut ctx = Context::headless(400, 240);
    let mut terminal = Terminal::new(2048, 32);
    let mut wrote = 0;

    ctx.frame(1.0 / 60.0, |ui| {
        let result = ui.terminal(
            "out",
            &mut terminal,
            TerminalOpts::new().no_input(true).size(12.0),
        );
        if result.command.is_some() {
            wrote += 1;
        }
        ui.column(BoxOpts::new(), |_| {});
    });

    assert_eq!(wrote, 0);
}
