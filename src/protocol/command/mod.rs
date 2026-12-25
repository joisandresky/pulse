use super::response::Response;
use crate::Broker;

#[derive(Debug, PartialEq, Eq)]
pub enum Command<'a> {
    Ping,
    Create(&'a str),
    Push(&'a str, &'a [u8]),
    Pop(&'a str),
    Len(&'a str),
    Delete(&'a str),
    Queues,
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
                Err(err) => err.into(),
            },
            Self::Push(queue, message) => match broker.push(queue, message) {
                Ok(()) => Response::Ok,
                Err(err) => err.into(),
            },
            Self::Pop(queue) => match broker.pop(queue) {
                Ok(Some(message)) => Response::Message(message),
                Ok(None) => Response::Empty,
                Err(err) => err.into(),
            },
            Self::Len(queue) => match broker.len(queue) {
                Ok(len) => Response::Length(len),
                Err(err) => err.into(),
            },
            Self::Delete(queue) => match broker.delete_queue(queue) {
                Ok(()) => Response::Ok,
                Err(err) => err.into(),
            },
            Self::Exit => Response::Exit,
            Self::Queues => Response::Queues(broker.queues().map(str::to_owned).collect()),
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
            Some(cmd) if cmd.eq_ignore_ascii_case("CREATE") => match (parts.next(), parts.next()) {
                (Some(name), None) => Self::Create(name),
                _ => Self::InvalidArguments,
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
                    }
                    _ => Self::InvalidArguments,
                };
            }
            Some(cmd) if cmd.eq_ignore_ascii_case("POP") => match (parts.next(), parts.next()) {
                (Some(name), None) => Self::Pop(name),
                _ => Self::InvalidArguments,
            },
            Some(cmd) if cmd.eq_ignore_ascii_case("LEN") => match (parts.next(), parts.next()) {
                (Some(name), None) => Self::Len(name),
                _ => Self::InvalidArguments,
            },
            Some(cmd) if cmd.eq_ignore_ascii_case("DELETE") => match (parts.next(), parts.next()) {
                (Some(name), None) => Self::Delete(name),
                _ => Self::InvalidArguments,
            },
            Some(cmd) if cmd.eq_ignore_ascii_case("QUEUES") => Self::Queues,

            _ => return Self::Unknown,
        };

        if parts.next().is_none() {
            command
        } else {
            Self::InvalidArguments
        }
    }
}

#[cfg(test)]
mod tests;
