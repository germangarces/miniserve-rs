use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use tracing::info;

#[derive(Debug)]
struct Request {
    method: String,
    path: String,
    version: String,
}

fn parse_request(mut stream: &TcpStream) -> anyhow::Result<(Request)> {
    let mut buffer = [0u8; 1024];
    let mut request: Request;

    info!("Parsing request");
    let size = stream.read(&mut buffer)?;
    let request_string = str::from_utf8(&buffer[..size])?;

    if let Some(first_line) = request_string.lines().next() {
        let mut iter = first_line.split_ascii_whitespace();
        let method = iter.next().unwrap();
        let path = iter.next().unwrap();
        let version = iter.next().unwrap();

        request = Request {
            method: method.to_string(),
            path: path.to_string(),
            version: version.to_string(),
        };
        info!("Request: {:#?}", request);
        
        Ok(request)
    } else {
        Err(anyhow::anyhow!("Failed to parse request"))
    }
}

fn handle_client(mut stream: TcpStream) -> anyhow::Result<()> {
    info!("New client connected");

    let request = parse_request(&stream)?;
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
