# Quickstart

[main.rs](src/main.rs) creates an OSS client, uploads a short string with `PutObject`, streams it back with `GetObject`, and queries `GetBucketInfo`.

## Run

Set up [OSS credentials](../INDEX.md#prerequisites) with permission to upload and read an object, and to read information about the bucket. Use a test bucket: the sample writes to the fixed key `samples/quickstart/hello-oss.txt`, can replace an object at that key, and leaves it in the bucket.

```bash
cd samples/scenario/quickstart
cargo run -- --region cn-hangzhou --bucket my-test-bucket
```

Add `--endpoint` to override the region endpoint.
