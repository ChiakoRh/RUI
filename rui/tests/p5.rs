use rui::{BoxOpts, Context, FilterField, GridColumn, GridOpts, GridState, TextAlign, TextBuffer};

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
