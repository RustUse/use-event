use use_event_status::EventStatus;

fn main() {
    let status = EventStatus::Handled;

    assert_eq!(status.as_str(), "handled");
    assert!(status.is_terminal());
}
