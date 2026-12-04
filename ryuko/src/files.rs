use std::ffi::{c_char, c_int, CStr, CString};
use std::mem;
use std::path::Path;

use ryuko_sys as sys;

use crate::media::Texture;
use crate::ui::{ControlSize, Size, Ui};

/// The bytes a path buffer holds. CUI writes a full path into it.
const PATH_CAP: usize = 4096;

fn cstr_option(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    Some(
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// Options for `path_bar`. Mirrors `cui_path_bar_opts`.
#[derive(Default)]
pub struct PathBarOpts {
    icon: Option<String>,
    text: Option<String>,
    placeholder: Option<String>,
    size: Option<ControlSize>,
    width: Option<Size>,
    menus: bool,
    no_edit: bool,
}

impl PathBarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// An icon before the first segment.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// What the text field starts with; the default is the segments joined by `/`.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// `Size::Fill` by default.
    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// A chevron menu after every segment, filled with its siblings.
    pub fn menus(mut self, menus: bool) -> Self {
        self.menus = menus;
        self
    }

    /// Leaves out the type-a-path mode.
    pub fn no_edit(mut self, no_edit: bool) -> Self {
        self.no_edit = no_edit;
        self
    }
}

/// What a path bar reported this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PathBarResult {
    /// The segment clicked, in the bar or in its `...` menu.
    pub clicked: Option<usize>,
    /// The path typed and Entered.
    pub submitted: Option<String>,
    /// The bar is showing its text field.
    pub editing: bool,
}

/// Options for `dropzone`. Mirrors `cui_dropzone_opts`.
#[derive(Default)]
pub struct DropzoneOpts {
    title: Option<String>,
    description: Option<String>,
    icon: Option<String>,
    accept: Option<String>,
    height: f32,
    width: Option<Size>,
    compact: bool,
}

impl DropzoneOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The default is "Drop files here".
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The default is "or click to browse".
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Extensions it takes, separated by semicolons, such as `"png;jpg;pdf"`.
    pub fn accept(mut self, accept: impl Into<String>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    /// Height in points; `0.0` keeps the default of 160.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// One row instead of a tall area.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

/// What a dropzone saw this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DropzoneResult {
    /// Files dropped on it; read them with `Context::dropped_file`.
    pub files: usize,
    /// The area was clicked: open a file dialog.
    pub clicked: bool,
}

/// What `avatar_upload` did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarEvent {
    #[default]
    Unchanged,
    /// The image changed; the avatar took a dropped file.
    Changed,
    /// Clicked: browse for an image.
    Browse,
}

/// One row of a folder listing. Mirrors `cui_file_entry`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub dir: bool,
    /// Bytes.
    pub size: u64,
    /// Seconds since 1970 (UTC); `0` when unknown.
    pub modified: i64,
}

/// Options for `file_browser`. Mirrors `cui_file_browser_opts`.
#[derive(Default)]
pub struct FileBrowserOpts {
    width: Option<Size>,
    height: Option<Size>,
    filter: Option<String>,
    folders_only: bool,
    hidden: bool,
    no_places: bool,
    places: Vec<String>,
    max_entries: i32,
}

impl FileBrowserOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// `Size::Px(380)` by default.
    pub fn height(mut self, height: Size) -> Self {
        self.height = Some(height);
        self
    }

    /// Patterns files must match, such as `"*.png;*.jpg"`; folders always show.
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    pub fn folders_only(mut self, folders_only: bool) -> Self {
        self.folders_only = folders_only;
        self
    }

    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// Leaves out the sidebar of places.
    pub fn no_places(mut self, no_places: bool) -> Self {
        self.no_places = no_places;
        self
    }

    /// Full paths for the sidebar, each shown by its last part.
    pub fn places(mut self, places: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.places = places.into_iter().map(Into::into).collect();
        self
    }

    /// `20_000` by default.
    pub fn max_entries(mut self, max_entries: i32) -> Self {
        self.max_entries = max_entries;
        self
    }
}

/// What a file browser reported this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileBrowserResult {
    /// The folder shown, after the browser moved around.
    pub path: String,
    /// A file double-clicked or Entered.
    pub picked: Option<String>,
    /// The selected entry.
    pub selected: Option<String>,
    /// The folder in `path` changed.
    pub navigated: bool,
    /// The folder could not be read.
    pub error: bool,
}

/// Options for `file_picker`. Mirrors `cui_file_picker_opts`.
#[derive(Default)]
pub struct FilePickerOpts {
    title: Option<String>,
    save: bool,
    folders: bool,
    start: Option<String>,
    name: Option<String>,
    filter: Option<String>,
    filter_label: Option<String>,
}

impl FilePickerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// The default is "Open", "Save" or "Choose a folder".
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A name field and Save.
    pub fn save(mut self, save: bool) -> Self {
        self.save = save;
        self
    }

    /// Chooses a folder instead of a file.
    pub fn folders(mut self, folders: bool) -> Self {
        self.folders = folders;
        self
    }

    /// The folder to start in.
    pub fn start(mut self, start: impl Into<String>) -> Self {
        self.start = Some(start.into());
        self
    }

    /// Save: the name to start with.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Such as `"*.png;*.jpg"`.
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    /// Such as `"Images"`.
    pub fn filter_label(mut self, filter_label: impl Into<String>) -> Self {
        self.filter_label = Some(filter_label.into());
        self
    }
}

/// Options for `emoji_picker`. Mirrors `cui_emoji_picker_opts`.
#[derive(Default)]
pub struct EmojiPickerOpts {
    width: Option<Size>,
    height: f32,
    size: f32,
    placeholder: Option<String>,
    empty_text: Option<String>,
    hint: Option<String>,
    group_names: Vec<String>,
    no_search: bool,
    no_preview: bool,
    no_tone: bool,
}

impl EmojiPickerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = Some(width);
        self
    }

    /// The grid's height; `0.0` keeps the default of 280.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Emoji size in points; `0.0` keeps the default of 26.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn empty_text(mut self, empty_text: impl Into<String>) -> Self {
        self.empty_text = Some(empty_text.into());
        self
    }

    /// The preview's text with nothing to show.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Ten group names: recent, then Unicode's nine groups.
    pub fn group_names(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.group_names = names.into_iter().map(Into::into).collect();
        self
    }

    pub fn no_search(mut self, no_search: bool) -> Self {
        self.no_search = no_search;
        self
    }

    pub fn no_preview(mut self, no_preview: bool) -> Self {
        self.no_preview = no_preview;
        self
    }

    pub fn no_tone(mut self, no_tone: bool) -> Self {
        self.no_tone = no_tone;
        self
    }
}

impl Ui<'_> {
    /// A breadcrumb of segments, with a menu on every separator when `menus` is
    /// set. Clicking the empty part starts typing a path.
    pub fn path_bar(&mut self, id: &str, segments: &[&str], opts: PathBarOpts) -> PathBarResult {
        let mut raw: sys::cui_path_bar_opts = unsafe { mem::zeroed() };
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.text = self.opt_str(opts.text.as_deref());
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        if let Some(size) = opts.size {
            raw.size = size.raw();
        }
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        raw.menus = opts.menus;
        raw.no_edit = opts.no_edit;
        let segments = self.cstr_array(segments);
        let id = self.arena.cstr(id);
        // SAFETY: the segments and their strings live in the frame arena.
        let result = unsafe {
            sys::cui_path_bar_ex(
                self.raw,
                id,
                segments.as_ptr(),
                segments.len() as c_int,
                &raw,
            )
        };
        PathBarResult {
            clicked: usize::try_from(result.clicked).ok(),
            submitted: cstr_option(result.submitted),
            editing: result.editing,
        }
    }

    /// The menu of separator `segment` in a `path_bar` built with `menus`: true
    /// while it is open, with the owner segment in `segment`. Fill it with menu
    /// items inside the closure.
    pub fn path_bar_menu<F: FnOnce(&mut Ui)>(&mut self, id: &str, segment: &mut i32, f: F) -> bool {
        let id = self.arena.cstr(id);
        if !unsafe { sys::cui_path_bar_menu_begin(self.raw, id, segment) } {
            return false;
        }
        let _guard = crate::nav::EndGuard(sys::cui_path_bar_menu_end, self.raw);
        f(self);
        true
    }

    /// A round avatar that takes a dropped image, with a camera badge on hover.
    pub fn avatar_upload(
        &mut self,
        id: &str,
        name: &str,
        image: &mut Texture,
        size: f32,
    ) -> AvatarEvent {
        let id = self.arena.cstr(id);
        let name = self.arena.cstr(name);
        // SAFETY: both strings live in the frame arena and `image` outlives the call.
        let result = unsafe { sys::cui_avatar_upload(self.raw, id, name, &mut image.0, size) };
        match result {
            1 => AvatarEvent::Changed,
            value if value < 0 => AvatarEvent::Browse,
            _ => AvatarEvent::Unchanged,
        }
    }

    /// A drop target for files from the OS, or a click to browse.
    pub fn dropzone(&mut self, id: &str, opts: DropzoneOpts) -> DropzoneResult {
        let mut raw: sys::cui_dropzone_opts = unsafe { mem::zeroed() };
        raw.title = self.opt_str(opts.title.as_deref());
        raw.description = self.opt_str(opts.description.as_deref());
        raw.icon = self.opt_str(opts.icon.as_deref());
        raw.accept = self.opt_str(opts.accept.as_deref());
        raw.height = opts.height;
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        raw.compact = opts.compact;
        let id = self.arena.cstr(id);
        // SAFETY: the strings live in the frame arena.
        let result = unsafe { sys::cui_dropzone_ex(self.raw, id, &raw) };
        DropzoneResult {
            files: usize::try_from(result).unwrap_or(0),
            clicked: result < 0,
        }
    }

    /// A folder listing with navigation, a path bar, a filter field and a
    /// sidebar of places. `path` is the folder shown; the result carries the one
    /// it moved to.
    pub fn file_browser(
        &mut self,
        id: &str,
        path: &str,
        opts: FileBrowserOpts,
    ) -> FileBrowserResult {
        let mut raw: sys::cui_file_browser_opts = unsafe { mem::zeroed() };
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        if let Some(height) = opts.height {
            raw.height = height.raw();
        }
        raw.filter = self.opt_str(opts.filter.as_deref());
        raw.folders_only = opts.folders_only;
        raw.hidden = opts.hidden;
        raw.no_places = opts.no_places;
        if !opts.places.is_empty() {
            let places: Vec<&str> = opts.places.iter().map(String::as_str).collect();
            let places = self.cstr_array(&places);
            raw.places = places.as_ptr();
            raw.place_count = places.len() as c_int;
        }
        raw.max_entries = opts.max_entries;
        let mut buffer = vec![0_i8; PATH_CAP];
        let bytes = path.as_bytes();
        let copy = bytes.len().min(PATH_CAP - 1);
        for (slot, byte) in buffer.iter_mut().zip(&bytes[..copy]) {
            *slot = *byte as i8;
        }
        let id = self.arena.cstr(id);
        // SAFETY: the buffer is `PATH_CAP` bytes and the places live in the arena.
        let result =
            unsafe { sys::cui_file_browser_ex(self.raw, id, buffer.as_mut_ptr(), PATH_CAP, &raw) };
        FileBrowserResult {
            path: cstr_option(buffer.as_ptr()).unwrap_or_default(),
            picked: cstr_option(result.picked),
            selected: cstr_option(result.selected),
            navigated: result.navigated,
            error: result.error,
        }
    }

    /// An open, save or folder dialog drawn by CUI. `open` is the dialog's
    /// state; the chosen path comes back once, when it is confirmed.
    pub fn file_picker(
        &mut self,
        id: &str,
        open: &mut bool,
        opts: FilePickerOpts,
    ) -> Option<String> {
        let mut raw: sys::cui_file_picker_opts = unsafe { mem::zeroed() };
        raw.title = self.opt_str(opts.title.as_deref());
        raw.save = opts.save;
        raw.folders = opts.folders;
        raw.start = self.opt_str(opts.start.as_deref());
        raw.name = self.opt_str(opts.name.as_deref());
        raw.filter = self.opt_str(opts.filter.as_deref());
        raw.filter_label = self.opt_str(opts.filter_label.as_deref());
        let mut buffer = vec![0_i8; PATH_CAP];
        let id = self.arena.cstr(id);
        // SAFETY: the buffer is `PATH_CAP` bytes and the strings live in the arena.
        let confirmed = unsafe {
            sys::cui_file_picker_ex(self.raw, id, open, buffer.as_mut_ptr(), PATH_CAP, &raw)
        };
        if !confirmed {
            return None;
        }
        Some(cstr_option(buffer.as_ptr()).unwrap_or_default())
    }

    /// One emoji as a component. It draws nothing when the font has no glyph.
    pub fn emoji(&mut self, emoji: &str, size: f32) {
        let ptr = self.arena.cstr(emoji);
        // SAFETY: the string lives in the frame arena.
        unsafe { sys::cui_emoji(self.raw, ptr, size) };
    }

    /// The emoji font, or the platform, can draw this string.
    pub fn emoji_supported(&self, emoji: &str) -> bool {
        let Ok(text) = CString::new(emoji) else {
            return false;
        };
        // SAFETY: `text` is a valid UTF-8 C string for the call.
        unsafe { sys::cui_emoji_supported(self.raw, text.as_ptr(), text.as_bytes().len() as c_int) }
    }

    /// Loads an emoji font from a file. Later emoji use it.
    pub fn emoji_font_load_file(&mut self, path: impl AsRef<Path>) -> bool {
        let Ok(path) = CString::new(path.as_ref().to_string_lossy().as_ref()) else {
            return false;
        };
        // SAFETY: `path` is a valid C string for the call.
        unsafe { sys::cui_emoji_font_load_file(self.raw, path.as_ptr()) }
    }

    /// Loads the system emoji font, which is what the picker falls back to.
    pub fn emoji_font_load_system(&mut self) -> bool {
        // SAFETY: no pointers cross the boundary.
        unsafe { sys::cui_emoji_font_load_system(self.raw) }
    }

    /// A searchable emoji grid with groups, recents and skin tones; the picked
    /// emoji comes back once. `tone` is the skin tone the caller keeps, 0 to 5.
    pub fn emoji_picker(
        &mut self,
        id: &str,
        tone: Option<&mut i32>,
        opts: EmojiPickerOpts,
    ) -> Option<String> {
        let mut raw: sys::cui_emoji_picker_opts = unsafe { mem::zeroed() };
        if let Some(width) = opts.width {
            raw.width = width.raw();
        }
        raw.height = opts.height;
        raw.size = opts.size;
        if let Some(tone) = tone {
            raw.tone = tone;
        }
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        raw.empty_text = self.opt_str(opts.empty_text.as_deref());
        raw.hint = self.opt_str(opts.hint.as_deref());
        if !opts.group_names.is_empty() {
            let names: Vec<&str> = opts.group_names.iter().map(String::as_str).collect();
            let names = self.cstr_array(&names);
            raw.group_names = names.as_ptr();
        }
        raw.no_search = opts.no_search;
        raw.no_preview = opts.no_preview;
        raw.no_tone = opts.no_tone;
        let id = self.arena.cstr(id);
        // SAFETY: the strings live in the frame arena and `tone` outlives the call.
        let picked = unsafe { sys::cui_emoji_picker_ex(self.raw, id, &raw) };
        cstr_option(picked)
    }
}

/// Whether `path` ends in one of the extensions in `accept`, such as
/// `"png;jpg;pdf"`.
pub fn path_has_extension(path: &str, accept: &str) -> bool {
    let Ok(path) = CString::new(path) else {
        return false;
    };
    let Ok(accept) = CString::new(accept) else {
        return false;
    };
    // SAFETY: both strings are valid C strings for the call.
    unsafe { sys::cui_path_has_extension(path.as_ptr(), accept.as_ptr()) }
}

/// Lists a folder on the local disk. `None` when it cannot be read.
pub fn fs_list(path: impl AsRef<Path>, hidden: bool) -> Option<Vec<FileEntry>> {
    let path = CString::new(path.as_ref().to_string_lossy().as_ref()).ok()?;
    let capacity = 4096_usize;
    let mut raw: Vec<sys::cui_file_entry> = Vec::with_capacity(capacity);
    let mut names = vec![0_i8; 256 * 1024];
    // SAFETY: both buffers hold `capacity` entries and `names.len()` bytes.
    let count = unsafe {
        sys::cui_fs_list(
            std::ptr::null_mut(),
            path.as_ptr(),
            raw.as_mut_ptr(),
            capacity as c_int,
            names.as_mut_ptr(),
            names.len(),
            hidden,
        )
    };
    if count < 0 {
        return None;
    }
    let count = (count as usize).min(capacity);
    // SAFETY: CUI filled the first `count` entries and their names.
    unsafe { raw.set_len(count) };
    let mut entries = Vec::with_capacity(count);
    for entry in &raw {
        entries.push(FileEntry {
            name: cstr_option(entry.name).unwrap_or_default(),
            dir: entry.dir,
            size: entry.size,
            modified: entry.modified,
        });
    }
    Some(entries)
}
