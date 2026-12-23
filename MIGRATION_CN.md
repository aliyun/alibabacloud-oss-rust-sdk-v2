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

## 读取流式响应体

0.1.x 发布了用于读取结果响应体的 `BodyDataReader` trait：`client` 下是 `get_all_data()`、`take_body()`、`set_body()`、`try_next()`，`types::operation` 下是 `get_all_data()`、`get_all_data_as_string()`、`take_body()`、`set_body_data()`、`get_cached_body_data()`。1.x 不再有该 trait，流式响应体通过结果模型本身读取：`GetObjectResult` 提供 inherent 方法 `body_mut()` 与 `take_body()`，`OperationOutput` 保留其公开的 `body` 字段。1.x 的响应体是普通的 `BodyStream`，不再是 `Option`：结果始终持有一个可读的流，空的流立即读取结束。

| 0.1.x | 1.x |
|:------|:----|
| `result.get_all_data().await` | 对 `result.body_mut()` 逐块读取，或 `ResponseBody::Stream(result.take_body()).into_bytes().await` |
| `result.get_all_data_as_string().await` | 同样读到结尾，再用 `String::from_utf8_lossy` 转换 |
| `result.try_next().await` | `result.body_mut().try_next().await`，来自 `futures_util::TryStreamExt` |
| `result.body`，公开的 `Option<BodyStream>` | 无对应接口：该字段仍为 crate 私有，通过 `body_mut()` 或 `take_body()` 访问流 |
| `result.set_body(body)` | 无对应接口：`take_body()` 将流移出，原位留下一个空的流 |
| `result.set_body_data(data)`、`result.get_cached_body_data()` | 无对应接口：结果不再缓存响应体 |
| `output.get_all_data().await` | `output.body.into_bytes().await` |

流的类型也随之变化：0.1.x 交出的是 `Pin<Box<dyn Stream<Item = Result<Bytes, reqwest::Error>> + Send>>`，1.x 交出的是 `BodyStream` 结构体，其数据块错误类型为 `Box<dyn std::error::Error + Send + Sync>`。提前结束读取用 `result.body_mut().close()`，或直接丢弃 `take_body()` 取出的流。

```rust
use futures_util::TryStreamExt;

let mut data: Vec<u8> = Vec::new();
while let Some(chunk) = result.body_mut().try_next().await? {
    data.extend_from_slice(&chunk);
}
```

`body_mut()` 以借用方式交出流：一次在等待响应体时被取消的读取不会带走流，未读的部分仍可继续读取。读取返回 `None` 表示响应体已读完，`take_body()` 之后同样如此。逐块读取需要依赖 `futures-util`，`BodyStream` 实现的正是它的 `Stream` trait。

## User-Agent

请求使用产品标识 `alibabacloud-rust-sdk-v2`，后面跟随 crate 版本。如果服务端的访问日志过滤规则或 bucket policy 匹配了旧的标识，需要更新该值。该标识并非取自 crate 名称，不受本次改名影响。

## 延伸阅读

[README](README.md) 提供快速开始，[`samples`](samples/INDEX.md) 为每个 API 提供一个可运行示例。
