# Upload and Download Progress

| Case | What it shows |
|------|---------------|
| [upload_with_progress.rs](src/bin/upload_with_progress.rs) | Report bytes through the `PutObject` progress callback, then wait for OSS to confirm the upload. |
| [download_with_progress.rs](src/bin/download_with_progress.rs) | Report bytes after writing each response chunk to a file. |

## Run

Set up [OSS credentials](../INDEX.md#prerequisites). The upload case needs permission to write and delete a test object. It generates an object key and removes the confirmed upload, targeting its version when OSS supplies one. The download case needs permission to read an existing object. It writes to a temporary file and publishes the result without replacing an existing destination.

```bash
cd samples/scenario/progress
cargo run --bin upload_with_progress -- --region cn-hangzhou --bucket my-test-bucket
cargo run --bin download_with_progress -- --region cn-hangzhou --bucket my-bucket --key report.bin --output report.local
```

Both cases accept `--endpoint`. For file output, choose a path that does not already exist, in an existing directory.
