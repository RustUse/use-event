use use_event_payload::EventPayload;

#[test]
fn wraps_event_payload() {
    let payload = EventPayload::new("rustuse build");

    assert_eq!(payload.into_inner(), "rustuse build");
}
