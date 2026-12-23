//! Filesystem calls the SDK makes on its own account: the probe of a file it is about to
//! send, the chunked read of a file body, and the file a download writes into. Reads and
//! writes wait on the runtime's blocking pool: a slow or stalled mount cannot tie up the thread
//! that polls the transfer, and an outer deadline can still cut the wait.

use std::io;
use std::path::{Path, PathBuf};

use futures_util::{StreamExt, TryStreamExt};
use tokio_util::codec::{BytesCodec, FramedRead};

use crate::types::{BODY_CHUNK_SIZE, BoxError, ByteStream};

/// What the file at the path is opened for.
#[derive(Clone, Copy)]
pub(crate) enum OpenMode {
    Read,
    /// Write over the file, emptying what was there and making one where there is none.
    Write,
}

/// Opens `path` for the SDK's own use.
pub(crate) async fn open_file(path: &Path, mode: OpenMode) -> io::Result<tokio::fs::File> {
    let mut options = tokio::fs::OpenOptions::new();
    match mode {
        OpenMode::Read => options.read(true),
        OpenMode::Write => options.write(true).create(true).truncate(true),
    }
    .open(path)
    .await
}

/// The metadata of `path`, stating its size and whether it is a regular file.
pub(crate) async fn file_metadata(path: &Path) -> io::Result<std::fs::Metadata> {
    tokio::fs::metadata(path).await
}

/// The bytes of `path` from `offset`, `length` of them, handed over as chunks of
/// [`BODY_CHUNK_SIZE`]. An unknown `length` reads to the end of the file.
///
/// The file is opened when the stream is first polled, which happens once per attempt: a
/// retried body re-reads from the beginning. A handle that cannot be opened, and a file
/// that ends before its stated length is read, come out as failed chunks.
pub(crate) fn file_chunks(path: PathBuf, offset: u64, length: Option<u64>) -> ByteStream {
    enum State {
        Open {
            path: PathBuf,
            offset: u64,
            remaining: Option<u64>,
        },
        Read {
            framed: FramedRead<tokio::fs::File, BytesCodec>,
            remaining: Option<u64>,
        },
        Done,
    }

    let stream = futures_util::stream::unfold(
        State::Open {
            path,
            offset,
            remaining: length,
        },
        |mut state| async move {
            loop {
                match state {
                    State::Done => return None,
                    State::Open {
                        path,
                        offset,
                        remaining,
                    } => {
                        if remaining == Some(0) {
                            // An empty range needs no handle.
                            return None;
                        }
                        let mut file = match open_file(&path, OpenMode::Read).await {
                            Ok(file) => file,
                            Err(e) => return Some((Err(e), State::Done)),
                        };
                        if offset > 0 {
                            use tokio::io::AsyncSeekExt;
                            if let Err(e) = file.seek(std::io::SeekFrom::Start(offset)).await {
                                return Some((Err(e), State::Done));
                            }
                        }
                        state = State::Read {
                            framed: FramedRead::with_capacity(
                                file,
                                BytesCodec::new(),
                                BODY_CHUNK_SIZE,
                            ),
                            remaining,
                        };
                    }
                    State::Read {
                        mut framed,
                        mut remaining,
                    } => {
                        if remaining == Some(0) {
                            return None;
                        }
                        match framed.next().await {
                            Some(Ok(chunk)) => {
                                let mut bytes = chunk.freeze();
                                if let Some(left) = remaining {
                                    if (bytes.len() as u64) >= left {
                                        bytes = bytes.slice(..left as usize);
                                        remaining = Some(0);
                                    } else {
                                        remaining = Some(left - bytes.len() as u64);
                                    }
                                }
                                return Some((Ok(bytes), State::Read { framed, remaining }));
                            }
                            Some(Err(e)) => return Some((Err(e), State::Done)),
                            None => {
                                // The file ended with bytes of the stated length unread.
                                if remaining.is_some_and(|left| left > 0) {
                                    return Some((
                                        Err(std::io::Error::new(
                                            std::io::ErrorKind::UnexpectedEof,
                                            "the file ended before its stated length",
                                        )),
                                        State::Done,
                                    ));
                                }
                                return None;
                            }
                        }
                    }
                }
            }
        },
    );

    ByteStream::new(stream.map_err(|e| Box::new(e) as BoxError))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    async fn drain(mut stream: ByteStream) -> Result<Vec<u8>, BoxError> {
        let mut out = Vec::new();
        while let Some(chunk) = stream.try_next().await? {
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }

    fn sample(name: &str, content: &[u8]) -> PathBuf {
        let path = dir().join(name);
        std::fs::write(&path, content).unwrap();
        path
    }

    #[tokio::test]
    async fn metadata_reports_a_regular_file() {
        let path = sample("meta.bin", b"0123456789");
        let meta = file_metadata(&path).await.unwrap();
        assert!(meta.is_file());
        assert_eq!(meta.len(), 10);

        let err = file_metadata(&dir().join("absent.bin")).await.unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[tokio::test]
    async fn chunks_read_the_whole_file_and_replay() {
        let content: Vec<u8> = (0..BODY_CHUNK_SIZE + 5).map(|i| i as u8).collect();
        let path = sample("whole.bin", &content);

        let read = drain(file_chunks(path.clone(), 0, Some(content.len() as u64)))
            .await
            .unwrap();
        assert_eq!(read, content);

        // A fresh cursor re-opens the file.
        let again = drain(file_chunks(path, 0, None)).await.unwrap();
        assert_eq!(again.len(), content.len());
    }

    #[tokio::test]
    async fn chunks_honor_the_offset_and_stop_at_the_stated_length() {
        let path = sample("range.bin", b"0123456789");
        let read = drain(file_chunks(path.clone(), 3, Some(4))).await.unwrap();
        assert_eq!(read, b"3456");

        // A stated length the file cannot cover is reported rather than sent short.
        let err = drain(file_chunks(path, 0, Some(1000))).await.unwrap_err();
        assert_eq!(
            err.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::UnexpectedEof
        );
    }

    #[tokio::test]
    async fn chunks_of_a_file_that_cannot_be_opened_fail_the_read() {
        let err = drain(file_chunks(dir().join("absent.bin"), 0, None))
            .await
            .unwrap_err();
        assert_eq!(
            err.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::NotFound
        );
    }

    /// The scratch directory of this test process.
    fn dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oss_fs_utils_test.{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The bytes at `path`, read until two reads a millisecond apart agree.
    async fn read_back(path: &std::path::Path) -> Vec<u8> {
        let mut last: Vec<u8> = Vec::new();
        for _ in 0..20 {
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            let bytes = tokio::fs::read(path).await.unwrap();
            if bytes == last {
                return bytes;
            }
            last = bytes;
        }
        last
    }

    #[tokio::test]
    async fn opening_for_writing_empties_the_file_at_the_path() {
        let path = sample("target.bin", b"previous");

        let file = open_file(&path, OpenMode::Write).await.unwrap();
        assert!(file.metadata().await.unwrap().is_file());
        assert_eq!(read_back(&path).await, b"");

        let err = match open_file(&dir().join("absent").join("file.bin"), OpenMode::Write).await {
            Ok(_) => panic!("the directory the file goes in is not there"),
            Err(err) => err,
        };
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[tokio::test]
    async fn writes_land_at_the_position_the_handle_reached() {
        let path = dir().join("written.bin");
        let mut file = open_file(&path, OpenMode::Write).await.unwrap();
        file.write_all(b"abc").await.unwrap();

        // One handle carries both stretches.
        file.write_all(b"de").await.unwrap();
        drop(file);

        assert_eq!(read_back(&path).await, b"abcde");
    }
}
