# Retry Strategies

[custom_retry_strategy.rs](src/bin/custom_retry_strategy.rs) applies a retry strategy to a real read-only `ListObjectsV2` operation.

| `--strategy` | Behavior |
|--------------|----------|
| `fixed` | Use a fixed delay between retries. This is the default mode. |
| `equal-jitter` | Use equal jitter to vary the delay between retries. |
| `no-retry` | Make one attempt without retrying. |
| `op-attempts` | Set `OperationOptions` to allow at most two attempts, including the first, for this operation only. The client's defaults stay unchanged. |

## Run

Set up [OSS credentials](../INDEX.md#prerequisites) with permission to list the existing bucket. The sample does not inject errors: only retryable failures trigger another attempt, and a first-attempt success does not wait for backoff.

```bash
cd samples/scenario/retry
cargo run --bin custom_retry_strategy -- --region cn-hangzhou --bucket my-bucket --strategy op-attempts
```

Add `--endpoint` to override the region endpoint.
