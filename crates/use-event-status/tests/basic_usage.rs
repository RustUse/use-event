use use_event_status::EventStatus;

#[test]
fn uses_event_status_helpers() {
    assert!(EventStatus::Handled.is_terminal());
    assert!(EventStatus::Failed.is_failure());
}
