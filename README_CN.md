# Alibaba Cloud OSS SDK for Rust V2

[![GitHub version](https://badge.fury.io/gh/aliyun%2Falibabacloud-oss-rust-sdk-v2.svg)](https://badge.fury.io/gh/aliyun%2Falibabacloud-oss-rust-sdk-v2)

alibabacloud-oss-rust-sdk-v2 是 OSS 在 Rust 编程语言下的第二版 SDK（开发者预览版）

## [README in English](README.md)

## 关于

> - 此 Rust SDK 基于[阿里云对象存储服务](http://www.aliyun.com/product/oss/)官方 API 构建。
> - 阿里云对象存储（Object Storage Service，简称 OSS），是阿里云对外提供的海量、安全、低成本、高可靠的云存储服务。
> - OSS 适合存放任意文件类型，适合各种网站、开发企业及开发者使用。
> - 使用此 SDK，用户可以方便地在任何应用、任何时间、任何地点上传、下载和管理数据。

## 环境要求

> - Rust 1.87 及以上版本（edition 2024）
> - [tokio](https://tokio.rs) 1.x 异步运行时
> - 支持平台：Linux、macOS、Windows

## 特性

- **类型化 API 覆盖** -- 对象操作、分片上传、Bucket 管理、服务级 API 等；每个接口一对类型化的 Request/Result
- **泛化接口** -- `invoke_operation()` 无需类型化模型即可调用任意 OSS API
- **异步** -- 基于 tokio 的全异步客户端
- **执行器栈** -- 中间件流水线（Retryer -> Signer -> ResponseChecker -> Transport），遵循 OSS V2 架构
- **自动重试** -- 可配置的指数退避重试策略，应对瞬时故障
- **V4 与 V1 签名** -- OSS4-HMAC-SHA256（V4）及旧版 V1 请求签名
- **多种凭证提供者** -- 环境变量、静态凭证（含 STS Token）、ECS RAM 角色、外部进程、匿名、自定义提供者
- **灵活的请求体** -- 支持文本、字节、异步流构造
- **分页器** -- `paginator()` 遍历列举接口的每一页，支持 `has_next()`/`next_page()` 与 `Stream` 两种方式
- **存在性检查** -- `is_object_exist()` 与 `is_bucket_exist()` 把一次元数据请求的结果读成 `bool`
- **Agentic Bucket 接口** -- `AgenticBucketClient` 与 `new_bucket_space_client()` 覆盖 Agentic Bucket 及其 Bucket Space，把短名展开为请求实际签名的 `{bucket}-{account-id}-{region}-ab-apsr` / `-bs-apsr` 物理名
- **可配置的传输与 Endpoint** -- 超时、代理、path-style/CNAME、内网/双栈/传输加速 Endpoint
- **日志** -- 可配置的日志级别与自定义日志输出

## 安装方法

### 在您的项目中使用

以 git 依赖方式引入：

```toml
[dependencies]
alibabacloud-oss-v2 = { git = "https://github.com/aliyun/alibabacloud-oss-rust-sdk-v2.git" }
futures-util = "0.3"      # 读取流式响应体
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

cargo 默认从仓库的默认分支读取 crate。`rev`（提交号）或 `tag` 把依赖固定在仓库的某一个状态上，不随分支移动：

```toml
alibabacloud-oss-v2 = { git = "https://github.com/aliyun/alibabacloud-oss-rust-sdk-v2.git", rev = "<commit>" }
alibabacloud-oss-v2 = { git = "https://github.com/aliyun/alibabacloud-oss-rust-sdk-v2.git", tag = "<tag>" }
```

### 通过源码构建

```bash
git clone https://github.com/aliyun/alibabacloud-oss-rust-sdk-v2.git
cd alibabacloud-oss-rust-sdk-v2
cargo build --workspace
cargo test --workspace    # 未配置 OSS_TEST_* 环境变量时集成测试自动跳过
```

## 快速开始

运行前通过环境变量设置凭证：

```bash
export OSS_ACCESS_KEY_ID="your_access_key_id"
export OSS_ACCESS_KEY_SECRET="your_access_key_secret"
```

```rust
use alibabacloud_oss_v2::{
    RequestBody, SignatureVersion,
    client::Client,
    config::Config,
    credential::EnvironmentVariableCredentialsProvider,
    models::{GetObjectRequest, PutObjectRequest},
};
use futures_util::TryStreamExt;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()))
        .with_signature_version(SignatureVersion::V4);
    let client = Client::new(&config)?;
    let bucket = "your-bucket-name";

    // 上传对象
    let request = PutObjectRequest {
        bucket: Some(bucket.to_string()),
        key: Some("hello.txt".to_string()),
        body: Some(RequestBody::from_string("Hello OSS!")),
        ..Default::default()
    };
    let result = client.put_object(&request).await?;
    println!("ETag: {}", result.etag());

    // 下载对象
    let request = GetObjectRequest {
        bucket: Some(bucket.to_string()),
        key: Some("hello.txt".to_string()),
        ..Default::default()
    };
    let mut result = client.get_object(&request).await?;
    // 响应体是流；逐个数据块都从结果自持的流中读取。
    let mut data: Vec<u8> = Vec::new();
    while let Some(body) = result.body_mut() {
        match body.try_next().await? {
            Some(chunk) => data.extend_from_slice(&chunk),
            None => break,
        }
    }
    println!("Content: {}", String::from_utf8_lossy(&data));

    Ok(())
}
```

## 错误处理

操作返回 `Result<T, Box<dyn std::error::Error + Send + Sync>>`。
服务端错误携带 `ServiceError`，包含解析后的 OSS 错误详情：

```rust
match client.get_object(&request).await {
    Ok(_) => { /* 使用结果 */ }
    Err(e) => {
        if let Some(se) = e.downcast_ref::<alibabacloud_oss_v2::ServiceError>() {
            eprintln!("Status: {}", se.status_code());
            eprintln!("Code: {}", se.error_code());
            eprintln!("Message: {}", se.error_message());
            eprintln!("EC: {}", se.ec());
            eprintln!("Request ID: {}", se.request_id());
            eprintln!("Request Target: {}", se.request_target());
            // XML body 的第一层子节点按名称收集。
            eprintln!("HostId: {:?}", se.field("HostId"));
        } else {
            eprintln!("Client-side error: {}", e);
        }
    }
}
```

常见错误（404、权限拒绝、非法输入）的分类与处理参见
[error_handling](samples/scenario/error_handling/src/main.rs) 示例。

## 线程安全

客户端是 `Send + Sync` 的：同一个 `Client` 可以跨线程共享（例如通过
`Arc<Client>`），并在多个任务中并发使用。请求与结果类型是 `Send` 的，
可以在线程间转移所有权；流式 body 由单一消费者持有，因此不是 `Sync` 的。

## 更多示例

更多示例参见 [`samples`](samples/INDEX.md) 目录：`api/` 下每个已实现的
API 各有一个示例，`agentic-api/` 下为 Agentic Bucket 与 Bucket Space 的示例，
`scenario/` 下为场景示例（快速开始、文件上传、Bucket 管理、
错误处理）。

示例是独立的 crate，在各自的目录下运行：

```bash
cd samples/api
cargo run --bin put_object -- --region cn-hangzhou --bucket my-bucket --key my-object
```

## 迁移指南

如果您正在从预览版本的 crate `alibabacloud-oss-sdk-rust-v2` 0.1.x 升级，
请参阅[迁移指南](MIGRATION_CN.md)，了解包改名、安装方式与模块路径的变化。

## 测试

```bash
cargo test --workspace    # 单元测试离线运行；集成测试需要 OSS_TEST_* 环境变量
```

测试目录结构、集成测试配置与约定参见 [tests/INDEX.md](tests/INDEX.md)。

## 许可协议

> - Apache-2.0，参见[许可文件](LICENSE)
