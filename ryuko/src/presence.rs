use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::feedback::Tone;
use crate::media::Texture;
use crate::ui::Ui;

/// Someone in the presence pill. Mirrors `cui_presence_user`.
#[derive(Clone, Copy, Debug)]
pub struct PresenceUser<'a> {
    pub name: &'a str,
    pub color: Color,
    pub avatar: Texture,
    /// Away: the avatar dims, its ring turns gray, the tooltip says "(away)".
    pub idle: bool,
}

impl Default for PresenceUser<'_> {
    fn default() -> Self {
        Self {
            name: "",
            color: Color::TRANSPARENT,
            avatar: Texture::NONE,
            idle: false,
        }
    }
}

/// A pointer on the canvas, as `live_cursors` and `presence_pill` take it.
/// Mirrors `cui_live_user`; `name` is also the identity that keeps a cursor
/// gliding, so keep it stable.
#[derive(Clone, Copy, Debug)]
pub struct LiveUser<'a> {
    pub name: &'a str,
    /// The cursor, flag and avatar; unset falls back to `tone`.
    pub color: Color,
    /// A tone of the theme when `color` is unset.
    pub tone: Option<Tone>,
    pub x: f32,
    pub y: f32,
    /// A chat bubble under the flag.
    pub says: Option<&'a str>,
    pub speaking: bool,
    /// The pointer is hidden, but the person stays in the presence pill.
    pub away: bool,
    pub avatar: Texture,
}

impl Default for LiveUser<'_> {
    fn default() -> Self {
        Self {
            name: "",
            color: Color::TRANSPARENT,
            tone: None,
            x: 0.0,
            y: 0.0,
            says: None,
            speaking: false,
            away: false,
            avatar: Texture::NONE,
        }
    }
}

/// Options for `live_cursors`. Mirrors `cui_live_cursors_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LiveCursorsOpts {
    /// Positions are canvas points under this pan and zoom.
    pub view: Option<crate::nodes::NodeView>,
    /// Jump to each new position instead of gliding there.
    pub no_glide: bool,
}

impl LiveCursorsOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn view(mut self, view: crate::nodes::NodeView) -> Self {
        self.view = Some(view);
        self
    }

    pub fn no_glide(mut self, no_glide: bool) -> Self {
        self.no_glide = no_glide;
        self
    }
}

/// Options for `presence_pill`. Mirrors `cui_presence_pill_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PresencePillOpts {
    size: f32,
    max_visible: usize,
}

impl PresencePillOpts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Avatar size in points; `0.0` keeps the default of 26.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How many avatars show before the rest become "+n"; `0` keeps 5.
    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible;
        self
    }
}

fn live_users(users: &[LiveUser<'_>]) -> Vec<sys::cui_live_user> {
    users
        .iter()
        .map(|user| sys::cui_live_user {
            name: std::ptr::null(),
            color: user.color.0,
            tone: user.tone.map_or(0, |tone| tone.raw()),
            x: user.x,
            y: user.y,
            says: std::ptr::null(),
            speaking: user.speaking,
            away: user.away,
            avatar: user.avatar.0,
        })
        .collect()
}

impl Ui<'_> {
    /// Who is here now: overlapping avatars with a colored ring each, spreading
    /// out on hover with a tooltip name.
    pub fn presence(
        &mut self,
        id: &str,
        users: &[PresenceUser<'_>],
        max_visible: usize,
        size: f32,
    ) {
        let mut raw = Vec::with_capacity(users.len());
        for user in users {
            raw.push(sys::cui_presence_user {
                name: self.arena.cstr(user.name),
                color: user.color.0,
                avatar: user.avatar.0,
                idle: user.idle,
            });
        }
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_presence(
                self.raw,
                id,
                raw.as_ptr(),
                raw.len() as i32,
                max_visible as i32,
                size,
            )
        };
    }

    /// Voice levels and a name for whoever is speaking, as a row of avatars.
    pub fn presence_pill(&mut self, id: &str, users: &[LiveUser<'_>], opts: PresencePillOpts) {
        let mut raw = live_users(users);
        for (raw, user) in raw.iter_mut().zip(users) {
            raw.name = self.arena.cstr(user.name);
            raw.says = self.opt_str(user.says);
        }
        let mut raw_opts: sys::cui_presence_pill_opts = unsafe { mem::zeroed() };
        raw_opts.size = opts.size;
        raw_opts.max_visible = opts.max_visible as i32;
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_presence_pill_ex(self.raw, id, raw.as_ptr(), raw.len() as i32, &raw_opts)
        };
    }

    /// Other people's pointers over the previous component: an arrow in their
    /// color, a name flag and an optional chat bubble. Cursors only draw.
    pub fn live_cursors(&mut self, id: &str, users: &[LiveUser<'_>], opts: LiveCursorsOpts) {
        let mut raw = live_users(users);
        for (raw, user) in raw.iter_mut().zip(users) {
            raw.name = self.arena.cstr(user.name);
            raw.says = self.opt_str(user.says);
        }
        let mut view = opts.view.map(|view| sys::cui_node_view {
            x: view.x,
            y: view.y,
            zoom: view.zoom,
        });
        let mut raw_opts: sys::cui_live_cursors_opts = unsafe { mem::zeroed() };
        raw_opts.view = match view {
            Some(ref mut view) => view as *mut _,
            None => std::ptr::null_mut(),
        };
        raw_opts.no_glide = opts.no_glide;
        let id = self.arena.cstr(id);
        unsafe {
            sys::cui_live_cursors_ex(self.raw, id, raw.as_ptr(), raw.len() as i32, &raw_opts)
        };
    }
}
