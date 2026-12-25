# Concurrent Requests

[concurrent_head.rs](src/bin/concurrent_head.rs) uses one async client and `tokio::join!` to fetch metadata for two objects. Both `HeadObject` operations finish even if one fails. The sample prints each result and exits with an error if either request fails.

## Run

Set up [OSS credentials](../INDEX.md#prerequisites) and choose two existing objects in the same bucket that those credentials can read. The sample does not download or modify either object. Add `--endpoint` to override the region endpoint.

```bash
cd samples/scenario/concurrency
cargo run --bin concurrent_head -- --region cn-hangzhou --bucket my-bucket --key first.txt --other-key second.txt
```
