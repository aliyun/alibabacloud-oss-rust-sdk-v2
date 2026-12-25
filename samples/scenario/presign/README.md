# Presigned URL Samples

`Client::presign` turns a request into a URL that carries its signature in the query. A client with
no credentials can then perform the operation with that URL. Signing sends no request: there is
no transport and no retry in this path.

Each case runs the two roles in one process. The server holds the credentials and signs; the
client only ever sees a URL, and reaches OSS with `reqwest` instead of the SDK.

A case judges what the service answered and exits non-zero on a mismatch, including its
counter-example: a request that should be refused must not come back with a success status.

| Case | What it shows | Run |
|------|---------------|-----|
| [upload.rs](src/bin/upload.rs) | A signed PUT URL uploads an object; the same URL fails once the client drops the signed `content-type` | `cargo run --bin upload -- --region <region> --bucket <bucket>` |
| [download.rs](src/bin/download.rs) | A HEAD URL for a pre-check, then a GET URL that names the saved file; reusing that GET URL as HEAD fails | `cargo run --bin download -- --region <region> --bucket <bucket>` |
| [multipart_upload.rs](src/bin/multipart_upload.rs) | The server initiates and completes while the client uploads one part per URL, then aborts a second upload through a presigned DELETE | `cargo run --bin multipart_upload -- --region <region> --bucket <bucket>` |

## Flow

Upload. The server signs once and never sees the bytes:

```text
    Server                              Client (no credentials)               OSS
    | presign(PutObject)                |                                     |
    | signs locally, no request         |                                     |
    | url + signed headers              |                                     |
    |---------------------------------->|                                     |
    |                                   | PUT url + signed content-type       |
    |                                   |------------------------------------>|
    |                                   | 200 OK + ETag                       |
    |                                   |<------------------------------------|
    |                                   |                                     |
    | head_object(key)                  |                                     |
    | HEAD                              |                                     |
    |------------------------------------------------------------------------>|
    | 200, length and type match        |                                     |
    |<------------------------------------------------------------------------|
```

Download. One URL answers the pre-check, another carries the saved-as name:

```text
    Server                              Client (no credentials)               OSS
    | put_object(key)                   |                                     |
    | body                              |                                     |
    |------------------------------------------------------------------------>|
    | 200 OK                            |                                     |
    |<------------------------------------------------------------------------|
    |                                   |                                     |
    | presign(HeadObject)               |                                     |
    | HEAD url                          |                                     |
    |---------------------------------->|                                     |
    |                                   | HEAD                                |
    |                                   |------------------------------------>|
    |                                   | 200 + content-length                |
    |                                   |<------------------------------------|
    |                                   |                                     |
    | presign(GetObject with            |                                     |
    | response-content-disposition)     |                                     |
    | GET url                           |                                     |
    |---------------------------------->|                                     |
    |                                   | GET                                 |
    |                                   |------------------------------------>|
    |                                   | 200 + saved-as filename             |
    |                                   |<------------------------------------|
    |                                   |                                     |
    |                                   | reuses that url for a HEAD          |
    |                                   | HEAD                                |
    |                                   |------------------------------------>|
    |                                   | 403, the method is signed           |
    |                                   |<------------------------------------|
```

Multipart upload. Only the part transfer leaves the server:

```text
    Server                              Client (no credentials)               OSS
    | initiate_multipart_upload         |                                     |
    | POST ?uploads                     |                                     |
    |------------------------------------------------------------------------>|
    | uploadId                          |                                     |
    |<------------------------------------------------------------------------|
    |                                   |                                     |
    | presign(UploadPart) per part;     |                                     |
    | uploadId and partNumber signed    |                                     |
    | one url per part                  |                                     |
    |---------------------------------->|                                     |
    |                                   | PUT part 1                          |
    |                                   |------------------------------------>|
    |                                   | 200 OK + ETag                       |
    |                                   |<------------------------------------|
    |                                   | PUT part 2                          |
    |                                   |------------------------------------>|
    |                                   | 200 OK + ETag                       |
    |                                   |<------------------------------------|
    |                                   |                                     |
    |                                   | the ETags go back                   |
    | no credential travels             |                                     |
    |<----------------------------------|                                     |
    |                                   |                                     |
    | complete_multipart_upload         |                                     |
    | POST ?uploadId + part list        |                                     |
    |------------------------------------------------------------------------>|
    | 200 OK + object ETag              |                                     |
    |<------------------------------------------------------------------------|
    |                                   |                                     |
    | presign(AbortMultipartUpload)     |                                     |
    | for an upload nobody finished     |                                     |
    | DELETE url, signed content-md5    |                                     |
    |---------------------------------->|                                     |
    |                                   | DELETE                              |
    |                                   |------------------------------------>|
    |                                   | 204 No Content                      |
    |                                   |<------------------------------------|
```

## What a presigned URL binds

- The method. A URL signed for GET does not answer a HEAD.
- The headers the signature covers, listed in `PresignResult::signed_headers`: `content-type`,
  `content-md5`, every `x-oss-*` header of the request, and the configured additional headers of
  the V4 signature. They must travel with the URL unchanged. `AbortMultipartUpload` always carries
  a `Content-MD5`, and its URL needs that header too.
- The query. `uploadId` and `partNumber` of a part URL are inside the signature; a client cannot
  retarget them.
- The validity window. Fifteen minutes unless `PresignOptions::with_expires_in` says otherwise, and
  a V4 URL is rejected beyond seven days.
- Nothing else about the request. A PUT URL accepts any body, and its size is not fixed by the
  signature.

An anonymous credentials provider produces a URL that is not signed at all, whose `expiration` is
`None`.

`response-content-type` is not overridable here: OSS answers such a URL with 400 `InvalidRequest`,
"Can not override response header on content-type", and EC `0017-00000902`.

## Prerequisites

- `OSS_ACCESS_KEY_ID` and `OSS_ACCESS_KEY_SECRET` in the environment, plus
  `OSS_SESSION_TOKEN` when using temporary credentials
- an existing bucket, which the samples write under `samples/presign/`
- permission to list multipart uploads on that bucket when running
  `multipart_upload`, which checks that the aborted upload is gone

## Run

```bash
cd samples/scenario/presign
cargo run --bin upload -- --region cn-hangzhou --bucket my-bucket
```
