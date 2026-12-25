# Request Bodies

[variants.rs](src/bin/variants.rs) compares `RequestBody::from_string`, `from_file`, `from_stream`, and `from_bytes` in real `PutObject` requests. The file body can be reopened, the stream is one-shot, and static `Bytes` can be shared without copying the underlying data. The sample reads each uploaded object back and checks its bytes.

[replayable_stream.rs](src/bin/replayable_stream.rs) implements `ByteContent` for
records generated on demand. `span_source()` returns a fresh stream from the
beginning of the same data for each HTTP attempt. This lets the SDK resend the
body if it retries, without retaining the entire body in memory. Unlike this
example, `RequestBody::from_stream` takes an existing one-shot stream and
prevents the SDK from retrying that request.

## Run

Set up [OSS credentials](../INDEX.md#prerequisites) with permission to write to
an existing test bucket. `variants` also needs permission to read and delete its
test objects. It creates a temporary file, generates keys under
`samples/request-body/`, and cleans up confirmed uploads. `replayable_stream`
writes to the supplied key; pick an unused key and remove it when finished. A
successful first attempt does not trigger a replay.

```bash
cd samples/scenario/request_body
cargo run --bin variants -- --region cn-hangzhou --bucket my-test-bucket
cargo run --bin replayable_stream -- --region cn-hangzhou --bucket my-test-bucket --key samples/request-body/records.txt
```

Add `--endpoint` to override the region endpoint.
