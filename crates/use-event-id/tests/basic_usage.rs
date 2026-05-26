use use_event_id::EventId;

#[test]
fn builds_event_id() {
    let id = EventId::new("evt-001");

    assert_eq!(id.as_str(), "evt-001");
}
