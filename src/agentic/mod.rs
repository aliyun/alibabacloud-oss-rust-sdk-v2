//! Agentic bucket access.
//!
//! An agentic bucket is addressed by a short name that the client expands into the
//! physical name `{bucket}-{account_id}-{region}-{suffix}` — `ab-apsr` for an
//! agentic bucket, `bs-apsr` for one of its bucket spaces. The expanded name is
//! what a request is signed with; only the alias URL style shortens the host label
//! to `{bucket}-alias-{suffix}`.
//!
//! Both settings come from [`Config`](crate::config::Config). A client created here
//! requires an account id and a region that can build a name; a missing or invalid
//! value fails a bucket operation before it sends anything, and the service-level
//! operations that address no bucket are unaffected.

mod addressing;
mod client;
mod models;
mod paginator;
pub(crate) mod transform;

pub use addressing::BucketSpaceHelper;
pub use client::{AgenticBucketClient, Paginable, new_bucket_space_client};
pub use models::*;
pub use paginator::{ListAgenticBucketsPaginator, ListBucketSpacesPaginator};
