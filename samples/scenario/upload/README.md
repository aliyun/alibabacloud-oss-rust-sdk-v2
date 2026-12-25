# Upload Objects (Rust SDK V2)

Choose an interface based on where your data comes from and how you want the
upload to recover from a failure.

| Scenario | Rust interface | Behavior and example |
|----------|----------------|----------------------|
| Upload bytes already in memory | `Client::put_object` with `RequestBody::from_bytes` | [Upload a small payload](src/bin/from_memory.rs) with one PUT. |
| Upload a local file with one PUT | `Client::put_object_from_file` | [Pass the file path](src/bin/from_file.rs) without loading the whole file into memory. The SDK can reopen the file for a retry. |
| Upload a stream with one PUT | `Client::put_object` with `RequestBody::from_stream` | See the [one-shot stream body example](../request_body/src/bin/variants.rs). The SDK cannot replay this body for a retry. |
| Append data at a known position | `Client::append_object` | [Start at offset zero](src/bin/append.rs), then use the returned position and CRC64 for the next append. |
| Keep appending to a log-like object | `Client::open_appendable_object` and `AppendOnlyFile` | [Write through `AsyncWrite`](src/bin/append_only_file.rs). The handle opens at the current end of an appendable object; rerunning the sample appends another record. |
| Control each multipart request | `Client::initiate_multipart_upload`, `Client::upload_part`, and `Client::complete_multipart_upload` | [Upload two parts](src/bin/multipart.rs), complete with their part numbers and ETags, and try to abort if a part or completion fails. |
| Let the SDK manage the upload | `Client::create_writable_object` and `WriteOnlyFile` | [Copy a local file into the writer](src/bin/write_only_file.rs). The same read/write loop works with any Tokio `AsyncRead` source. The SDK buffers parts and can upload them concurrently. |
| Resume an interrupted multipart upload | `WriteOnlyFile::checkpoint` and `Client::open_writable_object` | [Pause after one confirmed part, reopen the upload, and replay from the checkpoint](src/bin/resumable.rs). |
| Let someone upload without OSS credentials | `Client::presign` with a `PutObjectRequest` or `UploadPartRequest` | Reuse the [presigned PUT](../presign/src/bin/upload.rs) or [presigned multipart](../presign/src/bin/multipart_upload.rs) example. The recipient sends the data directly to OSS. |

A single PUT supports up to 5 GiB. An appendable object is also limited to 5 GiB in total. For multipart uploads, OSS allows up to 10,000 parts of up to 5 GiB each; all but the last part must be at least 100 KiB. See [Upload and Download Progress](../progress/README.md) for a `PutObject` progress callback.

The Rust SDK does not expose a `PostObject` or POST-policy signing API.
Presigned PUT is an alternative for direct uploads, not a form-policy equivalent.

## Managed upload and checkpoints

- `WriteOnlyFile` defaults to 6 MiB parts and up to three concurrent part uploads.
  If multipart has not started by the time you close it, the writer sends one PUT.
  `flush()` can start a multipart upload even for buffered data smaller than one
  part, but does not publish the object; `shutdown()` finishes the upload.
- A checkpoint records only the contiguous, confirmed full parts. Resume checks
  them with `ListParts`. Replay the same input from `checkpoint.offset`, not from
  the writer's last position, which may include unconfirmed data.
- `resumable` demonstrates the handoff between two handles in one run. To resume
  in another process, save the checkpoint with the destination and source
  identity and reload it before opening the writer. The SDK does not save or load
  a checkpoint file for you. Dropping the writer without closing it leaves the
  multipart session open; abort the upload if you decide not to resume it.

## Run

Set up [OSS credentials](../INDEX.md#prerequisites) with permission to write to
the bucket. `append_only_file` also needs permission to run `HeadObject`;
`resumable` needs `ListParts`. Allow `AbortMultipartUpload` for multipart cleanup.

Use unused keys in a test bucket: the examples may overwrite objects and leave
their results in the bucket. `append_only_file` can also use an existing
appendable object with no other writers.

```bash
cd samples/scenario/upload
cargo run --bin from_memory -- --region cn-hangzhou --bucket my-test-bucket --key samples/upload/memory.txt
cargo run --bin from_file -- --region cn-hangzhou --bucket my-test-bucket --key samples/upload/report.bin --file ./report.bin
cargo run --bin append -- --region cn-hangzhou --bucket my-test-bucket --key samples/upload/append.txt
cargo run --bin append_only_file -- --region cn-hangzhou --bucket my-test-bucket --key samples/upload/log.txt
cargo run --bin multipart -- --region cn-hangzhou --bucket my-test-bucket --key samples/upload/parts.bin
cargo run --bin write_only_file -- --region cn-hangzhou --bucket my-test-bucket --key samples/upload/archive.bin --file ./archive.bin
cargo run --bin resumable -- --region cn-hangzhou --bucket my-test-bucket --key samples/upload/resumed.bin --file ./archive.bin
```

All seven examples accept an optional `--endpoint`. Use a file larger than 6 MiB for `write_only_file` to see multipart uploads, and a file larger than 128 KiB for `resumable` so there is data after the checkpoint. Leave the source unchanged while uploading or resuming. For presigned examples, use the commands in the [presigned URL topic](../presign/README.md).
