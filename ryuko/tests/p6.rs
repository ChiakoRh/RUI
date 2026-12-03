use ryuko::{
    cron_next, diff_compute, diff_words, http_reason, markdown_apply_task, query_match, query_text,
    url_params, url_set_params, ApiEndpoint, ApiExplorerOpts, ApiParam, BlameCommit, BlameOpts,
    BoxOpts, CalendarEvent, Color, CommitEntry, CommitGraphOpts, Context, CoverageFile,
    CoverageOpts, CurveKey, Date, DateRange, Diagnostic, DiffHunk, DiffOpts, DiffRange, DiffRow,
    DiffRowKind, FeatureFlag, FeatureFlagsOpts, FlameOpts, FlameSpan, FlameView, GanttOpts,
    GanttTask, GraphEdge, GraphNode, GraphViewOpts, HexRange, HexSelection, HexViewOpts,
    HttpMethod, JobStatus, KanbanColumnOpts, Key, KeyCombo, KeymapBinding, KeymapOpts, KvPair, Log,
    LogLevel, LogViewOpts, MarkdownResult, Mods, MonthCalendarOpts, MonthEvent, NetRequest,
    NodeEditorOpts, NodeOpts, NodeView, PinOpts, PipelineJob, PipelineOpts, ProblemsOpts,
    QueryBuilderOpts, QueryField, QueryNode, QueryType, RegexTesterOpts, RequestBarOpts,
    ScheduleOpts, Severity, Size, StackFrame, StackTraceOpts, Terminal, TerminalOpts,
    TestExplorerOpts, TestItem, TextBuffer, TimelineClip, TimelineEditorOpts, TimelineTrack,
    TimelineView, Tone, TraceLink, TraceMarker, TraceOpts, TraceSpan, TraceTrack, TraceView,
    WaterfallOpts, WeekCalendarOpts, REGEX_ICASE,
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

#[test]
fn p6_flame_spans_sort_by_depth_then_start() {
    let mut spans = vec![
        FlameSpan::new("inner", 0.4, 0.6, 1),
        FlameSpan::new("root", 0.0, 1.0, 0),
        FlameSpan::new("early", 0.0, 0.3, 1),
        FlameSpan::new("late", 0.7, 0.9, 1),
    ];
    FlameSpan::sort(&mut spans);
    let names: Vec<&str> = spans.iter().map(|span| span.name.as_str()).collect();
    assert_eq!(names, ["root", "early", "inner", "late"]);
}

#[test]
fn p6_flame_graph_selects_nothing_without_input() {
    let mut ctx = Context::headless(640, 320);
    let mut spans = vec![
        FlameSpan::new("main", 0.0, 1.0, 0),
        FlameSpan::new("parse", 0.0, 0.4, 1),
        FlameSpan::new("render", 0.4, 1.0, 1),
    ];
    FlameSpan::sort(&mut spans);
    let mut view = FlameView::default();
    let mut selected = -1i32;
    let mut graph = ryuko::Id::NONE;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let result = ui.flame_graph(
                "flame",
                &spans,
                &mut view,
                &mut selected,
                FlameOpts::new().height(240.0),
            );
            graph = ui.last_id();
            assert!(!result.selection_changed, "no input must not select");
            assert_eq!(result.hovered, -1);
            assert_eq!(result.zoomed, -1);
        });
    }

    assert_eq!(selected, -1);
    ctx.frame(1.0 / 60.0, |ui| {
        let rect = ui.flame_span_rect(graph, &spans[1]);
        assert!(rect.w >= 0.0 && rect.h >= 0.0);
    });
}

#[test]
fn p6_trace_view_keeps_its_lanes() {
    let mut ctx = Context::headless(680, 360);
    let mut tracks = vec![TraceTrack::new("main"), TraceTrack::new("worker")];
    let mut spans = vec![
        TraceSpan::new("request", 0.0, 0.5, 0, 0),
        TraceSpan::new("db", 0.1, 0.3, 0, 1),
        TraceSpan::new("job", 0.2, 0.9, 1, 0),
    ];
    TraceSpan::sort(&mut spans);
    assert_eq!(spans[0].name, "request");
    let mut view = TraceView::default();
    let mut selected = -1i32;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let result = ui.trace_view(
                "trace",
                &mut tracks,
                &spans,
                &mut view,
                &mut selected,
                TraceOpts::new()
                    .height(300.0)
                    .markers(vec![TraceMarker::new("deploy", 0.5).tone(Tone::Info)])
                    .links(vec![TraceLink::new(0, 1)]),
            );
            assert!(!result.selection_changed);
            assert_eq!(result.hovered_link, -1);
        });
    }

    assert_eq!(selected, -1);
    assert!(!tracks[0].collapsed && !tracks[1].collapsed);
}

#[test]
fn p6_waterfall_reports_no_click() {
    let mut ctx = Context::headless(680, 320);
    let requests = vec![
        NetRequest::new("/index.html", "GET", 0.0)
            .size(1200.0)
            .timing([0.0, 0.01, 0.02, 0.0, 0.05, 0.02]),
        NetRequest::new("/app.js", "GET", 0.08)
            .size(48000.0)
            .kind("script"),
    ];
    let mut selected = -1i32;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let result = ui.waterfall(
                "net",
                &requests,
                &mut selected,
                WaterfallOpts::new()
                    .height(240.0)
                    .dom_loaded(0.2)
                    .loaded(0.4),
            );
            assert_eq!(result.clicked, -1);
            assert_eq!(result.activated, -1);
            assert_eq!(result.hovered, -1);
        });
    }

    assert_eq!(selected, -1);
}

#[test]
fn p6_coverage_sums_the_line_percent() {
    let mut ctx = Context::headless(640, 280);
    let files = vec![
        CoverageFile::new("src/ui.c", 100, 100)
            .branches(20, 15)
            .functions(10, 10),
        CoverageFile::new("src/table.c", 80, 50)
            .branches(10, 4)
            .functions(8, 6),
    ];

    let mut lines = 0.0;
    ctx.frame(1.0 / 60.0, |ui| {
        let result = ui.coverage("cov", &files, CoverageOpts::new().height(220.0));
        assert_eq!(result.activated, -1);
        lines = result.lines;
    });

    assert!((lines - 83.33).abs() < 0.5, "lines was {lines}");
}

#[test]
fn p6_diff_compute_finds_one_hunk() {
    let old = "a\nb\nc\n";
    let new = "a\nB\nc\n";
    let mut hunks = [DiffHunk::default(); 4];
    let (count, stats) = diff_compute(old, new, false, &mut hunks);
    assert_eq!(count, 1);
    assert_eq!(stats.hunks, 1);
    assert_eq!((stats.added, stats.removed), (1, 1));
    assert_eq!(stats.old_lines, 3);
    assert_eq!((hunks[0].old_start, hunks[0].new_start), (1, 1));

    // A trailing "\r" is not a change when line endings are ignored.
    let (count, _) = diff_compute("a\n", "a\r\n", true, &mut hunks);
    assert_eq!(count, 0);
}

#[test]
fn p6_diff_words_marks_the_changed_word() {
    let (old, new) = diff_words("let value = 1;", "let value = 2;").expect("marks");
    assert_eq!((old.len(), new.len()), (1, 1));
    let text = |line: &str, range: DiffRange| {
        let start = range.start as usize;
        let len = range.length as usize;
        line[start..start + len].to_string()
    };
    assert_eq!(text("let value = 1;", old[0]), "1");
    assert_eq!(text("let value = 2;", new[0]), "2");
    assert!(diff_words("completely", "different").is_none());
}

#[test]
fn p6_diff_view_rows_list_the_changes() {
    let mut ctx = Context::headless(600, 320);
    let mut current = -1i32;
    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.diff_view("d", "a\nb\nc\n", "a\nB\nc\n", &mut current, DiffOpts::new());
        });
    }

    let mut rows = [DiffRow::default(); 32];
    ctx.frame(1.0 / 60.0, |ui| {
        let count = ui.diff_view_rows("d", 0, &mut rows);
        assert!(count > 0, "the view has rows");
        assert!(
            rows[..count].iter().any(|row| matches!(
                row.kind,
                DiffRowKind::Changed | DiffRowKind::Removed | DiffRowKind::Added
            )),
            "the changed line is listed"
        );
    });
}

#[test]
fn p6_request_bar_reports_no_input() {
    let mut ctx = Context::headless(620, 160);
    let mut method = HttpMethod::Get;
    let mut url = TextBuffer::new("https://api.dev/items");
    let mut sent = false;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let result = ui.request_bar(
                "bar",
                &mut method,
                &mut url,
                RequestBarOpts::new().placeholder("https://"),
            );
            sent |= result.send || result.cancel || result.changed;
            ui.response_status(200, 0.184, 4821.0);
        });
    }

    assert!(!sent, "no input must not send or edit");
    assert_eq!(method, HttpMethod::Get);
    assert_eq!(url.as_str(), "https://api.dev/items");

    let (vertices, _) = ctx.draw_counts();
    assert!(vertices > 0);
}

#[test]
fn p6_url_params_round_trip() {
    let mut pairs = [KvPair::default(); 8];
    let count = url_params("https://api.dev/items?page=2&q=rust%20ui", &mut pairs);
    assert_eq!(count, 2);
    assert_eq!(pairs[0].key(), "page");
    assert_eq!(pairs[0].value(), "2");
    assert_eq!(pairs[1].key(), "q");
    assert_eq!(pairs[1].value(), "rust ui");

    let mut url = TextBuffer::new("https://api.dev/items");
    pairs[1].enabled = false;
    assert!(url_set_params(&mut url, &pairs[..2]));
    assert_eq!(url.as_str(), "https://api.dev/items?page=2");
}

#[test]
fn p6_http_names_come_from_cui() {
    assert_eq!(http_reason(404), "Not Found");
    assert_eq!(http_reason(200), "OK");
    assert_eq!(http_reason(999), "");
    assert_eq!(HttpMethod::Delete.name(), "DELETE");
    assert_eq!(HttpMethod::Options.name(), "OPTIONS");
}

#[test]
fn p6_node_editor_draws_nodes_and_links() {
    let mut ctx = Context::headless(640, 400);
    ctx.set_reduced_motion(true);

    let mut view = NodeView::default();
    let (mut ax, mut ay) = (0.0, 0.0);
    let (mut bx, mut by) = (260.0, 0.0);
    let mut events = Vec::new();

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            events = ui.node_editor(
                "nodes",
                &mut view,
                NodeEditorOpts::new().height(Size::Px(320.0)).minimap(true),
                |ui| {
                    ui.node(1, &mut ax, &mut ay, "Source", NodeOpts::new(), |ui| {
                        ui.node_output(10, "out", PinOpts::new());
                    });
                    ui.node(2, &mut bx, &mut by, "Sink", NodeOpts::new(), |ui| {
                        ui.node_input(20, "in", PinOpts::new());
                        ui.node_content(|ui| ui.muted("keep > 0"));
                    });
                    ui.node_link(1, 10, 20);
                },
            );
        });
    }

    assert!(events.is_empty(), "no input must produce no events");
    assert!(view.zoom.is_finite(), "zoom must stay a number");
    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
fn p6_node_editor_closed_editor_reports_nothing() {
    let mut ctx = Context::headless(400, 240);
    ctx.set_reduced_motion(true);

    let mut view = NodeView {
        x: 12.0,
        y: -8.0,
        zoom: 1.0,
    };
    let mut seen = 0;
    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            seen += ui
                .node_editor(
                    "empty",
                    &mut view,
                    NodeEditorOpts::new().no_grid(true),
                    |_| {},
                )
                .len();
        });
    }
    assert_eq!(seen, 0, "an empty editor must report no events");
    assert_eq!((view.x, view.y, view.zoom), (12.0, -8.0, 1.0));
}

#[test]
fn p6_kanban_builds_columns_and_cards() {
    let mut ctx = Context::headless(720, 400);
    ctx.set_reduced_motion(true);

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let moved = ui.kanban("board", |ui| {
                for (i, title) in ["Todo", "Doing"].iter().enumerate() {
                    let added = ui.kanban_column(
                        title,
                        2,
                        KanbanColumnOpts::new()
                            .limit(3)
                            .dot(Color::rgb(80, 120, 200)),
                        |ui| {
                            ui.kanban_card(i as i32 * 10, |ui| ui.label("One"));
                            ui.kanban_card(i as i32 * 10 + 1, |ui| ui.label("Two"));
                        },
                    );
                    assert!(!added, "no input must not click the column's +");
                }
            });
            assert!(moved.is_none(), "no input must not move a card");
        });
    }

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
fn p6_gantt_writes_a_drag_back_into_the_tasks() {
    let mut ctx = Context::headless(760, 320);
    ctx.set_reduced_motion(true);

    let mut tasks = vec![
        GanttTask::new("Design", 0, 4).progress(1.0),
        GanttTask::new("Build", 4, 9).progress(0.4).depends_on(0),
        GanttTask::new("Ship", 11, 11).milestone(true),
    ];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let hit = ui.gantt(
                "plan",
                &mut tasks,
                Date::new(2026, 12, 1),
                14,
                GanttOpts::new().height(Size::Px(280.0)).today(Some(6)),
            );
            assert!(hit.is_none(), "no input must not click a task");
        });
    }

    assert_eq!(
        tasks[1].start, 4,
        "a frame with no input must not move a bar"
    );
    assert_eq!(tasks[1].end, 9);
    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
fn p6_schedule_picker_reads_and_writes_the_cron_expression() {
    let mut ctx = Context::headless(420, 420);
    ctx.set_reduced_motion(true);

    let mut cron = TextBuffer::new("0 9 * * 1-5");
    let mut described = None;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let result = ui.schedule_picker("sched", &mut cron, ScheduleOpts::new().next_count(2));
            assert!(!result.changed, "no input must not edit the expression");
            assert!(result.valid, "0 9 * * 1-5 is valid");
            described = ui.cron_describe("0 9 * * 1-5");
        });
    }

    assert_eq!(
        cron.as_str(),
        "0 9 * * 1-5",
        "the picker must not rewrite it"
    );
    assert!(described.is_some(), "a valid expression has a description");
    assert!(
        cron_next("0 9 * * 1-5", 0, 0).is_some_and(|next| next > 0),
        "a valid expression has a next run"
    );
    assert!(cron_next("not a cron", 0, 0).is_none());
}

#[test]
fn p6_regex_tester_keeps_the_flags_and_reports_matches() {
    let mut ctx = Context::headless(520, 420);
    ctx.set_reduced_motion(true);

    let mut pattern = TextBuffer::new("(\\w+)@(\\w+)");
    let mut text = TextBuffer::new("a@b c@d");
    let mut flags = REGEX_ICASE;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let result = ui.regex_tester(
                "rx",
                &mut pattern,
                &mut text,
                &mut flags,
                RegexTesterOpts::new().height(200.0),
            );
            assert!(result.valid, "the pattern is valid");
            assert_eq!(result.error, None);
            assert_eq!(result.matches, 2, "two addresses in the test text");
        });
    }

    assert_eq!(
        pattern.as_str(),
        "(\\w+)@(\\w+)",
        "no input must not edit it"
    );
    assert_eq!(flags, REGEX_ICASE, "the flags stay as given");
}

#[test]
fn p6_query_builder_keeps_its_nodes_and_the_helpers_agree() {
    let mut ctx = Context::headless(460, 320);
    ctx.set_reduced_motion(true);

    let fields = vec![
        QueryField::new("Owner", QueryType::Text),
        QueryField::choice("Status", &["open", "merged", "closed"]),
    ];
    let mut nodes: Vec<QueryNode> = vec![
        QueryNode {
            group: true,
            ..QueryNode::default()
        },
        QueryNode {
            depth: 1,
            field: 1,
            value: "open".to_string(),
            ..QueryNode::default()
        },
    ];
    let before = nodes.clone();

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let changed = ui.query_builder(
                "q",
                &fields,
                &mut nodes,
                QueryBuilderOpts::new().width(Size::Px(380.0)),
            );
            assert!(!changed, "no input must not change the tree");
        });
    }
    assert_eq!(nodes, before, "two frames with no input keep the tree");

    let tree = nodes;

    let text = query_text(&fields, &tree);
    assert!(
        text.contains("Status"),
        "the sentence names the field: {text}"
    );
    assert!(query_match(&fields, &tree, &["mira", "open"]));
    assert!(!query_match(&fields, &tree, &["mira", "merged"]));
}

#[test]
fn p6_timeline_editor_keeps_its_keys_and_follows_the_view() {
    let mut ctx = Context::headless(720, 400);
    ctx.set_reduced_motion(true);

    let mut keys = Vec::with_capacity(16);
    keys.extend([
        CurveKey::new(0.0, 0.0),
        CurveKey::new(1.5, 30.0),
        CurveKey::new(3.0, 0.0),
    ]);
    let mut tracks = vec![
        TimelineTrack {
            name: "Hero".to_string(),
            ..TimelineTrack::default()
        },
        TimelineTrack {
            name: "Rotation".to_string(),
            color: 2,
            keys,
            clips: vec![TimelineClip {
                start: 0.5,
                end: 2.0,
                offset: 0.0,
                name: "take 1".to_string(),
                selected: false,
            }],
            ..TimelineTrack::default()
        },
    ];
    let mut time = 0.0f32;
    let mut view = TimelineView::default();

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let result = ui.timeline_editor(
                "anim",
                &mut tracks,
                &mut time,
                Some(&mut view),
                TimelineEditorOpts::new()
                    .range(0.0, 4.0)
                    .fps(24.0)
                    .height(300.0)
                    .toggles(true),
            );
            assert!(!result.changed, "no input must not move a key");
            assert!(!result.play_toggled);
            assert!(!result.time_changed);
        });
    }

    assert_eq!(time, 0.0, "the playhead stays put without input");
    assert_eq!(tracks[1].keys.len(), 3, "the keys survive the frame");
    assert!(
        tracks[1].keys.windows(2).all(|pair| pair[0].x <= pair[1].x),
        "keys stay sorted by time"
    );
    assert_eq!(tracks[1].clips.len(), 1);
    assert_eq!(tracks[1].clips[0].name, "take 1");
    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
fn p6_dev_views_build_a_frame_and_report_no_input() {
    let mut ctx = Context::headless(900, 700);
    ctx.set_reduced_motion(true);

    let diagnostics = vec![
        Diagnostic {
            severity: Severity::Error,
            message: "cannot find value `x`".to_string(),
            file: "src/main.rs".to_string(),
            line: 12,
            column: 9,
            source: Some("rustc".to_string()),
            code: Some("E0425".to_string()),
        },
        Diagnostic {
            severity: Severity::Warning,
            message: "unused variable".to_string(),
            file: "src/main.rs".to_string(),
            line: 20,
            column: 5,
            source: None,
            code: None,
        },
    ];
    let stages = ["build", "test"];
    let jobs = vec![
        PipelineJob {
            name: "cargo build".to_string(),
            stage: 0,
            status: JobStatus::Passed,
            duration: 12.5,
            allow_failure: false,
        },
        PipelineJob {
            name: "cargo test".to_string(),
            stage: 1,
            status: JobStatus::Running,
            duration: -1.0,
            allow_failure: false,
        },
    ];
    let bindings = vec![
        KeymapBinding {
            combo: KeyCombo::new(Mods::CTRL, Key::K),
            action: "Command palette".to_string(),
            category: 0,
        },
        KeymapBinding {
            combo: KeyCombo::new(Mods::CTRL, Key::S),
            action: "Save".to_string(),
            category: 0,
        },
    ];
    let commits = vec![
        CommitEntry {
            hash: "9f7f7ca15".to_string(),
            message: "regex: wrap the tester".to_string(),
            author: "Mira".to_string(),
            date: "2 hours ago".to_string(),
            refs: Some("main".to_string()),
            parents: [1, -1],
        },
        CommitEntry {
            hash: "8f9842b22".to_string(),
            message: "schedule: wrap the picker".to_string(),
            author: "Al".to_string(),
            date: "yesterday".to_string(),
            refs: None,
            parents: [-1, -1],
        },
    ];
    let nodes = vec![
        GraphNode {
            label: "ryuko".to_string(),
            detail: Some("crate".to_string()),
            tone: Tone::Accent,
        },
        GraphNode {
            label: "ryuko-sys".to_string(),
            detail: Some("crate".to_string()),
            tone: Tone::Info,
        },
    ];
    let edges = vec![GraphEdge { from: 0, to: 1 }];
    let items = vec![
        TestItem {
            name: "p6".to_string(),
            depth: 0,
            status: JobStatus::Passed,
            duration: 0.4,
            message: None,
        },
        TestItem {
            name: "kanban".to_string(),
            depth: 1,
            status: JobStatus::Failed,
            duration: 0.1,
            message: Some("assertion failed".to_string()),
        },
    ];
    let frames = vec![
        StackFrame {
            function: "main".to_string(),
            file: "src/main.rs".to_string(),
            line: 7,
            column: 5,
            external: false,
            source: vec!["fn main() {".to_string(), "    run();".to_string()],
            source_first: 6,
        },
        StackFrame {
            function: "std::rt::lang_start".to_string(),
            file: "library/std/src/rt.rs".to_string(),
            line: 1,
            column: 1,
            external: true,
            source: Vec::new(),
            source_first: 0,
        },
    ];
    let lines = ["fn main() {", "    run();", "}"];
    let line_commit = [0, 1, 0];
    let blame = vec![
        BlameCommit {
            hash: "ca9c556".to_string(),
            author: "Mira".to_string(),
            summary: "timeline: wrap the editor".to_string(),
            time: 1_700_000_000,
        },
        BlameCommit {
            hash: "f47f173".to_string(),
            author: "Al".to_string(),
            summary: "query: wrap the builder".to_string(),
            time: 1_699_000_000,
        },
    ];
    let envs = ["dev", "prod"];
    let mut flags = vec![
        FeatureFlag {
            key: "new_home".to_string(),
            description: "The new home page".to_string(),
            on: [true, false, false, false, false, false, false, false],
            rollout: [100, 10, 0, 0, 0, 0, 0, 0],
        },
        FeatureFlag {
            key: "fast_search".to_string(),
            description: String::new(),
            on: [true, true, false, false, false, false, false, false],
            rollout: [100, 100, 0, 0, 0, 0, 0, 0],
        },
    ];
    let endpoints = vec![ApiEndpoint {
        method: "GET".to_string(),
        path: "/users/{id}".to_string(),
        summary: "One user".to_string(),
        tag: "Users".to_string(),
        deprecated: false,
        params: vec![ApiParam {
            name: "id".to_string(),
            location: "path".to_string(),
            type_name: "string".to_string(),
            required: true,
            description: Some("The user's id".to_string()),
        }],
    }];
    let mut job_selected = -1;
    let mut commit_selected = -1;
    let mut node_selected = -1;
    let mut endpoint_selected = -1;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let problems = ui.problems("p", &diagnostics, ProblemsOpts::new().height(140.0));
            assert_eq!(problems.selected, None);
            assert_eq!(problems.activated, None);
            assert_eq!(problems.shown, 2);

            let pipeline = ui.pipeline(
                "ci",
                &stages,
                &jobs,
                Some(&mut job_selected),
                PipelineOpts::new(),
            );
            assert_eq!(pipeline.clicked, None);

            let keymap = ui.keymap(
                "keys",
                &bindings,
                KeymapOpts::new().categories(&["Editing"]),
            );
            assert_eq!(keymap.clicked, Key::None);
            assert_eq!(keymap.conflicts, 0);

            let graph = ui.commit_graph(
                "log",
                &commits,
                Some(&mut commit_selected),
                CommitGraphOpts::new().height(120.0),
            );
            assert_eq!(graph.clicked, None);

            let view = ui.graph_view(
                "deps",
                &nodes,
                &edges,
                Some(&mut node_selected),
                GraphViewOpts::new().height(160.0),
            );
            assert_eq!(view.clicked, None);

            let tests = ui.test_explorer("tests", &items, TestExplorerOpts::new().height(120.0));
            assert_eq!(tests.total, 1, "the counts are tests, not suites");
            assert_eq!(tests.failed, 1);
            assert!(!tests.run_all);

            let trace = ui.stack_trace(
                "trace",
                &frames,
                StackTraceOpts::new()
                    .title("TypeError")
                    .message("boom")
                    .lang("rust"),
            );
            assert_eq!(trace.clicked, None);

            let blame = ui.blame("blame", &lines, &line_commit, &blame, BlameOpts::new());
            assert_eq!(blame.clicked, None);

            let flags_out = ui.feature_flags("flags", &envs, &mut flags, FeatureFlagsOpts::new());
            assert_eq!(flags_out.flag, None);

            let api = ui.api_explorer(
                "api",
                &endpoints,
                Some(&mut endpoint_selected),
                ApiExplorerOpts::new().height(140.0),
            );
            assert_eq!(api.selected, None);
        });
    }

    assert_eq!(job_selected, -1, "no input must not select a job");
    assert_eq!(commit_selected, -1);
    assert_eq!(node_selected, -1);
    assert_eq!(endpoint_selected, -1);
    assert!(flags[0].on[0], "the flags come back as they went in");
    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
fn p6_markdown_apply_task_flips_the_box_it_was_told_about() {
    let mut text = String::from("- [ ] write the test\n- [x] ship\n");
    let result = MarkdownResult {
        task_offset: 3,
        task_line: 1,
        task_checked: true,
        ..MarkdownResult::default()
    };
    assert!(markdown_apply_task(&mut text, &result));
    assert_eq!(text, "- [x] write the test\n- [x] ship\n");

    let mut missed = String::from("- ship\n");
    let stale = MarkdownResult {
        task_offset: 3,
        task_line: 1,
        task_checked: false,
        ..MarkdownResult::default()
    };
    assert!(!markdown_apply_task(&mut missed, &stale));
    assert_eq!(missed, "- ship\n");
}

#[test]
fn p6_event_calendars_keep_their_events_without_input() {
    let mut ctx = Context::headless(900, 760);
    ctx.set_reduced_motion(true);

    let mut week = vec![
        CalendarEvent {
            title: "Standup".to_string(),
            detail: Some("Room 2".to_string()),
            day: 0,
            start: 9.0,
            end: 9.5,
            tone: Tone::Info,
        },
        CalendarEvent {
            title: "Design review".to_string(),
            detail: None,
            day: 2,
            start: 13.5,
            end: 15.0,
            tone: Tone::Accent,
        },
    ];
    let month_events = vec![
        MonthEvent {
            title: "Release 0.2".to_string(),
            start: Date::new(2026, 12, 3),
            end: Date::new(2026, 12, 5),
            time: 0.0,
            all_day: true,
            tone: Tone::Success,
        },
        MonthEvent {
            title: "Sync".to_string(),
            start: Date::new(2026, 12, 9),
            end: Date::new(2026, 12, 9),
            time: 10.0,
            all_day: false,
            tone: Tone::Info,
        },
    ];
    let mut month = Date::new(2026, 12, 1);
    let mut selected = Date::new(2026, 12, 3);
    let mut range = DateRange::new(Date::new(2026, 12, 1), Date::new(2026, 12, 10));
    let week_start = Date::new(2026, 12, 1);

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            let activated = ui.week_calendar(
                "week",
                week_start,
                &mut week,
                WeekCalendarOpts::new().start_hour(8.0).end_hour(18.0),
            );
            assert_eq!(activated, None);

            let out = ui.month_calendar(
                "month",
                &mut month,
                &month_events,
                Some(&mut selected),
                MonthCalendarOpts::new()
                    .cell_height(80.0)
                    .today(Date::new(2026, 12, 3)),
            );
            assert_eq!(out.event, None);
            assert!(!out.day_clicked && !out.day_activated && !out.month_changed);

            assert!(!ui.range_calendar("range", &mut range, 2));
        });
    }

    assert_eq!(week[0].start, 9.0, "no input must not move an event");
    assert_eq!(week[1].end, 15.0);
    assert_eq!(
        month,
        Date::new(2026, 12, 1),
        "no input must not turn the page"
    );
    assert_eq!(selected, Date::new(2026, 12, 3));
    assert_eq!(range.start, Date::new(2026, 12, 1));
    assert_eq!(range.end, Date::new(2026, 12, 10));
    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}
