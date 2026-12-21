//! Tiny HTTP/1.1 server on 127.0.0.1, one request per connection. `/file`
//! serves the data, `/redirect` answers 302 to `/file`.

use std::io::{Read as _, Write as _};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, Default)]
pub(super) struct Behavior {
    /// Answer `Range` with 206; otherwise always 200 with the whole body.
    pub(super) ranges: bool,
    /// The first request gets half the body, then the connection drops.
    pub(super) cut_first: bool,
    pub(super) slow: bool,
    pub(super) not_found: bool,
    /// Reads every request and never answers, keeping the connection open.
    pub(super) silent: bool,
    /// The first `/file` request gets a 45-byte page with this Content-Type.
    pub(super) portal_first: Option<&'static str>,
    /// 200 without Content-Length, with junk after the file.
    pub(super) overflow: bool,
}

pub(super) struct Server {
    pub(super) base: String,
    /// The `Range` header of every request to `/file`.
    pub(super) ranges_seen: Arc<Mutex<Vec<Option<String>>>>,
}

impl Server {
    pub(super) fn ranges(&self) -> Vec<Option<String>> {
        self.ranges_seen.lock().expect("lock").clone()
    }
}

pub(super) fn serve(data: Vec<u8>, behavior: Behavior) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let ranges_seen = Arc::new(Mutex::new(Vec::new()));
    let seen = ranges_seen.clone();
    thread::spawn(move || {
        let mut file_requests = 0usize;
        let mut held = Vec::new();
        for conn in listener.incoming() {
            let Ok(mut conn) = conn else { continue };
            let Some((path, range)) = read_request(&mut conn) else {
                continue;
            };
            if behavior.silent {
                seen.lock().expect("lock").push(range);
                held.push(conn);
                continue;
            }
            if behavior.not_found {
                let _ = conn.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
                continue;
            }
            if path == "/redirect" {
                let _ = conn.write_all(
                    b"HTTP/1.1 302 Found\r\nLocation: /file\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
                continue;
            }
            seen.lock().expect("lock").push(range.clone());
            file_requests += 1;
            if let (Some(kind), 1) = (behavior.portal_first, file_requests) {
                write_portal(&mut conn, kind);
            } else if behavior.overflow {
                write_overflow(&mut conn, &data);
            } else {
                write_file(&mut conn, &data, range, behavior, file_requests == 1);
            }
        }
    });
    Server { base, ranges_seen }
}

fn write_portal(conn: &mut TcpStream, kind: &str) {
    let page = b"<html><body>Sign in to Wi-Fi</body></html>\n\n";
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        page.len()
    );
    let _ = conn.write_all(head.as_bytes());
    let _ = conn.write_all(page);
    let _ = conn.shutdown(Shutdown::Both);
}

fn write_overflow(conn: &mut TcpStream, data: &[u8]) {
    let _ = conn.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
    let _ = conn.write_all(data);
    let _ = conn.write_all(&[0x55u8; 50_000]);
    let _ = conn.shutdown(Shutdown::Both);
}

fn write_file(
    conn: &mut TcpStream,
    data: &[u8],
    range: Option<String>,
    behavior: Behavior,
    first: bool,
) {
    let start = match (&range, behavior.ranges) {
        (Some(r), true) => r
            .trim()
            .strip_prefix("bytes=")
            .and_then(|r| r.strip_suffix('-'))
            .and_then(|s| s.parse::<usize>().ok()),
        _ => None,
    };
    let head = match start {
        Some(s) => format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {}-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            s,
            data.len() - 1,
            data.len(),
            data.len() - s
        ),
        None => format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            data.len()
        ),
    };
    let mut slice = &data[start.unwrap_or(0)..];
    if behavior.cut_first && first {
        slice = &slice[..slice.len() / 2];
    }
    let _ = conn.write_all(head.as_bytes());
    if behavior.slow {
        for piece in slice.chunks(8 * 1024) {
            if conn.write_all(piece).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(15));
        }
    } else {
        let _ = conn.write_all(slice);
    }
    let _ = conn.flush();
    let _ = conn.shutdown(Shutdown::Both);
}

fn read_request(conn: &mut TcpStream) -> Option<(String, Option<String>)> {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while !buf.ends_with(b"\r\n\r\n") {
        if conn.read(&mut byte).ok()? == 0 {
            return None;
        }
        buf.push(byte[0]);
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut lines = text.split("\r\n");
    let path = lines.next()?.split_whitespace().nth(1)?.to_string();
    let range = lines.find_map(|l| {
        let (name, value) = l.split_once(':')?;
        name.trim().eq_ignore_ascii_case("range").then(|| value.trim().to_string())
    });
    Some((path, range))
}
