# DBC engine CI review

This branch is an audit copy of the DBC engine implementation. Run the full Rust CI matrix before merging the corresponding feature branch. The tests must parse all 58 pinned OpenDBC source files and decode the BYD Atto 3 wheel-speed fixture. CI results are software verification only and do not qualify physical VCI or vehicle compatibility.
