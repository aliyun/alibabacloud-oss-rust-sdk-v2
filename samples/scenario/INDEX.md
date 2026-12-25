# Scenario Samples

Scenario samples are organized into one Cargo crate per topic and one binary per case.
Each case is a standalone Rust source file: copy it into your project, add the
third-party dependencies from its topic's `Cargo.toml`, and use your project's
SDK dependency in place of the repository-relative path. No other sample files
are required.

Each topic's README lists its examples, permissions, and run commands.

| Topic | Description |
|-------|-------------|
| [Quickstart](quickstart/README.md) | Set up a client, upload and download an object, and query bucket information. |
| [Presigned URLs](presign/README.md) | Upload, download, and upload multipart parts using presigned URLs. |
| [Credentials](credentials/README.md) | Use built-in and custom credential providers and see how failures are reported. |
| [Endpoint configuration](endpoint/README.md) | Configure endpoint selection and bucket addressing. |
| [Request bodies](request_body/README.md) | Upload a string, a file, a one-shot or replayable stream, and shared bytes. |
| [Streaming pagination](paginator/README.md) | Read one page as a stream, then continue with the same paginator. |
| [Progress](progress/README.md) | Observe upload callbacks and report download progress. |
| [Uploads](upload/README.md) | Choose an interface for simple, append, multipart, resumable, or presigned uploads. |
| [Downloads](download/README.md) | Choose an interface for streaming, buffered downloads, local file downloads, byte ranges, file-like reads, or presigned downloads. |
| [Retry strategies](retry/README.md) | Configure backoff, disable retries, or limit attempts for one operation. |
| [Cancellation and deadlines](cancellation/README.md) | Cancel a streaming download or set an overall request deadline. |
| [Server-side encryption](encryption/README.md) | Request SSE-OSS `AES256`, verify the download, and delete the test version. |
| [HTTP transport](transport/README.md) | Tune reqwest options or wrap the existing transport. |
| [Concurrent requests](concurrency/README.md) | Fetch metadata for two objects concurrently using one client. |

## Prerequisites

Each scenario sends requests to OSS. Use an existing bucket, preferably a test
bucket for samples that write objects. Pass `--region` and `--bucket`, with an
optional `--endpoint` unless the case requires one. Set `OSS_ACCESS_KEY_ID` and
`OSS_ACCESS_KEY_SECRET`, plus `OSS_SESSION_TOKEN` for temporary credentials.
