use use_event_metadata::EventMetadata;

#[test]
fn manages_event_metadata() {
    let mut metadata = EventMetadata::with_entry("trace_id", "abc");
    metadata.insert("source", "cli");

    assert_eq!(metadata.get("source"), Some("cli"));
    assert_eq!(metadata.len(), 2);
}
