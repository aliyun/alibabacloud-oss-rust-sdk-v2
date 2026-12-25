# Endpoint Configuration Samples

A client sends every request to one endpoint host. This topic is about setting that host, and about
the address the requests of a client then carry.

| Case | What it shows | Run |
|------|---------------|-----|
| [custom_endpoint.rs](src/bin/custom_endpoint.rs) | Compare a bare endpoint host with explicit HTTPS taking precedence over `disable_ssl` | `cargo run --bin custom_endpoint -- --region <region> --bucket <bucket> --endpoint <endpoint>` |
| [modes.rs](src/bin/modes.rs) | Send a request in public, internal, dual-stack, acceleration, custom, CNAME, or path-style mode | `cargo run --bin modes -- --region <region> --bucket <bucket> --mode dual-stack` |

## Setting the endpoint

```rust
let config = Config::default()
    .with_region("cn-hangzhou")
    .with_endpoint("oss-cn-hangzhou.aliyuncs.com")
    .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
let client = Client::from_config(&config);
```

- The endpoint is used as it is set. The host of a request is `{bucket}.{endpoint}`, and the key
  opens the path: `https://examplebucket.oss-cn-hangzhou.aliyuncs.com/docs/readme.txt`.
- An endpoint written without a scheme is sent over **https**. To go over http, write the scheme:
  `with_endpoint("http://oss-cn-hangzhou.aliyuncs.com")`. `with_disable_ssl(true)` adds `http` to a
  host that was given without a scheme; a scheme that is written is kept whatever that flag says.
- The region stays in the config next to the endpoint. The V4 signature puts the region into the
  scope of the signing key, and an operation of a client that has none is refused with
  `InvalidConfiguration: region is not set (required for V4 signature)`.
- Non-default ports are kept; an endpoint's path and query are not carried into a request.
- With no endpoint set, the host is built from the region: `oss-{region}.aliyuncs.com`, or the
  internal, the dual-stack and the acceleration host under `with_use_internal_endpoint`,
  `with_use_dual_stack_endpoint` and `with_use_accelerate_endpoint`. A configured endpoint outranks
  all three flags.
- `with_use_path_style(true)` puts the bucket in the first segment of the path instead. An OSS
  endpoint answers `403 SecondLevelDomainForbidden` for such a request: it wants the bucket in the
  leftmost label of its host name. `with_use_cname(true)` leaves the bucket name out of the address
  altogether, which asks for a domain that is bound to the bucket.

## Run against an existing bucket

Both cases send read-only `ListObjectsV2` requests over HTTPS. Set `OSS_ACCESS_KEY_ID`,
`OSS_ACCESS_KEY_SECRET`, and `OSS_SESSION_TOKEN` if using temporary credentials. Use credentials with
permission to list the bucket and only pass an endpoint you trust.

In `modes`, `custom` and `cname` require `--endpoint`, `path-style` accepts it
optionally, and the other modes derive the endpoint from `--region`.

```bash
cd samples/scenario/endpoint
cargo run --bin custom_endpoint -- --region cn-hangzhou --bucket my-bucket --endpoint oss-cn-hangzhou.aliyuncs.com
cargo run --bin modes -- --region cn-hangzhou --bucket my-bucket --mode internal
cargo run --bin modes -- --region cn-hangzhou --bucket my-bucket --mode cname --endpoint oss.example.com
```

Internal endpoints require access from the appropriate Alibaba Cloud network, acceleration must be
configured on the bucket, and a CNAME must be bound to it. The path-style case also sends the request;
expect standard OSS endpoints to reject it with `SecondLevelDomainForbidden`.
