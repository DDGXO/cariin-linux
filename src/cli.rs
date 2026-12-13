#[cfg(unix)]
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
#[cfg(unix)]
use std::path::PathBuf;

#[cfg(unix)]
use crate::json::{self, JsonVal};

pub fn is_cli_command(arg: &str) -> bool {
    matches!(arg, "ping" | "open" | "open-agent" | "snapshot" | "page" | "click" | "tabs" | "eval" | "screenshot" | "watch")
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
    eprintln!("Usage: cariin <ping|open <url>|open --agent <url>|open-agent <url>|snapshot|page|click [--cursor] [--trusted|--no-trusted] <ref>|tabs|eval <js>|screenshot [path]|watch [url] [--frames N] [--interval secs] [--out folder]>");
}

#[cfg(unix)]
fn send_command(cmd: &str) -> Option<String> {
    let sock_path = data_dir().join("agent.sock");
    let mut stream = UnixStream::connect(&sock_path).ok()?;
    writeln!(stream, "{cmd}").ok()?;
    stream.flush().ok()?;
    let mut resp = String::new();
    let mut reader = BufReader::new(&stream);
    reader.read_line(&mut resp).ok()?;
    let resp = resp.trim().to_string();
    if resp.is_empty() { None } else { Some(resp) }
}

#[cfg(unix)]
fn has_agent_tab() -> bool {
    let Some(resp) = send_command("tabs") else { return false };
    let Some(val) = json::parse(&resp) else { return false };
    let Some(tabs) = val.as_obj().and_then(|o| o.get("tabs")).and_then(JsonVal::as_arr) else {
        return false;
    };
    tabs.iter().any(|t| {
        t.as_obj()
            .is_some_and(|o| matches!(o.get("agent"), Some(JsonVal::Bool(true))))
    })
}

// The tab a wait should watch: the agent tab for agent work, the
// user's active tab otherwise.
#[cfg(unix)]
fn tracked_tab(agent: bool) -> Option<(String, String)> {
    let resp = send_command("tabs")?;
    let val = json::parse(&resp)?;
    let tabs = val.as_obj()?.get("tabs")?.as_arr()?;
    for t in tabs {
        let o = t.as_obj()?;
        let is_agent = matches!(o.get("agent"), Some(JsonVal::Bool(true)));
        let active = matches!(o.get("active"), Some(JsonVal::Bool(true)));
        if (agent && is_agent) || (!agent && (active || tabs.len() == 1)) {
            return Some((
                o.get("url").and_then(JsonVal::as_str).unwrap_or("").into(),
                o.get("title").and_then(JsonVal::as_str).unwrap_or("").into(),
            ));
        }
    }
    None
}

#[cfg(unix)]
fn page_items(agent: bool) -> Option<Vec<(String, String, String, String)>> {
    let resp = send_command(if agent { "page agent" } else { "page active" })?;
    let val = json::parse(&resp)?;
    let obj = val.as_obj()?;
    if !matches!(obj.get("ok"), Some(JsonVal::Bool(true))) {
        return None;
    }
    let items = obj.get("items")?.as_arr()?;
    Some(
        items
            .iter()
            .filter_map(|it| {
                let o = it.as_obj()?;
                Some((
                    o.get("ref").and_then(JsonVal::as_str).unwrap_or("").into(),
                    o.get("kind").and_then(JsonVal::as_str).unwrap_or("").into(),
                    o.get("label").and_then(JsonVal::as_str).unwrap_or("").into(),
                    o.get("href").and_then(JsonVal::as_str).unwrap_or("").into(),
                ))
            })
            .collect(),
    )
}

#[cfg(unix)]
fn items_signature(items: &[(String, String, String, String)]) -> String {
    items
        .iter()
        .map(|(r, k, l, h)| format!("{r}|{k}|{l}|{h}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(unix)]
fn click_expected(
    click_ref: &str,
    prev_url: &str,
    prev_items: &[(String, String, String, String)],
) -> Option<String> {
    if click_ref.starts_with("@p") {
        let (_, kind, _, href) = prev_items.iter().find(|(r, _, _, _)| r == click_ref)?;
        if kind == "link"
            && (href.starts_with("http://") || href.starts_with("https://"))
            && href.split('#').next() != prev_url.split('#').next()
        {
            return Some(href.clone());
        }
        return None;
    }
    if click_ref.starts_with("@e") {
        let resp = send_command("snapshot")?;
        let val = json::parse(&resp)?;
        let refs = val.as_obj()?.get("refs")?.as_arr()?;
        for item in refs {
            let o = item.as_obj()?;
            if o.get("ref").and_then(JsonVal::as_str) == Some(click_ref) {
                let kind = o.get("kind").and_then(JsonVal::as_str).unwrap_or("");
                let url = o.get("url").and_then(JsonVal::as_str).unwrap_or("");
                if matches!(kind, "tab" | "essential")
                    && !url.is_empty()
                    && url != prev_url
                    && url != "cariin://newtab"
                {
                    return Some(url.to_string());
                }
                return None;
            }
        }
    }
    None
}

// A navigating click returns only once the destination URL/title is
// active and its page items are readable and stable across polls, so
// `page` right after shows the destination. A non-navigating click
// returns after a short grace period with no change.
#[cfg(unix)]
fn wait_click(
    prev_url: &str,
    prev_title: &str,
    prev_sig: &str,
    expected: Option<&str>,
    agent: bool,
) -> Option<(String, String)> {
    let start = std::time::Instant::now();
    let deadline = start + std::time::Duration::from_secs(15);
    let grace = start + std::time::Duration::from_millis(1200);
    let mut last: Option<(String, String)> = None;
    let mut stable = 0u32;
    loop {
        let now = std::time::Instant::now();
        if let Some((url, title)) = tracked_tab(agent) {
            let items = page_items(agent);
            let sig = items.as_ref().map(|it| items_signature(it)).unwrap_or_default();
            let item_count = items.as_ref().map(|it| it.len()).unwrap_or(0);
            let changed = url != prev_url
                || title != prev_title
                || sig != prev_sig
                || (item_count == 0 && !prev_sig.is_empty());
            let navigated = match expected {
                Some(target) => {
                    // Reopening the URL already shown (agent tab
                    // reuse) counts once its page is readable.
                    let norm = |u: &str| {
                        u.trim()
                            .trim_start_matches("https://")
                            .trim_start_matches("http://")
                            .trim_end_matches('/')
                            .to_string()
                    };
                    url == target
                        || url.starts_with(target)
                        || url != prev_url
                        || norm(&url) == norm(target)
                }
                None => changed,
            };
            if navigated {
                if !url.is_empty() && url != "cariin://newtab" && item_count > 0 {
                    let key = (url.clone(), sig);
                    if last.as_ref() == Some(&key) {
                        stable += 1;
                    } else {
                        stable = 0;
                        last = Some(key);
                    }
                    if stable >= 2 {
                        return Some((url, title));
                    }
                } else {
                    stable = 0;
                    last = None;
                }
            } else if expected.is_none() && now >= grace {
                return Some((url, title));
            }
        } else if expected.is_none() && now >= grace {
            return tracked_tab(agent);
        }
        if now >= deadline {
            return tracked_tab(agent);
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
}

#[cfg(unix)]
pub fn run(args: &[String]) -> i32 {
    if args.is_empty() {
        print_usage();
        return 1;
    }
    if args[0] == "watch" {
        // Frame capture and transcript logic lives in cariin-cli.
        match std::process::Command::new("cariin-cli").args(args).status() {
            Ok(status) => return status.code().unwrap_or(1),
            Err(_) => {
                eprintln!("cariin: watch needs cariin-cli in PATH");
                return 1;
            }
        }
    }
    // open --agent <url> is the agent-tab form of open.
    let agent_open = args[0] == "open-agent" || (args[0] == "open" && args.get(1).is_some_and(|a| a == "--agent"));
    let verb_owned = if agent_open { "open-agent".to_string() } else { args[0].clone() };
    let verb_args: Vec<String> = if args[0] == "open" && agent_open {
        let mut v = vec!["open-agent".to_string()];
        v.extend_from_slice(&args[2.min(args.len())..]);
        v
    } else {
        args.to_vec()
    };
    // click [--cursor|--no-cursor] <ref>: cursor is off by
    // default, --cursor (or env CARIIN_AGENT_CURSOR=1) shows it.
    let mut click_cursor: Option<bool> = if crate::agent::agent_cursor_env() { Some(true) } else { None };
    let mut click_trusted = true;
    let mut verb_args = verb_args;
    if verb_owned == "click" {
        verb_args.retain(|a| {
            if a == "--cursor" { click_cursor = Some(true); false }
            else if a == "--no-cursor" { click_cursor = Some(false); false }
            else if a == "--trusted" { click_trusted = true; false }
            else if a == "--no-trusted" { click_trusted = false; false }
            else { true }
        });
    }
    let cmd = match verb_owned.as_str() {
        "ping" | "snapshot" | "page" | "tabs" => verb_owned.clone(),
        "open" | "open-agent" | "click" | "eval" => {
            let args = &verb_args;
            if args.len() < 2 || args[1].trim().is_empty() {
                print_usage();
                return 1;
            }
            if verb_owned == "click" {
                format!("click {}{}{}", match click_cursor { Some(true) => "--cursor ", Some(false) => "--no-cursor ", None => "" }, if click_trusted { "--trusted " } else { "--no-trusted " }, args[1..].join(" "))
            } else {
                format!("{} {}", args[0], args[1..].join(" "))
            }
        }
        "screenshot" => {
            let raw = args.get(1).map(String::as_str).unwrap_or("screenshot.png");
            let path = std::path::Path::new(raw);
            let abs = if path.is_absolute() {
                path.to_path_buf()
            } else {
                std::env::current_dir().unwrap_or_default().join(path)
            };
            format!("screenshot {}", abs.display())
        }
        _ => {
            print_usage();
            return 1;
        }
    };
    let sock_path = data_dir().join("agent.sock");
    let verb = verb_owned.as_str();
    // Page clicks land on the agent tab when one exists; window
    // clicks and plain open act on the user's active tab.
    let track_agent = verb == "open-agent"
        || (verb == "click" && verb_args.get(1).is_some_and(|a| a.starts_with("@p")) && has_agent_tab());
    let (prev_url, prev_title) = if matches!(verb, "open" | "open-agent" | "click") {
        tracked_tab(track_agent).unwrap_or_default()
    } else {
        (String::new(), String::new())
    };
    let prev_items = if matches!(verb, "open" | "open-agent" | "click") {
        page_items(track_agent).unwrap_or_default()
    } else {
        Vec::new()
    };
    let expected = if verb == "click" {
        click_expected(&verb_args[1], &prev_url, &prev_items)
    } else if matches!(verb, "open" | "open-agent") {
        Some(verb_args[1].clone())
    } else {
        None
    };
    let Some(resp_owned) = send_command(&cmd) else {
        eprintln!("cariin: cannot connect to {}", sock_path.display());
        return 1;
    };
    if matches!(verb, "open" | "open-agent" | "click") {
        let ok = json::parse(&resp_owned)
            .and_then(|v| v.as_obj().and_then(|o| o.get("ok").cloned()))
            .map(|v| matches!(v, JsonVal::Bool(true)))
            .unwrap_or(false);
        if ok {
            if let Some((url, title)) = wait_click(
                &prev_url,
                &prev_title,
                &items_signature(&prev_items),
                expected.as_deref(),
                track_agent,
            ) {
                println!(
                    "{{\"ok\":true,\"url\":{},\"title\":{}}}",
                    json::escape(&url),
                    json::escape(&title)
                );
                return 0;
            }
        }
    }
    let resp = resp_owned.as_str();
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
