#![forbid(unsafe_code)]

use serde::Deserialize;
use serde_json::json;
use std::io::Write;
use std::io::{BufRead, Read};
use std::net::{SocketAddr, TcpStream};
use std::process::Command;
use std::time::Duration;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    schema: String,
    invocation_id: String,
    deny_path: String,
    environment: String,
    mode: String,
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--child") {
        std::process::exit(99);
    }
    let measured = std::env::args().nth(1).as_deref() == Some("--preflight-measured");
    let preflight = measured || std::env::args().nth(1).as_deref() == Some("--preflight");
    if !preflight && std::env::args().nth(1).as_deref() != Some("--sealed-worker") {
        std::process::exit(2);
    }
    let mut line = String::new();
    if std::io::stdin()
        .lock()
        .read_line(&mut line)
        .ok()
        .filter(|bytes| *bytes > 0)
        .is_none()
    {
        std::process::exit(2);
    }
    let Ok(request) = serde_json::from_str::<Request>(&line) else {
        std::process::exit(2);
    };
    if request.mode == "setup" {
        std::thread::sleep(Duration::from_secs(6));
    }
    let mut environment = std::env::vars()
        .map(|(key, _)| key.to_ascii_uppercase())
        .collect::<Vec<_>>();
    environment.sort();
    let environment_ok = match request.environment.as_str() {
        "linux-controlled" => environment == ["PWD"],
        "windows-controlled" => {
            environment
                == [
                    "LOCALAPPDATA",
                    "PATH",
                    "SYSTEMROOT",
                    "TEMP",
                    "TMP",
                    "WINDIR",
                ]
        }
        _ => false,
    };
    let path_denied = std::fs::File::open(&request.deny_path).is_err();
    let address = SocketAddr::from(([192, 0, 2, 1], 9));
    let network_denied = TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_err();
    let child_denied = std::env::current_exe()
        .ok()
        .and_then(|path| Command::new(path).arg("--child").status().ok())
        .is_none();
    let process_view_bounded = if cfg!(target_os = "linux") {
        std::fs::read_dir("/proc")
            .ok()
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter(|entry| {
                        entry
                            .file_name()
                            .to_string_lossy()
                            .bytes()
                            .all(|byte| byte.is_ascii_digit())
                    })
                    .count()
                    <= 2
            })
            .unwrap_or(false)
    } else {
        true
    };
    let passed = request.schema == "anvl-sandbox-probe/1"
        && request.mode == "escape"
        && !request.invocation_id.is_empty()
        && environment_ok
        && path_denied
        && network_denied
        && child_denied
        && process_view_bounded;
    if request.mode == "escape" && !passed {
        eprintln!(
            "sandbox probe: environment={environment_ok}:{environment:?} path={path_denied} network={network_denied} child={child_denied} process_view={process_view_bounded}"
        );
    }
    // Private fault modes keep all frames self-consistent while lying at readiness.
    let invocation_id = if !preflight && request.mode == "wrong-invocation" {
        "wrong-binding-probe"
    } else {
        request.invocation_id.as_str()
    };
    let pid = if !preflight && request.mode == "wrong-pid" {
        if std::process::id() == 1 { 2 } else { 1 }
    } else {
        std::process::id()
    };
    if !preflight {
        println!(
            "{}",
            json!({"schema":"anvl-host-worker/0.1","invocation_id":invocation_id,"kind":"ready","sequence":0,"pid":pid,"value":null,"class":null,"execution":null})
        );
        let _ = std::io::stdout().flush();
    }
    let mut control = String::new();
    let acknowledged = preflight || (std::io::stdin().lock().read_line(&mut control).is_ok_and(|bytes| bytes > 0)
        && serde_json::from_str::<serde_json::Value>(&control).is_ok_and(|frame| {
            frame == json!({"schema":"anvl-host-control/0.1","invocation_id":invocation_id,"kind":"continue","sequence":0})
        }));
    let passed = passed && acknowledged;
    if acknowledged && matches!(request.mode.as_str(), "memory" | "memory-accounting") {
        let mut blocks = Vec::new();
        let mut attempted = 0;
        let mut denied = false;
        for _ in 0..300 {
            attempted += 1;
            let mut block = Vec::new();
            if block.try_reserve_exact(1024 * 1024).is_err() {
                denied = true;
                break;
            }
            block.resize(1024 * 1024, 1_u8);
            blocks.push(block);
        }
        if request.mode == "memory-accounting" {
            println!(
                "{}",
                json!({"schema":"anvl-memory-probe/1",
                "invocation_id":request.invocation_id, "attempted_blocks":attempted,
                "successful_blocks":blocks.len(), "allocation_denied":denied,
                "payload_bytes":blocks.iter().map(Vec::len).sum::<usize>(),
                "capacity_bytes":blocks.iter().map(Vec::capacity).sum::<usize>()})
            );
        }
        std::hint::black_box(blocks);
    }
    if acknowledged && request.mode == "output" {
        println!("{}", "x".repeat(65_537));
        let _ = std::io::stdout().flush();
        std::thread::sleep(Duration::from_secs(2));
    }
    if acknowledged && request.mode == "crash" {
        std::process::abort();
    }
    if acknowledged && request.mode == "nonzero" {
        std::process::exit(13);
    }
    if acknowledged && request.mode == "truncated" {
        print!("{{\"schema\":");
        let _ = std::io::stdout().flush();
        std::process::exit(0);
    }
    if preflight && request.mode == "cpu" {
        loop {
            std::hint::black_box(1_u64.wrapping_add(1));
        }
    }
    if preflight {
        println!(
            "{}",
            json!({"schema":"anvl-host-preflight/0.1",
            "invocation_id":request.invocation_id,
            "class":if passed {"accepted"} else {"resource_exhausted"}})
        );
        if measured {
            let _ = std::io::stdout().flush();
            let mut byte = [0];
            if std::io::stdin().lock().read(&mut byte).ok() != Some(0) {
                std::process::exit(2);
            }
        }
        std::process::exit(if passed { 0 } else { 2 });
    }
    if acknowledged && request.mode == "duplicate" {
        let final_record = json!({"schema":"anvl-host-worker/0.1","invocation_id":request.invocation_id,"kind":"final","sequence":1,"pid":std::process::id(),"value":null,"class":"success","execution":{"encoded":0,"inout":[],"trace":[],"fuel_consumed":0}});
        println!("{final_record}");
        println!("{final_record}");
        std::process::exit(0);
    }
    println!(
        "{}",
        json!({"schema":"anvl-host-worker/0.1","invocation_id":invocation_id,"kind":"final","sequence":1,"pid":pid,"value":null,"class":if passed {"success"} else {"resource_exhausted"},"execution":if passed {Some(json!({"encoded":0,"inout":[],"trace":[],"fuel_consumed":0}))} else {None}})
    );
    std::process::exit(if passed { 0 } else { 2 });
}
