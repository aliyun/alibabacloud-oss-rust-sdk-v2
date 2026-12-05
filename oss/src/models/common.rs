use std::collections::HashMap;

use serde::Serialize;

use crate::Headers;

#[derive(Debug, Default, Serialize)]
/// Allow for headers and parameters override, case-insensitive
pub struct RequestCommon {
    pub headers: Headers,
    pub parameters: HashMap<String, String>,
    pub payload: Option<Vec<u8>>,
}

#[derive(Debug, Default)]
pub struct ResultCommon {
    pub status: http::StatusCode,
    pub headers: Headers,
}
