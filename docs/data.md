# Data

Tables, trees and inspectors take a row count and a closure. Ryuko does not own
your rows: the closure is called once per visible row and you draw the cells.

## A data grid

```rust
use ryuko::{EmptyOpts, GridColumn, GridOpts, GridState, Size, TextAlign, Ui};

struct File<'a> {
    name: &'a str,
    lines: &'a str,
}

fn files(ui: &mut Ui, rows: &[File], state: &mut GridState) {
    let columns = [
        GridColumn::new("File").width(240.0).sortable(true),
        GridColumn::new("Lines").width(90.0).align(TextAlign::End),
    ];
    ui.data_grid(
        "files",
        &columns,
        rows.len() as i32,
        state,
        GridOpts::new().striped(true).selectable(true).height(Size::Px(240.0)),
        |ui, row, _| {
            ui.grid_cell_text(rows[row as usize].name);
            ui.grid_cell_text(rows[row as usize].lines);
        },
    );
}
```

`GridState` keeps the selection (`selected: Vec<bool>`), the sort, the keyboard
`cursor` and the shift `anchor`. Start with `GridState::new(rows.len())` so the
flags match the rows. `GridColumn` supports `width`, `align`, `sortable`,
`descending_first`, `fixed` and `priority`.

## Trees

`tree_table` is the same idea over a `Vec<TreeNode>`. Each node has a parent, a
first child and a next sibling, which is what makes an outline cheap:

```rust
use ryuko::{GridColumn, TreeNode, TreeTableOpts, TreeTableState};

let mut nodes = vec![TreeNode::new(), TreeNode::new()];
let mut state = TreeTableState::new();

let events = ui.tree_table(
    "tree",
    &[GridColumn::new("Name").width(280.0)],
    &mut nodes,
    &mut state,
    TreeTableOpts::new().height(Size::Px(260.0)).guides(true).draggable(true),
    |ui, node, _depth| {
        ui.tree_table_name("src", None);
    },
);
```

`events` carries `activated`, `expanded`, `collapsed` and the drop target, all
as `i32` node indices (`-1` for none). `tree_move` relinks a subtree, and
`tree_sort` sorts a level with your own comparator. For a context menu, call
`tree_table_menu` after the table with a `&mut i32` node index.

## Inspectors

An inspector is a two-column settings panel. The rows are `prop_*` calls:

```rust
use ryuko::{InspectorOpts, PropOpts};

ui.inspector("settings", InspectorOpts::new(), |ui| {
    ui.prop_bool("Enabled", &mut enabled, PropOpts::new());
    ui.prop_float("Opacity", &mut opacity, PropOpts::new());
    ui.prop_color("Accent", &mut accent, PropOpts::new());
});
```

`prop_int`, `prop_text`, `prop_enum` and `prop_vec` cover the other types.
`inspector_group` splits the panel into labelled sections. `kv_editor` edits a
small map in place. For read-only or diff views, use `json_view` and `diff_view`.

## Sorting, filtering and the empty state

Sorting is a Rust sort over your own slice; pass the result back through the
same closure. The empty state is a normal branch:

```rust
if rows.is_empty() {
    ui.empty_state("No files", EmptyOpts::new());
}
```

Next: [Charts](charts) once the table needs a picture.
