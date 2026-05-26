use use_event_payload::EventPayload;

fn main() {
    let payload = EventPayload::new("rustuse build");

    assert_eq!(*payload.get(), "rustuse build");
}
