# ActivitySmith for Rust

Send Push Notifications, Live Activities, and Lock Screen Widget values to your iPhone from Rust.

- [`activitysmith`](activitysmith): the Rust SDK, for any application
- [`activitysmith-laravel`](activitysmith-laravel): notification channels and test fakes for [Laravel Rust](https://laravel.com/rust)

## Development

```bash
cargo test --workspace
python3 scripts/check_readme.py
```

`spec/openapi.json` is a copy of the [ActivitySmith API contract](https://activitysmith.com/openapi.json). `activitysmith/tests/contract.rs` compares the SDK with it. After you update the copy, the tests fail until the SDK has every new operation and field.

## Releasing

1. Change the version in the crate's `Cargo.toml` and add it to its `CHANGELOG.md`.
2. Push a tag such as `activitysmith-v0.1.1` or `activitysmith-laravel-v0.1.1`. A workflow publishes that crate.
3. When both crates change, wait until the SDK is on crates.io before you tag the Laravel package.

The first version of a new crate needs `cargo publish` from a computer, because crates.io only accepts a workflow after that.
