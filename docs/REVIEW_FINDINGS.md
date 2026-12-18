# OAE Platform engineering review — 2026-12-19

## Scope

This review is a source-level review of the current repository and the GitHub Actions results visible for the exact commits. It is not a hardware qualification, OEM conformance assessment, or claim that every line of the repository has been independently audited.

## Changes landed on main in PR #22

- Bounded HTTP request-line/header parsing, rejected ambiguous request framing, added I/O timeouts and capped concurrent local connections.
- Bounded JSON-line input in the GUI bridge.
- Corrected UDS suppress-positive-response handling so a negative response is still surfaced instead of returning immediately.
- Added focused regression tests.

The PR #22 merge commit (d64e752ed23e6a8480fb50d364178d6167ac9e20) has a successful Android APK workflow. Its Rust CI run passed the Rust 1.85 MSRV job, but all three stable OS jobs stopped at cargo fmt --all -- --check. The failure was formatting-only in crates/oae-app-server/src/main.rs; Clippy, tests and builds were skipped in those jobs. Do not describe the full Rust CI as passing.

## Follow-up fixes in review/phase-completion

### ELM327 response bound

The serial reader previously checked for the > prompt before enforcing the 16 KiB response cap. A single oversized read containing the prompt could therefore bypass the cap. The reader now checks the accumulated size before accepting the prompt. Regression tests cover an oversized prompt-terminated chunk and the exact-size boundary.

### DBC input validation

DBC signal parsing now rejects bit lengths outside 1..=64 and non-finite factor/offset/minimum/maximum values. It preserves upstream min/max metadata verbatim because some source DBC files contain inverted or placeholder ranges; those values must not be silently rewritten or treated as trustworthy limits. Decoding rejects non-finite physical results. Regression tests cover zero/oversized bit lengths, NaN/infinity, upstream range preservation and physical-value overflow.

### Hex input allocation

The GUI API's hex decoder previously materialized a vector of (input offset, byte) tuples before decoding, causing a large intermediate allocation for a size-limited text payload. It now decodes directly from the input stream, tracks only the pending high nibble, and enforces the binary output limit while decoding. Regression tests cover separators and the maximum decoded size.

### Binary comparison memory bound

The API previously materialized every changed region. Alternating-byte inputs can create millions of tiny regions from otherwise size-limited files. The firmware layer now exposes a bounded comparison that caps returned regions while still counting every differing byte; the GUI API caps the returned list at 4,096 and reports when it was truncated. The UI now explains the truncation instead of presenting a partial list as complete. Regression tests cover the cap and full differing-byte count.

### Formatting

The HTTP server formatting reported by the failed Rust CI job has been corrected on this review branch. The branch must still pass the full CI matrix before the fix can be called verified.

## Remaining engineering findings

1. HTTP server: current local server is a deliberately small HTTP/1.x implementation. Keep it loopback-only. It rejects Transfer-Encoding rather than implementing chunked request bodies. If the protocol surface grows, replace it with a maintained HTTP server crate rather than extending a custom parser.
2. ELM327: this is a serial OBD-II request/response path, not a raw CAN/J2534 adapter. Adapter identity and capabilities remain unverified until a physical adapter is tested. No claim should be made based only on a serial port name.
3. SocketCAN: listen_only in the current adapter is a software transmit guard for this socket. It does not configure the Linux CAN controller into kernel/device listen-only mode. Interface bitrate and controller state remain OS/admin responsibilities.
4. ISO-TP: current implementation is Classical CAN normal addressing. CAN FD, alternate addressing, capture/replay and hardware conformance remain separate work.
5. UDS: current service coverage is intentionally narrow. It does not provide a full OEM DID catalogue, security access, coding, adaptation or programming.
6. Knowledge store: SQLite currently provides a versioned schema and immutable source/evidence rows. It is not yet a complete vehicle/ECU profile repository with signed packages, review workflow, revocation or exact-variant evidence matching.
7. Vehicle data: OpenDBC model labels and DBC signal definitions are not evidence of OAE diagnostic or programming compatibility.
8. Firmware: Intel HEX inspection and binary comparison are read-only tools. They do not infer memory maps or authorize firmware compatibility.
9. GUI: API responses should remain explicit about synthetic, unknown and unsupported results. Never turn missing data into guessed vehicle support.
10. Plugin boundary: manifest validation is not a runtime sandbox. No untrusted plugin should execute until runtime permissions, resource limits, isolation and signature/provenance checks are enforced.

## Required next gates

- Run cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace, release builds and the native-shell checks on Linux, Windows and macOS.
- Keep Rust 1.85 MSRV checks mandatory.
- Add fuzz/property tests for DBC, Intel HEX, UDS, ISO-TP and imported JSON before accepting untrusted external data at scale.
- Add dependency license inventory, SBOM and advisory policy before public stable releases.
- Record named VCI model, firmware, driver, ECU hardware/software identity and repeatable bench procedure before making any hardware/vehicle support claim.
- Keep all ECU write/programming operations disabled until an independently reviewed, exact-variant safety case and recovery evidence exist.

## Evidence rule

A green build is evidence of software build/test behavior on that commit and runner. It is not proof of physical adapter operation, vehicle compatibility, ECU safety or OEM validation.
