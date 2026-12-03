use std::mem;

use ryuko_sys as sys;

use crate::content::MarkdownResult;
use crate::forms::TextBuffer;
use crate::media::Texture;
use crate::ui::{Size, Ui};

/// Options for `chat_message`. Mirrors `cui_chat_opts`.
#[derive(Clone, Debug, Default)]
pub struct ChatOpts {
    mine: bool,
    author: Option<String>,
    time: Option<String>,
    status: Option<String>,
    grouped: bool,
    last_in_group: bool,
    avatar: Texture,
    markdown: bool,
}

impl ChatOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Right aligned in the accent bubble.
    pub fn mine(mut self, mine: bool) -> Self {
        self.mine = mine;
        self
    }

    /// The sender's name, shown above the first bubble of a group.
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.author = Some(author.into());
        self
    }

    /// Shown after the author's name; on your own messages after `status`.
    pub fn time(mut self, time: impl Into<String>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// Under your own last message, e.g. `"Read"`.
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Continues the previous message: tight stacking, avatar shown once.
    pub fn grouped(mut self, grouped: bool) -> Self {
        self.grouped = grouped;
        self
    }

    /// Shows the avatar (others) or the status (yours).
    pub fn last_in_group(mut self, last: bool) -> Self {
        self.last_in_group = last;
        self
    }

    /// A picture for the sender's avatar instead of initials.
    pub fn avatar(mut self, avatar: Texture) -> Self {
        self.avatar = avatar;
        self
    }

    /// Renders the text as Markdown, as wide as it needs.
    pub fn markdown(mut self, markdown: bool) -> Self {
        self.markdown = markdown;
        self
    }
}

/// What a `comment` reported. Mirrors the `CUI_COMMENT_*` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommentResult {
    /// The heart was clicked.
    pub like: bool,
    /// The reply button was clicked.
    pub reply: bool,
}

/// Options for `comment`. Mirrors `cui_comment_opts`.
#[derive(Clone, Debug, Default)]
pub struct CommentOpts {
    time: Option<String>,
    depth: i32,
    edited: bool,
    badge: Option<String>,
}

impl CommentOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Muted text after the author's name, e.g. `"2h ago"`.
    pub fn time(mut self, time: impl Into<String>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// `0` for a top level comment; each level indents a reply by 44 points.
    pub fn depth(mut self, depth: i32) -> Self {
        self.depth = depth;
        self
    }

    /// Adds "edited" after the time.
    pub fn edited(mut self, edited: bool) -> Self {
        self.edited = edited;
        self
    }

    /// A small badge after the author's name, e.g. `"Author"`.
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// One model of the `chat_composer` picker. Mirrors `cui_model`.
#[derive(Clone, Debug, Default)]
pub struct Model {
    /// Shown on the button and as the row heading in the list.
    pub name: String,
    /// Smaller muted line under the name, e.g. what the model is good at.
    pub detail: Option<String>,
    /// Small accent badge after the name, e.g. `"New"`.
    pub badge: Option<String>,
    pub icon: Option<String>,
}

impl Model {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// What the `chat_composer` reported. Mirrors the `CUI_COMPOSER_*` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComposerEvent {
    /// Enter, or the send button.
    pub send: bool,
    /// The stop button, while busy.
    pub stop: bool,
    /// The attach button.
    pub attach: bool,
    /// An attachment's x was clicked; the index is in `removed`.
    pub remove: bool,
    pub removed: Option<usize>,
    /// The model picker changed; read the index you passed.
    pub model: bool,
    /// The microphone button: open your microphone and set `recording`.
    pub record: bool,
    /// The take was thrown away.
    pub cancel: bool,
    /// The take was sent.
    pub voice: bool,
}

/// Options for `chat_composer`. Mirrors `cui_composer_opts`.
#[derive(Clone, Debug, Default)]
pub struct ComposerOpts {
    placeholder: Option<String>,
    busy: bool,
    attachments: Vec<String>,
    max_lines: i32,
    width: Size,
    mic: bool,
    recording: bool,
    record_seconds: f32,
}

impl ComposerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// A reply is being generated: send becomes stop and Enter does not send.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Names of the attached files, shown as chips each with an x.
    pub fn attachments<I, S>(mut self, attachments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.attachments = attachments.into_iter().map(Into::into).collect();
        self
    }

    /// Lines the text area grows to before it scrolls; `0` is the default 8.
    pub fn max_lines(mut self, max_lines: i32) -> Self {
        self.max_lines = max_lines;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Adds a microphone button that returns `ComposerEvent::record`.
    pub fn mic(mut self, mic: bool) -> Self {
        self.mic = mic;
        self
    }

    /// Shows the recorder instead of the text while a take is running.
    pub fn recording(mut self, recording: bool) -> Self {
        self.recording = recording;
        self
    }

    /// How long the take is so far, beside the recording dot.
    pub fn record_seconds(mut self, seconds: f32) -> Self {
        self.record_seconds = seconds;
        self
    }
}

impl Ui<'_> {
    /// One chat bubble. Returns the Markdown report when `ChatOpts::markdown` is
    /// set, otherwise `None`.
    pub fn chat_message(&mut self, text: &str, opts: ChatOpts) -> Option<MarkdownResult> {
        let mut raw: sys::cui_chat_opts = unsafe { mem::zeroed() };
        raw.mine = opts.mine;
        raw.author = self.opt_str(opts.author.as_deref());
        raw.time = self.opt_str(opts.time.as_deref());
        raw.status = self.opt_str(opts.status.as_deref());
        raw.grouped = opts.grouped;
        raw.last_in_group = opts.last_in_group;
        raw.avatar = opts.avatar.0;
        raw.markdown = opts.markdown;
        let text = self.arena.cstr(text);
        if !opts.markdown {
            unsafe { sys::cui_chat_message_ex(self.raw, text, &raw) };
            return None;
        }
        let mut result: sys::cui_markdown_result = unsafe { mem::zeroed() };
        raw.markdown_result = &mut result;
        unsafe { sys::cui_chat_message_ex(self.raw, text, &raw) };
        Some(MarkdownResult::from_raw(result))
    }

    /// A day divider in a conversation, e.g. `"Today"`.
    pub fn chat_divider(&mut self, label: &str) {
        let label = self.arena.cstr(label);
        unsafe { sys::cui_chat_divider(self.raw, label) };
    }

    /// Bouncing dots with the name of who is typing. Still while reduced motion
    /// is on.
    pub fn typing_indicator(&mut self, name: &str) {
        let name = self.arena.cstr(name);
        unsafe { sys::cui_typing_indicator(self.raw, name) };
    }

    /// A comment with replies; `depth` indents it under a connector line. CUI
    /// keeps `likes` and `liked` up to date when they are given.
    pub fn comment(
        &mut self,
        id: &str,
        author: &str,
        text: &str,
        likes: Option<&mut i32>,
        liked: Option<&mut bool>,
        opts: CommentOpts,
    ) -> CommentResult {
        let mut raw: sys::cui_comment_opts = unsafe { mem::zeroed() };
        raw.time = self.opt_str(opts.time.as_deref());
        raw.depth = opts.depth;
        raw.likes = likes.map_or(std::ptr::null_mut(), |likes| likes as *mut i32);
        raw.liked = liked.map_or(std::ptr::null_mut(), |liked| liked as *mut bool);
        raw.edited = opts.edited;
        raw.badge = self.opt_str(opts.badge.as_deref());
        let id = self.arena.cstr(id);
        let author = self.arena.cstr(author);
        let text = self.arena.cstr(text);
        let flags = unsafe { sys::cui_comment_ex(self.raw, id, author, text, &raw) };
        CommentResult {
            like: flags & sys::CUI_COMMENT_LIKE != 0,
            reply: flags & sys::CUI_COMMENT_REPLY != 0,
        }
    }

    /// A growing chat composer with attachments, an optional model picker and
    /// send/stop. Enter sends, Shift+Enter adds a line. `model` is the chosen
    /// index in `models`, read and written; pass an empty `models` for no
    /// picker.
    pub fn chat_composer(
        &mut self,
        id: &str,
        buffer: &mut TextBuffer,
        models: &[Model],
        model: &mut i32,
        opts: ComposerOpts,
        levels: &[f32],
    ) -> ComposerEvent {
        let mut raw: sys::cui_composer_opts = unsafe { mem::zeroed() };
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.busy = opts.busy;
        let mut attachments: Vec<*const std::ffi::c_char> =
            Vec::with_capacity(opts.attachments.len());
        for name in &opts.attachments {
            attachments.push(self.arena.cstr(name));
        }
        raw.attachments = attachments.as_ptr();
        raw.attachment_count = attachments.len() as i32;
        let mut raw_models: Vec<sys::cui_model> = Vec::with_capacity(models.len());
        for item in models {
            let mut entry: sys::cui_model = unsafe { mem::zeroed() };
            entry.name = self.arena.cstr(&item.name);
            entry.detail = self.opt_str(item.detail.as_deref());
            entry.badge = self.opt_str(item.badge.as_deref());
            entry.icon = self.opt_str(item.icon.as_deref());
            raw_models.push(entry);
        }
        raw.models = raw_models.as_ptr();
        raw.model_count = raw_models.len() as i32;
        raw.model = model;
        raw.max_lines = opts.max_lines;
        raw.width = opts.width.raw();
        raw.mic = opts.mic;
        raw.recording = opts.recording;
        raw.levels = levels.as_ptr();
        raw.level_count = levels.len() as i32;
        raw.record_seconds = opts.record_seconds;
        let mut removed = -1;
        raw.removed = &mut removed;
        let id = self.arena.cstr(id);
        let flags = unsafe {
            sys::cui_chat_composer_ex(
                self.raw,
                id,
                buffer.bytes.as_mut_ptr().cast(),
                buffer.bytes.len(),
                &raw,
            )
        };
        ComposerEvent {
            send: flags & sys::CUI_COMPOSER_SEND != 0,
            stop: flags & sys::CUI_COMPOSER_STOP != 0,
            attach: flags & sys::CUI_COMPOSER_ATTACH != 0,
            remove: flags & sys::CUI_COMPOSER_REMOVE != 0,
            removed: usize::try_from(removed).ok(),
            model: flags & sys::CUI_COMPOSER_MODEL != 0,
            record: flags & sys::CUI_COMPOSER_RECORD != 0,
            cancel: flags & sys::CUI_COMPOSER_CANCEL != 0,
            voice: flags & sys::CUI_COMPOSER_VOICE != 0,
        }
    }
}
