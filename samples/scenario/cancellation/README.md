# Cancellation and Deadlines

| Case | What it shows |
|------|---------------|
| [cancel_inflight_request.rs](src/bin/cancel_inflight_request.rs) | Start a `GetObject` request, then abort the Tokio task reading its response body. |
| [request_timeout.rs](src/bin/request_timeout.rs) | Put a caller deadline around `ListObjectsV2`, including any retries and backoff. |
| [read_write_timeout.rs](src/bin/read_write_timeout.rs) | Set a stall timeout and an overall per-attempt timeout on a streamed `GetObject`. |

For a streamed download using the default transport, `read_write_timeout`
limits the wait for response headers and for each next body chunk. Progress
can let the download take longer than that stall budget in total, but does not
extend `timeout`, which limits the entire attempt through the last byte.
A stall after headers have been returned can surface when consuming the stream
rather than from `get_object_with_options` itself.

## Run

Set up [OSS credentials](../INDEX.md#prerequisites). Use an existing bucket and
credentials with permission to list it for `request_timeout`, or to read the
selected object for the download examples. All three examples are read-only
and accept an optional `--endpoint`.

```bash
cd samples/scenario/cancellation
cargo run --bin cancel_inflight_request -- --region cn-hangzhou --bucket my-bucket --key large-object.bin --cancel-after-ms 1
cargo run --bin request_timeout -- --region cn-hangzhou --bucket my-bucket --timeout-ms 5000
cargo run --bin read_write_timeout -- --region cn-hangzhou --bucket my-bucket --key large-object.bin --read-write-timeout-ms 1000 --timeout-ms 30000
```

The cancellation timer starts after OSS responds. Use a large object and look
for `Cancelled the download task` to confirm cancellation. A small or fast
download can finish before cancellation. Aborting the task stops client-side
reads; it does not guarantee that OSS stopped work it had already received.
A caller deadline expires independently of the SDK's per-attempt timeout.

For `read_write_timeout`, choose an object larger than 64 KiB; the default
transport may buffer smaller responses before returning. The defaults are
1,000 ms for `--read-write-timeout-ms` and 30,000 ms for `--timeout-ms`.
A fast connection may complete the download without hitting either timeout.
