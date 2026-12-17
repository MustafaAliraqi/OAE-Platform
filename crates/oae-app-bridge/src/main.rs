#![forbid(unsafe_code)]

use std::io::{self, BufRead, Write};

use serde_json::json;

fn main() {
    if let Err(error) = run() {
        eprintln!("oae-app-bridge: {error}");
        std::process::exit(2);
    }
}

/// Reads one JSON request per line and writes one JSON response per line.
/// The process stays alive so GUI clients can reuse a single engine process.
fn run() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout().lock());

    for line in stdin.lock().lines() {
        let line = line?;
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

#[cfg(test)]
mod tests {
    use serde_json::Value;

    #[test]
    fn bridge_error_is_json_and_does_not_require_a_gui_specific_format() {
        let error = oae_app_api::dispatch_json(r#"{"command":"unknown"}"#).unwrap_err();
        let response = serde_json::json!({ "error": error.to_string() });
        let parsed: Value = serde_json::from_value(response).unwrap();
        assert!(parsed["error"].as_str().is_some());
    }
}
