use std::io::Write;

use crate::broker::BrokerError;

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
    Queues(Vec<String>),
    FrameTooLarge,
    MessageTooLarge,
}

impl Response {
    pub fn write_to<W: Write>(&self, writer: &mut W) -> std::io::Result<()> {
        match self {
            Self::Pong => writer.write_all(b"PONG\n")?,
            Self::Ok => writer.write_all(b"OK\n")?,
            Self::UnknownCommand => writer.write_all(b"ERR UNKNOWN_COMMAND\n")?,
            Self::InvalidArguments => writer.write_all(b"ERR INVALID_ARGUMENTS\n")?,
            Self::QueueAlreadyExist => writer.write_all(b"ERR QUEUE_ALREADY_EXIST\n")?,
            Self::QueueNotFound => writer.write_all(b"ERR QUEUE_NOT_FOUND\n")?,
            Self::FrameTooLarge => writer.write_all(b"ERR FRAME_TOO_LARGE\n")?,
            Self::MessageTooLarge => writer.write_all(b"ERR MESSAGE_TOO_LARGE\n")?,
            Self::Exit => writer.write_all(b"BYE\n")?,
            Self::Empty => writer.write_all(b"EMPTY\n")?,
            Self::Message(payload) => {
                writer.write_all(b"MSG ")?;
                writer.write_all(payload)?;
                writer.write_all(b"\n")?;
            }
            Self::Length(len) => writeln!(writer, "{}", len)?,
            Self::Queues(queues) => {
                if queues.is_empty() {
                    writer.write_all(b"EMPTY\n")?;
                } else {
                    for (i, queue) in queues.iter().enumerate() {
                        if i > 0 {
                            writer.write_all(b" ")?;
                        }
                        writer.write_all(queue.as_bytes())?;
                    }
                    writer.write_all(b"\n")?;
                }
            }
        };

        Ok(())
    }
}

impl From<BrokerError> for Response {
    fn from(value: BrokerError) -> Self {
        match value {
            BrokerError::QueueAlreadyExist => Self::QueueAlreadyExist,
            BrokerError::QueueNotFound => Self::QueueNotFound,
            BrokerError::MessageTooLarge => Self::MessageTooLarge,
        }
    }
}

#[cfg(test)]
mod tests;
