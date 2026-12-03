use std::mem;

use ryuko_sys as sys;

use crate::canvas::Color;
use crate::ui::{Rect, Size, Ui};

/// A picture the renderer owns. `Texture::NONE` draws nothing.
///
/// Create it in a frame and keep the handle in your state. The context frees
/// what is left when it is dropped; `Ui::image_destroy` frees it sooner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Texture(pub(crate) sys::cui_texture);

impl Texture {
    pub const NONE: Texture = Texture(0);

    pub fn is_none(self) -> bool {
        self.0 == 0
    }
}

/// Options for `image`. Mirrors `cui_image_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageOpts {
    width: Size,
    height: Size,
    radius: f32,
    tint: Option<Color>,
}

impl ImageOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    /// Corner radius in points.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The image is multiplied by this color; unset draws it as it is.
    pub fn tint(mut self, tint: Color) -> Self {
        self.tint = Some(tint);
        self
    }
}

/// Zoom and pan kept between frames for `image_viewer`; zeroed fits the image.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageView {
    /// Screen points per image pixel; `0.0` fits the image in the view.
    pub zoom: f32,
    /// The image point at the middle of the view, in pixels.
    pub cx: f32,
    pub cy: f32,
}

/// Options for `image_viewer`. Mirrors `cui_image_viewer_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageViewerOpts {
    width: Size,
    height: Size,
    max_zoom: f32,
    no_toolbar: bool,
    checkerboard: bool,
}

impl ImageViewerOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// `Size::Fit`, the default, is 360.
    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    /// `0.0` is 16 (1600%).
    pub fn max_zoom(mut self, max_zoom: f32) -> Self {
        self.max_zoom = max_zoom;
        self
    }

    /// Hide the zoom buttons and the percentage in the corner.
    pub fn no_toolbar(mut self, no_toolbar: bool) -> Self {
        self.no_toolbar = no_toolbar;
        self
    }

    /// A grid behind transparent images.
    pub fn checkerboard(mut self, checkerboard: bool) -> Self {
        self.checkerboard = checkerboard;
        self
    }
}

/// Options for `cropper`. Mirrors `cui_cropper_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CropperOpts {
    width: Size,
    height: Size,
    aspect: f32,
    round: bool,
    min_size: f32,
}

impl CropperOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// `Size::Fit`, the default, is 360.
    pub fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    /// Width / height to keep; `0.0` is free.
    pub fn aspect(mut self, aspect: f32) -> Self {
        self.aspect = aspect;
        self
    }

    /// A round mask, for avatars; keeps a 1:1 aspect.
    pub fn round(mut self, round: bool) -> Self {
        self.round = round;
        self
    }

    /// Smallest side in image pixels; `0.0` is 16.
    pub fn min_size(mut self, min_size: f32) -> Self {
        self.min_size = min_size;
        self
    }
}

/// Options for `image_compare`. Mirrors `cui_compare_opts`.
#[derive(Clone, Debug, Default)]
pub struct CompareOpts {
    width: Size,
    height: f32,
    before_label: Option<String>,
    after_label: Option<String>,
    aspect: f32,
}

impl CompareOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// `0.0` is the default height.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Caption in the top left corner; `"Before"` by default.
    pub fn before_label(mut self, label: impl Into<String>) -> Self {
        self.before_label = Some(label.into());
        self
    }

    /// Caption in the top right corner; `"After"` by default.
    pub fn after_label(mut self, label: impl Into<String>) -> Self {
        self.after_label = Some(label.into());
        self
    }

    /// The images' width / height; they are cropped to fill, never stretched.
    pub fn aspect(mut self, aspect: f32) -> Self {
        self.aspect = aspect;
        self
    }
}

impl<'a> Ui<'a> {
    /// An RGBA8 texture from tightly packed pixels; `rgba` must hold
    /// `width * height * 4` bytes.
    pub fn image_create(&mut self, width: i32, height: i32, rgba: &[u8]) -> Texture {
        assert!(
            width > 0 && height > 0,
            "image_create needs a positive size"
        );
        assert!(
            rgba.len() >= (width as usize) * (height as usize) * 4,
            "image_create needs width * height * 4 bytes"
        );
        Texture(unsafe { sys::cui_image_create(self.raw, width, height, rgba.as_ptr().cast()) })
    }

    /// A PNG or JPEG from disk; `None` when it could not be read.
    pub fn image_load(&mut self, path: &str) -> Option<(Texture, i32, i32)> {
        let path = self.arena.cstr(path);
        let mut width = 0;
        let mut height = 0;
        let texture = unsafe { sys::cui_image_load(self.raw, path, &mut width, &mut height) };
        (texture != 0).then_some((Texture(texture), width, height))
    }

    /// Replaces a rectangle of an RGBA8 texture; `rgba` must hold
    /// `width * height * 4` bytes.
    pub fn image_update(
        &mut self,
        texture: Texture,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        rgba: &[u8],
    ) {
        assert!(
            width > 0 && height > 0,
            "image_update needs a positive size"
        );
        assert!(
            rgba.len() >= (width as usize) * (height as usize) * 4,
            "image_update needs width * height * 4 bytes"
        );
        unsafe {
            sys::cui_image_update(
                self.raw,
                texture.0,
                x,
                y,
                width,
                height,
                rgba.as_ptr().cast(),
                0,
            )
        };
    }

    /// Frees a texture now instead of when the context dies.
    pub fn image_destroy(&mut self, texture: Texture) {
        unsafe { sys::cui_image_destroy(self.raw, texture.0) };
    }

    /// Draws a texture at a size and corner radius.
    pub fn image(&mut self, texture: Texture, opts: ImageOpts) {
        let mut raw: sys::cui_image_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.radius = opts.radius;
        if let Some(tint) = opts.tint {
            raw.tint = tint.0;
        }
        unsafe { sys::cui_image_ex(self.raw, texture.0, &raw) };
    }

    /// Zoom and pan a picture; returns true when the view changed.
    pub fn image_viewer(
        &mut self,
        id: &str,
        texture: Texture,
        image_width: i32,
        image_height: i32,
        view: &mut ImageView,
        opts: ImageViewerOpts,
    ) -> bool {
        let mut raw: sys::cui_image_viewer_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.max_zoom = opts.max_zoom;
        raw.no_toolbar = opts.no_toolbar;
        raw.checkerboard = opts.checkerboard;
        let mut state = sys::cui_image_view {
            zoom: view.zoom,
            cx: view.cx,
            cy: view.cy,
        };
        let id = self.arena.cstr(id);
        let changed = unsafe {
            sys::cui_image_viewer_ex(
                self.raw,
                id,
                texture.0,
                image_width,
                image_height,
                &mut state,
                &raw,
            )
        };
        view.zoom = state.zoom;
        view.cx = state.cx;
        view.cy = state.cy;
        changed
    }

    /// A crop rectangle over a picture, in image pixels; returns true when it
    /// changed. A zeroed `crop` starts as the largest centered rectangle.
    pub fn cropper(
        &mut self,
        id: &str,
        texture: Texture,
        image_width: i32,
        image_height: i32,
        crop: &mut Rect,
        opts: CropperOpts,
    ) -> bool {
        let mut raw: sys::cui_cropper_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height.raw();
        raw.aspect = opts.aspect;
        raw.round = opts.round;
        raw.min_size = opts.min_size;
        let mut rect = sys::cui_rect {
            x: crop.x,
            y: crop.y,
            w: crop.w,
            h: crop.h,
        };
        let id = self.arena.cstr(id);
        let changed = unsafe {
            sys::cui_cropper_ex(
                self.raw,
                id,
                texture.0,
                image_width,
                image_height,
                &mut rect,
                &raw,
            )
        };
        *crop = Rect {
            x: rect.x,
            y: rect.y,
            w: rect.w,
            h: rect.h,
        };
        changed
    }

    /// Two pictures with a draggable divider; `position` is `0..1`. Returns
    /// true when it moved.
    pub fn image_compare(
        &mut self,
        id: &str,
        before: Texture,
        after: Texture,
        position: &mut f32,
        opts: CompareOpts,
    ) -> bool {
        let mut raw: sys::cui_compare_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.before_label = self.opt_str(opts.before_label.as_deref());
        raw.after_label = self.opt_str(opts.after_label.as_deref());
        raw.aspect = opts.aspect;
        let id = self.arena.cstr(id);
        unsafe { sys::cui_image_compare_ex(self.raw, id, before.0, after.0, position, &raw) }
    }

    /// Bars from peaks in `0..=1`. With a progress out-pointer the played part
    /// is tinted and clicking or dragging seeks. Returns true when it sought.
    pub fn waveform(
        &mut self,
        id: &str,
        peaks: &[f32],
        progress: Option<&mut f32>,
        opts: WaveformOpts,
    ) -> bool {
        let mut raw: sys::cui_waveform_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.height = opts.height;
        raw.bar = opts.bar;
        raw.gap = opts.gap;
        if let Some(color) = opts.color {
            raw.color = color.0;
        }
        let id = self.arena.cstr(id);
        let progress = match progress {
            Some(p) => p as *mut f32,
            None => std::ptr::null_mut(),
        };
        unsafe {
            sys::cui_waveform_ex(
                self.raw,
                id,
                peaks.as_ptr(),
                peaks.len() as i32,
                progress,
                &raw,
            )
        }
    }

    /// Artwork, title, artist, a scrubber and the transport buttons. Writes the
    /// position and the playing flag back when the user seeks or flips them.
    pub fn now_playing(
        &mut self,
        id: &str,
        now_playing: &mut NowPlaying,
        opts: NowPlayingOpts,
    ) -> PlayerEvent {
        let mut raw: sys::cui_now_playing = unsafe { mem::zeroed() };
        raw.title = self.arena.cstr(&now_playing.title);
        raw.artist = self.arena.cstr(&now_playing.artist);
        raw.art = now_playing.art.0;
        raw.art_color = now_playing.art_color.0;
        raw.position = now_playing.position;
        raw.duration = now_playing.duration;
        raw.playing = now_playing.playing;

        let mut raw_opts: sys::cui_now_playing_opts = unsafe { mem::zeroed() };
        raw_opts.width = opts.width.raw();
        raw_opts.compact = opts.compact;

        let id = self.arena.cstr(id);
        let flags = unsafe { sys::cui_now_playing_ex(self.raw, id, &mut raw, &raw_opts) };
        now_playing.position = raw.position;
        now_playing.playing = raw.playing;
        PlayerEvent::from_raw(flags)
    }
}

/// Options for `waveform`. Mirrors `cui_waveform_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaveformOpts {
    width: Size,
    height: f32,
    bar: f32,
    gap: f32,
    color: Option<Color>,
}

impl WaveformOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Width of each bar in points; `0.0` keeps the default.
    pub fn bar(mut self, bar: f32) -> Self {
        self.bar = bar;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// A track in the now playing card. `position` and `playing` are read and
/// written each frame.
#[derive(Clone, Debug)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub art: Texture,
    pub art_color: Color,
    pub position: f32,
    pub duration: f32,
    pub playing: bool,
}

impl Default for NowPlaying {
    fn default() -> Self {
        Self {
            title: String::new(),
            artist: String::new(),
            art: Texture::NONE,
            art_color: Color::TRANSPARENT,
            position: 0.0,
            duration: 0.0,
            playing: false,
        }
    }
}

/// Options for `now_playing`. Mirrors `cui_now_playing_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct NowPlayingOpts {
    width: Size,
    compact: bool,
}

impl NowPlayingOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Smaller artwork and padding, and no previous button.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

/// What the user did to a player, from the `CUI_PLAYER_*` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerEvent {
    pub toggle: bool,
    pub prev: bool,
    pub next: bool,
    pub seek: bool,
    pub speed: bool,
}

impl PlayerEvent {
    pub(crate) fn from_raw(flags: i32) -> Self {
        Self {
            toggle: flags & sys::CUI_PLAYER_TOGGLE != 0,
            prev: flags & sys::CUI_PLAYER_PREV != 0,
            next: flags & sys::CUI_PLAYER_NEXT != 0,
            seek: flags & sys::CUI_PLAYER_SEEK != 0,
            speed: flags & sys::CUI_PLAYER_SPEED != 0,
        }
    }

    pub fn is_empty(self) -> bool {
        self == Self::default()
    }
}
