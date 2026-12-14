//! Data models for OSS operations (requests, results, shared shapes).

mod bucket_acl;
mod bucket_basic;
mod bucket_cors;
mod bucket_encryption;
mod bucket_logging;
mod bucket_policy;
mod bucket_referer;
mod bucket_request_payment;
mod bucket_tags;
mod bucket_versioning;
mod common;
mod object_acl;
mod object_basic;
mod object_multipart;
mod object_symlink;
mod object_tagging;
mod region;
mod service;

pub use bucket_acl::*;
pub use bucket_basic::*;
pub use bucket_cors::*;
pub use bucket_encryption::*;
pub use bucket_logging::*;
pub use bucket_policy::*;
pub use bucket_referer::*;
pub use bucket_request_payment::*;
pub use bucket_tags::*;
pub use bucket_versioning::*;
pub use common::*;
pub use object_acl::*;
pub use object_basic::*;
pub use object_multipart::*;
pub use object_symlink::*;
pub use object_tagging::*;
pub use region::*;
pub use service::*;
