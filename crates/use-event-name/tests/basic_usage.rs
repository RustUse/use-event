use use_event_name::EventName;

#[test]
fn builds_event_name() {
    let name = EventName::new("command.started");

    assert_eq!(name.as_str(), "command.started");
}
