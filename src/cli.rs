#[cfg(unix)]
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
#[cfg(unix)]
use std::path::PathBuf;

#[cfg(unix)]
use crate::json::{self, JsonVal};

pub fn is_cli_command(arg: &str) -> bool {
    matches!(arg, "ping" | "open" | "snapshot" | "page" | "click" | "tabs")
}

#[cfg(unix)]
fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("CARIIN_DATA_DIR") {
        return PathBuf::from(dir);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(&home).join(".local/share/cariin")
}

fn print_usage() {
    eprintln!("Usage: cariin <ping|open <url>|snapshot|page|click <ref>|tabs>");
}

#[cfg(unix)]
pub fn run(args: &[String]) -> i32 {
    if args.is_empty() {
        print_usage();
        return 1;
    }
    let cmd = match args[0].as_str() {
        "ping" | "snapshot" | "page" | "tabs" => args[0].clone(),
        "open" | "click" => {
            if args.len() < 2 || args[1].trim().is_empty() {
                print_usage();
                return 1;
            }
            format!("{} {}", args[0], args[1..].join(" "))
        }
        _ => {
            print_usage();
            return 1;
        }
    };
    let sock_path = data_dir().join("agent.sock");
    let mut stream = match UnixStream::connect(&sock_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cariin: cannot connect to {}: {e}", sock_path.display());
            return 1;
        }
    };
    if let Err(e) = writeln!(stream, "{cmd}").and_then(|()| stream.flush()) {
        eprintln!("cariin: write failed: {e}");
        return 1;
    }
    let mut resp = String::new();
    let mut reader = BufReader::new(&stream);
    if let Err(e) = reader.read_line(&mut resp) {
        eprintln!("cariin: read failed: {e}");
        return 1;
    }
    let resp = resp.trim_end_matches(&['\r', '\n'][..]);
    if resp.is_empty() {
        eprintln!("cariin: empty response from {}", sock_path.display());
        return 1;
    }
    if args[0] == "snapshot" {
        let Some(val) = json::parse(resp) else {
            eprintln!("cariin: invalid snapshot JSON");
            return 1;
        };
        let Some(refs) = val.as_obj().and_then(|o| o.get("refs")).and_then(JsonVal::as_arr) else {
            eprintln!("cariin: missing refs in snapshot");
            return 1;
        };
        for item in refs {
            let Some(o) = item.as_obj() else { continue };
            let r = o.get("ref").and_then(JsonVal::as_str).unwrap_or("");
            let kind = o.get("kind").and_then(JsonVal::as_str).unwrap_or("");
            let label = o.get("label").and_then(JsonVal::as_str).unwrap_or("");
            let url = o.get("url").and_then(JsonVal::as_str).unwrap_or("");
            if url.is_empty() {
                println!("{r} {kind} \"{label}\"");
            } else {
                println!("{r} {kind} \"{label}\" {url}");
            }
        }
    } else if args[0] == "page" {
        let Some(val) = json::parse(resp) else {
            eprintln!("cariin: invalid page JSON");
            return 1;
        };
        let Some(obj) = val.as_obj() else {
            eprintln!("cariin: invalid page response");
            return 1;
        };
        if obj.get("ok").and_then(JsonVal::as_bool) != Some(true) {
            let err = obj.get("error").and_then(JsonVal::as_str).unwrap_or("page error");
            eprintln!("cariin: {err}");
            return 1;
        }
        let Some(items) = obj.get("items").and_then(JsonVal::as_arr) else {
            eprintln!("cariin: missing items in page response");
            return 1;
        };
        for item in items {
            let Some(o) = item.as_obj() else { continue };
            let r = o.get("ref").and_then(JsonVal::as_str).unwrap_or("");
            let kind = o.get("kind").and_then(JsonVal::as_str).unwrap_or("");
            let label = o.get("label").and_then(JsonVal::as_str).unwrap_or("");
            let href = o.get("href").and_then(JsonVal::as_str).unwrap_or("");
            if kind == "link" && !href.is_empty() {
                println!("{r} {kind} \"{label}\" {href}");
            } else {
                println!("{r} {kind} \"{label}\"");
            }
        }
    } else {
        println!("{resp}");
    }
    0
}

#[cfg(not(unix))]
pub fn run(_args: &[String]) -> i32 {
    eprintln!("cariin: Unix domain socket transport is only available on Unix targets");
    1
}
