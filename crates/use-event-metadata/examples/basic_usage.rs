use use_event_metadata::EventMetadata;

fn main() {
    let mut metadata = EventMetadata::with_entry("trace_id", "abc");
    metadata.insert("trace_id", "def");

    assert_eq!(metadata.get("trace_id"), Some("def"));
}
