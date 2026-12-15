use std::{
    collections::{HashMap, VecDeque, hash_map::Entry},
    io::{Read, Write},
    net::TcpListener,
};

#[derive(Debug, PartialEq, Eq)]
pub enum Command<'a> {
    Ping,
    Create(&'a str),
    Push(&'a str, &'a [u8]),
    Pop(&'a str),
    Len(&'a str),
    InvalidArguments,
    Unknown,
    Exit,
}

impl<'a> Command<'a> {
    pub fn execute(&self, broker: &mut Broker) -> Response {
        match self {
            Self::Ping => Response::Pong,
            Self::Unknown => Response::UnknownCommand,
            Self::InvalidArguments => Response::InvalidArguments,
            Self::Create(name) => match broker.create_queue(name) {
                Ok(()) => Response::Ok,
                Err(err) => err.into()
            },
            Self::Push(queue, message) => match broker.push(queue, message) {
                Ok(()) => Response::Ok,
                Err(err) => err.into()
            },
            Self::Pop(queue) => match broker.pop(queue) {
                Ok(Some(message)) => Response::Message(message),
                Ok(None) => Response::Empty,
                Err(err) => err.into(),
            },
            Self::Len(queue) => match broker.len(queue) {
                Ok(len) => Response::Length(len),
                Err(err) => err.into()
            }
            Self::Exit => Response::Exit,
        }
    }
}

impl<'a> From<&'a str> for Command<'a> {
    fn from(value: &'a str) -> Self {
        let value = value
            .strip_suffix("\r\n")
            .or_else(|| value.strip_suffix('\n'))
            .unwrap_or(value);
        let mut parts = value.split_whitespace();

        let command = match parts.next() {
            Some(cmd) if cmd.eq_ignore_ascii_case("PING") => Self::Ping,
            Some(cmd) if cmd.eq_ignore_ascii_case("EXIT") => Self::Exit,
            Some(cmd) if cmd.eq_ignore_ascii_case("CREATE") => {
                match (parts.next(), parts.next()) {
                    (Some(name), None) => Self::Create(name),
                    _ => Self::InvalidArguments,
                }
            },
            Some(cmd) if cmd.eq_ignore_ascii_case("PUSH") => {
                let remaining = &value.trim_start()[cmd.len()..];
                let mut args = remaining.trim_start().splitn(2, char::is_whitespace);

                return match (args.next(), args.next()) {
                    (Some(queue), Some(message)) => {
                        let message = message.trim_start();

                        if message.is_empty() {
                            Self::InvalidArguments
                        } else {
                            Self::Push(queue, message.as_bytes())
                        }
                    },
                    _ => Self::InvalidArguments
                }

            },
            Some(cmd) if cmd.eq_ignore_ascii_case("POP") => {
                match (parts.next(), parts.next()) {
                    (Some(name), None) => Self::Pop(name),
                    _ => Self::InvalidArguments,
                }
            }
            Some(cmd) if cmd.eq_ignore_ascii_case("LEN") => {
                match (parts.next(), parts.next()) {
                    (Some(name), None) => Self::Len(name),
                    _ => Self::InvalidArguments,
                }
            }

            _ => return Self::Unknown,
        };

        if parts.next().is_none() {
            command
        } else {
            Self::InvalidArguments
        }
    }
}

#[derive(Debug)]
pub enum Response {
    Pong,
    UnknownCommand,
    Ok,
    InvalidArguments,
    QueueAlreadyExist,
    QueueNotFound,
    Exit,
    Message(Vec<u8>),
    Empty,
    Length(usize),
}

impl Response {
    fn write_to<W: Write>(
        &self,
        writer: &mut W,
    ) -> std::io::Result<()> {
        match self {
            Self::Pong => writer.write_all(b"PONG\n")?,
            Self::Ok => writer.write_all(b"OK\n")?,
            Self::UnknownCommand => writer.write_all(b"ERR UNKNOWN_COMMAND\n")?,
            Self::InvalidArguments => writer.write_all(b"ERR INVALID_ARGUMENTS\n")?,
            Self::QueueAlreadyExist => writer.write_all(b"ERR QUEUE_ALREADY_EXIST\n")?,
            Self::QueueNotFound => writer.write_all(b"ERR QUEUE_NOT_FOUND\n")?,
            Self::Exit => writer.write_all(b"BYE\n")?,
            Self::Empty => writer.write_all(b"EMPTY\n")?,
            Self::Message(payload) => {
                writer.write_all(b"MSG ")?;
                writer.write_all(payload)?;
                writer.write_all(b"\n")?;
            },
            Self::Length(len) => writeln!(writer, "{}", len)?
        };

        Ok(())
    }
}

impl From<BrokerError> for Response {
    fn from(value: BrokerError) -> Self {
        match value {
            BrokerError::QueueAlreadyExist => Self::QueueAlreadyExist,
            BrokerError::QueueNotFound => Self::QueueNotFound,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum BrokerError {
    QueueAlreadyExist,
    QueueNotFound,
}

pub struct Broker {
    queues: HashMap<String, VecDeque<Vec<u8>>>,
}

impl Broker {
    pub fn new() -> Self {
        Self {
            queues: HashMap::new(),
        }
    }

    pub fn create_queue(&mut self, name: &str) -> Result<(), BrokerError> {
        match self.queues.entry(name.to_owned()) {
            Entry::Occupied(_) => Err(BrokerError::QueueAlreadyExist),
            Entry::Vacant(entry) => {
                entry.insert(VecDeque::new());
                Ok(())
            }
        }
    }

    pub fn push(&mut self, queue: &str, message: &[u8]) -> Result<(), BrokerError> {
        let queue = self.queues.get_mut(queue).ok_or(BrokerError::QueueNotFound)?;

        queue.push_back(message.to_vec());

        Ok(())
    }

    pub fn pop(&mut self, queue: &str) -> Result<Option<Vec<u8>>, BrokerError> {
        let queue = self.queues.get_mut(queue).ok_or(BrokerError::QueueNotFound)?;
        
        Ok(queue.pop_front())
    }
    
    pub fn len(&self, queue: &str) -> Result<usize, BrokerError> {
        let queue = self.queues.get(queue).ok_or(BrokerError::QueueNotFound)?;

        Ok(queue.len())
    }
}

impl Default for Broker {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379")?;

    let mut buffer = [0u8; 4096];
    let mut broker = Broker::new();
    
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("Accepted client from: {:?}", stream.peer_addr());
                let mut pending = Vec::<u8>::new();

                'connection: loop {
                    let byte_reads = stream.read(&mut buffer)?;
                    if byte_reads == 0 {
                        break;
                    }
                    pending.extend_from_slice(&buffer[..byte_reads]);

                    while let Some(pos) = pending.iter().position(|&byte| byte == b'\n') {
                        let response = handle_command(&mut broker, &pending[..=pos]);
                        response.write_to(&mut stream)?;
                        if matches!(response, Response::Exit) {
                            break 'connection;
                        }

                        pending.drain(..=pos);
                    }
                }

                println!("Client Disconnected")
            }
            Err(err) => eprintln!("Failed to accept client connect: {}", err),
        }
    }

    Ok(())
}

fn handle_command(broker: &mut Broker, cmd: &[u8]) -> Response {
    let cmd = Command::from(str::from_utf8(cmd).unwrap_or("unknown"));

    cmd.execute(broker)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FailingWriter;

    impl Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
            let error = std::io::Error::new(std::io::ErrorKind::BrokenPipe, "simulated write failure");
            Err(error)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    struct PartialWriter {
        buffer: Vec<u8>,
        max_bytes_per_write: usize,
    }

    impl Write for PartialWriter {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            let n = buf.len().min(self.max_bytes_per_write);
            self.buffer.extend_from_slice(&buf[..n]);

            Ok(n)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    struct FailAfterWriter {
        buffer: Vec<u8>,
        max_bytes_per_write: usize,
        fail_after: usize,
    }

    impl Write for FailAfterWriter {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            if self.buffer.len() >= self.fail_after {
                return Err(std::io::Error::new(std::io::ErrorKind::BrokenPipe, "simulated write failure"));
            }

            let remaining = self.fail_after - self.buffer.len();
            let n = buf.len().min(self.max_bytes_per_write).min(remaining);
            self.buffer.extend_from_slice(&buf[..n]);

            Ok(n)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn test_create_queue() {
        let mut broker = Broker::new();
        assert_eq!(broker.create_queue("orders"), Ok(()));
        assert!(broker.queues.contains_key("orders"));
    }

    #[test]
    fn test_new_queue_is_empty() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        assert!(broker.queues.get("orders").unwrap().is_empty());
    }

    #[test]
    fn test_create_multiple_queue() {
        let mut broker = Broker::new();
        assert_eq!(broker.create_queue("orders"), Ok(()));
        assert_eq!(broker.create_queue("payments"), Ok(()));
        assert_eq!(broker.queues.len(), 2);
        assert!(broker.queues.contains_key("orders"));
        assert!(broker.queues.contains_key("payments"));
    }

    #[test]
    fn test_duplicate_create_queue() {
        let mut broker = Broker::new();
        assert_eq!(broker.create_queue("orders"), Ok(()));
        assert!(broker.queues.contains_key("orders"));
        assert_eq!(
            broker.create_queue("orders"),
            Err(BrokerError::QueueAlreadyExist)
        );
    }

    #[test]
    fn test_parser_ping() {
        assert_eq!(Command::from("PING"), Command::Ping);
        assert_eq!(Command::from("pInG"), Command::Ping);
        assert_eq!(Command::from("PING\r\n"), Command::Ping);
        assert_eq!(Command::from("ping"), Command::Ping);
        assert_eq!(Command::from("PING orders"), Command::InvalidArguments);
    }

    #[test]
    fn test_parser_create() {
        assert_eq!(Command::from("CREATE orders"), Command::Create("orders"));
        assert_eq!(Command::from("create orders"), Command::Create("orders"));
        assert_eq!(Command::from("CREATE\torders"), Command::Create("orders"));
        assert_eq!(Command::from("CREATE"), Command::InvalidArguments);
        assert_eq!(Command::from("CREATE orders payments"), Command::InvalidArguments);
    }

    #[test]
    fn test_parser_exit() {
        assert_eq!(Command::from("EXIT"), Command::Exit);
        assert_eq!(Command::from("exit"), Command::Exit);
        assert_eq!(Command::from("EXIT orders"), Command::InvalidArguments);
    }

    #[test]
    fn test_parser_unknown() {
        assert_eq!(Command::from("HELLO"), Command::Unknown);
        assert_eq!(Command::from(""), Command::Unknown);
    }

    #[test]
    fn test_push_message() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        broker.push("orders", b"order-001").unwrap();

        let queue = broker.queues.get("orders").unwrap();
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.front().unwrap(), b"order-001");
    }

    #[test]
    fn test_push_queue_not_found() {
        let mut broker = Broker::new();
        assert_eq!(broker.push("orders", b"order-001"), Err(BrokerError::QueueNotFound));
        assert!(broker.queues.is_empty());
    }

    #[test]
    fn test_push_multiple_messages() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        broker.push("orders", b"order-001").unwrap();
        broker.push("orders", b"order-002").unwrap();
        broker.push("orders", b"order-003").unwrap();

        let queue = broker.queues.get("orders").unwrap();

        assert_eq!(queue.len(), 3);
        assert_eq!(queue[0], b"order-001");
        assert_eq!(queue[1], b"order-002");
        assert_eq!(queue[2], b"order-003");
    }

    #[test]
    fn test_push_queue_isolation() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();
        broker.create_queue("payments").unwrap();

        broker.push("orders", b"order-001").unwrap();
        
        let order_queue = broker.queues.get("orders").unwrap();
        let payment_queue = broker.queues.get("payments").unwrap();

        assert_eq!(order_queue.len(), 1);
        assert!(payment_queue.is_empty());
    }

    #[test]
    fn test_push_message_ownership() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        {
            let message = String::from("order-001");

            broker.push("orders", message.as_bytes()).unwrap();
        }

        let queue = broker.queues.get("orders").unwrap();
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0], b"order-001");
    }

    #[test]
    fn test_parser_push() {
        assert_eq!(Command::from("PUSH orders hello world"), Command::Push("orders", b"hello world"));
        assert_eq!(Command::from("push orders hello world"), Command::Push("orders", b"hello world"));
    }

    #[test]
    fn test_parser_push_whitespace() {
        assert_eq!(Command::from("PUSH  orders  hello"), Command::Push("orders", b"hello"));
        assert_eq!(Command::from("PUSH orders hello  world"), Command::Push("orders", b"hello  world"));
        assert_eq!(Command::from("PUSH orders hello   "), Command::Push("orders", b"hello   "));
        assert_eq!(Command::from("PUSH orders hello\r\n"), Command::Push("orders", b"hello"));
        assert_eq!(Command::from("PUSH orders hello\n"), Command::Push("orders", b"hello"));
        assert_eq!(Command::from("PUSH\torders\thello"), Command::Push("orders", b"hello"));
    }

    #[test]
    fn test_parser_push_invalid_arguments() {
        assert_eq!(Command::from("PUSH"), Command::InvalidArguments);
        assert_eq!(Command::from("PUSH orders"), Command::InvalidArguments);
        assert_eq!(Command::from("PUSH orders\n"), Command::InvalidArguments);
        assert_eq!(Command::from("PUSH orders   "), Command::InvalidArguments);
        assert_eq!(Command::from("PUSH orders   \r\n"), Command::InvalidArguments);
        assert_eq!(Command::from("PUSH orders\t"), Command::InvalidArguments);
    }

    #[test]
    fn test_pop_message() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        broker.push("orders", b"order-001").unwrap();

        assert_eq!(broker.pop("orders"), Ok(Some(b"order-001".to_vec())));
        let queue = broker.queues.get("orders").unwrap();
        assert!(queue.is_empty());
    }

    #[test]
    fn test_pop_empty_queue() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        assert_eq!(broker.pop("orders"), Ok(None));
    }

    #[test]
    fn test_pop_queue_not_found() {
        let mut broker = Broker::new();

        assert_eq!(broker.pop("orders"), Err(BrokerError::QueueNotFound));
    }

    #[test]
    fn test_pop_fifo() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        broker.push("orders", b"order-001").unwrap();
        broker.push("orders", b"order-002").unwrap();
        broker.push("orders", b"order-003").unwrap();

        assert_eq!(broker.pop("orders"), Ok(Some(b"order-001".to_vec())));
        assert_eq!(broker.pop("orders"), Ok(Some(b"order-002".to_vec())));
        assert_eq!(broker.pop("orders"), Ok(Some(b"order-003".to_vec())));
        assert_eq!(broker.pop("orders"), Ok(None));
    }
    
    #[test]
    fn test_pop_queue_isolation() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();
        broker.create_queue("payments").unwrap();

        broker.push("orders", b"order-001").unwrap();
        broker.push("payments", b"payments-001").unwrap();

        assert_eq!(broker.pop("orders"), Ok(Some(b"order-001".to_vec())));
        assert_eq!(broker.pop("orders"), Ok(None));
        assert_eq!(broker.pop("payments"), Ok(Some(b"payments-001".to_vec())));
        assert_eq!(broker.pop("payments"), Ok(None));
    }

    #[test]
    fn test_response_pong() {
        let mut buffer = Vec::<u8>::new();

        Response::Pong.write_to(&mut buffer).unwrap();

        assert_eq!(buffer, b"PONG\n");
    }

    #[test]
    fn test_response_ok() {
        let mut buffer = Vec::<u8>::new();

        Response::Ok.write_to(&mut buffer).unwrap();

        assert_eq!(buffer, b"OK\n");
    }

    #[test]
    fn test_response_empty() {
        let mut buffer = Vec::<u8>::new();

        Response::Empty.write_to(&mut buffer).unwrap();

        assert_eq!(buffer, b"EMPTY\n");
    }

    #[test]
    fn test_response_message() {
        let mut buffer = Vec::<u8>::new();

        Response::Message(b"hello".to_vec()).write_to(&mut buffer).unwrap();

        assert_eq!(buffer, b"MSG hello\n");
    }

    #[test]
    fn test_response_message_whitespace() {
        let mut buffer = Vec::<u8>::new();

        Response::Message(b"hello   ".to_vec()).write_to(&mut buffer).unwrap();

        assert_eq!(buffer, b"MSG hello   \n");
    }

    #[test]
    fn test_response_queue_not_found() {
        let mut buffer = Vec::<u8>::new();

        Response::QueueNotFound.write_to(&mut buffer).unwrap();

        assert_eq!(buffer, b"ERR QUEUE_NOT_FOUND\n");
    }

    #[test]
    fn test_response_exit() {
        let mut buffer = Vec::<u8>::new();

        Response::Exit.write_to(&mut buffer).unwrap();

        assert_eq!(buffer, b"BYE\n");
    }

    #[test]
    fn test_response_write_failure() {
        let mut writer = FailingWriter;

        let result = Response::Pong.write_to(&mut writer);

        // Assert that result contains an error.
        // Assert that the error kind is BrokenPipe.
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn test_response_partial_write() {
        let mut writer = PartialWriter {
            buffer: Vec::new(),
            max_bytes_per_write: 2,
        };

        Response::Pong.write_to(&mut writer).unwrap();

        assert_eq!(writer.buffer, b"PONG\n");
    }

    #[test]
    fn test_response_partial_write_message() {
        let mut writer = PartialWriter {
            buffer: Vec::new(),
            max_bytes_per_write: 2,
        };

        Response::Message(b"hello world".to_vec()).write_to(&mut writer).unwrap();

        assert_eq!(writer.buffer, b"MSG hello world\n");
    }

    #[test]
    fn test_response_zero_byte_write() {
        let mut writer = PartialWriter {
            buffer: Vec::new(),
            max_bytes_per_write: 0,
        };

        let result = Response::Pong.write_to(&mut writer);

        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::WriteZero);
        assert!(writer.buffer.is_empty());
    }

    #[test]
    fn test_response_fail_after_partial_write() {
        let mut writer = FailAfterWriter {
            buffer: Vec::new(),
            max_bytes_per_write: 2,
            fail_after: 5,
        };

        let result = Response::Message(b"hello world".to_vec()).write_to(&mut writer);

        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::BrokenPipe);
        assert_eq!(writer.buffer, b"MSG h");
    }

    #[test]
    fn test_parser_pop() {
        assert_eq!(Command::from("POP orders"), Command::Pop("orders"));
        assert_eq!(Command::from("pop orders"), Command::Pop("orders"));
        assert_eq!(Command::from("PoP orders"), Command::Pop("orders"));
        assert_eq!(Command::from("POP\torders"), Command::Pop("orders"));
        assert_eq!(Command::from("POP orders\r\n"), Command::Pop("orders"));
        assert_eq!(
            Command::from("PoP Orders"),
            Command::Pop("Orders")
        );
        assert_eq!(Command::from("POP"), Command::InvalidArguments);
        assert_eq!(Command::from("POP orders payment"), Command::InvalidArguments);
    }

    #[test]
    fn test_len_empty_queue() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        assert_eq!(broker.len("orders"), Ok(0));
    }

    #[test]
    fn test_len_queue_not_found() {
        let broker = Broker::new();

        assert_eq!(broker.len("orders"), Err(BrokerError::QueueNotFound));
    }

    #[test]
    fn test_len_after_push() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        broker.push("orders", b"hello").unwrap();
        broker.push("orders", b"world").unwrap();
        broker.push("orders", b"rust").unwrap();

        assert_eq!(broker.len("orders"), Ok(3));
    }

    #[test]
    fn test_len_after_pop() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();

        broker.push("orders", b"hello").unwrap();
        broker.push("orders", b"world").unwrap();

        broker.pop("orders").unwrap();

        assert_eq!(broker.len("orders"), Ok(1));
    }

    #[test]
    fn test_len_queue_isolation() {
        let mut broker = Broker::new();
        broker.create_queue("orders").unwrap();
        broker.create_queue("payments").unwrap();

        broker.push("orders", b"hello").unwrap();
        broker.push("orders", b"world").unwrap();

        broker.pop("orders").unwrap();

        assert_eq!(broker.len("orders"), Ok(1));
        assert_eq!(broker.len("payments"), Ok(0));
    }

    #[test]
    fn test_parser_len() {
        assert_eq!(Command::from("LEN orders"), Command::Len("orders"));
        assert_eq!(Command::from("len orders"), Command::Len("orders"));
        assert_eq!(Command::from("lEn orders"), Command::Len("orders"));
        assert_eq!(Command::from("LEN\torders"), Command::Len("orders"));
        assert_eq!(
            Command::from("LEN Orders"),
            Command::Len("Orders")
        );

        assert_eq!(
            Command::from("LEN orders\r\n"),
            Command::Len("orders")
        );
        assert_eq!(Command::from("LEN"), Command::InvalidArguments);
        assert_eq!(Command::from("LEN orders payments"), Command::InvalidArguments);
    }

    #[test]
    fn test_response_length_zero() {
        let mut buffer = Vec::<u8>::new();

        Response::Length(0).write_to(&mut buffer).unwrap();

        assert_eq!(buffer, b"0\n");
    }

    #[test]
    fn test_response_length() {
        let mut buffer = Vec::<u8>::new();

        Response::Length(123).write_to(&mut buffer).unwrap();

        assert_eq!(buffer, b"123\n");
    }

    #[test]
    fn test_response_length_max() {
        let mut buffer = Vec::<u8>::new();

        Response::Length(usize::MAX).write_to(&mut buffer).unwrap();

        let expected = format!("{}\n", usize::MAX);
        assert_eq!(buffer, expected.as_bytes());
    }
}
