//! A tiny read-only localhost web dashboard: static assets plus two JSON
//! endpoints. It intentionally uses only the standard library's TCP server so
//! the simulation itself stays single-threaded.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::monitor::SharedSnapshot;

const INDEX_HTML: &str = include_str!("../web/index.html");
const APP_CSS: &str = include_str!("../web/app.css");

pub fn start(preferred_port: u16, snapshot: SharedSnapshot) -> Option<(u16, JoinHandle<()>)> {
    let mut listener = None;
    let mut chosen_port = preferred_port;

    for offset in 0..10u16 {
        let Some(port) = preferred_port.checked_add(offset) else {
            break;
        };

        match TcpListener::bind(("127.0.0.1", port)) {
            Ok(bound) => {
                listener = Some(bound);
                chosen_port = port;
                break;
            }
            Err(_) => continue,
        }
    }

    let listener = listener?;

    let handle = thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else {
                break;
            };

            let snapshot = snapshot.clone();

            thread::spawn(move || {
                handle_client(stream, &snapshot);
            });
        }
    });

    Some((chosen_port, handle))
}

fn handle_client(mut stream: TcpStream, snapshot: &SharedSnapshot) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));

    let mut buffer = [0u8; 8192];
    let read = match stream.read(&mut buffer) {
        Ok(read) => read,
        Err(_) => return,
    };

    if read == 0 {
        return;
    }

    let request = String::from_utf8_lossy(&buffer[..read]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let path = path.split('?').next().unwrap_or("/");

    match path {
        "/" | "/index.html" => respond(
            &mut stream,
            "200 OK",
            "text/html; charset=utf-8",
            INDEX_HTML,
        ),
        "/app.css" => respond(
            &mut stream,
            "200 OK",
            "text/css; charset=utf-8",
            APP_CSS,
        ),
        "/api/state" => {
            let body = {
                let snapshot = snapshot.read().ok();
                let snapshot = snapshot.as_ref().and_then(|guard| guard.as_ref());

                match snapshot {
                    Some(snapshot) => {
                        serde_json::to_string(&**snapshot).unwrap_or_else(|_| "{}".to_string())
                    }
                    None => "{}".to_string(),
                }
            };

            respond(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                &body,
            );
        }
        "/api/health" => {
            let (tick, age) = {
                let snapshot = snapshot.read().ok();
                let snapshot = snapshot.as_ref().and_then(|guard| guard.as_ref());

                match snapshot {
                    Some(snapshot) => (snapshot.tick, snapshot.age),
                    None => (0, 0.0),
                }
            };

            let body = format!("{{\"status\":\"ok\",\"tick\":{tick},\"age\":{age}}}");

            respond(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                &body,
            );
        }
        _ => respond(
            &mut stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            "Not found",
        ),
    }
}

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );

    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}
