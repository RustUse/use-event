use use_event_target::EventTarget;

fn main() {
    let target = EventTarget::new("worker");

    assert_eq!(target.as_str(), "worker");
}
