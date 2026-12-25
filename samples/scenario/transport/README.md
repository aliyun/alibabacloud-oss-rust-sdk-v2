# HTTP Transport

| Case | What it shows |
|------|---------------|
| [custom_reqwest.rs](src/bin/custom_reqwest.rs) | Start from `ReqwestHttpTransport::to_builder`, tune reqwest TCP keepalive settings, and build the transport with `from_builder`. |
| [logging_transport.rs](src/bin/logging_transport.rs) | Wrap an existing `ReqwestHttpTransport` with `HttpTransport::send`, adding per-attempt logs without changing how the request or response is handled. |

The logging wrapper reports only the HTTP method and status, or a generic transport failure. It does not print URLs, headers, or bodies.

## Run

Set up [OSS credentials](../INDEX.md#prerequisites) with permission to list the existing bucket. Both cases send a read-only `ListObjectsV2` request and accept `--endpoint` to override the region endpoint.

```bash
cd samples/scenario/transport
cargo run --bin custom_reqwest -- --region cn-hangzhou --bucket my-bucket
cargo run --bin logging_transport -- --region cn-hangzhou --bucket my-bucket
```
