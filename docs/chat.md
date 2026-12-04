# Chat

The chat widgets are ordinary views over your state: a `Vec` of messages, a
`TextBuffer` for the composer, and a model list for the picker. Nothing is
stored inside Ryuko.

## Messages

```rust
use ryuko::{ChatOpts, Ui};

fn thread(ui: &mut Ui) {
    ui.chat_message(
        "Shipped 0.3.0 today. The file pickers are in.",
        ChatOpts::new().author("Ada Lovelace").time("09:20").last_in_group(true),
    );
    ui.chat_message(
        "Nice. The path bar is the part I wanted.",
        ChatOpts::new().mine(true).grouped(true).last_in_group(true),
    );
    ui.typing_indicator("Ada Lovelace");
}
```

`mine(true)` puts the bubble on the right, `grouped(true)` drops the avatar and
the name when the same person wrote the message above, and `last_in_group`
closes the bubble shape. Long messages wrap; code fences in the text are drawn
as code.

## The composer

```rust
use ryuko::{ComposerOpts, Model, TextBuffer};

let models = [Model::new("Fast").detail("small context"), Model::new("Deep")];
let mut draft = TextBuffer::new();
let mut model = 0;
let mut attachments: Vec<String> = Vec::new();

let event = ui.chat_composer(
    "composer",
    &mut draft,
    &models,
    &mut model,
    ComposerOpts::new().placeholder("Ask anything").mic(true),
    &[],
);
if event.send {
    draft = TextBuffer::new();
}
```

`event` reports `send`, `stop` and whether the microphone was used. `@` mentions
and `/` commands open the list you pass as the last argument.

## Agent surfaces

- `reasoning(id, ReasoningOpts, |ui| ...)` is the collapsible "thinking" block.
- `tool_call(id, ToolCallOpts)` shows a tool, its arguments and its output, with
  a status.
- `agent_plan(id, &[PlanStep], AgentPlanOpts)` returns the step the user picked.
- `context_meter` shows how full the window is; `model_picker` chooses a model.
- `response_actions(id, Some(&mut vote), opts)` is the copy and vote row.
- `prompt_suggestions(id, &[PromptSuggestion], opts)` is the empty-state grid.

## Comments

`comment(id, author, text, likes, liked, CommentOpts)` draws a threaded comment:
`depth`, `time`, `badge` and `edited` are on the options. Likes are two
`Option<&mut i32>` / `Option<&mut bool>` out-parameters, so a read-only thread
passes `None` twice.

Next: [Creative](creative) for the canvas and the instruments.
