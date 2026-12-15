mod sha256;

use std::env;
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

const INDEX_HTML: &str = "aegis_technology_articulated_for_the_faithful.html";
const MAX_HEADER_BYTES: usize = 8192;
const SEC_HEADERS: &str = concat!(
    "X-Content-Type-Options: nosniff\r\n",
    "X-Frame-Options: DENY\r\n",
    "Referrer-Policy: strict-origin-when-cross-origin\r\n",
    "Content-Security-Policy: default-src 'self'; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com; img-src 'self' data:; script-src 'self' 'unsafe-inline'\r\n",
);

fn mime_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "application/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "jpeg" | "jpg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// Canonicalize and verify target stays strictly inside `base_dir` (prevents path traversal).
fn safe_join(base_dir: &Path, rel: &str) -> Option<PathBuf> {
    if rel.is_empty() || rel.contains('\0') || rel.contains('\\') || rel.contains("..") {
        return None;
    }
    let clean = rel.trim_start_matches('/');
    let base = fs::canonicalize(base_dir).ok()?;
    let target = fs::canonicalize(base.join(clean)).ok()?;
    if target.starts_with(&base) && target.is_file() {
        Some(target)
    } else {
        None
    }
}

fn write_response(stream: &mut TcpStream, status: &str, content_type: &str, extra: &str, body: &[u8]) -> io::Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n{SEC_HEADERS}{extra}\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)
}

fn stream_file(stream: &mut TcpStream, path: &Path, download: bool, cache: &str) -> io::Result<()> {
    let meta = fs::metadata(path)?;
    let mime = if download { "application/octet-stream" } else { mime_type(path) };
    let disp = if download {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("release.bin");
        format!("Content-Disposition: attachment; filename=\"{name}\"\r\n")
    } else {
        String::new()
    };
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: {cache}\r\nConnection: close\r\n{SEC_HEADERS}{disp}\r\n",
        meta.len()
    );
    stream.write_all(head.as_bytes())?;
    let mut reader = BufReader::with_capacity(65536, File::open(path)?);
    io::copy(&mut reader, stream)?;
    Ok(())
}

fn releases_json() -> String {
    let mut items = Vec::new();
    if let Ok(entries) = fs::read_dir("releases") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') { continue; }
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                let sha256 = sha256::file_hex(&path).unwrap_or_default();
                items.push(format!(
                    r#"{{"file":"{name}","url":"/releases/{name}","bytes":{size},"sha256":"{sha256}"}}"#
                ));
            }
        }
    }
    items.sort();
    format!(r#"{{"product":"Mazzaroth","releases":[{}]}}"#, items.join(","))
}

fn handle_client(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));

    let mut buf = vec![0u8; MAX_HEADER_BYTES];
    let mut len = 0;
    loop {
        match stream.read(&mut buf[len..]) {
            Ok(0) => break,
            Ok(n) => {
                len += n;
                if buf[..len].windows(4).any(|w| w == b"\r\n\r\n") || len >= MAX_HEADER_BYTES {
                    break;
                }
            }
            Err(_) => return,
        }
    }

    let req = String::from_utf8_lossy(&buf[..len]);
    let mut parts = req.lines().next().unwrap_or("").split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("");
    let path = raw_target.split('?').next().unwrap_or("/");

    if method != "GET" && method != "HEAD" {
        let _ = write_response(&mut stream, "405 Method Not Allowed", "text/plain; charset=utf-8", "", b"Method Not Allowed");
        return;
    }

    let res = match path {
        "/" | "/index.html" => stream_file(&mut stream, Path::new(INDEX_HTML), false, "no-cache"),
        "/health" => write_response(&mut stream, "200 OK", "application/json; charset=utf-8", "", br#"{"status":"ok"}"#),
        "/api/releases" => {
            let json = releases_json();
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", "Cache-Control: no-cache\r\n", json.as_bytes())
        }
        p if p.starts_with("/resources/") => {
            if let Some(file) = safe_join(Path::new("resources"), &p["/resources/".len()..]) {
                stream_file(&mut stream, &file, false, "public, max-age=86400")
            } else {
                write_response(&mut stream, "404 Not Found", "text/plain; charset=utf-8", "", b"Resource not found")
            }
        }
        p if p.starts_with("/releases/") => {
            if let Some(file) = safe_join(Path::new("releases"), &p["/releases/".len()..]) {
                stream_file(&mut stream, &file, true, "public, max-age=3600")
            } else {
                write_response(
                    &mut stream,
                    "404 Not Found",
                    "application/json; charset=utf-8",
                    "",
                    br#"{"error":"release_not_staged","message":"Place installer binary in releases/ to serve this endpoint."}"#,
                )
            }
        }
        _ => write_response(&mut stream, "404 Not Found", "text/plain; charset=utf-8", "", b"Not Found"),
    };
    let _ = res;
}

fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&addr).expect("failed to bind address");
    println!("AEGIS server listening on http://{addr}");
    for stream in listener.incoming().flatten() {
        std::thread::spawn(|| handle_client(stream));
    }
}
