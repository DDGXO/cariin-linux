#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc;

use crate::engine;
use crate::json::{self, JsonVal};
use crate::model::{AppState, SidebarMode};
use crate::net;
#[cfg(unix)]
use crate::store;

pub struct PageItem {
    pub ref_id: String,
    pub kind: String,
    pub label: String,
    pub href: String,
}

pub const PAGE_COLLECT_JS: &str = r#"(function(){
  function vis(el){
    var s=window.getComputedStyle(el);
    if(s.display==='none'||s.visibility==='hidden'||s.opacity==='0')return false;
    var r=el.getBoundingClientRect();
    return r.width>0&&r.height>0;
  }
  var sel='h1,h2,h3,p,li,a,button,input,textarea,select,img,[role="button"]';
  var nodes=document.querySelectorAll(sel);
  var refs=[],items=[];
  for(var i=0;i<nodes.length;i++){
    var el=nodes[i];
    if(!vis(el))continue;
    var tag=el.tagName;
    var kind='button';
    var href='';
    if(tag==='H1'||tag==='H2'||tag==='H3'){kind='heading';}
    else if(tag==='P'||tag==='LI'){kind='text';}
    else if(tag==='IMG'){kind='image';href=el.currentSrc||el.src||'';}
    else if(tag==='A'){kind='link';href=el.href||'';}
    else if(tag==='INPUT'||tag==='TEXTAREA'||tag==='SELECT'){kind='input';}
    var txt=(el.innerText||el.value||el.getAttribute('alt')||el.getAttribute('aria-label')||el.getAttribute('placeholder')||el.getAttribute('title')||'').replace(/\s+/g,' ').trim();
    if(!txt&&kind==='input')txt=el.getAttribute('type')||'input';
    if(!txt)continue;
    if(txt.length>300)txt=txt.slice(0,300);
    refs.push(el);
    items.push({kind:kind,label:txt,href:href});
  }
  window.__cariinRefs=refs;
  return JSON.stringify(items);
})()"#;

pub fn parse_page_items(raw_json: &str) -> Result<Vec<PageItem>, String> {
    let val = json::parse(raw_json).ok_or_else(|| "invalid page JSON".to_string())?;
    let arr = val.as_arr().ok_or_else(|| "expected JSON array".to_string())?;
    let mut items = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        let Some(o) = item.as_obj() else { continue };
        let kind = o.get("kind").and_then(JsonVal::as_str).unwrap_or("button").to_string();
        let label_raw = o.get("label").and_then(JsonVal::as_str).unwrap_or("");
        let label: String = label_raw.chars().take(300).collect();
        let href = o.get("href").and_then(JsonVal::as_str).unwrap_or("").to_string();
        items.push(PageItem {
            ref_id: format!("@p{}", i + 1),
            kind,
            label,
            href,
        });
    }
    Ok(items)
}

pub fn format_page_response(items: &[PageItem]) -> String {
    let parts: Vec<String> = items
        .iter()
        .map(|it| {
            format!(
                r#"{{"ref":{},"kind":{},"label":{},"href":{}}}"#,
                json::escape(&it.ref_id),
                json::escape(&it.kind),
                json::escape(&it.label),
                json::escape(&it.href)
            )
        })
        .collect();
    format!(r#"{{"ok":true,"items":[{}]}}"#, parts.join(","))
}

// Embed the script as an expression instead of calling eval(), so
// pages whose CSP forbids eval still run it. Statement scripts that
// do not parse as an expression fall back to eval_wrap_js_fallback.
pub fn eval_wrap_js(script: &str) -> String {
    format!(
        "(function(){{try{{var v=({script}\n);var out;try{{out=JSON.stringify(v===undefined?null:v);}}catch(e2){{out=JSON.stringify(String(v));}}return JSON.stringify({{ok:true,result:JSON.parse(out)}});}}catch(e){{return JSON.stringify({{ok:false,error:String(e&&e.message?e.message:e)}});}}}})()"
    )
}

pub fn eval_wrap_js_fallback(script: &str) -> String {
    let inner = json::escape(script);
    format!(
        r#"(function(){{try{{var v=eval({inner});var out;try{{out=JSON.stringify(v===undefined?null:v);}}catch(e2){{out=JSON.stringify(String(v));}}return JSON.stringify({{ok:true,result:JSON.parse(out)}});}}catch(e){{return JSON.stringify({{ok:false,error:String(e&&e.message?e.message:e)}});}}}})()"#
    )
}

// The agent cursor is off by default so agent clicks fire
// immediately with no glide delay. It only shows when a click
// asks for it (--cursor) or the GUI process runs with
// CARIIN_AGENT_CURSOR=1.
pub fn agent_cursor_env() -> bool {
    matches!(
        std::env::var("CARIIN_AGENT_CURSOR").ok().as_deref(),
        Some("1") | Some("true") | Some("yes") | Some("on")
    )
}

// Parse a click argument:
// "[--cursor|--no-cursor] [--trusted|--no-trusted] <ref>".
// Returns (ref, show_cursor, trusted). Trusted native mouse
// events are the default: pages reject synthetic DOM clicks
// (event.isTrusted is false), e.g. video ad Skip buttons.
// --no-trusted forces the plain DOM click path.
pub fn parse_click_arg(arg: &str) -> (&str, bool, bool) {
    let mut cursor = agent_cursor_env();
    let mut trusted = true;
    let mut rest = arg.trim();
    loop {
        if let Some(r) = rest.strip_prefix("--no-cursor") {
            cursor = false;
            rest = r.trim_start();
        } else if let Some(r) = rest.strip_prefix("--cursor") {
            cursor = true;
            rest = r.trim_start();
        } else if let Some(r) = rest.strip_prefix("--no-trusted") {
            trusted = false;
            rest = r.trim_start();
        } else if let Some(r) = rest.strip_prefix("--trusted") {
            trusted = true;
            rest = r.trim_start();
        } else {
            break;
        }
    }
    (rest, cursor, trusted)
}

// Probe for a trusted native click: scroll the element into
// view, optionally glide the agent cursor to it, and return
// the viewport center as "x,y". The native side then sends a
// real mouse press/release at that point, so the page sees
// event.isTrusted === true. No DOM click happens here.
pub fn click_probe_js(index: usize, show_cursor: bool) -> String {
    let cursor_fn = if show_cursor { agent_cursor_js() } else { "" };
    let draw = if show_cursor {
        "try{cariinAgentCursor(x,y,null);}catch(e){}"
    } else { "" };
    format!(
        r#"(function(){{{cursor_fn}
  var els=window.__cariinRefs||[];
  var el=els[{index}];
  if(!el)return "missing";
  try{{el.scrollIntoView({{block:"center",inline:"center",behavior:"instant"}});}}
  catch(e){{if(el.scrollIntoView)el.scrollIntoView({{block:"center"}});}}
  var r=el.getBoundingClientRect();
  if(r.width===0&&r.height===0)return "missing";
  var x=Math.max(1,Math.min(window.innerWidth-2,r.left+r.width/2));
  var y=Math.max(1,Math.min(window.innerHeight-2,r.top+r.height/2));
  {draw}
  return x+","+y;
}})()"#
    )
}

// Shared agent cursor overlay: a fixed amber arrow with an Agent
// label that glides from its previous position to the target point
// over about 1.4 seconds, fires the callback at arrival, stays briefly,
// then fades out. pointer-events is none, so it never steals the
// user's own clicks.
fn agent_cursor_js() -> &'static str {
    r##"function cariinAgentCursor(tx,ty,done){
  var prev=window.__cariinAgentCursorPos||{x:24,y:24};
  var old=document.getElementById('cariin-agent-cursor');
  if(old)old.remove();
  var d=document.createElement('div');
  d.id='cariin-agent-cursor';
  d.setAttribute('aria-hidden','true');
  d.style.cssText='position:fixed;left:0;top:0;z-index:2147483647;pointer-events:none;opacity:0;transform:translate('+prev.x+'px,'+prev.y+'px);transition:transform 1400ms cubic-bezier(.22,.61,.36,1),opacity 120ms linear;will-change:transform,opacity;';
  // Build the arrow with DOM calls, never raw HTML: strict
  // pages (YouTube) enforce Trusted Types and throw on it.
  var svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
  svg.setAttribute('width','52');svg.setAttribute('height','52');
  svg.setAttribute('viewBox','0 0 24 24');
  svg.setAttribute('style','display:block;filter:drop-shadow(0 1px 2px rgba(0,0,0,.45))');
  var path=document.createElementNS('http://www.w3.org/2000/svg','path');
  path.setAttribute('d','M4 2 L20 12 L12.5 13.5 L9 21 Z');
  path.setAttribute('fill','#f59e0b');path.setAttribute('stroke','#ffffff');
  path.setAttribute('stroke-width','1.4');path.setAttribute('stroke-linejoin','round');
  svg.appendChild(path);d.appendChild(svg);
  var tag=document.createElement('span');
  tag.textContent='Agent';
  tag.style.cssText='position:absolute;left:36px;top:34px;background:#f59e0b;color:#1c1005;font:700 15px system-ui,sans-serif;padding:3px 10px;border-radius:999px;white-space:nowrap;box-shadow:0 1px 3px rgba(0,0,0,.35)';
  d.appendChild(tag);
  (document.body||document.documentElement).appendChild(d);
  window.__cariinAgentCursorPos={x:tx,y:ty};
  // Force a reflow so the transition starts from the previous
  // position even when animation frames are throttled.
  void d.offsetWidth;
  d.style.opacity='1';
  d.style.transform='translate('+tx+'px,'+ty+'px)';
  setTimeout(function(){
    d.style.transition='transform 90ms ease-out,opacity 400ms linear 900ms';
    d.style.transform='translate('+tx+'px,'+ty+'px) scale(.82)';
    if(done)done();
    setTimeout(function(){d.style.opacity='0';},120);
    setTimeout(function(){if(d.parentNode)d.remove();},2100);
  },1450);
}"##
}

pub fn click_page_js(index: usize, show_cursor: bool) -> String {
    if !show_cursor {
        // No overlay, no glide, no delay: click right away.
        return format!(
            r#"(function(){{
  var els=window.__cariinRefs||[];
  var el=els[{index}];
  if(!el)return "missing";
  try{{el.scrollIntoView({{block:"center",inline:"center",behavior:"instant"}});}}
  catch(e){{if(el.scrollIntoView)el.scrollIntoView({{block:"center"}});}}
  el.click();
  return "ok";
}})()"#
        );
    }
    let cursor = agent_cursor_js();
    format!(
        r#"(function(){{{cursor}
  var els=window.__cariinRefs||[];
  var el=els[{index}];
  if(!el)return "missing";
  try{{el.scrollIntoView({{block:"center",inline:"center",behavior:"instant"}});}}
  catch(e){{if(el.scrollIntoView)el.scrollIntoView({{block:"center"}});}}
  var r=el.getBoundingClientRect();
  var x=Math.max(0,Math.min(window.innerWidth-4,r.left+r.width/2));
  var y=Math.max(0,Math.min(window.innerHeight-4,r.top+r.height/2));
  try{{cariinAgentCursor(x,y,function(){{el.click();}});}}
  catch(e){{el.click();}}
  return "ok";
}})()"#
    )
}

// Cursor overlay for shell UI controls (@e refs): glide to the
// element whose title or text matches the label. The native side
// applies the actual intent after the glide, so this only draws.
pub fn shell_cursor_js(label: &str) -> String {
    let cursor = agent_cursor_js();
    let want = json::escape(label);
    format!(
        r#"(function(){{{cursor}
  var want={want};
  var nodes=document.querySelectorAll('button,.tab-row,.kept-tile,[title]');
  var found=null;
  for(var i=0;i<nodes.length;i++){{
    var n=nodes[i];
    var title=n.getAttribute('title')||'';
    var text=(n.textContent||'').replace(/\s+/g,' ').trim();
    if(title===want||text===want){{found=n;break;}}
    if(!found&&want&&text.indexOf(want)>=0)found=n;
  }}
  if(!found)return "missing";
  var r=found.getBoundingClientRect();
  if(r.width===0&&r.height===0)return "missing";
  var x=Math.max(0,Math.min(window.innerWidth-4,r.left+r.width/2));
  var y=Math.max(0,Math.min(window.innerHeight-4,r.top+r.height/2));
  cariinAgentCursor(x,y,null);
  return "ok";
}})()"#
    )
}

pub struct AgentRequest {
    pub cmd: String,
    pub reply: mpsc::Sender<String>,
}

pub struct AgentRef {
    pub ref_id: String,
    pub kind: String,
    pub label: String,
    pub id: String,
    pub url: String,
}

pub fn build_refs(s: &AppState) -> Vec<AgentRef> {
    let mut refs = Vec::new();
    let mut idx = 1usize;

    // Agent refs only ever point at the agent tab, never at a
    // user tab.
    for t in s.tabs.iter().filter(|t| t.agent && t.profile_id == s.active_profile_id) {
        refs.push(AgentRef {
            ref_id: format!("@e{idx}"),
            kind: "tab".into(),
            label: if t.agent && !t.title.starts_with("Agent") {
                format!("Agent: {}", t.title)
            } else {
                t.title.clone()
            },
            id: t.id.clone(),
            url: t.url.clone(),
        });
        idx += 1;
    }

    for k in s.kept_sites.iter().filter(|k| k.profile_id == s.active_profile_id) {
        refs.push(AgentRef {
            ref_id: format!("@e{idx}"),
            kind: "essential".into(),
            label: k.title.clone(),
            id: k.id.clone(),
            url: k.url.clone(),
        });
        idx += 1;
    }

    let ask_model = s
        .settings
        .get("ai.model")
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .unwrap_or("gpt-4o-mini");
    let ask_label = format!("Ask {ask_model}");

    let buttons = [
        ("shield", "Shield"),
        ("star", "Star"),
        ("note", "Note"),
        ("ask", ask_label.as_str()),
        ("sidebar", "Toggle Sidebar"),
        ("browse", "Browse"),
        ("work", "Work"),
    ];
    for (id, label) in buttons {
        refs.push(AgentRef {
            ref_id: format!("@e{idx}"),
            kind: "button".into(),
            label: label.into(),
            id: id.into(),
            url: String::new(),
        });
        idx += 1;
    }

    refs
}

pub fn handle_command(state: &mut AppState, cmd_line: &str) -> (String, bool) {
    let trimmed = cmd_line.trim();
    if trimmed.is_empty() {
        return (r#"{"ok":false,"error":"empty command"}"#.into(), false);
    }

    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let verb = parts.next().unwrap_or("");
    let arg = parts.next().map(str::trim).unwrap_or("");

    match verb {
        "ping" => (r#"{"ok":true}"#.into(), false),
        "settings" => {
            let section = if arg.is_empty() { "general" } else { arg };
            let intent = format!(
                r#"{{"type":"set_surface","surface":"settings","section":{}}}"#,
                json::escape(section)
            );
            match crate::engine::apply_intent(state, &intent) {
                Ok(()) => (
                    format!(r#"{{"ok":true,"surface":"settings","section":{}}}"#, json::escape(section)),
                    true,
                ),
                Err(e) => (format!(r#"{{"ok":false,"error":{}}}"#, json::escape(&e)), false),
            }
        }
        // Agent open always lands in the agent tab. There is no
        // agent path that navigates a user tab.
        "open" | "open-agent" => {
            if arg.is_empty() {
                return (r#"{"ok":false,"error":"missing url"}"#.into(), false);
            }
            let intent = format!(r#"{{"type":"agent_open","url":{}}}"#, json::escape(arg));
            match engine::apply_intent(state, &intent) {
                Ok(()) => {
                    let tab_id = state.agent_tab().map(|t| t.id.as_str()).unwrap_or("");
                    (
                        format!(
                            r#"{{"ok":true,"agent":true,"label":"Agent","tab_id":{}}}"#,
                            json::escape(tab_id)
                        ),
                        true,
                    )
                }
                Err(e) => (format!(r#"{{"ok":false,"error":{}}}"#, json::escape(&e)), false),
            }
        }
        "tabs" => {
            let tabs_json: Vec<String> = state
                .tabs
                .iter()
                .filter(|t| t.profile_id == state.active_profile_id)
                .map(|t| {
                    format!(
                        r#"{{"id":{},"title":{},"url":{},"active":{},"agent":{},"label":{}}}"#,
                        json::escape(&t.id),
                        json::escape(&t.title),
                        json::escape(&t.url),
                        t.id == state.active_tab_id,
                        t.agent,
                        json::escape(if t.agent { "Agent" } else { "" })
                    )
                })
                .collect();
            (format!(r#"{{"ok":true,"tabs":[{}]}}"#, tabs_json.join(",")), false)
        }
        "snapshot" => {
            let base = engine::project_state_json(state);
            let refs = build_refs(state);
            let refs_json: Vec<String> = refs
                .iter()
                .map(|r| {
                    format!(
                        r#"{{"ref":{},"kind":{},"label":{},"id":{},"url":{}}}"#,
                        json::escape(&r.ref_id),
                        json::escape(&r.kind),
                        json::escape(&r.label),
                        json::escape(&r.id),
                        json::escape(&r.url)
                    )
                })
                .collect();
            let prefix = base.strip_suffix('}').unwrap_or(&base);
            (format!(r#"{prefix},"refs":[{}]}}"#, refs_json.join(",")), false)
        }
        "click" => {
            let (arg, _cursor, _trusted) = parse_click_arg(arg);
            if arg.is_empty() {
                return (r#"{"ok":false,"error":"missing ref"}"#.into(), false);
            }
            let refs = build_refs(state);
            let Some(target) = refs.into_iter().find(|r| r.ref_id == arg) else {
                return (r#"{"ok":false,"error":"unknown ref"}"#.into(), false);
            };
            let intent = match target.kind.as_str() {
                "tab" => {
                    let is_agent = state.tabs.iter().any(|t| t.id == target.id && t.agent);
                    if !is_agent {
                        return (r#"{"ok":false,"error":"agent commands only work in the agent tab"}"#.into(), false);
                    }
                    format!(r#"{{"type":"tab_select","id":{}}}"#, json::escape(&target.id))
                }
                "essential" => format!(r#"{{"type":"agent_open","url":{}}}"#, json::escape(&target.url)),
                "button" => match target.id.as_str() {
                    "shield" => {
                        let url = state.active_tab().map(|t| t.url.as_str()).unwrap_or("");
                        let domain = net::extract_domain(url);
                        if domain.is_empty() {
                            return (r#"{"ok":true}"#.into(), false);
                        }
                        format!(r#"{{"type":"blocker_toggle_site","domain":{}}}"#, json::escape(&domain))
                    }
                    "star" => r#"{"type":"bookmark_toggle"}"#.into(),
                    "note" => r#"{"type":"set_tool_slot","slot":"notes"}"#.into(),
                    "ask" => r#"{"type":"set_tool_slot","slot":"ask"}"#.into(),
                    "split" => {
                        return (r#"{"ok":false,"error":"agent commands only work in the agent tab"}"#.into(), false);
                    }
                    "sidebar" => {
                        let next_mode = if state.sidebar_mode == SidebarMode::Expanded {
                            "compact"
                        } else {
                            "expanded"
                        };
                        format!(r#"{{"type":"set_sidebar_mode","mode":{}}}"#, json::escape(next_mode))
                    }
                    "browse" => r#"{"type":"set_mode","mode":"browse"}"#.into(),
                    "work" => r#"{"type":"set_mode","mode":"work"}"#.into(),
                    _ => return (r#"{"ok":false,"error":"unknown ref"}"#.into(), false),
                },
                _ => return (r#"{"ok":false,"error":"unknown ref"}"#.into(), false),
            };
            match engine::apply_intent(state, &intent) {
                Ok(()) => (r#"{"ok":true}"#.into(), true),
                Err(e) => (format!(r#"{{"ok":false,"error":{}}}"#, json::escape(&e)), false),
            }
        }
        _ => (format!(r#"{{"ok":false,"error":"unknown command: {verb}"}}"#), false),
    }
}

#[cfg(unix)]
fn handle_client(mut stream: UnixStream, tx: &mpsc::Sender<AgentRequest>) {
    let mut line = String::new();
    let mut reader = BufReader::new(&stream);
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let (reply_tx, reply_rx) = mpsc::channel();
    if tx.send(AgentRequest { cmd: line, reply: reply_tx }).is_err() {
        let _ = writeln!(stream, r#"{{"ok":false,"error":"agent channel closed"}}"#);
        return;
    }
    let resp = reply_rx
        .recv()
        .unwrap_or_else(|_| r#"{"ok":false,"error":"no response"}"#.into());
    let _ = writeln!(stream, "{resp}");
    let _ = stream.flush();
}

#[cfg(unix)]
pub fn start_socket_server(tx: mpsc::Sender<AgentRequest>) {
    let dir = store::data_dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let sock_path = dir.join("agent.sock");
    let _ = fs::remove_file(&sock_path);
    let Ok(listener) = UnixListener::bind(&sock_path) else {
        return;
    };
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let tx_clone = tx.clone();
            std::thread::spawn(move || {
                handle_client(stream, &tx_clone);
            });
        }
    });
}

#[cfg(not(unix))]
pub fn start_socket_server(_tx: mpsc::Sender<AgentRequest>) {}
