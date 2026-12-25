# Credential Provider Samples

The client asks a `CredentialsProvider` for keys at signing time. This topic is about the sources
the SDK ships, the ones you write, and how each failure shape reaches the caller.

Every case judges its own outcome and exits non-zero when the client or the service answers
differently from what the case claims.

| Case | What it shows | Run |
|------|---------------|-----|
| [environment_and_static.rs](src/bin/environment_and_static.rs) | The environment provider, the same keys through `StaticCredentialsProvider`, and the difference between an empty source and keys the service does not know | `cargo run --bin environment_and_static -- --region <region> --bucket <bucket>` |
| [function_provider.rs](src/bin/function_provider.rs) | `CredentialsProviderFunc`: a closure as the source, with the closure's own error reaching the caller | `cargo run --bin function_provider -- --region <region> --bucket <bucket>` |
| [custom_provider.rs](src/bin/custom_provider.rs) | A type of your own implementing `CredentialsProvider`, counted reads, and the cache in `CredentialsFetcherProvider` | `cargo run --bin custom_provider -- --region <region> --bucket <bucket>` |
| [process_credentials.rs](src/bin/process_credentials.rs) | `ProcessCredentialsProvider`: credentials on the stdout of a command, its run count, and three ways to get the output wrong | `cargo run --bin process_credentials -- --region <region> --bucket <bucket>` |
| [anonymous_access.rs](src/bin/anonymous_access.rs) | The anonymous provider skipping signing on a request and in a presigned URL | `cargo run --bin anonymous_access -- --region <region> --bucket <bucket>` |

## Flow

Keys read on request, and the two places a call can fail.

```text
    Provider                            Client                                OSS
    | head_object(key)                  |                                     |
    |<----------------------------------|                                     |
    | the keys it holds                 |                                     |
    |---------------------------------->|                                     |
    |                                   | signs locally, then HEAD            |
    |                                   |------------------------------------>|
    |                                   | 200 OK                              |
    |                                   |<------------------------------------|
    |                                   | a plain provider is read again      |
    |                                   | on the next call                    |
    | get_object(key)                   |                                     |
    |<----------------------------------|                                     |
    | no keys, or an error              |                                     |
    |---------------------------------->|                                     |
    |                                   | client error, nothing was sent      |
    |                                   |                                     |
    | put_object(key)                   |                                     |
    |<----------------------------------|                                     |
    | keys never issued                 |                                     |
    |---------------------------------->|                                     |
    |                                   | signs locally, then PUT             |
    |                                   |------------------------------------>|
    |                                   | 403 InvalidAccessKeyId              |
    |                                   |<------------------------------------|
```

A cache in front of the same source.

```text
    Vault                               Client                                OSS
    | the first of three reads          |                                     |
    |<----------------------------------|                                     |
    | one fetch, good for an hour       |                                     |
    |---------------------------------->|                                     |
    |                                   | signs, HEAD                         |
    |                                   |------------------------------------>|
    |                                   | 200 OK                              |
    |                                   |<------------------------------------|
    |                                   | the next two calls answer from      |
    |                                   | the cache                           |
    |                                   |                                     |
    |                                   | signs, HEAD twice                   |
    |                                   |------------------------------------>|
    |                                   | 200 OK                              |
    |                                   |<------------------------------------|
    |                                   |                                     |
    | an Expiration already in the      |                                     |
    | past sends the cache back to the  |                                     |
    | vault on every call, and the      |                                     |
    | calls still succeed               |                                     |
```

A command as the source.

```text
    Command                             Client                                OSS
    | head_object(key)                  |                                     |
    |<----------------------------------|                                     |
    | run 1, stdout holds credentials   |                                     |
    |---------------------------------->|                                     |
    |                                   | signs, HEAD                         |
    |                                   |------------------------------------>|
    |                                   | 200 OK                              |
    |                                   |<------------------------------------|
    |                                   |                                     |
    | head_object(key) again            |                                     |
    |<----------------------------------|                                     |
    | run 2                             |                                     |
    |---------------------------------->|                                     |
    |                                   | signs, HEAD                         |
    |                                   |------------------------------------>|
    |                                   | 200 OK                              |
    |                                   |<------------------------------------|
    |                                   |                                     |
    | output that is not credentials or |                                     |
    | a command that fails is a client  |                                     |
    | error with the request still      |                                     |
    | unsent                            |                                     |
```

Nothing to sign.

```text
    Provider                            Client (anonymous)                    OSS
    | never asked                       |                                     |
    |                                   | HEAD with no Authorization header   |
    |                                   |------------------------------------>|
    |                                   | 403 AccessDenied                    |
    |                                   |<------------------------------------|
    |                                   |                                     |
    | presign(GetObject)                |                                     |
    |<----------------------------------|                                     |
    | url with expiration None          |                                     |
    | and no signed header              |                                     |
    |---------------------------------->|                                     |
    |                                   | the url is an anonymous GET         |
```

## What the SDK does with a provider

- It is read at signing time, once per attempt, which puts a secrets manager call on the request
  path: `custom_provider` counts three reads for three calls, and `process_credentials` counts three
  runs of the command.
- `CredentialsFetcherProvider` is the cache the SDK gives you. `expired_factor` of 0.8 and
  `refresh_duration` of two minutes are its defaults. A fetch reporting an `Expiration` further out
  than the refresh window is refetched once the time left falls to `time_left * 0.8`; one closer than
  the window is kept until that `Expiration`. Credentials with no `Expiration` are kept for the life
  of the provider, which is what `process_credentials` measures.
- `Credentials::expires` means nothing to the signer. It is read only by the providers that cache,
  which is why credentials past their `Expiration` still authenticate, and why a slow source does not
  break a call. `custom_provider` shows both halves.
- The anonymous provider is recognized by type id, and signing is skipped for it. The request leaves
  with no `Authorization` header, and `presign` returns a URL whose `expiration` is `None` and whose
  signed headers are empty.
- A source that fails is a `ClientError`, and the request is never sent: `CredentialsFetchException`
  carries what your provider or command reported as its source, and `CredentialsException` means the
  keys came back empty. Keys that exist but are wrong reach the service, which answers with a
  `ServiceError` carrying a status, a code and a request id.
- `ProcessCredentialsProvider` runs the command as `sh -c <command>` (`cmd.exe /C` on Windows), with
  the parent environment, under a fifteen second timeout. Standard output must be a credentials
  object: `AccessKeyId` and `AccessKeySecret` are required, `SecurityToken` and `Expiration` are
  optional, and an `Expiration` is RFC3339.

## Built-in providers

| Provider | Source |
|----------|--------|
| `EnvironmentVariableCredentialsProvider` | `OSS_ACCESS_KEY_ID`, `OSS_ACCESS_KEY_SECRET`, `OSS_SESSION_TOKEN` |
| `StaticCredentialsProvider` | values handed to `new(id, secret, tokens)`, the first token being the security token |
| `AnonymousCredentialsProvider` | nothing: requests go out unsigned |
| `CredentialsProviderFunc` | a closure returning `Result<Credentials, _>` |
| `ProcessCredentialsProvider` | the stdout of a command |
| `CredentialsFetcherProvider` | anything implementing `CredentialsFetcher`, kept in a cache |
| `EcsRoleCredentialsProvider` | the ECS metadata service, with its own refresh |

Set one with `Config::with_credentials_provider(Arc::new(provider))`. Each example builds its own
client configuration from `--region`, `--endpoint`, and the provider it demonstrates.

## Prerequisites

- `OSS_ACCESS_KEY_ID` and `OSS_ACCESS_KEY_SECRET` in the environment, plus
  `OSS_SESSION_TOKEN` when using temporary credentials
- an existing bucket, which the cases write under `samples/credentials/`; for
  `anonymous_access`, the test object must not be publicly readable
- a POSIX shell for `process_credentials`, which keeps a run counter in the temporary directory

## Run

```bash
cd samples/scenario/credentials
cargo run --bin environment_and_static -- --region cn-hangzhou --bucket my-bucket
```
