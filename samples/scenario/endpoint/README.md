# Endpoint Configuration Samples

Use [custom_endpoint.rs](src/bin/custom_endpoint.rs) to set an endpoint explicitly, or
[modes.rs](src/bin/modes.rs) to choose an endpoint mode. Both examples verify the configuration
with a read-only `ListObjectsV2` request.

## Choose an endpoint mode

Always set the bucket's region with `with_region`, even when an endpoint is provided explicitly.

| `--mode` | SDK configuration | When to use it |
|----------|-------------------|----------------|
| `public` (default) | Set only the region | Use the regional public endpoint |
| `internal` | `with_use_internal_endpoint(true)` | Connect from an Alibaba Cloud network that can reach the internal endpoint |
| `dual-stack` | `with_use_dual_stack_endpoint(true)` | Use an endpoint that supports both IPv4 and IPv6 |
| `accelerate` | `with_use_accelerate_endpoint(true)` | Use transfer acceleration enabled on the bucket |
| `custom` | `with_endpoint(endpoint)` | Use an explicit endpoint; requires `--endpoint` |
| `cname` | `with_endpoint(endpoint)` and `with_use_cname(true)` | Use a domain bound to the bucket; requires `--endpoint` |
| `path-style` | `with_use_path_style(true)` and optionally `with_endpoint(endpoint)` | Use an endpoint that supports path-style requests; standard OSS endpoints reject them with `SecondLevelDomainForbidden` |

An explicit endpoint takes precedence over regional endpoint selection. A host without a scheme
uses HTTPS by default. To choose HTTP explicitly, include `http://` in `--endpoint`. Prefer HTTPS
for requests sent over untrusted networks.

## Run against an existing bucket

Set up [OSS credentials](../INDEX.md#prerequisites) with permission to list the bucket. Use only
endpoints you trust.

```bash
cd samples/scenario/endpoint
cargo run --bin custom_endpoint -- --region cn-hangzhou --bucket my-bucket --endpoint oss-cn-hangzhou.aliyuncs.com
cargo run --bin modes -- --region cn-hangzhou --bucket my-bucket --mode internal
cargo run --bin modes -- --region cn-hangzhou --bucket my-bucket --mode cname --endpoint oss.example.com
```
