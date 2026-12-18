#![forbid(unsafe_code)]

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

const MAX_BODY: usize = 20 * 1024 * 1024;
const MAX_REQUEST_LINE: usize = 4 * 1024;
const MAX_HEADER_LINE: usize = 8 * 1024;
const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_CONNECTIONS: usize = 32;
const IO_TIMEOUT: Duration = Duration::from_secs(15);
static ACTIVE_CONNECTIONS: AtomicUsize = AtomicUsize::new(0);

const INDEX: &str = include_str!("../../../mobile-app/index.html");
const WORKBENCH: &str = include_str!("../../../mobile-app/workbench.js");
const MANIFEST: &str = include_str!("../../../mobile-app/manifest.webmanifest");
const SERVICE_WORKER: &str = include_str!("../../../mobile-app/sw.js");
const ICON: &str = include_str!("../../../mobile-app/assets/oae-icon.svg");

struct ActiveConnection;

impl ActiveConnection {
    fn try_acquire() -> Option<Self> {
        let mut active = ACTIVE_CONNECTIONS.load(Ordering::Acquire);
        loop {
            if active >= MAX_CONNECTIONS {
                return None;
            }
            match ACTIVE_CONNECTIONS.compare_exchange_weak(
                active,
                active + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return Some(Self),
                Err(current) => active = current,
            }
        }
    }
}

impl Drop for ActiveConnection {
    fn drop(&mut self) {
        ACTIVE_CONNECTIONS.fetch_sub(1, Ordering::AcqRel);
    }
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8765")?;
    eprintln!("OAE Platform GUI: http://127.0.0.1:8765");
    for incoming in listener.incoming() {
        match incoming {
            Ok(mut stream) => {
                let Some(guard) = ActiveConnection::try_acquire() else {
                    let _ = respond(&mut stream, 503, "text/plain", "server busy");
                    continue;
                };
                if let Err(error) =
                    thread::Builder::new()
                        .name("oae-http-client".into())
                        .spawn(move || {
                            let _guard = guard;
                            if let Err(error) = handle(stream) {
                                eprintln!("request error: {error}");
                            }
                        })
                {
                    eprintln!("could not start request worker: {error}");
                }
            }
            Err(error) => eprintln!("connection error: {error}"),
        }
    }
    Ok(())
}

fn handle(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let mut reader = BufReader::new(stream.try_clone()?);

    let request_line = read_bounded_line(&mut reader, MAX_REQUEST_LINE)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "missing request line"))?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    let version = parts.next().unwrap_or("");
    if parts.next().is_some() || target.is_empty() || !matches!(version, "HTTP/1.0" | "HTTP/1.1") {
        return respond(&mut stream, 400, "text/plain", "invalid request line");
    }
    let path = target.split('?').next().unwrap_or("/");

    let mut content_length = None;
    let mut host = None;
    let mut origin = None;
    let mut transfer_encoding = false;
    let mut header_bytes = request_line.len();
    loop {
        let Some(line) = read_bounded_line(&mut reader, MAX_HEADER_LINE)? else {
            return respond(&mut stream, 400, "text/plain", "incomplete headers");
        };
        header_bytes = header_bytes.saturating_add(line.len());
        if header_bytes > MAX_HEADER_BYTES {
            return respond(&mut stream, 431, "text/plain", "headers too large");
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            return respond(&mut stream, 400, "text/plain", "malformed header");
        };
        let value = value.trim();
        if name.eq_ignore_ascii_case("content-length") {
            if content_length.is_some() {
                return respond(&mut stream, 400, "text/plain", "duplicate content-length");
            }
            let Ok(length) = value.parse::<usize>() else {
                return respond(&mut stream, 400, "text/plain", "invalid content-length");
            };
            content_length = Some(length);
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            transfer_encoding = true;
        } else if name.eq_ignore_ascii_case("host") {
            if host.is_some() {
                return respond(&mut stream, 400, "text/plain", "duplicate host header");
            }
            host = Some(value.to_owned());
        } else if name.eq_ignore_ascii_case("origin") {
            if origin.is_some() {
                return respond(&mut stream, 400, "text/plain", "duplicate origin header");
            }
            origin = Some(value.to_owned());
        }
    }

    if transfer_encoding {
        return respond(
            &mut stream,
            400,
            "text/plain",
            "transfer-encoding is not supported",
        );
    }
    if host
        .as_deref()
        .is_some_and(|value| value != "127.0.0.1:8765" && value != "localhost:8765")
        || (version == "HTTP/1.1" && host.is_none())
    {
        return respond(&mut stream, 403, "text/plain", "invalid host");
    }
    if origin
        .as_deref()
        .is_some_and(|value| value != "http://127.0.0.1:8765" && value != "http://localhost:8765")
    {
        return respond(&mut stream, 403, "text/plain", "invalid origin");
    }
    let content_length = content_length.unwrap_or(0);
    if content_length > MAX_BODY {
        return respond(
            &mut stream,
            413,
            "application/json",
            r#"{"error":"request body too large"}"#,
        );
    }

    if method == "POST" && path == "/api/v1" {
        let mut body = vec![0; content_length];
        reader.read_exact(&mut body)?;
        let input = String::from_utf8(body).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "request body must be UTF-8")
        })?;
        return match oae_app_api::dispatch_json(&input) {
            Ok(output) => respond(&mut stream, 200, "application/json; charset=utf-8", &output),
            Err(error) => {
                let output = serde_json::json!({"error": error.to_string()}).to_string();
                respond(&mut stream, 400, "application/json; charset=utf-8", &output)
            }
        };
    }

    if method != "GET" {
        return respond(&mut stream, 405, "text/plain", "method not allowed");
    }

    let (content_type, body) = match path {
        "/" | "/index.html" => ("text/html; charset=utf-8", INDEX),
        "/workbench.js" => ("text/javascript; charset=utf-8", WORKBENCH),
        "/manifest.webmanifest" => ("application/manifest+json", MANIFEST),
        "/sw.js" => ("text/javascript; charset=utf-8", SERVICE_WORKER),
        "/assets/oae-icon.svg" => ("image/svg+xml", ICON),
        "/health" => ("application/json", r#"{"ok":true,"engine":"rust","api":1}"#),
        _ => return respond(&mut stream, 404, "text/plain", "not found"),
    };
    respond(&mut stream, 200, content_type, body)
}

fn read_bounded_line<R: BufRead>(reader: &mut R, limit: usize) -> io::Result<Option<String>> {
    let mut bytes = Vec::new();
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            if bytes.is_empty() {
                return Ok(None);
            }
            break;
        }
        let newline = available.iter().position(|byte| *byte == b'\n');
        let count = newline.map_or(available.len(), |index| index + 1);
        if bytes.len().saturating_add(count) > limit {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "HTTP line too large",
            ));
        }
        bytes.extend_from_slice(&available[..count]);
        reader.consume(count);
        if newline.is_some() {
            break;
        }
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "HTTP line must be UTF-8"))
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &str) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        431 => "Request Header Fields Too Large",
        503 => "Service Unavailable",
        _ => "Error",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn embedded_gui_assets_are_included() {
        assert!(INDEX.contains("OAE Platform"));
        assert!(WORKBENCH.contains("/api/v1"));
        assert!(MANIFEST.contains("OAE Platform"));
        assert!(SERVICE_WORKER.starts_with("const CACHE="));
        assert!(ICON.contains("<svg"));
    }

    #[test]
    fn bounded_line_reader_accepts_complete_line() {
        let mut input = Cursor::new(b"GET / HTTP/1.1\r\nnext".to_vec());
        assert_eq!(
            read_bounded_line(&mut input, 32).unwrap().as_deref(),
            Some("GET / HTTP/1.1\r\n")
        );
    }

    #[test]
    fn bounded_line_reader_rejects_oversized_line() {
        let mut input = Cursor::new(b"123456789\n".to_vec());
        assert_eq!(
            read_bounded_line(&mut input, 8).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn connection_limit_is_enforced() {
        let guards: Vec<_> = (0..MAX_CONNECTIONS)
            .map(|_| ActiveConnection::try_acquire().expect("capacity should remain"))
            .collect();
        assert!(ActiveConnection::try_acquire().is_none());
        drop(guards);
        assert!(ActiveConnection::try_acquire().is_some());
    }
}
