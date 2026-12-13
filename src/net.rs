use std::process::Command;
use crate::json;

const TRACKER_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "google-analytics.com",
    "googletagmanager.com",
    "facebook.net",
    "adservice.google.com",
    "ads.yahoo.com",
    "scorecardresearch.com",
    "taboola.com",
    "outbrain.com",
];

fn encode_query(q: &str) -> String {
    q.bytes()
        .map(|b| match b {
            b' ' => "+".to_string(),
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn format_search_url(search_engine: &str, encoded: &str) -> String {
    let tmpl = match search_engine.trim().to_lowercase().as_str() {
        "duckduckgo" | "" => "https://duckduckgo.com/?q={query}",
        "google" => "https://www.google.com/search?q={query}",
        "bing" => "https://www.bing.com/search?q={query}",
        "brave" => "https://search.brave.com/search?q={query}",
        _ => search_engine.trim(),
    };
    if tmpl.contains("{query}") {
        tmpl.replace("{query}", encoded)
    } else {
        format!("{tmpl}{encoded}")
    }
}

pub fn normalize_url_or_search(raw: &str, search_engine: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "cariin://newtab".into();
    }
    if trimmed.starts_with("cariin://")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("file://")
    {
        return trimmed.to_string();
    }
    let bangs = [
        ("!br ", "brave"),
        ("!g ", "google"),
        ("!d ", "duckduckgo"),
        ("!b ", "bing"),
    ];
    let lower = trimmed.to_lowercase();
    for (prefix, engine) in bangs {
        if lower.starts_with(prefix) {
            let query = trimmed[prefix.len()..].trim();
            if !query.is_empty() {
                return format_search_url(engine, &encode_query(query));
            }
        }
    }
    if trimmed.contains('.') && !trimmed.contains(' ') {
        return format!("https://{trimmed}");
    }
    format_search_url(search_engine, &encode_query(trimmed))
}

pub fn extract_domain(url: &str) -> String {
    let without_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    without_scheme
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_lowercase()
}

pub fn is_blocked_domain(domain: &str, blocker_enabled: bool, paused: &[String]) -> bool {
    if !blocker_enabled {
        return false;
    }
    if paused.iter().any(|p| domain == p || domain.ends_with(&format!(".{p}"))) {
        return false;
    }
    TRACKER_DOMAINS.iter().any(|t| domain == *t || domain.ends_with(&format!(".{t}")))
}

pub fn is_focus_blocked(domain: &str, focus_active: bool, blocked_domains: &[String]) -> bool {
    if !focus_active {
        return false;
    }
    blocked_domains.iter().any(|d| domain == d || domain.ends_with(&format!(".{d}")))
}

pub fn ask_ai(endpoint: &str, api_key: &str, model: &str, prompt: &str, page_ctx: &str) -> String {
    if endpoint.trim().is_empty() {
        return format!("Local Assistant (AI endpoint not configured in Settings -> AI): '{prompt}' on {page_ctx}.");
    }
    let body = format!(
        "{{\"model\":{},\"messages\":[{{\"role\":\"system\",\"content\":\"You are Ask Cariin.\"}},{{\"role\":\"user\",\"content\":{}}}]}}",
        json::escape(model),
        json::escape(&format!("Context: {page_ctx}\n\nQuestion: {prompt}"))
    );
    let mut cmd = Command::new("curl");
    cmd.args(["-fsSL", "--max-time", "12", "-H", "Content-Type: application/json"]);
    if !api_key.trim().is_empty() {
        cmd.args(["-H", &format!("Authorization: Bearer {api_key}")]);
    }
    cmd.args(["-d", &body, endpoint]);
    match cmd.output() {
        Ok(out) if out.status.success() => {
            let txt = String::from_utf8_lossy(&out.stdout).to_string();
            if let Some(val) = json::parse(&txt) {
                if let Some(choices) = val.as_obj().and_then(|o| o.get("choices")).and_then(|c| c.as_arr()) {
                    if let Some(msg) = choices.first().and_then(|c| c.as_obj()).and_then(|c| c.get("message")).and_then(|m| m.as_obj()).and_then(|m| m.get("content")).and_then(|s| s.as_str()) {
                        return msg.to_string();
                    }
                }
            }
            txt
        }
        Ok(out) => format!("AI request failed ({}): {}", out.status, String::from_utf8_lossy(&out.stderr).trim()),
        Err(e) => format!("AI request error: {e}"),
    }
}
