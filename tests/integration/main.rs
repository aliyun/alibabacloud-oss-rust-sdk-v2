//! Integration tests against a real OSS endpoint, one module per API group.
//!
//! `env_config_or_skip!` skips a test when the `OSS_TEST_*` variables are absent.

mod common;

mod agentic;
mod bucket_access_monitor;
mod bucket_acl;
mod bucket_archive_direct_read;
mod bucket_basic;
mod bucket_cors;
mod bucket_encryption;
mod bucket_https_config;
mod bucket_logging;
mod bucket_objects;
mod bucket_policy;
mod bucket_referer;
mod bucket_request_payment;
mod bucket_resource_group;
mod bucket_tags;
mod bucket_transfer_acceleration;
mod bucket_versioning;
mod client_integration;
mod extensions;
mod fs;
mod invoke_operation;
mod object_acl;
mod object_append;
mod object_basic;
mod object_copy;
mod object_meta;
mod object_multipart;
mod object_process;
mod object_symlink;
mod object_tagging;
mod paginator;
mod presign;
mod public_access_block;
mod region;
mod service_basic;
mod sts_token;
