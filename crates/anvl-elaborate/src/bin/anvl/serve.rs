//! One bounded HTTP request per loopback connection. The guest only sees text.
use std::{
    collections::BTreeSet,
    io::{self, Read, Write},
    net::{Ipv4Addr, Shutdown, SocketAddrV4, TcpListener, TcpStream},
    thread,
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(5);
const HEAD: usize = 8192;
const BODY: usize = 4096;
const BAD: &str = "400 Bad Request";
const EXPIRED: &str = "408 Request Timeout";
const TOO_LARGE: &str = "413 Content Too Large";

fn address(text: &str) -> Result<SocketAddrV4, String> {
    text.parse::<SocketAddrV4>()
        .ok()
        .filter(|addr| *addr.ip() == Ipv4Addr::LOCALHOST && addr.to_string() == text)
        .ok_or_else(|| "--listen requires 127.0.0.1:PORT".into())
}

pub(super) fn serve(
    address_text: &str,
    workers: usize,
    run: impl Fn(&str) -> Result<String, String> + Sync,
) -> Result<(), String> {
    if !(1..=16).contains(&workers) {
        return Err("serve requires 1..16 workers".into());
    }
    let listener = TcpListener::bind(address(address_text)?).map_err(|e| e.to_string())?;
    let host = listener
        .local_addr()
        .map_err(|e| e.to_string())?
        .to_string();
    // Each worker owns at most one connection. Pending clients stay in
    // the bounded OS listen queue.
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                for incoming in listener.incoming() {
                    match incoming {
                        Ok(stream) => handle(stream, &host, &run),
                        Err(_) => thread::sleep(Duration::from_millis(50)),
                    }
                }
            });
        }
        eprintln!("listening on http://{host}/");
    });
    Ok(())
}

fn remaining(deadline: Instant) -> Option<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
}

fn handle(mut stream: TcpStream, host: &str, run: &impl Fn(&str) -> Result<String, String>) {
    let read_deadline = Instant::now() + TIMEOUT;
    let input = request(host, read_deadline, |timeout, buf| {
        stream.set_read_timeout(Some(timeout))?;
        stream.read(buf)
    });
    let (status, body) = match input {
        Ok(text) => match run(&text) {
            Ok(output) => ("200 OK", output),
            Err(message) => ("422 Unprocessable Content", message),
        },
        Err(status) => (status, status.to_owned()),
    };
    let (status, body) = if body.len() > 64 * 1024 {
        ("500 Internal Server Error", "response too large")
    } else {
        (status, body.as_str())
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: text/plain; charset=utf-8\r\n\
         X-Content-Type-Options: nosniff\r\nAllow: POST\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let deadline = Instant::now() + TIMEOUT;
    for mut bytes in [head.as_bytes(), body.as_bytes()] {
        while !bytes.is_empty() {
            let Some(time) = remaining(deadline) else {
                return;
            };
            if stream.set_write_timeout(Some(time)).is_err() {
                return;
            }
            match stream.write(bytes) {
                Ok(0) | Err(_) => return,
                Ok(n) => bytes = &bytes[n..],
            }
        }
    }
    // Closing with unread data can reset the connection and discard the 413.
    // Send FIN before waiting for late body bytes. A client that stays open
    // can occupy this worker until the original read deadline.
    if status == TOO_LARGE && stream.shutdown(Shutdown::Write).is_ok() {
        let mut discard = [0; HEAD];
        let mut used = 0;
        while used < HEAD {
            let Some(time) = remaining(read_deadline) else {
                break;
            };
            if stream.set_read_timeout(Some(time)).is_err() {
                break;
            }
            match stream.read(&mut discard[used..]) {
                Ok(0) | Err(_) => break,
                Ok(n) => used += n,
            }
        }
    }
}

fn request(
    host: &str,
    deadline: Instant,
    mut read: impl FnMut(Duration, &mut [u8]) -> io::Result<usize>,
) -> Result<String, &'static str> {
    let mut receive = |buf: &mut [u8]| match read(remaining(deadline).ok_or(EXPIRED)?, buf) {
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
            ) =>
        {
            Err(EXPIRED)
        }
        Ok(0) | Err(_) => Err(BAD),
        Ok(n) => Ok(n),
    };
    let mut bytes = [0; HEAD + BODY];
    let mut used: usize = 0;
    let end = loop {
        if used == HEAD {
            return Err("431 Request Header Fields Too Large");
        }
        let from = used.saturating_sub(3);
        used += receive(&mut bytes[used..HEAD])?;
        if let Some(i) = bytes[from..used].windows(4).position(|w| w == b"\r\n\r\n") {
            break from + i;
        }
    };
    let length = headers(std::str::from_utf8(&bytes[..end]).map_err(|_| BAD)?, host)?;
    let start = end + 4;
    if used > start + length {
        return Err(BAD);
    }
    while used < start + length {
        used += receive(&mut bytes[used..start + length])?;
    }
    std::str::from_utf8(&bytes[start..used])
        .map(str::to_owned)
        .map_err(|_| BAD)
}

fn headers(head: &str, host: &str) -> Result<usize, &'static str> {
    let same_host = |s: &str| s == host || (host == "127.0.0.1:80" && s == "127.0.0.1");
    let mut lines = head.split("\r\n");
    let mut parts = lines.next().ok_or(BAD)?.split(' ');
    let (Some(method), Some(path), Some("HTTP/1.1"), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(BAD);
    };
    if method != "POST" {
        return Err("405 Method Not Allowed");
    }
    if path != "/" {
        return Err("404 Not Found");
    }
    let mut seen = BTreeSet::new();
    let mut length = None;
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(BAD)?;
        if name.is_empty()
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || !value.bytes().all(|b| b == b'\t' || (32..=126).contains(&b))
        {
            return Err(BAD);
        }
        let name = name.to_ascii_lowercase();
        let value = value.trim_matches([' ', '\t']);
        if !seen.insert(name.clone()) {
            return Err(BAD);
        }
        match name.as_str() {
            "host" if !same_host(value) => return Err("403 Forbidden"),
            "origin" if !value.strip_prefix("http://").is_some_and(same_host) => {
                return Err("403 Forbidden");
            }
            "transfer-encoding" | "content-encoding" | "trailer" | "upgrade" => return Err(BAD),
            "connection"
                if !value.eq_ignore_ascii_case("close")
                    && !value.eq_ignore_ascii_case("keep-alive") =>
            {
                return Err(BAD);
            }
            "expect" => return Err("417 Expectation Failed"),
            "content-length" => {
                if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(BAD);
                }
                length = Some(
                    value
                        .parse::<usize>()
                        .ok()
                        .filter(|&n| n <= BODY)
                        .ok_or(TOO_LARGE)?,
                );
            }
            _ => {}
        }
    }
    if !seen.contains("host") {
        return Err(BAD);
    }
    length.ok_or("411 Length Required")
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOST: &str = "127.0.0.1:8080";

    fn parse(mut bytes: &[u8]) -> Result<String, &'static str> {
        request(HOST, Instant::now() + TIMEOUT, |_, buf| bytes.read(buf))
    }

    #[test]
    fn only_literal_loopback_can_bind() {
        assert_eq!(address("127.0.0.1:0").unwrap().port(), 0);
        assert_eq!(address(HOST).unwrap().port(), 8080);
        for bad in [
            "localhost:80",
            "0.0.0.0:80",
            "127.0.0.2:80",
            "[::1]:80",
            "127.0.0.1:65536",
        ] {
            assert!(address(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn fragmented_headers_and_exact_utf8_byte_limit() {
        let body = "é".repeat(2048);
        let wire = format!(
            "POST / HTTP/1.1\r\nhOsT: {HOST}\r\nOrigin: http://{HOST}\r\nContent-Length: 4096\r\n\r\n{body}"
        );
        let mut bytes = wire.as_bytes();
        let result = request(HOST, Instant::now() + TIMEOUT, |_, buf| {
            bytes.read(&mut buf[..1])
        });
        assert_eq!(result.unwrap(), body);
        assert_eq!(
            parse(b"POST / HTTP/1.1\r\nHost: 127.0.0.1:8080\r\nContent-Length: 0\r\n\r\n").unwrap(),
            ""
        );
    }

    #[test]
    fn reject_ambiguous_framing_or_foreign_authority() {
        let default_port =
            "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://127.0.0.1\r\nContent-Length: 0";
        assert_eq!(headers(default_port, "127.0.0.1:80"), Ok(0));
        assert_eq!(headers(default_port, HOST), Err("403 Forbidden"));
        for (fields, status) in [
            (
                "Host: localhost:8080\r\nContent-Length: 0",
                "400 Bad Request",
            ),
            ("Origin: null\r\nContent-Length: 0", "403 Forbidden"),
            (
                "Origin: http://127.0.0.1:8081\r\nContent-Length: 0",
                "403 Forbidden",
            ),
            ("Content-Length: 0\r\ncOntEnt-LeNgth: 0", "400 Bad Request"),
            (
                "Content-Length: 0\r\nTransfer-Encoding: chunked",
                "400 Bad Request",
            ),
            ("Content-Length: 0, 0", "400 Bad Request"),
            (
                "Content-Length: 0\r\nConnection: Content-Length",
                "400 Bad Request",
            ),
            ("Content-Length : 0", "400 Bad Request"),
            ("Content-Length: +0", "400 Bad Request"),
            ("Content-Length: 0\r\n folded: yes", "400 Bad Request"),
            ("Content-Length: 4097", "413 Content Too Large"),
            ("Accept: */*", "411 Length Required"),
        ] {
            let wire = format!("POST / HTTP/1.1\r\nHost: {HOST}\r\n{fields}\r\n\r\n");
            assert_eq!(parse(wire.as_bytes()), Err(status), "{fields}");
        }
        assert_eq!(
            parse(b"POST / HTTP/1.1\r\nHost: localhost:8080\r\nContent-Length: 0\r\n\r\n"),
            Err("403 Forbidden")
        );
        assert_eq!(
            parse(b"POST / HTTP/1.1\r\nContent-Length: 0\r\n\r\n"),
            Err("400 Bad Request")
        );
        assert_eq!(
            parse(&[b'a'; 8192]),
            Err("431 Request Header Fields Too Large")
        );
        for body in [b"".as_slice(), b"\xff", b"xy"] {
            let mut wire = format!("POST / HTTP/1.1\r\nHost: {HOST}\r\nContent-Length: 1\r\n\r\n")
                .into_bytes();
            wire.extend(body);
            assert_eq!(parse(&wire), Err("400 Bad Request"));
        }
    }

    fn read_413_to_eof(client: &mut TcpStream) {
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        assert_eq!(head.lines().next(), Some("HTTP/1.1 413 Content Too Large"));
        assert!(head.lines().any(|line| line == "Content-Length: 21"));
        assert_eq!(body, "413 Content Too Large");
    }

    #[test]
    fn oversized_post_returns_complete_413_with_or_without_a_queued_body() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        for sent in [4097, 0] {
            let mut client = TcpStream::connect(addr).unwrap();
            client.set_write_timeout(Some(TIMEOUT)).unwrap();
            client.set_read_timeout(Some(TIMEOUT)).unwrap();
            let (server, _) = listener.accept().unwrap();

            // Fill the entire header window so the first read cannot consume any body.
            // Queue the request before handling it and leave the client's write side open.
            let mut wire =
                format!("POST / HTTP/1.1\r\nHost: {addr}\r\nContent-Length: 4097\r\nX-Pad: ")
                    .into_bytes();
            wire.resize(8192 - 4, b'a');
            wire.extend_from_slice(b"\r\n\r\n");
            wire.extend(std::iter::repeat_n(b'x', sent));
            client.write_all(&wire).unwrap();
            let worker = thread::spawn(move || {
                handle(server, &addr.to_string(), &|_| {
                    panic!("oversized input reached the guest")
                })
            });
            read_413_to_eof(&mut client);
            drop(client);
            worker.join().unwrap();
        }
    }

    #[test]
    fn oversized_post_discards_late_bytes_only_up_to_one_header_window() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        for (length, unread) in [(4097, 0), (8193, 1)] {
            let mut client = TcpStream::connect(addr).unwrap();
            client.set_write_timeout(Some(TIMEOUT)).unwrap();
            client.set_read_timeout(Some(TIMEOUT)).unwrap();
            let (server, _) = listener.accept().unwrap();
            // Inspect the remaining receive queue only after the handler returns.
            let mut observer = server.try_clone().unwrap();
            let worker = thread::spawn(move || {
                handle(server, &addr.to_string(), &|_| {
                    panic!("oversized input reached the guest")
                })
            });
            write!(
                client,
                "POST / HTTP/1.1\r\nHost: {addr}\r\nContent-Length: {length}\r\n\r\n"
            )
            .unwrap();
            // The server must send the complete response and FIN before any body arrives.
            read_413_to_eof(&mut client);
            client.write_all(&vec![b'x'; length]).unwrap();
            client.shutdown(Shutdown::Write).unwrap();
            worker.join().unwrap();

            observer.set_read_timeout(Some(TIMEOUT)).unwrap();
            let mut rest = Vec::new();
            observer.read_to_end(&mut rest).unwrap();
            assert_eq!(rest.len(), unread, "late body of {length} bytes");
        }
    }

    #[test]
    fn expired_budget_does_not_start_another_read() {
        let result = request(HOST, Instant::now(), |_, _| panic!("read after deadline"));
        assert_eq!(result, Err("408 Request Timeout"));
    }

    #[test]
    fn body_reads_share_the_header_deadline_on_both_socket_timeout_kinds() {
        for kind in [io::ErrorKind::WouldBlock, io::ErrorKind::TimedOut] {
            let mut partial =
                b"POST / HTTP/1.1\r\nHost: 127.0.0.1:8080\r\nContent-Length: 2\r\n\r\nx".as_slice();
            let budget = Duration::from_secs(2);
            let result = request(HOST, Instant::now() + budget, |remaining, buf| {
                assert!(remaining <= budget);
                if partial.is_empty() {
                    assert_eq!(buf.len(), 1);
                    Err(kind.into())
                } else {
                    partial.read(buf)
                }
            });
            assert_eq!(result, Err("408 Request Timeout"));
        }
    }
}
