# 迁移指南

[English](MIGRATION.md)

本指南介绍从预览版本的 crate `alibabacloud-oss-sdk-rust-v2` 0.1.x 迁移到 `alibabacloud-oss-v2`。库本身改名，模型类型合并进来：升级只是替换 crate 名称和少数模块路径，接口操作与 client 方法的形态保持不变。

## 主要破坏性变更

- 包名从 `alibabacloud-oss-sdk-rust-v2` 变更为 `alibabacloud-oss-v2`，crate 标识符从 `alibabacloud_oss_sdk_rust_v2` 变更为 `alibabacloud_oss_v2`。
- `alibabacloud-oss-sdk-rust-v2-api-model` 不再是独立的 crate，它的类型由 `alibabacloud_oss_v2::models` 提供。
- 请求与结果类型从 `api::bucket`、`api::object` 合并到单一的 `models` 模块。
- 凭证提供者从 `credential::providers::` 移动到 `credential::`。
- `BodyContent` 枚举被 `RequestBody` 取代，后者的工厂函数返回 `Arc<dyn ByteContent>`。
- 最低支持的 Rust 版本从 1.69 提升到 1.87，crate 使用 edition 2024 构建。
- 默认的 `User-Agent` 产品标识从 `alibabacloud-oss-sdk-rust-v2` 变更为 `alibabacloud-rust-sdk-v2`。

## 最低 Rust 版本

1.x 版本线要求 Rust 1.87 或更高版本。0.1.x 支持 Rust 1.69。

## 安装 crate

该 crate 从 crates.io 安装：

```toml
[dependencies]
alibabacloud-oss-v2 = "1.0.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

0.1.x 也从 crates.io 安装，用的是旧名字：

```toml
[dependencies]
alibabacloud-oss-sdk-rust-v2 = "0.1.0-delta.1"
```

## crate 改名

| 0.1.x | 1.x | 说明 |
|:------|:----|:-----|
| `alibabacloud_oss_sdk_rust_v2` | `alibabacloud_oss_v2` | 重命名 |
| `alibabacloud_oss_sdk_rust_v2_api_model` | `alibabacloud_oss_v2::models` | 合并进主 crate |

该标识符出现在每条 `use` 语句、每个路径限定的类型，以及生成的文档链接中。

```rust
// 0.1.x
use alibabacloud_oss_sdk_rust_v2::{
    api::bucket::GetBucketInfoRequest,
    api::object::{GetObjectRequest, PutObjectRequest},
    client::Client,
    config::Config,
    credential::providers::StaticCredentialsProvider,
    BodyContent,
};

// 1.x
use alibabacloud_oss_v2::{
    client::Client,
    config::Config,
    credential::StaticCredentialsProvider,
    models::{GetBucketInfoRequest, GetObjectRequest, PutObjectRequest},
    RequestBody,
};
```

## 模块路径

| 0.1.x | 1.x | 说明 |
|:------|:----|:-----|
| `api::bucket` | `models` | 合并 |
| `api::object` | `models` | 合并 |
| `api::service` | `models` | 合并 |
| `credential::providers::AnonymousCredentialsProvider` | `credential::AnonymousCredentialsProvider` | 拍平 |
| `credential::providers::StaticCredentialsProvider` | `credential::StaticCredentialsProvider` | 拍平 |
| `client`、`config`、`credential`、`log`、`retry`、`signer`、`transport`、`utils` | 相同 | 未变更 |
| -- | `agentic`、`paginator` | 1.x 新增 |

## 请求体

`BodyContent` 是枚举，它的每个变体携带负载、长度与可选的 MD5 摘要。`RequestBody` 是一个工厂，它的函数返回 `Arc<dyn ByteContent>`，这也是请求 `body` 字段现在的类型。

```rust
// 0.1.x
body: Some(BodyContent::from_text("Hello OSS!".to_string(), None)),

// 1.x
body: Some(RequestBody::from_string("Hello OSS!")),
```

## User-Agent

请求使用产品标识 `alibabacloud-rust-sdk-v2`，后面跟随 crate 版本。如果服务端的访问日志过滤规则或 bucket policy 匹配了旧的标识，需要更新该值。该标识并非取自 crate 名称，不受本次改名影响。

## 延伸阅读

[README](README.md) 提供快速开始，[`samples`](samples/INDEX.md) 为每个 API 提供一个可运行示例。
