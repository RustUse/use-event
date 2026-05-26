use use_event_id::EventId;

fn main() {
    let id = EventId::new("evt-001");

    assert_eq!(id.as_str(), "evt-001");
}
