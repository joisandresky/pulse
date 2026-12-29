use std::{
    io::Read,
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
};

use crate::{
    broker::Broker,
    protocol::{command::Command, response::Response},
};

mod broker;
mod protocol;

const MAX_FRAME_SIZE: usize = 8 * 1024;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379")?;

    let broker = Arc::new(Mutex::new(Broker::new()));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let broker_cloned = Arc::clone(&broker);
                std::thread::spawn(move || {
                    if let Err(err) = handle_connection(stream, broker_cloned) {
                        eprintln!("failed to handle connection: {}", err);
                    }
                });
            }
            Err(err) => eprintln!("Failed to accept client connect: {}", err),
        }
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream, broker: Arc<Mutex<Broker>>) -> std::io::Result<()> {
    println!("Accepted client from: {:?}", stream.peer_addr());
    let mut buffer = [0u8; 4096];
    let mut pending = Vec::<u8>::new();

    'connection: loop {
        let byte_reads = stream.read(&mut buffer)?;
        if byte_reads == 0 {
            break;
        }
        pending.extend_from_slice(&buffer[..byte_reads]);

        while let Some(pos) = pending.iter().position(|&byte| byte == b'\n') {
            if pos + 1 > MAX_FRAME_SIZE {
                Response::FrameTooLarge.write_to(&mut stream)?;
                break 'connection;
            }

            let response = {
                let mut guard = broker.lock().expect("broker mutex poisoned");
                handle_command(&mut guard, &pending[..=pos])
            };
            response.write_to(&mut stream)?;
            if matches!(response, Response::Exit) {
                break 'connection;
            }

            pending.drain(..=pos);
        }

        if pending.len() > MAX_FRAME_SIZE {
            Response::FrameTooLarge.write_to(&mut stream)?;
            break 'connection;
        }
    }

    println!("Client Disconnected");

    Ok(())
}

fn handle_command(broker: &mut Broker, cmd: &[u8]) -> Response {
    let cmd = Command::from(str::from_utf8(cmd).unwrap_or("unknown"));

    cmd.execute(broker)
}
