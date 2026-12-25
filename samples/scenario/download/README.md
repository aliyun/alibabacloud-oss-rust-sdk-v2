# Download Objects (Rust SDK V2)

Choose an interface based on how you want to read the object and who will download it.

| Scenario | Rust interface | Behavior and example |
|----------|----------------|----------------------|
| Read the whole object as a stream | `Client::get_object` | Consume the response body as chunks. An interrupted body stream does not resume itself. [Stream to a new file and verify CRC-64](src/bin/to_file_with_crc.rs) or [report download progress](../progress/src/bin/download_with_progress.rs). |
| Read a small object into memory with a download timeout | `Client::get_object_with_options` with `timeout` and `timeout_only` | The SDK reads the full response into memory before returning, with one timeout per attempt. See the [timeout example](src/bin/timeout_only.rs). |
| Download directly to a local file | [`Client::get_object_to_file`](../../../src/client/extensions.rs#L430) | The SDK writes the whole object to the specified path and can recover an interrupted read within the same call. The API can truncate an existing file or leave a partial file on failure; [the example](src/bin/to_file.rs) stages the download to avoid both. |
| Read a specific byte range | `Client::get_object` with [`GetObjectRequest::with_range`](../../../src/models/object_basic.rs#L541) | [The range example](src/bin/range.rs) saves an HTTP `206 Partial Content` response, for example the first 1,024 bytes with `bytes=0-1023`. |
| Read and seek like a file | `Client::open_object` or `Client::open_object_with_options` | `ReadOnlyFile` supports seeking, automatic recovery within the same process, and optional concurrent HTTP Range prefetch. See the [file-like download example](src/bin/read_only_file.rs). |
| Let someone download without OSS credentials | `Client::presign` with a `GetObjectRequest` | Generate a temporary URL the recipient can use without OSS credentials. See the [presigned download example](../presign/src/bin/download.rs). |

## Streaming or reading into memory

- **Streaming:** For large objects, read chunks as they arrive with
  `Client::get_object`. When the response is streamed, `Ok` means the response
  headers arrived; reading the body can still fail.
- **Buffered:** Use the [timeout example](src/bin/timeout_only.rs) for a small
  object whose full contents you need at once. With `timeout_only`, the default
  transport reads the whole body into memory before returning `Ok`. The same
  timeout covers each attempt through the last byte. Retries have their own
  timeout; see [cancellation and deadlines](../cancellation/README.md) to bound
  the operation as a whole.

## ReadOnlyFile behavior

- **Automatic recovery within the same process:** If an interruption can be retried, `ReadOnlyFile` opens a Range request at the current read offset and continues without restarting the download. The sample does not save a checkpoint for a later run.
- **Optional concurrent Range prefetch:** Pass `--prefetch` to fetch upcoming byte ranges concurrently while reading sequentially. Prefetch needs a known object size and is off by default; automatic recovery does not depend on it.

## Run

Set up [OSS credentials](../INDEX.md#prerequisites) with permission to read the existing objects. For `timeout_only`, choose a small object known to fit in memory. For examples with `--output`, choose a new path in an existing directory; these examples do not replace an existing file. Use an object of at least 1,024 bytes for the range command below.

```bash
cd samples/scenario/download
cargo run --bin timeout_only -- --region cn-hangzhou --bucket my-bucket --key config.json --timeout-ms 10000
cargo run --bin to_file -- --region cn-hangzhou --bucket my-bucket --key report.bin --output report.local
cargo run --bin to_file_with_crc -- --region cn-hangzhou --bucket my-bucket --key report.bin --output verified.bin
cargo run --bin range -- --region cn-hangzhou --bucket my-bucket --key report.bin --range bytes=0-1023 --output first-1k.bin
cargo run --bin read_only_file -- --region cn-hangzhou --bucket my-bucket --key report.bin --output resumed.bin --prefetch
```

`to_file_with_crc` and `read_only_file` verify the whole-object CRC-64 from `GetObject` and `HeadObject`, respectively. `read_only_file` also requires an ETag, and accepts `--version-id` to select a specific version. All five examples accept `--endpoint`. `timeout_only` defaults to 10,000 ms per attempt. For the presigned example, follow the [presigned URL instructions](../presign/README.md).
