# Server-Side Encryption

[server_side_encryption.rs](src/bin/server_side_encryption.rs) uploads a new test object with SSE-OSS `AES256`. It reads back the exact uploaded version, verifies the encryption header and plaintext, and deletes that version even if verification fails. OSS manages the encryption keys; the sample does not implement client-side encryption.

## Run

Use an existing test bucket with **versioning already enabled**. Set up [OSS credentials](../INDEX.md#prerequisites) with permission to read the bucket's versioning status, upload an object, and read and delete the uploaded version. The sample deletes only the version ID it receives, never the key alone. If an upload response is lost, an unconfirmed version may remain; check the reported key in the test bucket.

```bash
cd samples/scenario/encryption
cargo run --bin server_side_encryption -- --region cn-hangzhou --bucket my-versioned-test-bucket
```

Add `--endpoint` to override the region endpoint.
