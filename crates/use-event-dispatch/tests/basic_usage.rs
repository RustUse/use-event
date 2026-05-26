use use_event_dispatch::{DispatchOutcome, DispatchStatus};

#[test]
fn builds_dispatch_outcome() {
    let outcome = DispatchOutcome::failed("handler error");

    assert_eq!(outcome.status, DispatchStatus::Failed);
    assert_eq!(outcome.message.as_deref(), Some("handler error"));
    assert!(!outcome.is_success());
}
