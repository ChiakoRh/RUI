use ryuko::{
    voice_resample, AgentPlanOpts, AgentStatusOpts, ChatOpts, CommentOpts, ComposerOpts, Context,
    ContextOpts, GradientTextOpts, LiveCursorsOpts, LiveUser, Model, ModelPickerOpts, NowPlaying,
    NowPlayingOpts, PlanStep, PresencePillOpts, PresenceUser, PromptSuggestion,
    PromptSuggestionsOpts, ReasoningOpts, ResponseActionsOpts, Source, TaskStatus, TextBuffer,
    TextFxOpts, ToolCallOpts, VizItem, VoiceNote, VoiceNoteOpts, VoiceOrbOpts, VoiceOwner,
    VoiceSessionOpts, VoiceState, VoiceWaveOpts, WaveformOpts,
};

#[test]
fn p7_conversation_widgets_keep_their_state_without_input() {
    let mut ctx = Context::headless(720, 720);
    ctx.set_reduced_motion(true);

    let mut composer = TextBuffer::new("Draft line");
    let mut model = 0;
    let mut likes = 3;
    let mut liked = false;

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            let report = ui.chat_message(
                "Hello **there**",
                ChatOpts::new()
                    .author("Ada")
                    .time("09:20")
                    .markdown(true)
                    .last_in_group(true),
            );
            assert!(report.is_some(), "a markdown bubble reports its layout");

            let plain = ui.chat_message(
                "plain reply",
                ChatOpts::new().mine(true).status("Read").grouped(true),
            );
            assert!(plain.is_none(), "a plain bubble has no markdown report");

            ui.chat_divider("Today");
            ui.typing_indicator("Ada");

            let comment = ui.comment(
                "c1",
                "Ada",
                "Looks good to me.",
                Some(&mut likes),
                Some(&mut liked),
                CommentOpts::new().time("2h ago").badge("Author"),
            );
            assert!(!comment.like && !comment.reply, "nothing is clicked");

            let event = ui.chat_composer(
                "composer",
                &mut composer,
                &[
                    Model::new("Fast"),
                    Model::new("Deep").detail("slow but thorough"),
                ],
                &mut model,
                ComposerOpts::new()
                    .placeholder("Message")
                    .attachments(["main.rs"])
                    .mic(true),
                &[],
            );
            assert_eq!(event, Default::default(), "no button was pressed");
        });
    }

    assert_eq!(composer.as_str(), "Draft line", "the draft survives");
    assert_eq!(likes, 3, "CUI must not invent a like");
    assert!(!liked, "the heart stays cold without input");
    assert_eq!(model, 0, "the model index is left alone");
}

#[test]
fn p7_agent_panels_keep_their_state_without_input() {
    let mut ctx = Context::headless(720, 720);
    ctx.set_reduced_motion(true);

    let steps = [
        PlanStep::new("Read the request").status(TaskStatus::Done),
        PlanStep::new("Edit the table")
            .status(TaskStatus::Running)
            .detail("table.rs"),
        PlanStep::new("Run the tests").status(TaskStatus::Pending),
    ];
    let sources = [
        Source::new("https://github.com/yappologistic/CUI")
            .title("CUI")
            .snippet("the C engine"),
        Source::new("https://docs.rs/ryuko"),
    ];
    let suggestions = [
        PromptSuggestion::new("Explain the arena").icon("book-open"),
        PromptSuggestion::new("Write a test").detail("headless, two frames"),
    ];
    let models = [Model::new("Fast"), Model::new("Deep")];
    let parts = [VizItem::new("history", 12.0), VizItem::new("docs", 4.0)];

    let mut vote = 0;
    let mut model = 0;
    let mut bodies = Vec::new();

    for thinking in [true, false] {
        ctx.frame(0.016, |ui| {
            let mut built = false;
            ui.reasoning(
                "reasoning",
                ReasoningOpts::new().thinking(thinking).seconds(12.0),
                |ui| {
                    built = true;
                    ui.label("weighing the two options");
                },
            );
            bodies.push(built);

            ui.tool_call(
                "tool",
                "read_file",
                ToolCallOpts::new()
                    .status(TaskStatus::Done)
                    .detail("ryuko/src/table.rs")
                    .input("{\"path\":\"ryuko/src/table.rs\"}")
                    .output("ok")
                    .seconds(0.4),
            );
            assert_eq!(ui.agent_plan("plan", &steps, AgentPlanOpts::new()), None);
            ui.agent_status(
                "Editing",
                AgentStatusOpts::new()
                    .status(TaskStatus::Running)
                    .seconds(42.0),
            );
            assert_eq!(ui.source_list("sources", &sources), None);
            assert!(!ui.citation(1, &sources[0]));
            ui.context_meter(
                "context",
                16.0,
                200.0,
                &parts,
                ContextOpts::new().unit("k tokens"),
            );
            let actions = ui.response_actions(
                "actions",
                Some(&mut vote),
                ResponseActionsOpts::new().copy_text("answer"),
            );
            assert_eq!(actions, Default::default(), "nothing was clicked");
            assert!(!ui.model_picker("model", &models, &mut model, ModelPickerOpts::new()));
            assert_eq!(
                ui.prompt_suggestions("prompts", &suggestions, PromptSuggestionsOpts::new()),
                None
            );
        });
    }

    assert_eq!(bodies, [true, false], "the body folds when thinking ends");
    assert_eq!(vote, 0, "no vote without a click");
    assert_eq!(model, 0, "the chosen model is left alone");
}

#[test]
fn p7_text_effects_show_their_final_state_with_reduced_motion() {
    let mut ctx = Context::headless(640, 480);
    ctx.set_reduced_motion(true);

    let words = ["fast", "safe", "small"];
    let mut finished = Vec::new();

    for _ in 0..2 {
        ctx.frame(0.25, |ui| {
            ui.shimmer_text("Thinking", TextFxOpts::new().speed(1.5));
            finished.push(ui.typewriter(
                "typed",
                "a steady line",
                TextFxOpts::new().speed(40.0).caret(true),
            ));
            ui.text_reveal("reveal", "fades in word by word", TextFxOpts::new());
            ui.word_rotate("rotate", &words, 2.0, TextFxOpts::new());
            ui.number_roll("roll", "$64,210", TextFxOpts::new());
            ui.gradient_text("Ryuko", GradientTextOpts::new().animate(true).size(28.0));
        });
    }

    assert_eq!(
        finished,
        [true, true],
        "reduced motion shows the finished line at once"
    );
}

#[test]
fn p7_voice_and_presence_leave_the_callers_state_alone() {
    let mut ctx = Context::headless(720, 720);
    ctx.set_reduced_motion(true);

    let levels = [0.1, 0.4, 0.9, 0.3, -1.0, 0.6];
    let owners = [VoiceOwner::You, VoiceOwner::Reply, VoiceOwner::Reply];
    let mut progress = 0.25_f32;
    let mut muted = false;
    let mut note = VoiceNote {
        position: 1.5,
        duration: 12.0,
        speed: 1.0,
        playing: true,
    };
    let mut track = NowPlaying {
        title: "Kite".into(),
        artist: "Sora".into(),
        duration: 180.0,
        playing: true,
        ..NowPlaying::default()
    };
    let peaks = [0.2, 0.5, 0.8, 0.3];

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            ui.voice_orb("orb", VoiceState::Listening, 0.5, VoiceOrbOpts::new());
            assert!(!ui.voice_wave(
                "wave",
                &levels,
                Some(&owners),
                Some(&mut progress),
                VoiceWaveOpts::new(),
            ));
            assert!(ui
                .voice_note("note", &levels, &mut note, VoiceNoteOpts::new())
                .is_empty());
            assert!(ui
                .voice_session(
                    "session",
                    VoiceState::Speaking,
                    &levels,
                    Some(&owners),
                    Some(&mut muted),
                    VoiceSessionOpts::new().transcript("hello"),
                )
                .is_empty());
            assert!(!ui.waveform("peaks", &peaks, Some(&mut progress), WaveformOpts::new()));
            assert!(ui
                .now_playing("track", &mut track, NowPlayingOpts::new())
                .is_empty());

            ui.presence(
                "here",
                &[PresenceUser {
                    name: "Ada",
                    ..PresenceUser::default()
                }],
                5,
                30.0,
            );
            ui.presence_pill(
                "pill",
                &[LiveUser {
                    name: "Ada",
                    speaking: true,
                    ..LiveUser::default()
                }],
                PresencePillOpts::new(),
            );
            ui.live_cursors(
                "cursors",
                &[LiveUser {
                    name: "Ada",
                    x: 10.0,
                    y: 20.0,
                    ..LiveUser::default()
                }],
                LiveCursorsOpts::new(),
            );
        });
    }

    assert_eq!(progress, 0.25, "nothing was dragged");
    assert!(!muted, "the mute button was not pressed");
    assert_eq!(note.position, 1.5);
    assert!(note.playing);
    assert_eq!(track.position, 0.0);
    assert!(track.playing);
    assert_eq!(voice_resample(&levels, 3).len(), 3);
}
