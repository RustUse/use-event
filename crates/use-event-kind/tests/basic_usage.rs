use use_event_kind::EventKind;

#[test]
fn uses_event_kind_labels() {
    assert_eq!(EventKind::Started.as_str(), "started");
    assert_eq!(EventKind::custom("checkpoint").to_string(), "checkpoint");
}
