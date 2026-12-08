//! Just enough HTTP/1.1 for one phone talking to one laptop: one request
//! per connection, bodies with a length, and a byte range for downloads
//! that carry on. Written over `std::net` so the laptop needs no server
//! crate.

use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The longest request head accepted.
const MAX_HEAD: usize = 16 * 1024;
/// The largest request body accepted: a statistics batch for a big library.
const MAX_BODY: usize = 32 * 1024 * 1024;
/// How long a connection may sit idle.
const IDLE: Duration = Duration::from_secs(30);

/// One request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// `GET`, `POST`.
    pub method: String,
    /// The path, query included.
    pub path: String,
    /// Headers, names in lowercase.
    pub headers: Vec<(String, String)>,
    /// The body.
    pub body: Vec<u8>,
}

impl Request {
    /// A header's value; `name` in lowercase.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Where a `Range: bytes=N-` asks to start.
    pub fn range_start(&self) -> u64 {
        self.header("range")
            .and_then(|range| range.strip_prefix("bytes="))
            .and_then(|range| range.strip_suffix('-'))
            .and_then(|start| start.parse().ok())
            .unwrap_or(0)
    }
}

/// What a response carries.
#[derive(Debug)]
pub enum Body {
    /// Bytes in memory.
    Bytes(Vec<u8>),
    /// A file, from a byte offset to its end.
    File {
        /// The file.
        path: PathBuf,
        /// Where to start.
        from: u64,
    },
}

/// One response.
#[derive(Debug)]
pub struct Response {
    /// The status code.
    pub status: u16,
    /// The body.
    pub body: Body,
}

impl Response {
    /// A JSON body with status 200.
    pub fn json(bytes: Vec<u8>) -> Self {
        Self {
            status: 200,
            body: Body::Bytes(bytes),
        }
    }

    /// An empty body with a status.
    pub fn status(status: u16) -> Self {
        Self {
            status,
            body: Body::Bytes(Vec::new()),
        }
    }
}

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_string())
}

/// Reads one request.
pub fn read_request(reader: &mut impl BufRead) -> io::Result<Request> {
    let mut head = Vec::new();
    loop {
        let start = head.len();
        let read = reader
            .take((MAX_HEAD + 1 - start) as u64)
            .read_until(b'\n', &mut head)?;
        if read == 0 {
            return Err(bad("the connection closed"));
        }
        if head.len() > MAX_HEAD {
            return Err(bad("the request head is too long"));
        }
        if head[start..] == *b"\r\n" || head[start..] == *b"\n" {
            break;
        }
    }
    let head = String::from_utf8(head).map_err(|_| bad("the request head is not text"))?;
    let mut lines = head.lines();
    let mut first = lines.next().unwrap_or_default().split(' ');
    let method = first.next().unwrap_or_default().to_string();
    let path = first.next().unwrap_or_default().to_string();
    if method.is_empty() || !path.starts_with('/') {
        return Err(bad("not an HTTP request"));
    }
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
        .collect();
    let length: usize = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .map_or(Ok(0), |(_, value)| value.parse())
        .map_err(|_| bad("a bad content length"))?;
    if length > MAX_BODY {
        return Err(bad("the request body is too large"));
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    Ok(Request {
        method,
        path,
        headers,
        body,
    })
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        206 => "Partial Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        429 => "Too Many Requests",
        _ => "Error",
    }
}

/// Writes a response and its body.
pub fn write_response(stream: &mut impl Write, response: Response) -> io::Result<()> {
    match response.body {
        Body::Bytes(bytes) => {
            write!(
                stream,
                "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                response.status,
                reason(response.status),
                bytes.len()
            )?;
            stream.write_all(&bytes)?;
        }
        Body::File { path, from } => {
            let mut file = match std::fs::File::open(&path) {
                Ok(file) => file,
                Err(_) => return write_response(stream, Response::status(404)),
            };
            let size = file.metadata()?.len();
            let from = from.min(size);
            file.seek(SeekFrom::Start(from))?;
            let status = if from > 0 { 206 } else { 200 };
            write!(
                stream,
                "HTTP/1.1 {status} {}\r\nContent-Length: {}\r\n",
                reason(status),
                size - from
            )?;
            if from > 0 {
                write!(
                    stream,
                    "Content-Range: bytes {from}-{}/{size}\r\n",
                    size.saturating_sub(1)
                )?;
            }
            write!(stream, "Connection: close\r\n\r\n")?;
            io::copy(&mut file.take(size - from), stream)?;
        }
    }
    stream.flush()
}

fn handle(stream: TcpStream, handler: &(dyn Fn(Request) -> Response + Send + Sync)) {
    let _ = stream.set_read_timeout(Some(IDLE));
    let _ = stream.set_write_timeout(Some(IDLE));
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);
    let response = match read_request(&mut reader) {
        Ok(request) => handler(request),
        Err(_) => Response::status(400),
    };
    if let Err(error) = write_response(&mut writer, response) {
        // The phone went away mid-file; it carries on next time.
        tracing::debug!("sync: a response was cut short: {error}");
    }
}

/// Answers connections on `listener` until `stop` is set, each on its own
/// thread. Returns when the listener fails or `stop` is set (checked
/// between connections; the listener must be non-blocking for a prompt
/// stop).
pub fn serve(
    listener: TcpListener,
    handler: Arc<dyn Fn(Request) -> Response + Send + Sync>,
    stop: Arc<AtomicBool>,
) {
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let _ = stream.set_nonblocking(false);
                let handler = handler.clone();
                let spawned = std::thread::Builder::new()
                    .name("sync-connection".into())
                    .spawn(move || handle(stream, handler.as_ref()));
                if let Err(error) = spawned {
                    tracing::warn!("sync: no thread for a connection: {error}");
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(error) => {
                tracing::warn!("sync: the listener failed: {error}");
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_request() {
        let raw = b"POST /stats?x=1 HTTP/1.1\r\nHost: a\r\nContent-Length: 2\r\nRange: bytes=10-\r\n\r\n{}";
        let request = read_request(&mut &raw[..]).unwrap();
        assert_eq!(request.method, "POST");
        assert_eq!(request.path, "/stats?x=1");
        assert_eq!(request.header("host"), Some("a"));
        assert_eq!(request.range_start(), 10);
        assert_eq!(request.body, b"{}");
    }

    #[test]
    fn refuses_what_is_not_http() {
        assert!(read_request(&mut &b"hello\r\n\r\n"[..]).is_err());
        assert!(read_request(&mut &b"GET / HTTP/1.1\r\n"[..]).is_err());
        let huge = format!(
            "POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY + 1
        );
        assert!(read_request(&mut huge.as_bytes()).is_err());
    }

    #[test]
    fn sends_part_of_a_file() {
        let dir = std::env::temp_dir().join(format!("onsa-sync-http-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("song.flac");
        std::fs::write(&path, b"0123456789").unwrap();
        let mut out = Vec::new();
        write_response(
            &mut out,
            Response {
                status: 200,
                body: Body::File { path, from: 4 },
            },
        )
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("HTTP/1.1 206"));
        assert!(text.contains("Content-Range: bytes 4-9/10"));
        assert!(text.ends_with("\r\n\r\n456789"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
