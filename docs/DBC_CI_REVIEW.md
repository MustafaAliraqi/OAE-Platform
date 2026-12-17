# DBC and adapter CI review

This feature branch contains the DBC parser, pinned OpenDBC data catalog, Rust GUI API, native Tauri shell scaffold, Linux SocketCAN adapter and SQLite knowledge schema. CI must pass formatting, Clippy, all 58 DBC parser fixtures, SQLite migrations, and the platform matrix before merge. Physical VCI and vehicle qualification remain separate.

The branch has been formatted by rustfmt after adding the ELM327 and OBDb crates. Re-run the full CI matrix.

ELM327 Clippy findings fixed; rerun quality checks.

Formatted SocketCAN request/response API variants; rerun CI.

Imported missing hardware API traits and device types; rerun quality checks.
