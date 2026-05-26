use use_event_kind::EventKind;

fn main() {
    let kind = EventKind::Started;
    let custom = EventKind::custom("checkpoint");

    assert_eq!(kind.as_str(), "started");
    assert_eq!(custom.as_str(), "checkpoint");
}
