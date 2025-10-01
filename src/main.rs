use http::{Request, Response, Version};
use std::collections::HashMap;
use std::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tracing::{debug, info};

type HandlerFn = fn(Request<()>) -> Response<String>;
#[derive(Debug, Clone)]
struct Router {
    routes: HashMap<String, HandlerFn>,
}

impl Router {
    fn new() -> Self {
        Self {
            routes: HashMap::new(),
        }
    }

    fn add_route(&mut self, path: &str, handler: HandlerFn) {
        self.routes.insert(path.to_string(), handler);
    }

    fn handle_request(&self, req: Request<()>) -> Response<String> {
        if let Some(handler) = self.routes.get(&req.uri().path().to_string()) {
            handler(req)
        } else {
            Response::builder()
                .status(http::StatusCode::NOT_FOUND)
                .body("Not Found".to_string())
                .unwrap()
        }
    }
}

async fn parse_request(stream: &mut TcpStream) -> anyhow::Result<http::Request<()>> {
    let mut buffer = [0u8; 1024];

    info!("Parsing request");
    let size = stream.read(&mut buffer).await?;
    let request_string = str::from_utf8(&buffer[..size])?;

    if let Some(first_line) = request_string.lines().next() {
        let mut iter = first_line.split_ascii_whitespace();
        let method = iter.next().ok_or(anyhow::anyhow!("Invalid HTTP method"))?;
        let path = iter.next().ok_or(anyhow::anyhow!("Invalid HTTP path"))?;
        let version = match iter.next().ok_or(anyhow::anyhow!("Invalid HTTP version"))? {
            "HTTP/0.9" => Version::HTTP_09,
            "HTTP/1.0" => Version::HTTP_10,
            "HTTP/1.1" => Version::HTTP_11,
            "HTTP/2.0" => Version::HTTP_2,
            "HTTP/3.0" => Version::HTTP_3,
            _ => return Err(anyhow::anyhow!("Invalid HTTP version")),
        };

        let request = Request::builder()
            .method(method)
            .uri(path)
            .version(version)
            .body(())
            .unwrap();
        debug!("Request: {:#?}", request);

        Ok(request)
    } else {
        Err(anyhow::anyhow!("Failed to parse request"))
    }
}

fn serialize_response(response: &Response<String>) -> Vec<u8> {
    let body_bytes = response.body().as_bytes();

    let mut response_bytes = format!(
        "HTTP/1.1 {} {}\r\n",
        response.status().as_str(),
        response.status().canonical_reason().unwrap_or("")
    )
    .into_bytes();

    for (name, value) in response.headers() {
        response_bytes.extend_from_slice(
            format!("{}: {}\r\n", name, value.to_str().unwrap_or("")).as_bytes(),
        );
    }

    response_bytes
        .extend_from_slice(format!("Content-Length: {}\r\n\r\n", body_bytes.len()).as_bytes());
    response_bytes.extend_from_slice(body_bytes);

    response_bytes
}

async fn handle_client(router: Router, mut stream: TcpStream) -> anyhow::Result<()> {
    info!("Handling client request");
    let request = parse_request(&mut stream).await?;

    info!("Creating response");
    // let response = create_response(&request).unwrap();
    let response = router.handle_request(request);

    info!("Serializing response");
    let response_bytes = serialize_response(&response);

    stream.write_all(&response_bytes).await?;
    stream.flush().await?;

    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    info!("Starting miniserve-rs...");
    let mut router = Router::new();
    router.add_route("/", |_| {
        Response::builder()
            .header("Content-Type", "text/html")
            .body(fs::read_to_string("index.html").unwrap())
            .unwrap()
    });

    let listener = TcpListener::bind("127.0.0.1:7878").await?;

    loop {
        let (socket, _) = listener.accept().await?;
        let router = router.clone();

        tokio::spawn(async move { handle_client(router, socket).await });
    }
}
