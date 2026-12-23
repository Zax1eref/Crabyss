//! `cargo run`: serves the game on this computer and checks code with its own
//! `rustc`. The web files are built in, so the finished program is one file.

use crabyss_core::judge::RunRequest;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::process::Command;
use std::thread;
use std::time::Duration;
use tiny_http::{Header, Method, Request, Response, Server};

/// The port of the web server in the Rust Book: "rust" on a phone keypad.
const PORT: u16 = 7878;
const MAX_CODE: u64 = 256 * 1024;

const FILES: &[(&str, &str, &[u8])] = &[
    ("/style.css", "text/css; charset=utf-8", include_bytes!("../../../dist/style.css")),
    ("/icon.svg", "image/svg+xml", include_bytes!("../../../dist/icon.svg")),
    ("/start.js", "text/javascript; charset=utf-8", include_bytes!("../../../dist/start.js")),
    ("/crabyss.js", "text/javascript; charset=utf-8", include_bytes!("../../../dist/crabyss.js")),
    ("/crabyss_bg.wasm", "application/wasm", include_bytes!("../../../dist/crabyss_bg.wasm")),
];
const INDEX: &str = include_str!("../../../dist/index.html");

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("headers here are plain ASCII")
}

fn reply(request: Request, status: u16, kind: &str, body: Vec<u8>) {
    let response = Response::from_data(body)
        .with_status_code(status)
        .with_header(header("Content-Type", kind))
        .with_header(header("Cache-Control", "no-cache"))
        .with_header(header("X-Content-Type-Options", "nosniff"))
        .with_header(header("X-Frame-Options", "DENY"));
    // The browser may have gone away. Nothing to do about that.
    let _ = request.respond(response);
}

fn field<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    request.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str())
}

/// This server runs code, so it must listen to our own page only. Another
/// site cannot send the extra header without permission, which we never give,
/// and checking the host stops names that are made to point at this computer.
fn from_our_page(request: &Request, port: u16) -> bool {
    let host_ok = field(request, "Host").is_some_and(|h| h == format!("127.0.0.1:{port}") || h == format!("localhost:{port}"));
    host_ok && field(request, "x-crabyss") == Some("1")
}

fn run_code(mut request: Request, port: u16) {
    if !from_our_page(&request, port) {
        return reply(request, 403, "text/plain", b"not allowed".to_vec());
    }
    let mut body = String::new();
    let read = request.as_reader().take(MAX_CODE).read_to_string(&mut body);
    let Some(job) = read.ok().and_then(|_| serde_json::from_str::<RunRequest>(&body).ok()) else {
        return reply(request, 400, "text/plain", b"bad request".to_vec());
    };
    let answer = crabyss_runner::run(&job).and_then(|r| Ok(serde_json::to_vec(&r)?));
    match answer {
        Ok(json) => reply(request, 200, "application/json", json),
        Err(e) => reply(request, 500, "text/plain", e.to_string().into_bytes()),
    }
}

fn handle(request: Request, port: u16, index: &str) {
    let path = request.url().split('?').next().unwrap_or("/").to_string();
    if *request.method() == Method::Post && path == "/api/run" {
        return run_code(request, port);
    }
    if path == "/" || path == "/index.html" {
        return reply(request, 200, "text/html; charset=utf-8", index.as_bytes().to_vec());
    }
    match FILES.iter().find(|(name, ..)| *name == path) {
        Some((_, kind, bytes)) => reply(request, 200, kind, bytes.to_vec()),
        None => reply(request, 404, "text/plain", b"not found".to_vec()),
    }
}

fn open_browser(url: &str) {
    let result = if cfg!(windows) {
        Command::new("cmd").args(["/C", "start", "", url]).spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    };
    if result.is_err() {
        println!("Could not open a browser. Open the address yourself.");
    }
}

/// Is this game already open in another window? A second copy would get another
/// port, and with it an empty save, because browsers keep saves per address.
fn already_running() -> bool {
    let ask = || -> std::io::Result<String> {
        let address = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), PORT);
        let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(500))?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        write!(stream, "GET / HTTP/1.1\r\nHost: localhost:{PORT}\r\nConnection: close\r\n\r\n")?;
        let mut page = String::new();
        stream.take(MAX_CODE).read_to_string(&mut page)?;
        Ok(page)
    };
    ask().is_ok_and(|page| page.contains("crabyss_bg.wasm"))
}

fn main() {
    let open = !std::env::args().any(|a| a == "--no-open");
    if already_running() {
        let url = format!("http://localhost:{PORT}/");
        println!("Crabyss is already running at {url}");
        if open {
            open_browser(&url);
        }
        return;
    }
    let found = (PORT..PORT + 20).find_map(|port| {
        let address = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
        Server::http(address).ok().map(|server| (server, port))
    });
    let Some((server, port)) = found else {
        eprintln!("No free port between {PORT} and {}.", PORT + 19);
        std::process::exit(1);
    };

    // With a compiler here the page is told to use it. Without one it falls
    // back to the Rust Playground, as on the web.
    let index = match crabyss_runner::rustc_version() {
        Some(version) => {
            // It goes into the page, so let nothing through that could be HTML.
            let version = version.replace(|c: char| !c.is_ascii_alphanumeric() && !" .-_".contains(c), "");
            println!("Checking code with {version}.");
            INDEX.replace("</head>", &format!("<meta name=\"crabyss-compiler\" content=\"{version}\">\n</head>"))
        }
        None => {
            println!("No rustc found, so code is checked by play.rust-lang.org.");
            INDEX.to_string()
        }
    };

    let url = format!("http://localhost:{port}/");
    println!("Crabyss is running at {url}\nClose this window or press Ctrl+C to stop.");
    if open {
        open_browser(&url);
    }

    thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| {
                while let Ok(request) = server.recv() {
                    handle(request, port, &index);
                }
            });
        }
    });
}
