# Contributing

Thank you for helping improve `use-event`.

## Scope

This workspace intentionally stays small and dependency-free. Contributions should keep implementation in focused crates under `crates/` and keep the top-level `use-event` crate as a facade and re-export crate.

## Development

Run the main validation path before opening a pull request:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-features --examples
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## Guidelines

- Do not add runtime dependencies without a clear RustUse maintainer decision.
- Do not add brokers, queues, schedulers, async runtimes, persistence, or framework behavior.
- Prefer focused primitives with direct examples and tests.
- Keep public APIs explicit and conservative for the experimental `0.1.0` line.
