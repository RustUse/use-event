use use_event_target::EventTarget;

#[test]
fn builds_event_target() {
    let target = EventTarget::new("worker");

    assert_eq!(target.as_str(), "worker");
}
