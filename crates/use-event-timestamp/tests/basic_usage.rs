use std::time::SystemTime;
use use_event_timestamp::EventTimestamp;

#[test]
fn builds_event_timestamp() {
    let timestamp = EventTimestamp::from_system_time(SystemTime::UNIX_EPOCH);

    assert_eq!(timestamp.as_system_time(), SystemTime::UNIX_EPOCH);
}
