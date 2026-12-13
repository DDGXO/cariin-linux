macro_rules! head_css_lit {
    () => {
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>Cariin</title>
<style>
:root {
  --bg: #f4f6f8;
  --surface: #ffffff;
  --surface-2: #e9edf1;
  --border: #d8dee5;
  --text: #141a21;
  --muted: #5b6b7a;
  --accent: #2563eb;
  --accent-soft: rgba(37, 99, 235, 0.12);
  --private: #4f46e5;
  --sky: linear-gradient(160deg, #bfe3f5 0%, #e8f4fa 60%, #f7fbfd 100%);
}
html[data-theme="dark"] {
  --bg: #101318;
  --surface: #171c23;
  --surface-2: #1f262f;
  --border: #2a333e;
  --text: #eef1f5;
  --muted: #93a1af;
  --accent: #5b9cf5;
  --accent-soft: rgba(91, 156, 245, 0.16);
  --sky: linear-gradient(160deg, #0b132b 0%, #1c2541 55%, #2b2d42 100%);
}
* { box-sizing: border-box; margin: 0; padding: 0; }
body {
  font-family: system-ui, -apple-system, sans-serif;
  background: var(--bg);
  color: var(--text);
  height: 100vh;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  font-size: 13px;
}
button, input, textarea, select { font: inherit; color: inherit; }
button {
  cursor: pointer;
  border: 1px solid var(--border);
  background: var(--surface);
  border-radius: 8px;
  padding: 5px 10px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
}
button svg { width: 16px; height: 16px; display: block; flex-shrink: 0; }
button:hover { background: var(--surface-2); }
button:disabled { opacity: 0.45; cursor: default; }
button.primary { background: var(--accent); color: #fff; border-color: var(--accent); }
button.primary:hover { filter: brightness(1.08); background: var(--accent); }
.badge {
  background: var(--accent-soft);
  color: var(--accent);
  border-radius: 999px;
  padding: 1px 6px;
  font-size: 10px;
  font-weight: 600;
}
input, textarea, select {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 6px 10px;
  outline: none;
  -webkit-appearance: none;
  appearance: none;
}
input:focus, textarea:focus, select:focus { border-color: var(--accent); }

.sidebar {
  width: 100%; height: 100vh;
  background: var(--bg);
  border-right: 1px solid var(--border);
  display: flex; flex-direction: column; padding: 10px; gap: 8px;
}
.sidebar.compact { align-items: center; padding: 10px 6px; }
.sb-head { display: flex; align-items: center; justify-content: space-between; gap: 6px; width: 100%; }
.mode-tabs { display: flex; gap: 2px; background: var(--surface-2); padding: 3px; border-radius: 9px; border: 1px solid var(--border); }
.mode-tabs button { border: none; background: transparent; padding: 4px 10px; font-weight: 600; }
.mode-tabs button.active { background: var(--surface); box-shadow: 0 1px 4px rgba(0,0,0,0.10); }
.private-bar {
  background: var(--private); color: #fff; border-radius: 8px; padding: 6px 8px;
  display: flex; align-items: center; justify-content: space-between; font-size: 12px;
}
.kept-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
.kept-tile {
  padding: 6px; border-radius: 8px; background: var(--surface); text-align: center;
  font-size: 11px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; border: 1px solid var(--border);
}
.addr-row { display: flex; gap: 4px; align-items: center; }
.addr-row select { flex: 1; min-width: 0; }
.tab-list {
  flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; width: 100%;
}
.tab-row {
  display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-radius: 8px;
  cursor: pointer; border: 1px solid transparent;
}
.tab-row:hover { background: var(--surface-2); }
.tab-row.active { background: var(--surface); border-color: var(--border); font-weight: 600; }
.tab-row.sleeping { opacity: 0.55; }
.tab-title { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.agent-badge { flex: none; background: #f59e0b; color: #1c1005; font-size: 10px; font-weight: 700; padding: 1px 6px; border-radius: 999px; }
.tab-row button { border: none; background: transparent; padding: 2px; }
.utility-tray {
  display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px;
  border-top: 1px solid var(--border); padding-top: 8px; width: 100%;
}
.utility-tray button { font-size: 11px; padding: 6px 4px; display: inline-flex; align-items: center; justify-content: center; }

.topbar {
  width: 100%; max-width: 100%;
  height: 44px; display: flex; flex-wrap: nowrap; align-items: center; gap: 6px; padding: 5px 8px;
  overflow: hidden;
  background: var(--bg);
  border-bottom: 1px solid var(--border);
}
.topbar button { flex: none; width: 30px; height: 30px; padding: 0; }
.topbar button.shield-btn { width: auto; min-width: 30px; padding: 0 6px; }
.topbar button.ask-btn { width: auto; padding: 0 10px; white-space: nowrap; }
.topbar form { flex: 1 1 auto; min-width: 120px; display: flex; gap: 6px; }
.topbar form input { flex: 1 1 auto; min-width: 0; width: 100%; border-radius: 999px; padding: 6px 14px; }
.topbar input.find-input { flex: 0 1 110px; max-width: 110px; min-width: 60px; border-radius: 999px; }
.statusbar {
  height: 26px; padding: 4px 12px; font-size: 11px; color: var(--muted);
  background: var(--bg);
  border-top: 1px solid var(--border);
  display: flex; justify-content: space-between; align-items: center;
}
.stage { flex: 1; overflow-y: auto; display: flex; flex-direction: column; height: 100vh; background: var(--bg); }
.newtab {
  flex: 1; background: var(--sky); display: flex; flex-direction: column;
  justify-content: space-between; padding: 28px 36px; height: 100vh;
}
.newtab-center { max-width: 620px; width: 100%; margin: auto; text-align: center; display: flex; flex-direction: column; gap: 14px; }
.wordmark { font-size: 32px; font-weight: 700; letter-spacing: -0.5px; }
.clock { font-size: 44px; font-weight: 300; }
.newtab-foot { display: flex; justify-content: space-between; align-items: center; font-size: 12px; color: var(--muted); }
.pill {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 999px; padding: 5px 12px; cursor: pointer;
}

.page-body { padding: 20px 28px; max-width: 960px; line-height: 1.6; overflow-y: auto; flex: 1; }
.card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 14px; margin-bottom: 10px;
}
.work-canvas { padding: 20px 28px; flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 12px; }
.work-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 12px; }
.settings-wrap { display: flex; flex: 1; height: 100vh; }
.settings-nav {
  width: 210px;
  background: var(--bg);
  border-right: 1px solid var(--border);
  padding: 12px; overflow-y: auto; display: flex; flex-direction: column; gap: 2px;
}
.settings-nav button { justify-content: flex-start; border: none; background: transparent; padding: 7px 10px; }
.settings-nav button:hover { background: var(--surface-2); }
.settings-nav button.primary { background: var(--accent-soft); color: var(--accent); }
.settings-body { flex: 1; padding: 20px 28px; overflow-y: auto; }
.tool-slot {
  width: 100%; height: 100vh;
  background: var(--bg);
  border-left: 1px solid var(--border);
  display: flex; flex-direction: column; padding: 12px; gap: 8px;
}
.launcher-box {
  width: 100%; height: 100vh;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 14px;
  box-shadow: 0 16px 48px rgba(0,0,0,0.22);
  padding: 14px; display: flex; flex-direction: column; gap: 8px; overflow-y: auto;
}
.tab-ctx-menu {
  position: fixed; z-index: 9999; min-width: 185px; max-height: calc(100vh - 16px); overflow-y: auto;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 10px;
  box-shadow: 0 12px 36px rgba(0,0,0,0.20);
  padding: 4px; display: flex; flex-direction: column; gap: 2px;
}
.tab-ctx-item {
  width: 100%; text-align: left; border: none; background: transparent; border-radius: 7px;
  padding: 6px 10px; font-size: 12px; display: flex; justify-content: space-between; align-items: center;
}
.tab-ctx-item:hover:not(:disabled) { background: var(--surface-2); }
.tab-ctx-item:disabled { opacity: 0.45; cursor: default; }
.tab-ctx-sep { height: 1px; background: var(--border); margin: 3px 4px; }
.tab-ctx-label { padding: 4px 10px 2px; font-size: 11px; color: var(--muted); }
.tab-ctx-sub { padding-left: 18px; font-size: 12px; }
</style>
</head>
"##
    };
}

macro_rules! body_lit {
    () => {
        r##"<body>
<div id="root" style="width:100%;height:100vh;display:flex;flex-direction:column;"></div>
"##
    };
}

macro_rules! script_lit {
    () => {
        r##"<script>
const ROLE = __ROLE__;
let S = null;
let settingsSection = "general";
let settingsSearch = "";
let launcherQuery = "";
let tabMenu = null;

document.addEventListener("click", function(e) {
  if (tabMenu && !e.target.closest(".tab-ctx-menu")) {
    tabMenu = null;
    render();
  }
  // No render otherwise: rebuilding the DOM on every click
  // drops focus from form inputs before typing starts.
});
document.addEventListener("keydown", function(e) {
  if (e.key === "Escape" && tabMenu) {
    tabMenu = null;
    render();
  }
});

function openTabMenu(e, id) {
  e.preventDefault();
  e.stopPropagation();
  const x = Math.max(4, Math.min(e.clientX, window.innerWidth - 196));
  const y = Math.max(4, Math.min(e.clientY, window.innerHeight - 360));
  tabMenu = { id, x, y };
  render();
}

function runTabMenuAction(payload) {
  tabMenu = null;
  intent(payload);
  render();
}

function intent(payload) {
  if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.cariin) {
    window.webkit.messageHandlers.cariin.postMessage(JSON.stringify(payload));
  }
}

window.__cariinUpdate = function(nextState) {
  S = nextState;
  if (S.settings_section) settingsSection = S.settings_section;
  const t = S.settings["ui.theme"] || "system";
  const dark = t === "dark" || (t === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.setAttribute("data-theme", dark ? "dark" : "light");
  render();
};

function esc(str) {
  return String(str ?? "").replace(/[&<>\"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;","\"":"&quot;","'":"&#39;"}[c]));
}

function activeTab() {
  return S.tabs.find(t => t.id === S.active_tab_id) || S.tabs[0];
}

function askLabel() {
  const m = (S && S.settings && S.settings["ai.model"] || "").trim();
  return "Ask " + (m || "gpt-4o-mini");
}

function render() {
  if (!S) return;
  const ae = document.activeElement;
  const focusKey = ae && ae.name ? ae.name : (ae && ae.id ? ae.id : "");
  const focusVal = ae && "value" in ae ? ae.value : null;
  const root = document.getElementById("root");
  if (ROLE === "sidebar") root.innerHTML = renderSidebar();
  else if (ROLE === "topbar") root.innerHTML = renderTopbar();
  else if (ROLE === "statusbar") root.innerHTML = renderStatusbar();
  else if (ROLE === "toolslot") root.innerHTML = renderToolSlot();
  else if (ROLE === "launcher") root.innerHTML = renderLauncher();
  else {
    root.innerHTML = renderStage();
    if (S.launcher_open) {
      const ov = document.createElement("div");
      ov.setAttribute("style", "position:fixed;inset:0;background:rgba(10,15,25,.35);display:flex;align-items:flex-start;justify-content:center;padding-top:90px;z-index:999");
      ov.innerHTML = renderLauncher();
      ov.addEventListener("click", (e) => { if (e.target === ov) intent({type:'launcher_toggle'}); });
      root.appendChild(ov);
    }
  }
  if (focusKey) {
    const el = root.querySelector('[name="' + focusKey + '"]') || document.getElementById(focusKey);
    if (el && el !== document.activeElement) {
      if (focusVal !== null && "value" in el && el.value !== focusVal) el.value = focusVal;
      el.focus();
    }
  }
}

function renderSidebar() {
  const compact = S.sidebar_mode === "compact";
  return `<aside class="sidebar ${compact ? 'compact' : ''}">
    <div class="sb-head">
      <button title="Toggle Sidebar" onclick="intent({type:'set_sidebar_mode',mode:S.sidebar_mode==='expanded'?'compact':'expanded'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/></svg></button>
      ${!compact ? `
        <div class="mode-tabs">
          <button title="Browse" class="${S.mode==='browse'?'active':''}" onclick="intent({type:'set_mode',mode:'browse'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg></button>
          <button title="Work" class="${S.mode==='work'?'active':''}" onclick="intent({type:'set_mode',mode:'work'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="14" x="2" y="7" rx="2"/><path d="M16 21V5a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16"/></svg></button>
        </div>
        <button title="Cmd" onclick="intent({type:'launcher_toggle'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 3a3 3 0 0 0-3 3v12a3 3 0 0 0 3 3 3 3 0 0 0 3-3 3 3 0 0 0-3-3H6a3 3 0 0 0-3 3 3 3 0 0 0 3 3 3 3 0 0 0 3-3V6a3 3 0 0 0-3-3 3 3 0 0 0-3 3 3 3 0 0 0 3 3h12a3 3 0 0 0 3-3 3 3 0 0 0-3-3z"/></svg></button>
      ` : ""}
    </div>
    ${S.is_private && !compact ? `<div class="private-bar"><span>Private</span><button title="Exit" onclick="intent({type:'private_close'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg></button></div>` : ""}
    ${!compact ? `
      <div class="addr-row">
        <select onchange="intent({type:'profile_switch',id:this.value})">
          ${S.profiles.map(p => `<option value="${esc(p.id)}" ${p.id===S.active_profile_id?'selected':''}>${esc(p.name)}${p.is_private?' (Private)':''}</option>`).join("")}
        </select>
        <button title="Priv" onclick="intent({type:'profile_create',name:'Incognito',is_private:true})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg></button>
      </div>
      <div class="kept-grid">
        ${S.kept_sites.map(k => `<button class="kept-tile" onclick="intent({type:'navigate',url:'${esc(k.url)}'})">${esc(k.title)}</button>`).join("")}
      </div>
      <div class="addr-row">
        <select onchange="intent({type:'space_select',id:this.value})">
          ${S.spaces.map(sp => `<option value="${esc(sp.id)}" ${sp.id===S.active_space_id?'selected':''}>${esc(sp.name)}</option>`).join("")}
        </select>
        <button title="New Space" onclick="const n=prompt('Space name');if(n)intent({type:'space_new',name:n})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 10v6"/><path d="M9 13h6"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg></button>
      </div>
    ` : ""}
    <div style="display:flex;gap:4px;width:100%">
      <button title="New Tab" class="primary" style="flex:1" onclick="intent({type:'tab_new'})">${compact?'+':'+ New Tab'}</button>
      ${!compact ? `<button title="Reopen Closed Tab" ${S.closed_tabs&&S.closed_tabs.length?'':'disabled'} onclick="intent({type:'tab_reopen'})">Reopen</button>` : ""}
    </div>
    <div class="tab-list">
      ${S.tabs.map(t => `
        <div class="tab-row ${t.id===S.active_tab_id?'active':''} ${t.sleeping?'sleeping':''}" onclick="intent({type:'tab_select',id:'${esc(t.id)}'})" oncontextmenu="openTabMenu(event,'${esc(t.id)}')">
          <span>${t.pinned?'*':'o'}</span>
          ${t.agent?'<span class="agent-badge" title="Agent tab">Agent</span>':""}
          ${!compact ? `
            <span class="tab-title">${esc(t.title)}</span>
            <button title="Pin" onclick="event.stopPropagation();intent({type:'tab_pin',id:'${esc(t.id)}'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 17v5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/></svg></button>
            <button title="Sleep" onclick="event.stopPropagation();intent({type:'tab_sleep',id:'${esc(t.id)}'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg></button>
            <button title="Close" onclick="event.stopPropagation();intent({type:'tab_close',id:'${esc(t.id)}'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg></button>
          ` : ""}
        </div>
      `).join("")}
    </div>
    ${renderTabContextMenu()}
    ${!compact ? `
      <div class="utility-tray">
        <button title="History" onclick="intent({type:'set_surface',surface:'history'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l4 2"/></svg></button>
        <button title="Downloads" onclick="intent({type:'set_surface',surface:'downloads'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/></svg></button>
        <button title="Tasks" onclick="intent({type:'set_surface',surface:'tasks'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="m9 12 2 2 4-4"/></svg></button>
        <button title="Notes" onclick="intent({type:'set_surface',surface:'notes'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/></svg></button>
        <button title="Time" onclick="intent({type:'set_surface',surface:'time'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg></button>
        <button title="Extensions" onclick="intent({type:'set_surface',surface:'extensions'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19.439 7.85c-.049.322.059.648.289.878l1.568 1.568c.47.47.706 1.087.706 1.704s-.235 1.233-.706 1.704l-1.611 1.611a.98.98 0 0 1-.837.276c-.47-.07-.802-.48-.968-.925a2.501 2.501 0 1 0-3.214 3.214c.446.166.855.497.925.968a.979.979 0 0 1-.276.837l-1.61 1.61a2.404 2.404 0 0 1-1.705.707 2.402 2.402 0 0 1-1.704-.706l-1.568-1.568a1.026 1.026 0 0 0-.877-.29c-.493.074-.84.504-1.02.968a2.5 2.5 0 1 1-3.237-3.237c.464-.18.894-.527.967-1.02a1.026 1.026 0 0 0-.289-.877l-1.568-1.568A2.402 2.402 0 0 1 1.998 12c0-.617.236-1.234.706-1.704L4.23 8.77c.24-.24.581-.353.917-.303.515.077.877.528 1.073 1.01a2.5 2.5 0 1 0 3.259-3.259c-.482-.196-.933-.558-1.01-1.073-.05-.336.062-.676.303-.917l1.525-1.525A2.402 2.402 0 0 1 12 1.998c.617 0 1.234.236 1.704.706l1.568 1.568c.23.23.556.338.877.29.493-.074.84-.504 1.02-.968a2.5 2.5 0 1 1 3.237 3.237c-.464.18-.894.527-.967 1.02Z"/></svg></button>
        <button title="${esc(askLabel())}" onclick="intent({type:'set_tool_slot',slot:'ask'})">Ask</button>
        <button title="Settings" onclick="intent({type:'set_surface',surface:'settings'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/></svg></button>
      </div>
    ` : ""}
  </aside>`;
}

function renderTabContextMenu() {
  if (!tabMenu) return "";
  const t = S.tabs.find(x => x.id === tabMenu.id);
  if (!t) { tabMenu = null; return ""; }
  const hasClosed = S.closed_tabs && S.closed_tabs.length > 0;
  return `<div class="tab-ctx-menu" style="left:${tabMenu.x}px;top:${tabMenu.y}px" onclick="event.stopPropagation()">
    <button class="tab-ctx-item" onclick="runTabMenuAction({type:'tab_reload',id:'${esc(t.id)}'})">Reload Tab</button>
    <button class="tab-ctx-item" onclick="runTabMenuAction({type:'tab_duplicate',id:'${esc(t.id)}'})">Duplicate Tab</button>
    <button class="tab-ctx-item" onclick="runTabMenuAction({type:'tab_copy_link',id:'${esc(t.id)}'})">Copy Link</button>
    <button class="tab-ctx-item" onclick="runTabMenuAction({type:'bookmark_toggle',id:'${esc(t.id)}'})">Bookmark Tab</button>
    <button class="tab-ctx-item" onclick="runTabMenuAction({type:'kept_add',url:'${esc(t.url)}',title:'${esc(t.title)}'})">Add to Essentials</button>
    <div class="tab-ctx-sep"></div>
    <div class="tab-ctx-label">Move Tab to Space</div>
    ${S.spaces.map(sp => `<button class="tab-ctx-item tab-ctx-sub" onclick="runTabMenuAction({type:'tab_move_space',id:'${esc(t.id)}',space_id:'${esc(sp.id)}'})">${esc(sp.name)}${t.space_id===sp.id?' *':''}</button>`).join("")}
    <div class="tab-ctx-sep"></div>
    <button class="tab-ctx-item" onclick="tabMenu=null;if(S.active_tab_id!=='${esc(t.id)}')intent({type:'tab_select',id:'${esc(t.id)}'});if(S.tool_slot!=='ask')intent({type:'set_tool_slot',slot:'ask'});render()">${esc(askLabel())}</button>
    <button class="tab-ctx-item" onclick="runTabMenuAction({type:'split_toggle',id:'${esc(t.id)}'})">Open in Split View</button>
    <button class="tab-ctx-item" ${hasClosed?'':'disabled'} onclick="runTabMenuAction({type:'tab_reopen'})">Reopen Closed Tab</button>
    <div class="tab-ctx-sep"></div>
    <button class="tab-ctx-item" onclick="runTabMenuAction({type:'tab_close',id:'${esc(t.id)}'})">Close Tab</button>
    <button class="tab-ctx-item" onclick="runTabMenuAction({type:'tab_close_others',id:'${esc(t.id)}'})">Close Other Tabs</button>
    <button class="tab-ctx-item" onclick="runTabMenuAction({type:'tab_close_below',id:'${esc(t.id)}'})">Close Tabs Below</button>
  </div>`;
}

function renderTopbar() {
  const tab = activeTab();
  return `<div class="topbar">
    ${S.sidebar_mode==='hidden'?`<button title="Menu" onclick="intent({type:'set_sidebar_mode',mode:'expanded'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="4" x2="20" y1="12" y2="12"/><line x1="4" x2="20" y1="6" y2="6"/><line x1="4" x2="20" y1="18" y2="18"/></svg></button>`:""}
    <button title="Back" ${tab&&tab.can_back?"":"disabled"} onclick="intent({type:'nav_back'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg></button>
    <button title="Forward" ${tab&&tab.can_forward?"":"disabled"} onclick="intent({type:'nav_forward'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg></button>
    <button title="Reload" onclick="intent({type:'nav_reload'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/></svg></button>
    <form onsubmit="event.preventDefault();intent({type:'navigate',url:this.u.value})">
      <input name="u" value="${esc(tab?tab.url:'')}" placeholder="Search or enter address" />
    </form>
    <input class="find-input" placeholder="Find in page" value="${esc(S.find_query)}" onchange="intent({type:'set_find',query:this.value})" />
    <button class="shield-btn" title="Shield" onclick="const u=activeTab()?.url||'';const d=u.replace(/^https?:\\/\\//,'').split('/')[0];if(d)intent({type:'blocker_toggle_site',domain:d})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l7 3v5c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6z"/></svg><span class="badge">${S.total_blocked}</span></button>
    <button title="Bookmark" onclick="intent({type:'bookmark_toggle'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg></button>
    <button title="Notes" onclick="intent({type:'set_tool_slot',slot:'notes'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M18.375 2.625a2.121 2.121 0 1 1 3 3L12 15l-4 1 1-4Z"/></svg></button>
    <button class="ask-btn" title="${esc(askLabel())}" onclick="intent({type:'set_tool_slot',slot:'ask'})">${esc(askLabel())}</button>
    <button title="Split View" onclick="const other=S.tabs.find(t=>t.id!==S.active_tab_id);intent({type:'split_toggle',id:other?other.id:''})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M12 3v18"/></svg></button>
  </div>`;
}

function renderStatusbar() {
  return `<div class="statusbar">
    <span>Profile: ${esc(S.active_profile_id)} | ${esc(S.engine_label || "WebKitGTK Native")} | Blocked: ${S.total_blocked} | Focus: ${S.focus.active ? Math.floor(S.focus.remaining_secs/60)+"m" : "Off"}</span>
    <span>${esc(S.status_notice || "Ready")}</span>
  </div>`;
}

function renderStage() {
  switch (S.active_surface) {
    case "work": return renderWork();
    case "settings": return renderSettings();
    case "history": return renderHistory();
    case "downloads": return renderDownloads();
    case "tasks": return renderTasks();
    case "notes": return renderNotesPage();
    case "time": return renderTime();
    case "extensions": return renderExtensions();
    case "library": return renderLibrary();
    case "onboarding": return renderOnboarding();
    default: return renderNewTab();
  }
}

function renderNewTab() {
  const hhmm = new Date().toTimeString().slice(0,5);
  const dueToday = S.tasks.filter(t => !t.done && t.list === "today").length;
  return `<div class="newtab">
    <div style="display:flex;justify-content:flex-end;gap:8px">
      <button onclick="settingsSection='appearance';intent({type:'set_surface',surface:'settings'})">Customize</button>
      <button onclick="settingsSection='account';intent({type:'set_surface',surface:'settings'})">Account</button>
    </div>
    <div class="newtab-center">
      ${S.settings["ui.newtab-wordmark"]!=="false"?'<div class="wordmark">Cariin</div>':""}
      ${S.settings["ui.newtab-clock"]!=="false"?`<div class="clock">${hhmm}</div>`:""}
      ${S.settings["ui.newtab-greeting"]!=="false"?"<div>Good day</div>":""}
      <form onsubmit="event.preventDefault();intent({type:'navigate',url:this.q.value})">
        <input name="q" style="width:100%;padding:12px 16px;font-size:15px" placeholder="Search the web or enter URL" />
      </form>
    </div>
    <div class="newtab-foot">
      <span class="pill">Trackers Blocked: ${S.total_blocked}</span>
      <span class="pill" onclick="intent({type:'set_surface',surface:'time'})">Focus: ${S.focus.active?"Active":"25m"}</span>
      <span class="pill" onclick="intent({type:'set_surface',surface:'tasks'})">Today Tasks: ${dueToday}</span>
    </div>
  </div>`;
}

function renderToolSlot() {
  if (S.tool_slot === "ask") {
    return `<aside class="tool-slot">
      <div style="display:flex;justify-content:space-between"><strong>${esc(askLabel())}</strong><button title="Close" onclick="intent({type:'set_tool_slot',slot:'none'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg></button></div>
      <div style="flex:1;overflow-y:auto;display:flex;flex-direction:column;gap:8px">
        ${S.ask_messages.map(m => `<div class="card"><strong>${esc(m.role)}:</strong> ${esc(m.content)}</div>`).join("")}
      </div>
      <form style="display:flex;gap:4px" onsubmit="event.preventDefault();intent({type:'ask_send',prompt:this.p.value});this.p.value=''">
        <input name="p" style="flex:1" placeholder="Ask about this page..." />
        <button class="primary" type="submit">Send</button>
      </form>
      <button onclick="intent({type:'ask_continue_in_work'})">Continue in Work</button>
    </aside>`;
  }
  return `<aside class="tool-slot">
    <div style="display:flex;justify-content:space-between"><strong>Notes (Side)</strong><button title="Close" onclick="intent({type:'set_tool_slot',slot:'none'})"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg></button></div>
    <form style="display:flex;flex-direction:column;gap:6px" onsubmit="event.preventDefault();intent({type:'note_save',id:'',title:this.t.value,content:this.c.value})">
      <input name="t" placeholder="Note title" />
      <textarea name="c" rows="8" placeholder="Markdown note..."></textarea>
      <button class="primary" type="submit">Save .md</button>
    </form>
  </aside>`;
}

function renderWork() {
  return `<div class="work-canvas">
    <h2>Work Canvas</h2>
    <form style="display:flex;gap:8px" onsubmit="event.preventDefault();intent({type:'work_start',objective:this.obj.value})">
      <input name="obj" style="flex:1" value="${esc(S.work.objective)}" placeholder="Describe an outcome..." />
      <button class="primary" type="submit">Run Work</button>
    </form>
    ${S.work.pending_approval ? `
      <div class="card" style="border-color:var(--accent)">
        <strong>Human Decision Gate</strong>
        <p>${esc(S.work.pending_approval)}</p><br>
        <button class="primary" onclick="intent({type:'work_approve',approved:true})">Approve</button>
        <button onclick="intent({type:'work_approve',approved:false})">Reject</button>
      </div>
    ` : ""}
    <div class="work-grid">
      ${S.work.steps.map(st => `<div class="card"><strong>${esc(st.helper)}</strong><p>${esc(st.title)}</p><small>${esc(st.status)}</small></div>`).join("")}
      ${S.work.cards.map(c => `<div class="card"><strong>${esc(c.title)}</strong><p>${esc(c.body)}</p><br><button onclick="intent({type:'task_add',title:'${esc(c.title)}'})">+ Task</button> <button onclick="intent({type:'note_save',id:'',title:'${esc(c.title)}',content:'${esc(c.body)}'})">+ Note</button></div>`).join("")}
    </div>
  </div>`;
}

function renderHistory() {
  return `<div class="page-body">
    <div style="display:flex;justify-content:space-between;margin-bottom:12px"><h2>History</h2><button onclick="intent({type:'history_clear'})">Clear History</button></div>
    ${S.history.map(h => `<div class="card"><a href="#" onclick="intent({type:'navigate',url:'${esc(h.url)}'})">${esc(h.title)}</a><div><small>${esc(h.url)}</small></div></div>`).join("") || "<p>No history.</p>"}
  </div>`;
}

function renderDownloads() {
  return `<div class="page-body">
    <div style="display:flex;justify-content:space-between;margin-bottom:12px"><h2>Downloads</h2><button onclick="intent({type:'download_clear'})">Clear</button></div>
    ${S.downloads.map(d => `<div class="card"><strong>${esc(d.filename)}</strong> - ${esc(d.status)} (${d.progress_pct}%)</div>`).join("") || "<p>No downloads.</p>"}
  </div>`;
}

function renderTasks() {
  return `<div class="page-body">
    <h2>Tasks</h2><br>
    <form style="display:flex;gap:8px;margin-bottom:12px" onsubmit="event.preventDefault();intent({type:'task_add',title:this.t.value,source_url:activeTab()?.url||''});this.t.value=''">
      <input name="t" style="flex:1" placeholder="e.g. Review docs tomorrow" />
      <button class="primary" type="submit">Add Task</button>
    </form>
    ${S.tasks.map(t => `<div class="card"><label><input type="checkbox" ${t.done?"checked":""} onchange="intent({type:'task_toggle',id:'${esc(t.id)}'})"/> <strong>${esc(t.title)}</strong></label> <small>[${esc(t.list)}] ${esc(t.source_url)}</small></div>`).join("") || "<p>No tasks.</p>"}
  </div>`;
}

function renderNotesPage() {
  return `<div class="page-body">
    <h2>Notes (.md)</h2><br>
    <form class="card" style="display:flex;flex-direction:column;gap:8px" onsubmit="event.preventDefault();intent({type:'note_save',id:'',title:this.t.value,content:this.c.value});this.t.value='';this.c.value=''">
      <input name="t" placeholder="Note title" />
      <textarea name="c" rows="4" placeholder="Markdown content"></textarea>
      <button class="primary" type="submit">Create Note</button>
    </form>
    ${S.notes.map(n => `<div class="card"><strong>${esc(n.title)}</strong><p>${esc(n.content)}</p><button onclick="intent({type:'note_delete',id:'${esc(n.id)}'})">Delete</button></div>`).join("")}
  </div>`;
}

function renderTime() {
  return `<div class="page-body">
    <h2>Time & Focus</h2><br>
    <div class="card">
      <h3>Focus Round (${S.focus.active ? "Active" : "Idle"})</h3>
      <p>Remaining: ${Math.floor(S.focus.remaining_secs/60)}m ${S.focus.remaining_secs%60}s</p><br>
      <button class="primary" onclick="intent({type:'focus_toggle'})">${S.focus.active ? "Stop Focus" : "Start 25m Focus"}</button>
    </div>
    <h3>Time by Domain</h3><br>
    ${S.time_entries.map(e => `<div class="card">${esc(e.domain)}: ${e.seconds}s</div>`).join("") || "<p>No recorded site time yet.</p>"}
  </div>`;
}

function renderExtensions() {
  return `<div class="page-body">
    <h2>Extensions</h2><br>
    ${S.extensions.map(e => `<div class="card" style="display:flex;justify-content:space-between;align-items:center"><div><strong>${esc(e.name)}</strong> (${esc(e.version)})<br><small>${esc(e.description)}</small></div><button onclick="intent({type:'ext_toggle',id:'${esc(e.id)}'})">${e.enabled?"Enabled":"Disabled"}</button></div>`).join("")}
  </div>`;
}

function renderLibrary() {
  return `<div class="page-body"><h2>Library & Bookmarks</h2><br>${S.bookmarks.map(b => `<div class="card">${esc(b.title)} - ${esc(b.url)}</div>`).join("") || "<p>No bookmarks.</p>"}</div>`;
}

function searchPreset(val) {
  if (!val || val === "https://duckduckgo.com/?q=" || val === "duckduckgo") return "duckduckgo";
  if (val === "https://www.google.com/search?q={query}" || val === "google") return "google";
  if (val === "https://www.bing.com/search?q={query}" || val === "bing") return "bing";
  if (val === "https://search.brave.com/search?q={query}" || val === "brave") return "brave";
  return "custom";
}

function onSearchPresetChange(preset) {
  const map = {
    duckduckgo: "https://duckduckgo.com/?q=",
    google: "https://www.google.com/search?q={query}",
    bing: "https://www.bing.com/search?q={query}",
    brave: "https://search.brave.com/search?q={query}"
  };
  if (map[preset]) {
    intent({type:'setting_set',key:'search.engine',value:map[preset]});
  } else {
    const cur = S.settings["search.engine"] || "";
    const nextVal = searchPreset(cur) === "custom" ? cur : "https://kagi.com/search?q={query}";
    intent({type:'setting_set',key:'search.engine',value:nextVal});
  }
}

function settingToggle(key, label) {
  const on = S.settings[key] !== "false";
  return `<div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>${label}</span><button onclick="intent({type:'setting_set',key:'${key}',value:'${on ? "false" : "true"}'})">${on ? "On" : "Off"}</button></div>`;
}

function renderSettings() {
  const cats = ["general","appearance","tabs","profiles","search","privacy","features","agent","focus","work","ai","sites","performance","account","about"];
  if (!cats.includes(settingsSection)) settingsSection = "general";
  const curSearch = S.settings["search.engine"] || "https://duckduckgo.com/?q=";
  const preset = searchPreset(curSearch);
  const sleeping = S.tabs.filter(t => t.sleeping).length;
  let body = "";
  if (settingsSection === "general") {
    body = `
      ${settingToggle("ui.newtab-wordmark", "New Tab Wordmark")}
      ${settingToggle("ui.newtab-clock", "New Tab Clock")}
      ${settingToggle("ui.newtab-greeting", "New Tab Greeting")}
      <div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>Sidebar</span><span>
        <button onclick="intent({type:'set_sidebar_mode',mode:'expanded'})">Expanded</button>
        <button onclick="intent({type:'set_sidebar_mode',mode:'compact'})">Compact</button>
        <button onclick="intent({type:'set_sidebar_mode',mode:'hidden'})">Hidden</button></span></div>`;
  } else if (settingsSection === "appearance") {
    body = `
      <div class="card">
        <label>Theme: <select onchange="intent({type:'setting_set',key:'ui.theme',value:this.value})">
          <option value="system" ${S.settings["ui.theme"]==="system"?"selected":""}>System</option>
          <option value="light" ${S.settings["ui.theme"]==="light"?"selected":""}>Light</option>
          <option value="dark" ${S.settings["ui.theme"]==="dark"?"selected":""}>Dark</option>
        </select></label>
      </div>
      ${settingToggle("ui.newtab-wordmark", "New Tab Wordmark")}
      ${settingToggle("ui.newtab-clock", "New Tab Clock")}
      ${settingToggle("ui.newtab-greeting", "New Tab Greeting")}`;
  } else if (settingsSection === "tabs") {
    body = `
      <div class="card">Open tabs: ${S.tabs.length} | Sleeping: ${sleeping} | Closed: ${(S.closed_tabs||[]).length}</div>
      <div class="card" style="display:flex;gap:8px">
        <button class="primary" onclick="intent({type:'tab_new'})">New Tab</button>
        <button ${(S.closed_tabs||[]).length ? "" : "disabled"} onclick="intent({type:'tab_reopen'})">Reopen Closed Tab</button>
        <button onclick="S.tabs.filter(t => t.id !== S.active_tab_id && !t.sleeping).forEach(t => intent({type:'tab_sleep',id:t.id}))">Sleep Inactive Tabs</button>
      </div>
      ${S.tabs.map(t => `<div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>${esc(t.title)}${t.sleeping ? " (sleeping)" : ""}</span><span><button onclick="intent({type:'tab_select',id:'${esc(t.id)}'})">Open</button> <button onclick="intent({type:'tab_close',id:'${esc(t.id)}'})">Close</button></span></div>`).join("")}`;
  } else if (settingsSection === "profiles") {
    body = `
      ${S.profiles.map(p => `<div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>${esc(p.name)}${p.is_private ? " (Private)" : ""}${p.id===S.active_profile_id ? " - active" : ""}</span><button ${p.id===S.active_profile_id ? "disabled" : ""} onclick="intent({type:'profile_switch',id:'${esc(p.id)}'})">Switch</button></div>`).join("")}
      <div class="card"><button onclick="intent({type:'profile_create',name:'Incognito',is_private:true})">New Private Profile</button></div>`;
  } else if (settingsSection === "search") {
    body = `
      <div class="card" style="display:flex;flex-direction:column;gap:8px">
        <label>Search Engine: <select onchange="onSearchPresetChange(this.value)">
          <option value="duckduckgo" ${preset==="duckduckgo"?"selected":""}>Engine 1</option>
          <option value="google" ${preset==="google"?"selected":""}>Engine 2</option>
          <option value="bing" ${preset==="bing"?"selected":""}>Engine 3</option>
          <option value="brave" ${preset==="brave"?"selected":""}>Engine 4</option>
          <option value="custom" ${preset==="custom"?"selected":""}>Custom</option>
        </select></label>
        <label>Search URL Template: <input style="width:320px" value="${esc(curSearch)}" onchange="intent({type:'setting_set',key:'search.engine',value:this.value})" placeholder="https://example.com/search?q={query}" /></label>
        <small style="color:var(--muted)">Bangs: !g, !d, !b, !br</small>
      </div>`;
  } else if (settingsSection === "privacy") {
    body = `
      <div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>Tracker Blocker (blocked: ${S.total_blocked})</span><button onclick="intent({type:'blocker_toggle_global'})">${S.settings["privacy.blocker"]==="false"?"Off":"On"}</button></div>
      <div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>History (${S.history.length} entries)</span><button onclick="intent({type:'history_clear'})">Clear History</button></div>
      <div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>Downloads (${S.downloads.length})</span><button onclick="intent({type:'download_clear'})">Clear Downloads</button></div>
      <div class="card"><button onclick="intent({type:'profile_create',name:'Incognito',is_private:true})">New Private Profile</button></div>`;
  } else if (settingsSection === "features") {
    body = `
      <div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>Tracker Blocker</span><button onclick="intent({type:'blocker_toggle_global'})">${S.settings["privacy.blocker"]==="false"?"Off":"On"}</button></div>
      ${settingToggle("ui.newtab-wordmark", "New Tab Wordmark")}
      ${settingToggle("ui.newtab-clock", "New Tab Clock")}
      ${settingToggle("ui.newtab-greeting", "New Tab Greeting")}
      <div class="card" style="display:flex;gap:8px;flex-wrap:wrap">
        <button onclick="intent({type:'launcher_toggle'})">Launcher</button>
        <button onclick="intent({type:'set_tool_slot',slot:'ask'})">${esc(askLabel())}</button>
        <button onclick="intent({type:'set_tool_slot',slot:'notes'})">Notes Panel</button>
        <button onclick="intent({type:'set_surface',surface:'extensions'})">Extensions</button>
        <button onclick="intent({type:'set_surface',surface:'library'})">Library</button>
      </div>`;
  } else if (settingsSection === "agent") {
    const cursorOn = S.settings["agent.cursor"] === "true";
    body = `
      <div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>Agent Cursor<br><small style="color:var(--muted)">Show the amber Agent cursor gliding to click targets. Off: clicks fire immediately. CLI --cursor / --no-cursor still wins.</small></span><button onclick="intent({type:'setting_set',key:'agent.cursor',value:'${cursorOn ? "false" : "true"}'})">${cursorOn ? "On" : "Off"}</button></div>
      <div class="card">
        <strong>Vault</strong><br>
        <small style="color:var(--muted)">Same vault as cariin-cli: ~/.dgxo/cariin/vault.json. Passwords are never shown here.</small>
        ${(S.vault_entries||[]).map(e => `<div style="display:flex;justify-content:space-between;align-items:center;padding:6px 0;border-top:1px solid var(--border)"><span><strong>${esc(e.name)}</strong><br><small>${esc(e.username)}</small></span><button onclick="intent({type:'vault_remove',name:'${esc(e.name)}'})">Remove</button></div>`).join("") || '<div style="padding:6px 0">Vault is empty.</div>'}
        <form style="display:flex;gap:6px;flex-wrap:wrap;margin-top:8px" onsubmit="event.preventDefault();intent({type:'vault_add',name:this.n.value,username:this.u.value,password:this.p.value});this.p.value=''">
          <input name="n" placeholder="Name (e.g. github)" required />
          <input name="u" placeholder="Username" required />
          <input name="p" type="password" placeholder="Password" required />
          <button class="primary" type="submit">Add to Vault</button>
        </form>
      </div>
      <div class="card" style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px">
        <span><strong>Record</strong><br><small style="color:var(--muted)">Capture this window into ~/.dgxo/cariin/recording.mp4 (same as cariin-cli record).</small></span>
        <span><input id="record-seconds" type="number" value="10" min="1" max="600" style="width:70px" /> seconds
        <button class="primary" onclick="intent({type:'record_start',seconds:parseInt(document.getElementById('record-seconds').value)||10})">Record</button></span>
      </div>
      <div class="card">
        <strong>Monitor</strong><br>
        <small style="color:var(--muted)">Watch a page for changes (same as cariin-cli monitor). Output: ~/.dgxo/cariin/last-monitor.log</small>
        <form style="display:flex;gap:6px;flex-wrap:wrap;margin-top:8px" onsubmit="event.preventDefault();intent({type:'monitor_start',url:this.url.value,interval:parseInt(this.interval.value)||10,count:parseInt(this.count.value)||6})">
          <input name="url" style="flex:1;min-width:220px" placeholder="https://example.com" required />
          <input name="interval" type="number" value="10" min="1" style="width:70px" title="Interval seconds" />
          <input name="count" type="number" value="6" min="1" style="width:70px" title="Checks" />
          <button class="primary" type="submit">Monitor</button>
        </form>
      </div>`;
  } else if (settingsSection === "focus") {
    body = `
      <div class="card">
        <h3>Focus Round (${S.focus.active ? "Active" : "Idle"})</h3>
        <p>Remaining: ${Math.floor(S.focus.remaining_secs/60)}m ${S.focus.remaining_secs%60}s</p><br>
        <button class="primary" onclick="intent({type:'focus_toggle'})">${S.focus.active ? "Stop Focus" : "Start 25m Focus"}</button>
        <button onclick="intent({type:'set_surface',surface:'time'})">Time by Domain</button>
      </div>`;
  } else if (settingsSection === "work") {
    body = `
      <div class="card" style="display:flex;flex-direction:column;gap:8px">
        <span>Objective: ${esc(S.work.objective || "-")}</span>
        <span>Steps: ${S.work.steps.length} | Cards: ${S.work.cards.length}</span>
        <span><button class="primary" onclick="intent({type:'set_mode',mode:'work'});intent({type:'set_surface',surface:'work'})">Open Work</button></span>
      </div>`;
  } else if (settingsSection === "ai") {
    body = `
      <div class="card" style="display:flex;flex-direction:column;gap:8px">
        <label>AI Endpoint: <input style="width:300px" value="${esc(S.settings["ai.endpoint"]||"")}" onchange="intent({type:'setting_set',key:'ai.endpoint',value:this.value})" placeholder="http://localhost:11434/v1/chat/completions" /></label>
        <label>AI Model: <input style="width:300px" value="${esc(S.settings["ai.model"]||"")}" onchange="intent({type:'setting_set',key:'ai.model',value:this.value})" placeholder="gpt-4o-mini" /></label>
        <small style="color:var(--muted)">Ask button label follows the model name.</small>
      </div>`;
  } else if (settingsSection === "sites") {
    body = `
      <div class="card">Essentials (${S.kept_sites.length})</div>
      ${S.kept_sites.map(k => `<div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>${esc(k.title)}<br><small>${esc(k.url)}</small></span><button onclick="intent({type:'navigate',url:'${esc(k.url)}'})">Open</button></div>`).join("") || '<div class="card">No essentials yet. Right-click a tab, Add to Essentials.</div>'}`;
  } else if (settingsSection === "performance") {
    body = `
      <div class="card">Open tabs: ${S.tabs.length} | Sleeping: ${sleeping} | Trackers blocked: ${S.total_blocked}</div>
      <div class="card" style="display:flex;gap:8px">
        <button onclick="S.tabs.filter(t => t.id !== S.active_tab_id && !t.sleeping).forEach(t => intent({type:'tab_sleep',id:t.id}))">Sleep Inactive Tabs</button>
        <button onclick="intent({type:'history_clear'})">Clear History</button>
        <button onclick="intent({type:'download_clear'})">Clear Downloads</button>
      </div>`;
  } else if (settingsSection === "account") {
    body = `
      <div class="card">Active profile: ${esc((S.profiles.find(p => p.id===S.active_profile_id)||{}).name || S.active_profile_id)}</div>
      ${S.profiles.map(p => `<div class="card" style="display:flex;justify-content:space-between;align-items:center"><span>${esc(p.name)}${p.is_private ? " (Private)" : ""}</span><button ${p.id===S.active_profile_id ? "disabled" : ""} onclick="intent({type:'profile_switch',id:'${esc(p.id)}'})">Switch</button></div>`).join("")}`;
  } else {
    body = `
      <div class="card" style="display:flex;flex-direction:column;gap:6px">
        <strong>Cariin</strong>
        <span>Engine: ${esc(S.engine_label || "WebKitGTK Native")}</span>
        <span>Profile: ${esc(S.active_profile_id)} | Space: ${esc(S.active_space_id)}</span>
        <span>Tabs: ${S.tabs.length} | History: ${S.history.length} | Notes: ${S.notes.length} | Tasks: ${S.tasks.length}</span>
      </div>`;
  }
  return `<div class="settings-wrap">
    <div class="settings-nav">
      <input name="settings-search" placeholder="Search settings" value="${esc(settingsSearch)}" oninput="settingsSearch=this.value;render()" />
      ${cats.filter(c => c.includes(settingsSearch.toLowerCase())).map(c => `<button class="${settingsSection===c?'primary':''}" onclick="settingsSection='${c}';intent({type:'set_surface',surface:'settings',section:'${c}'});render()">${c.toUpperCase()}</button>`).join("")}
    </div>
    <div class="settings-body">
      <h2>Settings: ${esc(settingsSection.toUpperCase())}</h2><br>
      ${body}
    </div>
  </div>`;
}

function renderLauncher() {
  return `<div class="launcher-box">
    <form style="display:flex;gap:6px" onsubmit="event.preventDefault();if(launcherQuery.trim()){intent({type:'navigate',url:launcherQuery});launcherQuery='';intent({type:'launcher_toggle'})}">
      <input autofocus style="flex:1" value="${esc(launcherQuery)}" oninput="launcherQuery=this.value" placeholder="Search web (!g !d !b !br), URL, tabs, or task..." />
      <button class="primary" type="submit">Go</button>
    </form>
    <button onclick="if(launcherQuery){intent({type:'task_add',title:launcherQuery});launcherQuery='';intent({type:'launcher_toggle'})}">Create Task from Input</button>
    ${S.tabs.filter(t => t.title.toLowerCase().includes(launcherQuery.toLowerCase())).map(t => `<button onclick="intent({type:'tab_select',id:'${esc(t.id)}'});intent({type:'launcher_toggle'})">Tab: ${esc(t.title)}</button>`).join("")}
  </div>`;
}

function renderOnboarding() {
  return `<div class="page-body" style="margin:auto">
    <div class="card">
      <h1>Welcome to Cariin</h1>
      <p>Native WebKitGTK browser and Work environment.</p><br>
      <button class="primary" onclick="intent({type:'onboarding_finish',theme:'light'})">Start with Light Theme</button>
      <button onclick="intent({type:'onboarding_finish',theme:'dark'})">Start with Dark Theme</button>
    </div>
  </div>`;
}
</script>
</body>
</html>
"##
    };
}

#[allow(dead_code)]
pub const HEAD_CSS: &str = head_css_lit!();
#[allow(dead_code)]
pub const BODY: &str = body_lit!();
#[allow(dead_code)]
pub const SCRIPT: &str = script_lit!();

pub const UI_HTML: &str = concat!(head_css_lit!(), body_lit!(), script_lit!());
