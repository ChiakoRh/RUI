//! Query builder: nested conditions joined by "all" or "any", the sentence it
//! writes, and the record test.

use std::ffi::{c_char, CStr, CString};
use std::mem;

use ryuko_sys as sys;

use crate::ui::{Size, Ui};

/// The kind of value a field holds. Mirrors `cui_query_type`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueryType {
    #[default]
    Text,
    Number,
    Choice,
    Bool,
}

impl QueryType {
    pub(crate) fn raw(self) -> sys::cui_query_type {
        match self {
            QueryType::Text => sys::cui_query_type_CUI_QUERY_TEXT,
            QueryType::Number => sys::cui_query_type_CUI_QUERY_NUMBER,
            QueryType::Choice => sys::cui_query_type_CUI_QUERY_CHOICE,
            QueryType::Bool => sys::cui_query_type_CUI_QUERY_BOOL,
        }
    }

    /// The operator at `op`, or `None` past the last one for this type. Text
    /// is "is", "is not", "contains" and so on; numbers use "=", "!=" and the
    /// comparisons; choice is "is" and "is not"; bool is "is true" and
    /// "is false". The strings are CUI's literals and live forever.
    pub fn op_name(self, op: i32) -> Option<&'static str> {
        let name = unsafe { sys::cui_query_op_name(self.raw(), op) };
        if name.is_null() {
            return None;
        }
        // CUI returns string literals, so the bytes last as long as the program.
        Some(unsafe { CStr::from_ptr(name) }.to_str().unwrap_or(""))
    }

    /// Every operator this type offers, in order.
    pub fn ops(self) -> Vec<&'static str> {
        let mut ops = Vec::new();
        let mut op = 0;
        while let Some(name) = self.op_name(op) {
            ops.push(name);
            op += 1;
        }
        ops
    }
}

/// One field a rule can test. Mirrors `cui_query_field`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueryField {
    pub name: String,
    pub ty: QueryType,
    /// The values to pick from, for `QueryType::Choice`.
    pub choices: Vec<String>,
}

impl QueryField {
    pub fn new(name: impl Into<String>, ty: QueryType) -> Self {
        Self {
            name: name.into(),
            ty,
            choices: Vec::new(),
        }
    }

    pub fn choice(name: impl Into<String>, choices: &[&str]) -> Self {
        Self {
            name: name.into(),
            ty: QueryType::Choice,
            choices: choices.iter().map(|c| (*c).to_string()).collect(),
        }
    }
}

/// One node of the tree. Mirrors `cui_query_node`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueryNode {
    /// 0 for the outer group.
    pub depth: i32,
    /// A group of the nodes after it that are one level deeper.
    pub group: bool,
    /// A group joins with "any" instead of "all".
    pub any: bool,
    /// Index into the fields.
    pub field: i32,
    /// Operator, as numbered by `cui_query_op_name`.
    pub op: i32,
    /// Up to 63 bytes; CUI truncates longer values.
    pub value: String,
}

/// Options for `query_builder`. Mirrors `cui_query_opts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct QueryBuilderOpts {
    width: Size,
    max_depth: i32,
    read_only: bool,
}

impl QueryBuilderOpts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// How deep groups may nest; 0 uses CUI's default of 3.
    pub fn max_depth(mut self, max_depth: i32) -> Self {
        self.max_depth = max_depth;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
}

fn node_to_raw(node: &QueryNode) -> sys::cui_query_node {
    let mut raw: sys::cui_query_node = unsafe { mem::zeroed() };
    raw.depth = node.depth;
    raw.group = node.group;
    raw.any = node.any;
    raw.field = node.field;
    raw.op = node.op;
    let bytes = node.value.as_bytes();
    let len = bytes.len().min(raw.value.len() - 1);
    for (slot, byte) in raw.value.iter_mut().zip(&bytes[..len]) {
        *slot = *byte as c_char;
    }
    raw
}

fn node_from_raw(raw: &sys::cui_query_node) -> QueryNode {
    // CUI keeps `value` NUL-terminated.
    let value = unsafe { CStr::from_ptr(raw.value.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    QueryNode {
        depth: raw.depth,
        group: raw.group,
        any: raw.any,
        field: raw.field,
        op: raw.op,
        value,
    }
}

impl Ui<'_> {
    /// Nested conditions. `nodes` is in and out, and its capacity is the limit
    /// on how many nodes CUI may create, so reserve room for the rules you
    /// expect. Returns whether anything changed.
    pub fn query_builder(
        &mut self,
        id: &str,
        fields: &[QueryField],
        nodes: &mut Vec<QueryNode>,
        opts: QueryBuilderOpts,
    ) -> bool {
        if nodes.capacity() < 1 {
            nodes.reserve(1);
        }
        let capacity = nodes.capacity() as i32;

        let mut raw_fields = Vec::with_capacity(fields.len());
        for field in fields {
            let mut raw: sys::cui_query_field = unsafe { mem::zeroed() };
            raw.name = self.arena.cstr(&field.name);
            raw.type_ = field.ty.raw();
            if !field.choices.is_empty() {
                let pointers = field
                    .choices
                    .iter()
                    .map(|choice| self.arena.cstr(choice))
                    .collect();
                let array = self.arena.array(pointers);
                raw.choices = array.as_ptr();
                raw.choice_count = array.len() as i32;
            }
            raw_fields.push(raw);
        }

        let mut raw_nodes: Vec<sys::cui_query_node> = nodes.iter().map(node_to_raw).collect();
        // CUI writes up to `capacity` nodes through this pointer, so the buffer
        // must be that long, not just reserved.
        raw_nodes.resize(capacity as usize, unsafe { mem::zeroed() });
        let mut options: sys::cui_query_opts = unsafe { mem::zeroed() };
        options.width = opts.width.raw();
        options.max_depth = opts.max_depth;
        options.read_only = opts.read_only;

        let mut count = raw_nodes.len() as i32;
        let id = self.arena.cstr(id);
        let changed = unsafe {
            sys::cui_query_builder_ex(
                self.raw,
                id,
                raw_fields.as_ptr(),
                raw_fields.len() as i32,
                raw_nodes.as_mut_ptr(),
                &mut count,
                capacity,
                &options,
            )
        };

        let count = count.max(0) as usize;
        nodes.clear();
        nodes.extend(raw_nodes[..count].iter().map(node_from_raw));
        changed
    }
}

/// The tree as a sentence, e.g. `Status is open all Owner contains al`.
pub fn query_text(fields: &[QueryField], nodes: &[QueryNode]) -> String {
    let mut raw_fields = Vec::with_capacity(fields.len());
    let mut strings: Vec<CString> = Vec::new();
    let mut arrays: Vec<Box<[*const c_char]>> = Vec::new();
    for field in fields {
        let mut raw: sys::cui_query_field = unsafe { mem::zeroed() };
        raw.name = intern(&mut strings, &field.name);
        raw.type_ = field.ty.raw();
        if !field.choices.is_empty() {
            let pointers: Vec<*const c_char> = field
                .choices
                .iter()
                .map(|choice| intern(&mut strings, choice))
                .collect();
            let boxed = pointers.into_boxed_slice();
            raw.choices = boxed.as_ptr();
            raw.choice_count = boxed.len() as i32;
            arrays.push(boxed);
        }
        raw_fields.push(raw);
    }
    let raw_nodes: Vec<sys::cui_query_node> = nodes.iter().map(node_to_raw).collect();

    let mut buffer = vec![0u8; 256];
    loop {
        let needed = unsafe {
            sys::cui_query_text(
                raw_fields.as_ptr(),
                raw_fields.len() as i32,
                raw_nodes.as_ptr(),
                raw_nodes.len() as i32,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
            )
        };
        if needed < buffer.len() {
            return unsafe { CStr::from_ptr(buffer.as_ptr().cast()) }
                .to_string_lossy()
                .into_owned();
        }
        buffer.resize(needed + 1, 0);
    }
}

/// Whether one record passes the tree. `values[i]` is the record's value for
/// field `i`, as text: `"1"`, `"true"`, `"open"`.
pub fn query_match(fields: &[QueryField], nodes: &[QueryNode], values: &[&str]) -> bool {
    let mut raw_fields = Vec::with_capacity(fields.len());
    let mut strings: Vec<CString> = Vec::new();
    let mut arrays: Vec<Box<[*const c_char]>> = Vec::new();
    for field in fields {
        let mut raw: sys::cui_query_field = unsafe { mem::zeroed() };
        raw.name = intern(&mut strings, &field.name);
        raw.type_ = field.ty.raw();
        if !field.choices.is_empty() {
            let pointers: Vec<*const c_char> = field
                .choices
                .iter()
                .map(|choice| intern(&mut strings, choice))
                .collect();
            let boxed = pointers.into_boxed_slice();
            raw.choices = boxed.as_ptr();
            raw.choice_count = boxed.len() as i32;
            arrays.push(boxed);
        }
        raw_fields.push(raw);
    }
    let raw_nodes: Vec<sys::cui_query_node> = nodes.iter().map(node_to_raw).collect();
    let record: Vec<*const c_char> = values
        .iter()
        .map(|value| intern(&mut strings, value))
        .collect();
    unsafe {
        sys::cui_query_match(
            raw_fields.as_ptr(),
            raw_fields.len() as i32,
            raw_nodes.as_ptr(),
            raw_nodes.len() as i32,
            record.as_ptr(),
        )
    }
}

fn intern(strings: &mut Vec<CString>, text: &str) -> *const c_char {
    let owned = CString::new(text.replace('\0', "")).unwrap_or_default();
    let ptr = owned.as_ptr();
    strings.push(owned);
    ptr
}
