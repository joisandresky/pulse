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
            Self::Exit => writer.write_all(b"BYE\n")?,
            Self::Empty => writer.write_all(b"EMPTY\n")?,
            Self::Message(payload) => {
                writer.write_all(b"MSG ")?;
                writer.write_all(payload)?;
                writer.write_all(b"\n")?;
            }
            Self::Length(len) => writeln!(writer, "{}", len)?,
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

#[cfg(test)]
mod tests;
