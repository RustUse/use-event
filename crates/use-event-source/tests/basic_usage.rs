use use_event_source::EventSource;

#[test]
fn builds_event_source() {
    let source = EventSource::new("cli");

    assert_eq!(source.as_str(), "cli");
}
