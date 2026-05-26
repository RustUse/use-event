use use_event_source::EventSource;

fn main() {
    let source = EventSource::new("cli");

    assert_eq!(source.as_str(), "cli");
}
