# Contributing

Thanks for helping build OAE Platform.

## Before contributing

- Read the architecture, safety, protocol and hardware support documents.
- Open an issue before large architectural changes.
- Do not submit proprietary firmware, paid definitions, private VINs, credentials, or vendor SDKs without redistribution rights.
- Keep claims of support tied to reproducible evidence.

## Development

- Use stable Rust.
- Format with cargo fmt --all.
- Run cargo test --workspace.
- Run cargo clippy --workspace --all-targets -- -D warnings.
- Add tests for protocol edge cases, malformed input, timeouts and error paths.
- Keep physical I/O behind adapter interfaces.
- Do not add physical write operations without a separate safety design review.

## Pull requests

Describe scope, compatibility impact, tests run, hardware used (if any), and known limitations. Mark simulator-only results as simulated.
