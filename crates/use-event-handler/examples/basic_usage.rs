use core::convert::Infallible;
use use_event_handler::EventHandler;

fn main() {
    let handler = |event: &str| -> Result<usize, Infallible> { Ok(event.len()) };

    assert_eq!(handler.handle("command.started"), Ok(15));
}
