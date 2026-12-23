//! Common shapes and wire-value conversions shared by the model layer.
//!
//! Every `XxxRequest` carries typed property fields plus a [`RequestCommon`]
//! extension bag, and exposes `set_header`/`set_parameter`/`get_headers`/
//! `get_parameters` as inherent methods, so callers can configure new OSS
//! features without modifying the SDK. Typed fields are encoded onto the wire
//! by the transform layer, not stored as wire strings in the request.

use std::collections::HashMap;

/// The common, operation-agnostic extension bag carried by every request.
///
/// Holds raw user-supplied HTTP headers and URL query parameters, stored
/// verbatim (case-sensitive). Header names are normalized to lowercase later,
/// when the transform merges them into [`OperationInput`](crate::OperationInput);
/// query parameter keys stay case-sensitive end to end. Reach it through the
/// request's `set_header`/`set_parameter`/`get_headers`/`get_parameters` methods.
#[derive(Clone, Debug, Default)]
pub struct RequestCommon {
    /// Custom HTTP headers (raw keys; normalized at transform time).
    pub(crate) headers: HashMap<String, String>,
    /// Custom URL query parameters (case-sensitive, verbatim).
    pub(crate) parameters: HashMap<String, String>,
}

/// Converts a typed field value into its on-the-wire string form.
pub trait ToWire {
    fn to_wire(&self) -> String;
}

/// Parses a typed field value back from its on-the-wire string form.
pub trait FromWire: Sized {
    fn from_wire(value: &str) -> Option<Self>;
}

impl ToWire for String {
    #[inline]
    fn to_wire(&self) -> String {
        self.clone()
    }
}
impl FromWire for String {
    #[inline]
    fn from_wire(value: &str) -> Option<Self> {
        Some(value.to_string())
    }
}

impl ToWire for u64 {
    #[inline]
    fn to_wire(&self) -> String {
        self.to_string()
    }
}
impl FromWire for u64 {
    #[inline]
    fn from_wire(value: &str) -> Option<Self> {
        value.parse().ok()
    }
}

impl ToWire for i32 {
    #[inline]
    fn to_wire(&self) -> String {
        self.to_string()
    }
}
impl FromWire for i32 {
    #[inline]
    fn from_wire(value: &str) -> Option<Self> {
        value.parse().ok()
    }
}

impl ToWire for i64 {
    #[inline]
    fn to_wire(&self) -> String {
        self.to_string()
    }
}
impl FromWire for i64 {
    #[inline]
    fn from_wire(value: &str) -> Option<Self> {
        value.parse().ok()
    }
}

impl ToWire for bool {
    #[inline]
    fn to_wire(&self) -> String {
        self.to_string()
    }
}
impl FromWire for bool {
    #[inline]
    fn from_wire(value: &str) -> Option<Self> {
        value.parse().ok()
    }
}

// Deliberately no `ToWire`/`FromWire` impl for `chrono::DateTime`: the wire form
// of a timestamp depends on where it travels. Condition headers use RFC1123 GMT
// (`Fri, 13 Nov 2015 14:47:53 GMT`) and XML body elements use RFC3339
// (`2015-11-13T14:47:53.000Z`), so request-side fields are carried as `String`
// and response-side fields go through the dedicated converters in
// [`crate::utils`]. A single lossy default would silently emit the wrong format.
