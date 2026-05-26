use use_event_log::EventLog;

#[test]
fn appends_event_log_entries() {
    let mut log = EventLog::new();
    log.append("command.started");

    assert_eq!(log.entries(), ["command.started"]);
    assert_eq!(log.last(), Some(&"command.started"));
}
