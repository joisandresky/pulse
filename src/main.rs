use std::{
    io::Read,
    net::{TcpListener, TcpStream},
};

use crate::{
    broker::Broker,
    protocol::{command::Command, response::Response},
};

mod broker;
mod protocol;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379")?;

    let mut broker = Broker::new();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                handle_connection(stream, &mut broker)?;
            }
            Err(err) => eprintln!("Failed to accept client connect: {}", err),
        }
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream, broker: &mut Broker) -> std::io::Result<()> {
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
            let response = handle_command(broker, &pending[..=pos]);
            response.write_to(&mut stream)?;
            if matches!(response, Response::Exit) {
                break 'connection;
            }

            pending.drain(..=pos);
        }
    }

    println!("Client Disconnected");

    Ok(())
}

fn handle_command<'b>(broker: &'b mut Broker, cmd: &[u8]) -> Response<'b> {
    let cmd = Command::from(str::from_utf8(cmd).unwrap_or("unknown"));

    cmd.execute(broker)
}
