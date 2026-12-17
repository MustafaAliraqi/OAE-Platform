# GUI-to-engine bridge

## Local desktop IPC

The `oae-app-bridge` executable exposes the shared Rust application API over
newline-delimited JSON (NDJSON). A GUI launches one bridge process and keeps
its stdin/stdout pipes open:

- Send one API v1 request as one JSON line.
- Read exactly one JSON response line for each non-empty request line.
- A request error is returned as JSON: `{"error":"..."}`; it does not terminate
  the bridge process.
- Standard output is reserved for protocol messages. Diagnostics go to stderr.
- Empty input lines are ignored; EOF exits cleanly.

Run it from the repository root:

```sh
cargo run -p oae-app-bridge
```

Example request:

```json
{"command":"get_status"}
```

The response currently reports read-only experimental mode and explicitly
reports that physical VCI access and ECU programming are unavailable.

## Client integration contract

Desktop GUI code should manage the child process lifecycle, serialize requests,
match responses to requests in FIFO order, surface errors, and restart a crashed
bridge without silently replaying non-idempotent operations. API v1 currently
contains only read-only commands.

Android and iOS must not assume desktop stdin/stdout IPC is available. Their
native targets need a platform-specific Rust FFI/JNI bridge with explicit
lifecycle and permission handling. This crate is a desktop integration
foundation, not proof that native mobile GUIs are connected.

## Safety boundary

The bridge does not add physical transport drivers, OEM definitions, vehicle
profiles, security access, ECU coding or firmware programming. It only exposes
commands implemented by `oae-app-api`.
