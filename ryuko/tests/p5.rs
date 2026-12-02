use ryuko::{
    BoxOpts, Context, FilterField, GridColumn, GridOpts, GridState, InspectorOpts, KvEditorOpts,
    KvPair, MenuItemOpts, PropOpts, Size, TextAlign, TextBuffer, TreeEvents, TreeNode,
    TreeTableOpts, TreeTableState,
};

const NAMES: [&str; 4] = ["index.rs", "table.rs", "nav.rs", "lib.rs"];

#[test]
fn p5_grid_renders_and_keeps_state() {
    let mut ctx = Context::headless(760, 420);
    ctx.set_reduced_motion(true);

    let mut state = GridState::new(NAMES.len());
    let mut edited = TextBuffer::new("index.rs");
    let mut clicks = 0;

    let columns = [
        GridColumn::new("File").width(260.0).sortable(true),
        GridColumn::new("Lines").width(90.0).align(TextAlign::End),
        GridColumn::new("Edited"),
    ];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(12.0), |ui| {
                ui.data_grid(
                    "files",
                    &columns,
                    NAMES.len() as i32,
                    &mut state,
                    GridOpts::new().striped(true).selectable(true),
                    |ui, row, clicked| {
                        if clicked {
                            clicks += 1;
                        }
                        ui.grid_cell_text(NAMES[row as usize]);
                        ui.grid_cell_text("128");
                        ui.grid_cell_edit(&mut edited);
                    },
                );
            });
        });
    }

    assert_eq!(clicks, 0, "no input must not click a row");
    assert!(
        state.selected.iter().all(|flag| !flag),
        "nothing is selected"
    );
    assert_eq!(state.cursor, -1, "no cursor without input");

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
fn p5_grid_sort_starts_at_zero() {
    let mut ctx = Context::headless(400, 300);
    let mut state = GridState::new(2);
    let columns = [GridColumn::new("A").sortable(true)];

    ctx.frame(1.0 / 60.0, |ui| {
        ui.data_grid("g", &columns, 2, &mut state, GridOpts::new(), |ui, _, _| {
            ui.grid_cell_text("x")
        });
    });

    assert_eq!(state.sort.column, 0);
    assert!(!state.sort.descending);
}

#[test]
fn p5_filter_bar_renders() {
    let mut ctx = Context::headless(560, 200);
    let mut selected = [0u32; 2];
    let mut search = TextBuffer::new("");
    let fields = [
        FilterField::new("Status").options(&["Open", "Merged", "Closed"]),
        FilterField::new("Owner").options(&["Ada", "Grace"]),
    ];

    let mut changed = true;
    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            changed = ui.filter_bar("filters", &fields, &mut selected, &mut search);
        });
    }

    assert!(!changed, "no input must not change a filter");
    assert_eq!(selected, [0, 0]);
    assert_eq!(search.as_str(), "");
}

#[test]
fn p5_tree_table_renders_and_copies_events() {
    let mut ctx = Context::headless(600, 320);
    ctx.set_reduced_motion(true);

    // 0 src -> 1 nav.rs, 2 table.rs; 1 nav.rs -> 3 dockspace.rs
    let mut nodes = [TreeNode::new(); 4];
    nodes[0].first_child = 1;
    nodes[0] = nodes[0].open(true);
    nodes[1].parent = 0;
    nodes[1].first_child = 3;
    nodes[1].next_sibling = 2;
    nodes[1] = nodes[1].open(true);
    nodes[2].parent = 0;
    nodes[3].parent = 1;

    let mut state = TreeTableState::new();
    let mut menu_node = -1;
    let mut events = TreeEvents::default();
    let columns = [
        GridColumn::new("Name").width(260.0),
        GridColumn::new("Lines").width(80.0).align(TextAlign::End),
    ];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            events = ui.tree_table(
                "files",
                &columns,
                &mut nodes,
                &mut state,
                TreeTableOpts::new().height(Size::Px(220.0)).guides(true),
                |ui, node, _depth| {
                    ui.tree_table_name(
                        ["src", "nav.rs", "table.rs", "dock.rs"][node as usize],
                        None,
                    );
                    ui.grid_cell_text("10");
                },
            );
            assert!(
                !ui.tree_table_menu("files", &mut menu_node, |ui| {
                    ui.menu_item("Rename", MenuItemOpts::new());
                }),
                "no input must not open the menu"
            );
        });
    }

    assert_eq!(events.activated, -1);
    assert_eq!(events.expanded, -1);
    assert_eq!(events.collapsed, -1);
    assert!(events.load.is_empty() && events.dropped.is_empty());
    assert!(!events.selection_changed);
    assert_eq!(state.cursor, -1);
    assert!(nodes[0].is_open() && nodes[1].is_open());

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
fn p5_tree_menu_stays_closed_without_input() {
    let mut ctx = Context::headless(400, 240);
    let mut nodes = [TreeNode::new().open(true), TreeNode::new()];
    nodes[0].first_child = 1;
    nodes[1].parent = 0;
    let mut state = TreeTableState::new();
    let mut node = -1;
    let columns = [GridColumn::new("Name")];

    ctx.frame(1.0 / 60.0, |ui| {
        ui.tree_table(
            "t",
            &columns,
            &mut nodes,
            &mut state,
            TreeTableOpts::new(),
            |ui, _, _| ui.tree_table_name("row", None),
        );
        let open = ui.tree_table_menu("t", &mut node, |ui| {
            ui.menu_item("Delete", MenuItemOpts::new());
        });
        assert!(!open);
    });
}

#[test]
fn p5_tree_cell_toggles_only_with_input() {
    let mut ctx = Context::headless(400, 240);
    let mut open = true;
    let mut leaf_open = false;
    let mut toggled = false;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            toggled |= ui.tree_cell("src", 0, true, Some(&mut open), None);
            let leaf = ui.tree_cell("lib.rs", 1, false, None, None);
            assert!(!leaf);
            toggled |= ui.tree_cell("src", 0, true, Some(&mut leaf_open), None);
        });
    }

    assert!(!toggled, "no input must not toggle");
    assert!(open, "the open flag is left alone");
    assert!(!leaf_open);
}

#[test]
fn p5_inspector_rows_keep_their_values() {
    let mut ctx = Context::headless(420, 420);
    let mut open = true;
    let mut width = 128.0f32;
    let mut count = 3i32;
    let mut shadow = true;
    let mut name = TextBuffer::new("Panel");
    let mut mode = 1i32;
    let mut margin = [8.0f32, 12.0, 8.0, 12.0];
    let mut changed = false;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.inspector("props", InspectorOpts::new().width(Size::Px(360.0)), |ui| {
                if ui.inspector_group("Layout", &mut open) {
                    changed |= ui.prop_float(
                        "Width",
                        &mut width,
                        PropOpts::new().range(0.0, 400.0).suffix("px"),
                    );
                    changed |= ui.prop_int("Columns", &mut count, PropOpts::new());
                    changed |= ui.prop_vec("Margin", &mut margin, PropOpts::new());
                }
                if ui.inspector_group("Style", &mut open) {
                    changed |= ui.prop_bool("Shadow", &mut shadow, PropOpts::new());
                    changed |= ui.prop_text("Name", &mut name, PropOpts::new());
                    changed |= ui.prop_enum("Mode", &["Light", "Dark"], &mut mode, PropOpts::new());
                }
            });
        });
    }

    assert!(!changed, "no input must not change a value");
    assert_eq!(width, 128.0);
    assert_eq!(count, 3);
    assert!(shadow);
    assert_eq!(name.as_str(), "Panel");
    assert_eq!(mode, 1);
    assert_eq!(margin, [8.0, 12.0, 8.0, 12.0]);

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}

#[test]
fn p5_kv_editor_keeps_its_pairs() {
    let mut ctx = Context::headless(520, 320);
    let mut pairs = [
        KvPair::new("Accept", "application/json"),
        KvPair::new("Authorization", "secret"),
    ];
    pairs[1].secret = true;
    let mut count = 2i32;
    let mut changed = true;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            changed = ui.kv_editor("headers", &mut pairs, &mut count, KvEditorOpts::new());
        });
    }

    assert!(!changed, "no input must not change a pair");
    assert_eq!(count, 2);
    assert_eq!(pairs[0].key(), "Accept");
    assert_eq!(pairs[0].value(), "application/json");
    assert!(pairs[0].enabled && pairs[1].secret);
}

#[test]
#[should_panic(expected = "within the pair capacity")]
fn p5_kv_editor_guards_the_count() {
    let mut ctx = Context::headless(320, 200);
    let mut pairs = [KvPair::default()];
    let mut count = 3i32;
    ctx.frame(1.0 / 60.0, |ui| {
        ui.kv_editor("kv", &mut pairs, &mut count, KvEditorOpts::new());
    });
}

#[test]
#[should_panic(expected = "2, 3 or 4 components")]
fn p5_prop_vec_rejects_one_component() {
    let mut ctx = Context::headless(320, 200);
    let mut one = [1.0f32];
    ctx.frame(1.0 / 60.0, |ui| {
        ui.prop_vec("One", &mut one, PropOpts::new());
    });
}

#[test]
#[should_panic(expected = "one flag per row")]
fn p5_grid_guards_the_selection_buffer() {
    let mut ctx = Context::headless(400, 300);
    let mut state = GridState::new(1);
    let columns = [GridColumn::new("A")];

    ctx.frame(1.0 / 60.0, |ui| {
        ui.data_grid(
            "g",
            &columns,
            5,
            &mut state,
            GridOpts::new().selectable(true),
            |ui, _, _| ui.grid_cell_text("x"),
        );
    });
}
