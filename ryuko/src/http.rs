//! HTTP helpers: the request bar, the response status line and URL parameters.

use std::ffi::CStr;
use std::mem;

use ryuko_sys as sys;

use crate::forms::{KvPair, TextBuffer};
use crate::ui::{Size, Ui};

/// The method of a `request_bar`. Mirrors `cui_http_method`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HttpMethod {
    #[default]
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

impl HttpMethod {
    fn raw(self) -> i32 {
        match self {
            HttpMethod::Get => sys::cui_http_method_CUI_HTTP_GET,
            HttpMethod::Post => sys::cui_http_method_CUI_HTTP_POST,
            HttpMethod::Put => sys::cui_http_method_CUI_HTTP_PUT,
            HttpMethod::Patch => sys::cui_http_method_CUI_HTTP_PATCH,
            HttpMethod::Delete => sys::cui_http_method_CUI_HTTP_DELETE,
            HttpMethod::Head => sys::cui_http_method_CUI_HTTP_HEAD,
            HttpMethod::Options => sys::cui_http_method_CUI_HTTP_OPTIONS,
        }
    }

    fn from_raw(method: i32) -> Self {
        match method {
            1 => HttpMethod::Post,
            2 => HttpMethod::Put,
            3 => HttpMethod::Patch,
            4 => HttpMethod::Delete,
            5 => HttpMethod::Head,
            6 => HttpMethod::Options,
            _ => HttpMethod::Get,
        }
    }

    /// The method as CUI spells it, e.g. `"GET"`.
    pub fn name(self) -> &'static str {
        // CUI returns a string literal.
        unsafe { CStr::from_ptr(sys::cui_http_method_name(self.raw())) }
            .to_str()
            .unwrap_or("")
    }
}

/// The reason phrase of a status code, e.g. `"Not Found"`; `""` when unknown.
pub fn http_reason(status: i32) -> &'static str {
    // CUI returns a string literal.
    unsafe { CStr::from_ptr(sys::cui_http_reason(status)) }
        .to_str()
        .unwrap_or("")
}

/// Options for `request_bar`. Mirrors `cui_request_bar_opts`.
#[derive(Clone, Debug, Default)]
pub struct RequestBarOpts {
    width: Size,
    loading: bool,
    placeholder: Option<String>,
}

impl RequestBarOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// A request is in flight: the button reads Cancel and Enter does not send.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
}

/// What the `request_bar` reported this frame. Mirrors `cui_request_bar_result`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RequestBarResult {
    /// Send was pressed, or Enter in the URL.
    pub send: bool,
    /// Cancel was pressed while loading.
    pub cancel: bool,
    /// The method or the URL was edited.
    pub changed: bool,
}

impl Ui<'_> {
    /// A method picker, a URL field and a Send button.
    pub fn request_bar(
        &mut self,
        id: &str,
        method: &mut HttpMethod,
        url: &mut TextBuffer,
        opts: RequestBarOpts,
    ) -> RequestBarResult {
        let mut raw: sys::cui_request_bar_opts = unsafe { mem::zeroed() };
        raw.width = opts.width.raw();
        raw.loading = opts.loading;
        raw.placeholder = self.opt_str(opts.placeholder.as_deref());
        let id = self.arena.cstr(id);
        let mut method_raw = method.raw();
        let (url_ptr, url_cap) = url.raw();
        let result = unsafe {
            sys::cui_request_bar_ex(self.raw, id, &mut method_raw, url_ptr, url_cap, &raw)
        };
        *method = HttpMethod::from_raw(method_raw);
        RequestBarResult {
            send: result.send,
            cancel: result.cancel,
            changed: result.changed,
        }
    }

    /// A response line: status, time and size, with the status tinted.
    pub fn response_status(&mut self, status: i32, seconds: f64, bytes: f64) {
        unsafe { sys::cui_response_status(self.raw, status, seconds, bytes) }
    }
}

/// The query pairs of `url`, decoded, written into `pairs`; returns how many
/// were written.
pub fn url_params(url: &str, pairs: &mut [KvPair]) -> usize {
    let url = match std::ffi::CString::new(url) {
        Ok(url) => url,
        // A URL cannot hold a NUL; nothing to parse.
        Err(_) => return 0,
    };
    let written =
        unsafe { sys::cui_url_params(url.as_ptr(), pairs.as_mut_ptr().cast(), pairs.len() as i32) };
    written.max(0) as usize
}

/// Replace the query of `url` with the enabled pairs; false when it did not
/// fit the buffer.
pub fn url_set_params(url: &mut TextBuffer, pairs: &[KvPair]) -> bool {
    let (url_ptr, url_cap) = url.raw();
    unsafe { sys::cui_url_set_params(url_ptr, url_cap, pairs.as_ptr().cast(), pairs.len() as i32) }
}
