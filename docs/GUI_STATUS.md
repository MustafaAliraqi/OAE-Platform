# GUI implementation status

## Current mobile GUI increment

The Arabic RTL PWA in `mobile-app/` is a user-interface prototype, not a native Android/iOS application and not a desktop GUI. This increment adds two functional, read-only browser tools to its Firmware workspace:

- **Intel HEX inspection:** parses data, EOF, extended address and start-address records; validates record lengths and checksums; rejects unsupported record types, malformed control records, data after EOF and conflicting overlapping bytes; reports record counts, data byte counts and address range.
- **Binary comparison:** compares two local files, reports differing bytes and size delta, lists the first differing offsets, and computes SHA-256 for each input using Web Crypto.

Files are processed locally in the browser. No file upload, ECU write, firmware compatibility inference, VCI communication or Rust-engine integration is performed.

## Product work still required

- A desktop GUI application and installers for Windows, Linux and macOS.
- Native Android and iOS application shells, signing and store/distribution workflows.
- A versioned application API/IPC bridge from GUI to Rust domain services.
- Real diagnostic workflows connected to the shared Rust engines.
- Device discovery and physical VCI drivers, each validated against named hardware and operating systems.
- Automated browser UI tests, accessibility checks and cross-platform packaging tests.

## Acceptance rule

A GUI feature is marked complete only when its user action has a real implementation, visible success/error states, automated tests, and a documented boundary. A visual placeholder must not be represented as a working diagnostic feature. Simulator, hardware and vehicle evidence must remain distinct.
