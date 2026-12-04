# Dev tools

Ryuko ships the panels a developer tool needs, not only form controls. They all
follow the same rule: the data lives in your state, the widget draws it, and a
result type tells you what the user did.

## Terminal and logs

```rust
use ryuko::{LogViewOpts, Terminal, TerminalOpts, Ui};

fn console(ui: &mut Ui, term: &mut Terminal, log: &mut ryuko::Log) {
    let result = ui.terminal(
        "term",
        term,
        TerminalOpts::new().height(300.0).prompt("$ "),
    );
    if let Some(command) = result.command {
        term.writeln(&format!("ran {command}"));
    }
    if result.interrupt {
        term.writeln("^C");
    }
    ui.log_view("log", log, LogViewOpts::new().height(280.0).timestamps(true));
}
```

`Terminal` keeps its own scrollback and input line. `Log` stores entries with a
level and an optional time; `writeln` appends and keeps the view pinned to the
bottom when it was already there.

## Files and bytes

`hex_view(id, bytes, HexViewOpts)` shows a dump, `hex_view_edit` makes it
editable, and `hex_view_goto(id, offset)` scrolls to a byte. `diff_view` compares
two strings and reports the rows, while `diff_compute` returns hunks and totals
when you want your own renderer.

## Structure and process

- `kanban`, `kanban_column` and `kanban_card` build a board; the return value is
  the move the user made, so your state stays the source of truth.
- `gantt(id, tasks, GanttOpts)` draws a schedule with dependencies.
- `node_editor` is a graph canvas with typed sockets.
- `query_builder`, `regex_tester` and `schedule_picker` edit a rule and show
  what it matches.
- `flame_graph`, `trace_view`, `waterfall` and `coverage` are the profiler views.
- `problems`, `test_explorer`, `stack_trace`, `blame`, `pipeline` and
  `api_explorer` are ready-made panes for a build or API tool.

## Performance

The panels are virtualised: only the rows in view run their closure, so a log
with a hundred thousand lines scrolls as cheaply as one with ten. Keep the row
closure free of allocation where you can; it runs for every visible row, every
frame.

Next: [Chat](chat) for the conversation panel.
