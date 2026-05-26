# RustUse Event Crate Template

Use this checklist when adding or expanding a focused `use-event` crate.

## Layout

```text
crates/use-event-example/
  Cargo.toml
  README.md
  examples/
    basic_usage.rs
  src/
    lib.rs
  tests/
    basic_usage.rs
```

## Cargo

- Inherit version, edition, license, repository, homepage, authors, and rust version from the workspace.
- Set `publish = true` for focused crates that are part of the release wave.
- Add `documentation = "https://docs.rs/<crate>"` and docs.rs `all-features = true`.
- Use `[lints] workspace = true`.
- Give examples and integration tests unique target names in `Cargo.toml`.

## Code

- Add `#![forbid(unsafe_code)]` and `#![doc = include_str!("../README.md")]`.
- Keep constructors infallible unless the crate explicitly documents a validation policy.
- Keep event types primitive and dependency-free.
- Add unit tests for public behavior and one integration test for intended usage.

## Non-Goals

Focused crates should not add event framework behavior, async runtimes, queues, schedulers, brokers, persistence, serialization, UUID generation, or clock policy beyond `SystemTime` wrapping.
