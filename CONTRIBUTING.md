# Contributing

Thanks for your interest. A few rules to keep the project simple and safe.

## Before opening a PR

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test -p apkdl-core
```

- Business rules live in `crates/core` and need tests. Tauri (`src-tauri`) only orchestrates.
- No shell: external processes are started with an argument list.
- No token may reach a log, error message, or the clipboard without going through `mask_secrets`.
- New UI strings go into `ui/i18n.js` in **Portuguese and English**.

## New apkeep output

When apkeep changes an error message:

1. Save the real output (with tokens removed) in `crates/core/tests/fixtures/<case>.txt`.
2. If it is a new case, add it to `src/bin/fake_apkeep.rs` and to `tests/integration.rs`.
3. Adjust the patterns in `crates/core/src/errors.rs` until the tests pass.

## New provider

Implement the `Provider` trait in `src-tauri/src/provider.rs`. The UI must not know store details.

## Commits and releases

- Small commits with descriptive messages.
- Releases are built by CI from `vX.Y.Z` tags.
