use use_event_dispatch::{DispatchOutcome, DispatchStatus};

fn main() {
    let outcome = DispatchOutcome::dispatched();

    assert_eq!(outcome.status, DispatchStatus::Dispatched);
    assert!(outcome.is_success());
}
