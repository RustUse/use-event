use use_event_name::EventName;

fn main() {
    let name = EventName::new("command.started");

    assert_eq!(name.as_str(), "command.started");
}
