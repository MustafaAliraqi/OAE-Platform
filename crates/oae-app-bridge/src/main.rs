#![forbid(unsafe_code)]

use std::io::{self, BufRead, Write};

use serde_json::json;

const MAX_REQUEST_LINE_BYTES: usize = 20 * 1024 * 1024;

fn main() {
    if let Err(error) = run() {
        eprintln!("oae-app-bridge: {error}");
        std::process::exit(2);
    }
}

/// Reads one bounded JSON request per line and writes one JSON response per line.
/// The process stays alive so GUI clients can reuse a single engine process.
fn run() -> io::Result<()> {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut stdout = io::BufWriter::new(io::stdout().lock());

    while let Some(line) = read_bounded_line(&mut input, MAX_REQUEST_LINE_BYTES)? {
        if line.trim().is_empty() {
            continue;
        }

        let response = match oae_app_api::dispatch_json(&line) {
            Ok(response) => response,
            Err(error) => json!({ "error": error.to_string() }).to_string(),
        };

        writeln!(stdout, "{response}")?;
        stdout.flush()?;
    }

    Ok(())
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
                "JSON request line exceeds the configured size limit",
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
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "request line must be UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn bridge_error_is_json_and_does_not_require_a_gui_specific_format() {
        let error = oae_app_api::dispatch_json(r#"{"command":"unknown"}"#).unwrap_err();
        let response = serde_json::json!({ "error": error.to_string() });
        let parsed: serde_json::Value = serde_json::from_value(response).unwrap();
        assert!(parsed["error"].as_str().is_some());
    }

    #[test]
    fn bounded_reader_accepts_a_json_line() {
        let mut input = Cursor::new(b"{\"command\":\"get_status\"}\n".to_vec());
        assert_eq!(
            read_bounded_line(&mut input, 64).unwrap().as_deref(),
            Some("{\"command\":\"get_status\"}\n")
        );
    }

    #[test]
    fn bounded_reader_rejects_oversized_input() {
        let mut input = Cursor::new(b"123456789\n".to_vec());
        assert_eq!(
            read_bounded_line(&mut input, 8).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
