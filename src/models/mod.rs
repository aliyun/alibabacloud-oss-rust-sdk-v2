//! Data models for OSS operations (requests, results, shared shapes).

mod bucket_acl;
mod bucket_basic;
mod common;
mod object_acl;
mod object_basic;
mod object_multipart;
mod service;

pub use bucket_acl::*;
pub use bucket_basic::*;
pub use common::*;
pub use object_acl::*;
pub use object_basic::*;
pub use object_multipart::*;
pub use service::*;
