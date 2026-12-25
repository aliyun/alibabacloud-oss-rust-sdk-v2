# Streaming Pagination

[paginator_stream.rs](src/bin/paginator_stream.rs) reads one page with
`Paginator::stream()` and drops the stream before reading the next page with
`next_page()` on the same paginator. The stream borrows the paginator; dropping
it ends consumption without resetting the continuation cursor. Both methods
return whole pages, not individual objects.

## Run

Set up [OSS credentials](../INDEX.md#prerequisites) with permission to list the
bucket. Use a bucket with at least two objects: the example requests one object
per page and stops after at most two pages. Add `--endpoint` to override the
region endpoint.

```bash
cd samples/scenario/paginator
cargo run --bin paginator_stream -- --region cn-hangzhou --bucket my-bucket
```
