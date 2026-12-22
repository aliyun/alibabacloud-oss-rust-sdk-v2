# Tests

Tests are organized as offline unit tests under `unit/` and integration tests
against a real OSS endpoint under `integration/`. Pure unit tests for internal
components also live inline in `src` (`#[cfg(test)]` modules), following
Rust convention.

## Directory Structure

| Directory | Description |
|-----------|-------------|
| [unit/](unit/main.rs) | Offline unit tests: API models, credential providers, errors, extension methods, logging, paginators, retry, signer |
| [integration/](integration/main.rs) | Integration tests against a real OSS endpoint, one module per API group |
| [proxy_env.rs](proxy_env.rs) | Tests that write the proxy variables of the environment |
| [data/](data) | Fixture files the integration tests upload, such as `example.jpg` for the image processing tests |

Each directory is a test target through its `main.rs`, which cargo discovers
automatically, so `Cargo.toml` declares no test targets. Adding a test file
means adding one `mod <file>;` line to the group's `main.rs`. Request/response
serde tests for the transform layer live inline in `src/transform/serde_*.rs`
(`#[cfg(test)]` modules), one set per operation.

A transport reads the environment while it is built. A test that writes a
proxy variable would carry the requests of whatever else runs at the time.
The targets run one after another, each in its own process. Those tests stand
alone in `proxy_env.rs`.

## Unit Tests

```bash
cargo test --lib                     # inline unit tests in src
cargo test --test unit               # all of tests/unit
cargo test --test unit signer::      # one module of tests/unit
cargo test --test proxy_env          # the environment proxy reads
cargo test --workspace               # everything (integration tests skip without env)
```

## Integration Tests

Configuration comes from environment variables:

```bash
export OSS_TEST_ENDPOINT=<endpoint>          # e.g. oss-cn-hangzhou.aliyuncs.com
export OSS_TEST_REGION=<region>              # e.g. cn-hangzhou
export OSS_TEST_ACCESS_KEY_ID=<ak>
export OSS_TEST_ACCESS_KEY_SECRET=<sk>
export OSS_TEST_BUCKET_PREFIX=<prefix>       # unique bucket name prefix
export OSS_TEST_RAM_ROLE_ARN=<role-arn>      # optional, for the tests that assume a role
export OSS_TEST_ACCOUNT_ID=<account-id>      # required by the agentic tests
```

When these variables are absent, each test prints a skip notice and returns.

Conventions:

- Every test creates its own bucket from `OSS_TEST_BUCKET_PREFIX`, runs against
  it, and deletes it afterwards. `delete_bucket` purges versions, delete markers
  and multipart uploads first, since a versioned bucket refuses a plain delete.
- libtest has no suite-level teardown, so the first `create_bucket` of a run also
  sweeps the leftover `<prefix>-rust-` buckets from earlier interrupted runs.
- Fixtures that a test uploads live in `tests/data` and are read through the shared
  `data` helper, which resolves the name against the crate root rather than the
  working directory.
- Tests assert actual response content (status, headers, body, error
  code/message), not just non-empty results.
- The RAM role tests call STS `AssumeRole` with the configured keys and work with the
  temporary credentials that come back. They skip when `OSS_TEST_RAM_ROLE_ARN` is unset,
  or when the call is refused.
- The agentic tests need `OSS_TEST_ACCOUNT_ID` on top of the variables above, and skip
  when it is unset. The client builds every physical name from the short name, the account
  id and the region. The suite reads and writes its configuration groups on one bucket under
  a fixed name that outlives the run, and creates a bucket of its own only for the cases that
  create, disable or release one.
- The reaper empties the bucket spaces of a disabled agentic bucket, then asks for its
  release once. A delete that follows a disable comes back `AgenticBucketNotReady`, and the
  service confirms the bucket after the run has ended; the reaper of a later run takes it. It
  runs once before the first create of a process and again in teardown. The account caps
  agentic buckets at ten.
- A `SecondLevelDomainForbidden` refusal from path-style addressing over an agentic host is
  reported as a skip.
- Scenarios cover: normal case, invalid input, resource not exist, invalid
  credentials.
- Some test accounts forbid public bucket/object ACLs; ACL tests accept either
  success or `403 AccessDenied`.
- Sealing an appendable object is likewise refused on some accounts with
  `400 OperationNotSupported`; the seal test then asserts only the refusal, and
  the signing of the `seal` parameter still gets covered because the service
  checks the signature first.
- Restore tests write their object with the `ColdArchive` storage class, because
  a Standard object refuses `RestoreObject`. The task is asynchronous, so the
  tests assert the acceptance (`202`) and the in-progress refusal (`409`) rather
  than waiting for the restore to finish.
- Versioning state is not readable the instant `PutBucketVersioning` succeeds, so
  those tests poll `GetBucketVersioning` until the expected state appears before
  depending on it.
- A CORS configuration is likewise not published the instant `PutBucketCors`
  succeeds, and not gone the instant `DeleteBucketCors` succeeds, so those
  tests poll `GetBucketCors` until the expected rules appear or disappear.
- `OptionObject` is the family's only OPTIONS request. It names an object and carries no subresource,
  so the answer is the response header set rather than a body, and the tests assert what Go's own CORS
  case asserts: `200` for an origin and method an allowed rule covers, and `404 NoSuchBucket` with EC
  `0015-00000101` when the bucket is missing. The rest of the answer — which values an accepted
  preflight writes into the `Access-Control-Allow-*` headers, and whether a denied one leaves them out
  — is left to a real-machine run, so the tests only check that each typed getter reads the header of
  its name and never disagrees with `headers()`.
- Logging state propagates the same way, so those tests poll `GetBucketLogging`
  until the `LoggingEnabled` element carries the written target, and until it is
  gone again after the delete. A bucket that never enabled logging keeps the element
  and leaves it empty, so the target is what tells the states apart. The custom log
  fields propagate the same way too, but an unconfigured bucket refuses the read
  with `404 NoSuchUserDefinedLogFieldsConfig`, so those tests poll until the read
  answers with the written sets and until it refuses again after the delete.
- Encryption state propagates the same way, so those tests poll `GetBucketEncryption`
  until the rule carries the written algorithm. A bucket without a rule refuses the
  read with `404 NoSuchServerSideEncryptionRule`, which is also what a delete leaves
  behind, so the tests poll until the read answers again and until it refuses. A rule
  without an `SSEAlgorithm` element is serialized faithfully and refused by the
  service with `400 MalformedXML`.
- `GetBucketStat` counters lag several minutes behind writes, so that test asserts
  only the zeros of a freshly created bucket; the whole body is covered by the
  transform unit tests instead.
- A bucket policy propagates the same way, so those tests poll `GetBucketPolicy` until
  the document they wrote comes back and until the read refuses again after the delete. A
  bucket that carries no policy fails the read with `404 NoSuchBucketPolicy`, while
  `GetBucketPolicyStatus` always answers: the verdict is derived from the policy, so
  a bucket without one reports `IsPublic` as `false`. A document the service cannot parse
  is refused with `400 InvalidPolicyDocument`, and a statement that grants anonymous
  access is refused with `403 AccessDenied` on accounts that block public access, so the
  `IsPublic = true` path stays uncovered until the public access block APIs land.
- The request payment setting always has a value to report: a bucket that never
  configured it answers `GetBucketRequestPayment` with the default `BucketOwner` rather
  than failing the read. The service validates the payer, so an unknown value, a lowercase
  one, and a body without the `Payer` element all come back as `400 MalformedXML`, and the
  refused writes leave the setting untouched. The bucket owner is exempt from
  `x-oss-request-payer`, so the object test asserts that both a request that names the
  payer and one that does not succeed for the owning account.
- Bucket tags always answer the read: a bucket without tags returns an empty `<Tagging>`
  body rather than the 404 that logging, encryption or a policy report. The set a PUT
  writes is the whole set, and the service is the one that judges it — a body without
  tags is `400 MalformedXML`, a key the body repeats is `400 RepeatedTags`, an
  `Aliyun`-prefixed or empty key is `400 InvalidArgument`, and a set past 20 tags is
  `400 TooManyTags` — so leaving a bucket untagged goes through DELETE rather than
  through an empty PUT. A DELETE whose `tagging` subresource carries a list of keys
  removes only those tags, which the test reaches through `set_parameter` because the
  request has no typed field for it.
- A bucket belongs to a resource group whether or not anyone moved it, so `GetBucketResourceGroup`
  answers `200` with the ID of the default group of the account rather than failing the way an
  unset logging or encryption configuration does, and the ID agrees with the one `GetBucketInfo`
  reports. There is no DELETE for the setting: an empty `ResourceGroupId` writes the default group
  back, while a body that leaves the element out is refused with `400 MalformedXML`. The service
  prechecks the ID, so a value the account cannot use comes back as `400 ResourceGroupIdPreCheckError`
  — including the `rg-default-id` stand-in some siblings document — which is why the tests write the
  ID they read. A write to a bucket that is gone is refused over the body before the bucket is looked
  up, so it reports `MalformedXML` where the read reports `NoSuchBucket`.
- `PutBucket` carries the same setting through the `x-oss-resource-group-id` header instead of a
  body, so its refusals differ from those of the settings write: an unusable ID still fails the
  precheck with `400 ResourceGroupIdPreCheckError`, but it happens before the bucket exists and
  leaves nothing behind, and an empty header value is a `400 InvalidArgument` rather than the move
  back to the default group. A creation that names no ID lands in that default group too, which is
  why the header and the settings read report the same value.
- The transfer acceleration flag propagates the same way, so those tests poll `GetBucketTransferAcceleration`
  until it carries the written value and `GetBucketInfo` until its `TransferAcceleration` element words the
  same state. Unlike the payment setting, an unconfigured bucket has no default to report: the read refuses
  with `404 NoSuchTransferAccelerationConfiguration`, while the info read words the absence as `Disabled`.
  Once written, the container stays — a write of `false` leaves the read answering `false` rather than
  refusing again — which is how the setting goes back, since there is no DELETE. A body without the
  `Enabled` element is refused with `400 MalformedXML`, and a write to a bucket that is gone reports
  `NoSuchBucket` rather than the `MalformedXML` the resource group write reports.
- Access tracking is the bucket setting that is never unconfigured: `GetBucketAccessMonitor`
  answers a fresh bucket with `Disabled`, the way the payment setting answers `BucketOwner`, and
  the `AccessMonitor` element of `GetBucketInfo` words the same state once the write has
  propagated — which the tests poll for, because a read taken right after a PUT still answers with
  the previous status. The service compares the status case-sensitively, so a lowercase `enabled`
  is refused with `400 MalformedXML` (`0036-00000004`) just as a body that leaves the element out
  is (`0036-00000002`), and a refused write leaves the setting where it was. There is no DELETE:
  writing `Disabled` is how tracking goes back. Unlike the other bucket subresources,
  `accessmonitor` stays out of the V1 signed subresource list, which the V1 test covers by having
  both operations succeed through such a client.

- The HTTPS configuration propagates the same way, so those tests poll `GetBucketHttpsConfig`
  until the TLS container carries the written versions — which they compare as a set, because
  the service publishes the list it accepted in an order of its own and collapses a repeat. A
  bucket that never wrote the configuration refuses the read with
  `404 NoSuchHttpsConfig`, and once written the answer carries both containers: the cipher
  suites a bucket never named read back as a disabled container rather than as a missing one.
  There is no DELETE: writing `Enable` as `false` is how the restriction goes back, and the
  containers stay. Every body the service cannot use is refused and leaves the setting
  untouched — TLS on without a version is `400 MalformedXML`, a `TLS` container without
  `Enable` is `0045-00000103`, cipher suites without TLS management on are `0045-00000125`, an
  enabled container that names no suite is `0045-00000122`, and an unsupported suite name is
  `0045-00000123` — while a version the service does not serve is written as it is given.

- Archive direct read answers the read whether or not anybody configured it: `GetBucketArchiveDirectRead`
  reports `false` for a fresh bucket, the way the payment setting reports `BucketOwner`, and there is
  no DELETE — writing `false` is how the setting goes back. The flag propagates, so those tests poll
  `GetBucketArchiveDirectRead` until it carries the written value. The service requires the element in
  the body, so a container that leaves it out is refused with `400 MalformedXML` (`0017-00000605`) and
  the refused write leaves the setting where it was, while a request without the container fails in the
  transform layer. No sibling SDK models the setting in `GetBucketInfo`, so there is no second read
  to cross-check it against, the way access tracking or transfer acceleration have. Unlike
  `accessmonitor`, `bucketArchiveDirectRead` is a V1 signed subresource, so the signer whitelists it
  and the V1 test covers both operations through such a client.

- Public access block is the bucket setting with an account-level twin: one
  `PublicAccessBlockConfiguration` container carrying a single `BlockPublicAccess` flag, written,
  read and deleted under the `publicAccessBlock` subresource at both levels. The bucket operations
  name the bucket in the host; the account operations name nothing, which is what the signer test
  pins as the `/?publicAccessBlock` canonicalized resource. A container that leaves the flag out is
  refused with `400 MalformedXML` at both levels, while a request without the container fails in the
  transform layer. The delete is the reset rather than the other way round: it takes the container
  away, and the read afterwards reports `false` — so the difference between writing `false` and
  deleting is the container, not the value. `GetBucketInfo` carries the bucket flag too, so the
  module compares the two reads the way access tracking and transfer acceleration do. Like the TS
  SDK's static list, `publicAccessBlock` is a V1 signed subresource, so the signer whitelists it and
  the V1 test covers both levels through such a client. The account setting is shared state the other
  modules could trip over, so every test that touches it reads the original value first and puts it
  back at the end, serialized.

| Module | Covers |
|--------|--------|
| `agentic` | CreateAgenticBucket (with a configuration, read back through the expanded name), GetAgenticBucket (required bucket, missing bucket, invalid credentials), ListAgenticBuckets (service level, paginator, the created bucket under eventual consistency), PutAgenticBucketStatus (the status document is required), the attribute groups of the parent (ACL, encryption, versioning, public access block, policy, storage quota: write, read-back, reset, missing bucket), ListBucketSpaces (page and required bucket), the bucket space (created under its parent, bucket and object interfaces through the space client, the same space through a plain client with the helper name, the read after its delete), the two-phase release (disable, then the delete the service reports as not ready), path-style addressing on both clients |
| `client_integration` | Client lifecycle: normal flow, invalid input, missing resources, invalid credentials |
| `extensions` | IsObjectExist (uploaded, deleted, never written, missing bucket, invalid credentials), IsBucketExist (created, never created, deleted, invalid credentials), both with per-operation options |
| `bucket_basic` | PutBucket, GetBucketInfo, DeleteBucket |
| `bucket_access_monitor` | PutBucketAccessMonitor (enabled, disabled, a body without the status, a lowercase status, V1 signature), GetBucketAccessMonitor (the default of a fresh bucket, the state GetBucketInfo words the same way, missing bucket) |
| `bucket_acl` | PutBucketAcl, GetBucketAcl |
| `bucket_archive_direct_read` | PutBucketArchiveDirectRead (enabled, disabled, a body without the flag, V1 signature), GetBucketArchiveDirectRead (the default of a fresh bucket, missing bucket) |
| `bucket_cors` | PutBucketCors (full rules, overwrite semantics, V1 signature), GetBucketCors (rules, response vary, missing bucket), DeleteBucketCors (NoSuchCORSConfiguration, missing bucket), OptionObject (preflight, missing bucket) |
| `bucket_encryption` | PutBucketEncryption (AES256, KMS with the data encryption, whole-rule overwrite, malformed rule, V1 signature), GetBucketEncryption (unset bucket, missing bucket), DeleteBucketEncryption (204, missing bucket) |
| `bucket_https_config` | PutBucketHttpsConfig (TLS versions, custom cipher suites, an unsupported suite, a flag without a version, a container without the flag, cipher suites without TLS or without a suite, V1 signature), GetBucketHttpsConfig (unconfigured bucket, both containers of the answer, the disabled state, missing bucket) |
| `bucket_logging` | PutBucketLogging (enabled target/prefix, added role, overwrite semantics, V1 signature), GetBucketLogging (disabled bucket, missing bucket), DeleteBucketLogging (204, missing bucket), PutUserDefinedLogFieldsConfig (header and parameter sets, overwrite semantics), GetUserDefinedLogFieldsConfig (unconfigured bucket, missing bucket), DeleteUserDefinedLogFieldsConfig (204, missing bucket) |
| `bucket_policy` | PutBucketPolicy (deny statement, overwrite semantics, non-JSON and empty-statement documents, public statement, V1 signature), GetBucketPolicy (verbatim document, missing policy, missing bucket), DeleteBucketPolicy (204, twice), GetBucketPolicyStatus (not public without a policy, its own subresource) |
| `bucket_objects` | ListObjects (prefix, delimiter, marker pagination) and ListObjectsV2: prefix, delimiter, pagination |
| `bucket_referer` | PutBucketReferer (whitelist + blacklist, overwrite semantics, V1 signature), GetBucketReferer (allow flags, missing bucket) |
| `bucket_request_payment` | PutBucketRequestPayment (BucketOwner/Requester, overwrite semantics, unknown and missing payer, V1 signature), GetBucketRequestPayment (default of a fresh bucket, the payer header of an object request, missing bucket) |
| `bucket_resource_group` | PutBucketResourceGroup (the id the read reported, an empty id, an unusable id, a body without the id, V1 signature), GetBucketResourceGroup (the default group of a fresh bucket, the id GetBucketInfo agrees with, missing bucket), PutBucket (the id through the header, no header, an unusable id, an empty id) |
| `bucket_tags` | PutBucketTags (tag set, replace semantics, empty and repeated and reserved keys, count limit, V1 signature), GetBucketTags (untagged bucket, escaped characters, missing bucket), DeleteBucketTags (204, twice, selected keys, missing bucket) |
| `bucket_transfer_acceleration` | PutBucketTransferAcceleration (enabled, disabled, a body without the flag, V1 signature), GetBucketTransferAcceleration (unconfigured bucket, the state GetBucketInfo words the same way, missing bucket) |
| `bucket_versioning` | PutBucketVersioning (Enabled/Suspended, invalid status), GetBucketVersioning (unconfigured bucket), ListObjectVersions (versions + delete markers, delimiter, pagination, missing bucket) |
| `object_basic` | PutObject (text/bytes/empty/stream/headers), GetObject (full/range/streaming), HeadObject, DeleteObject, DeleteMultipleObjects, RestoreObject (accepted, already in progress), CleanRestoredObject (task running) |
| `object_acl` | PutObjectAcl, GetObjectAcl |
| `object_meta` | GetObjectMeta, HeadObject metadata |
| `object_append` | AppendObject (chained position/CRC64, stale position, detected Content-Type, V1 signature), SealAppendObject (sealed time, stale position) |
| `object_copy` | CopyObject: basic, metadata REPLACE, forbid-overwrite, missing source, required source key, encoded source names |
| `object_multipart` | Initiate/UploadPart/UploadPartCopy (plain and encoded source)/ListParts/Complete/Abort/ListMultipartUploads |
| `object_process` | ProcessObject (resize + sys/saveas JSON, unknown instruction, missing key, invalid credentials), AsyncProcessObject (task body or refusal, invalid credentials) |
| `object_symlink` | PutSymlink (metadata, forbid-overwrite, missing target), GetSymlink (verbatim encoded target, missing key) |
| `object_tagging` | PutObjectTagging (replace set, empty value), GetObjectTagging (empty set, missing key), DeleteObjectTagging (untagged object) |
| `paginator` | ListObjects (marker), ListObjectsV2 (continuation token, stream form), ListObjectVersions (key + version id markers), ListParts (part number), ListMultipartUploads (key + upload id markers), ListBuckets (marker) |
| `public_access_block` | PutPublicAccessBlock (enabled, disabled, a container without the flag, V1 signature), GetPublicAccessBlock (the account flag, invalid credentials), DeletePublicAccessBlock (204), PutBucketPublicAccessBlock (enabled, disabled, a container without the flag, required bucket, required configuration, V1 signature, missing bucket), GetBucketPublicAccessBlock (the flag GetBucketInfo words the same way, missing bucket, invalid credentials), DeleteBucketPublicAccessBlock (204, the read afterwards, missing bucket) |
| `region` | GetBucketLocation (region, missing bucket), GetBucketStat (fresh bucket zeros, missing bucket), DescribeRegions (all regions, region filter) |
| `service_basic` | ListBuckets |
| `presign` | Presign (V1 and V4): GetObject with an escaped key and a response override, HeadObject, PutObject with the signed content type and metadata, the whole multipart upload (initiate, upload part, complete, abort), a URL sent without one of its signed headers, an anonymously signed URL, a past expiration, the expiration bounds |
| `sts_token` | AssumeRole of the configured RAM role, header signing (V1 and V4): put/get/head/list with the token header, the temporary keys refused without it; presign (V1 and V4): the token in the query, the same URL refused without it |
| `invoke_operation` | Raw OperationInput/OperationOutput path |

```bash
cargo test --test integration                 # all integration modules
cargo test --test integration object_basic::  # one module
cargo test --workspace                        # full suite with env configured
```
