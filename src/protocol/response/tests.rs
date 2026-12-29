use std::io::Write;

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
            return Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "simulated write failure",
            ));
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

    Response::Message(b"hello".to_vec())
        .write_to(&mut buffer)
        .unwrap();

    assert_eq!(buffer, b"MSG hello\n");
}

#[test]
fn test_response_message_whitespace() {
    let mut buffer = Vec::<u8>::new();

    Response::Message(b"hello   ".to_vec())
        .write_to(&mut buffer)
        .unwrap();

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

    Response::Message(b"hello world".to_vec())
        .write_to(&mut writer)
        .unwrap();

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

#[test]
fn test_response_queues_empty() {
    let mut buffer = Vec::<u8>::new();

    Response::Queues(vec![]).write_to(&mut buffer).unwrap();

    assert_eq!(buffer, b"EMPTY\n");
}

#[test]
fn test_response_queues_single() {
    let mut buffer = Vec::<u8>::new();

    Response::Queues(vec!["orders".to_owned()])
        .write_to(&mut buffer)
        .unwrap();

    assert_eq!(buffer, b"orders\n");
}

#[test]
fn test_response_queues_multiple() {
    let mut buffer = Vec::<u8>::new();

    Response::Queues(vec!["orders".to_owned(), "payments".to_owned()])
        .write_to(&mut buffer)
        .unwrap();

    assert_eq!(buffer, b"orders payments\n");
}

#[test]
fn test_response_frame_too_large() {
    let mut buffer = Vec::<u8>::new();

    Response::FrameTooLarge.write_to(&mut buffer).unwrap();

    assert_eq!(buffer, b"ERR FRAME_TOO_LARGE\n");
}

#[test]
fn test_response_message_too_large() {
    let mut buffer = Vec::<u8>::new();

    Response::MessageTooLarge.write_to(&mut buffer).unwrap();

    assert_eq!(buffer, b"ERR MESSAGE_TOO_LARGE\n");
}
