use use_event_stream::EventStream;

fn main() {
    let mut stream = EventStream::new();
    stream.push("command.started");

    assert_eq!(stream.iter().next(), Some(&"command.started"));
}
