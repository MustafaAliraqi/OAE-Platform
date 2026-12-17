#![forbid(unsafe_code)]

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const MAX_BODY: usize = 8 * 1024 * 1024;
const INDEX: &str = include_str!("../../../mobile-app/index.html");
const WORKBENCH: &str = include_str!("../../../mobile-app/workbench.js");
const MANIFEST: &str = include_str!("../../../mobile-app/manifest.webmanifest");
const SERVICE_WORKER: &str = include_str!("../../../mobile-app/sw.js");

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8765")?;
    eprintln!("OAE Platform GUI: http://127.0.0.1:8765");
    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(error) = handle(stream) {
                        eprintln!("request error: {error}");
                    }
                });
            }
            Err(error) => eprintln!("connection error: {error}"),
        }
    }
    Ok(())
}

fn handle(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(std::time::Duration::from_secs(15)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts
        .next()
        .unwrap_or("/")
        .split('?')
        .next()
        .unwrap_or("/");
    let mut content_length = 0usize;
    let mut host = String::new();
    let mut origin = String::new();
    let mut header_bytes = request_line.len();

    loop {
        let mut line = String::new();
        let count = reader.read_line(&mut line)?;
        if count == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        header_bytes += count;
        if header_bytes > 16 * 1024 {
            return respond(&mut stream, 431, "text/plain", "headers too large");
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse().unwrap_or(usize::MAX);
            } else if name.eq_ignore_ascii_case("host") {
                host = value.trim().to_owned();
            } else if name.eq_ignore_ascii_case("origin") {
                origin = value.trim().to_owned();
            }
        }
    }

    if host != "127.0.0.1:8765" && host != "localhost:8765" {
        return respond(&mut stream, 403, "text/plain", "invalid host");
    }
    if !origin.is_empty()
        && origin != "http://127.0.0.1:8765"
        && origin != "http://localhost:8765"
    {
        return respond(&mut stream, 403, "text/plain", "invalid origin");
    }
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
            Ok(output) => respond(
                &mut stream,
                200,
                "application/json; charset=utf-8",
                &output,
            ),
            Err(error) => {
                let output = serde_json::json!({"error": error.to_string()}).to_string();
                respond(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &output,
                )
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
        "/health" => ("application/json", r#"{"ok":true,"engine":"rust","api":1}"#),
        _ => return respond(&mut stream, 404, "text/plain", "not found"),
    };
    respond(&mut stream, 200, content_type, body)
}

fn respond(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &str,
) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        431 => "Request Header Fields Too Large",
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

    #[test]
    fn embedded_gui_assets_are_included() {
        assert!(INDEX.contains("OAE Platform"));
        assert!(WORKBENCH.contains("/api/v1"));
        assert!(MANIFEST.contains("OAE Platform"));
        assert!(!SERVICE_WORKER.is_empty());
    }
}
