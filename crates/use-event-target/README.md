# use-event-target

Lightweight event target primitive for `RustUse`.

## Install

```toml
[dependencies]
use-event-target = "0.1.0"
```

## Example

```rust
use use_event_target::EventTarget;

let target = EventTarget::new("worker");

assert_eq!(target.as_str(), "worker");
assert_eq!(target.to_string(), "worker");
```

## Scope

- Store caller-provided event target text.
- Provide common string conversions and display behavior.
- Support optional envelope target labeling.

## Non-Goals

- No delivery or routing behavior.
- No target registry.
- No transport integration.

## Status

Experimental v0.1.0 primitive.

## License

Licensed under either of the following, at your option:

- Apache License, Version 2.0
- MIT license
