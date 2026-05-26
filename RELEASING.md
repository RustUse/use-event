# Releasing use-event

`use-event` uses a focused-crate-first release order. Publish focused crates first, wait for crates.io index propagation, then publish the facade crate.

## First Publish Order

1. `use-event-id`
2. `use-event-name`
3. `use-event-kind`
4. `use-event-status`
5. `use-event-source`
6. `use-event-target`
7. `use-event-payload`
8. `use-event-metadata`
9. `use-event-timestamp`
10. `use-event-handler`
11. `use-event-dispatch`
12. `use-event-stream`
13. `use-event-log`
14. `use-event-envelope`
15. `use-event`

## Validation

```sh
cargo fmt --all -- --check
cargo check --workspace --all-features --examples
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
cargo doc --workspace --all-features --no-deps
```

## Dry Runs

```sh
make publish-dry-run-focused
make publish-dry-run-facade
```

The facade dry run can fail before focused crates are published and visible on crates.io because Cargo verifies versioned sibling dependencies through the registry during packaging.
