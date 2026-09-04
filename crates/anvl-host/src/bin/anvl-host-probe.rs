#![forbid(unsafe_code)]

use serde::Deserialize;
use serde_json::json;
use std::io::BufRead;
use std::io::Write;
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
    if std::env::args().nth(1).as_deref() != Some("--sealed-worker") {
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
    println!(
        "{}",
        json!({"schema":"anvl-host-worker/0.1","invocation_id":request.invocation_id,"kind":"ready","sequence":0,"pid":std::process::id(),"value":null,"class":null,"execution":null})
    );
    let _ = std::io::stdout().flush();
    let mut control = String::new();
    let acknowledged = std::io::stdin().lock().read_line(&mut control).is_ok_and(|bytes| bytes > 0)
        && serde_json::from_str::<serde_json::Value>(&control).is_ok_and(|frame| {
            frame == json!({"schema":"anvl-host-control/0.1","invocation_id":request.invocation_id,"kind":"continue","sequence":0})
        });
    let passed = passed && acknowledged;
    if acknowledged && request.mode == "memory" {
        let mut blocks = Vec::new();
        for _ in 0..300 {
            let mut block = Vec::new();
            if block.try_reserve_exact(1024 * 1024).is_err() {
                break;
            }
            block.resize(1024 * 1024, 1_u8);
            blocks.push(block);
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
    if acknowledged && request.mode == "duplicate" {
        let final_record = json!({"schema":"anvl-host-worker/0.1","invocation_id":request.invocation_id,"kind":"final","sequence":1,"pid":std::process::id(),"value":null,"class":"success","execution":{"encoded":0,"inout":[],"trace":[],"fuel_consumed":0}});
        println!("{final_record}");
        println!("{final_record}");
        std::process::exit(0);
    }
    println!(
        "{}",
        json!({"schema":"anvl-host-worker/0.1","invocation_id":request.invocation_id,"kind":"final","sequence":1,"pid":std::process::id(),"value":null,"class":if passed {"success"} else {"resource_exhausted"},"execution":if passed {Some(json!({"encoded":0,"inout":[],"trace":[],"fuel_consumed":0}))} else {None}})
    );
    std::process::exit(if passed { 0 } else { 2 });
}
