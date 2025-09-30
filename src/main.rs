use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use tracing::info;

fn handle_client(mut stream: TcpStream) -> anyhow::Result<()> {
    info!("New client connected");

    // let mut buffer = [0u8; 1024];
    // let size = stream.read(&mut buffer)?;
    // let request = str::from_utf8(&buffer[..size])?;
    // println!("{:?}", request);
    info!("Sending response to client");
    let response = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 13\r\n\r\nHello, world!";
    
    stream.write(response.as_bytes())?;

    Ok(())
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    info!("Starting miniserve-rs...");
    let listener = TcpListener::bind("127.0.0.1:7878")?;

    for stream in listener.incoming() {
        handle_client(stream?)?;
    }

    Ok(())
}
