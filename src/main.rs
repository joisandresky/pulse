use std::{
    collections::{HashMap, VecDeque, hash_map::Entry},
    io::{Read, Write},
    net::TcpListener,
};

#[derive(Debug, PartialEq, Eq)]
pub enum Command<'a> {
    Ping,
    Create(&'a str),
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
            Self::Exit => Response::Exit,
        }
    }
}

impl<'a> From<&'a str> for Command<'a> {
    fn from(value: &'a str) -> Self {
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
    QueueAlreadyExist,
    InvalidArguments,
    Exit,
}

impl Response {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "OK\n",
            Self::QueueAlreadyExist => "ERR QUEUE_ALREADY_EXIST\n",
            Self::Pong => "PONG\n",
            Self::UnknownCommand => "ERR UNKNOWN_COMMAND\n",
            Self::InvalidArguments => "ERR INVALID_ARGUMENTS\n",
            Self::Exit => "BYE\n"
        }
    }
}

impl std::fmt::Display for Response {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<BrokerError> for Response {
    fn from(value: BrokerError) -> Self {
        match value {
            BrokerError::QueueAlreadyExist => Self::QueueAlreadyExist
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum BrokerError {
    QueueAlreadyExist,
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
                        stream.write_all(response.as_str().as_bytes())?;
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
}
