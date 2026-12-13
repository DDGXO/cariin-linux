<div align="center">

# Cariin

**A fast, native Linux browser and work environment,
built for you and your agents.**

![Version](https://img.shields.io/badge/version-0.2.1-blue)
![License](https://img.shields.io/badge/license-MIT-green)
![Platform](https://img.shields.io/badge/platform-Linux-lightgrey)

</div>

![Cariin new tab](assets/newtab.png)

Cariin is an open source browser written in Rust on top of GTK 3 and
WebKitGTK, the native web engine of the Linux desktop. The host is
pure Rust FFI to GTK
and WebKitGTK, the shell UI renders in a WebKit webview, and the whole
release binary is about 1.1 MB.

## Work

Work is an agent canvas inside the browser. Describe an outcome, and
Work breaks it into steps on a canvas you can watch, approve, and turn
into tasks and notes.

![Cariin Work](assets/work.png)

- **Starts from your context.** The active tab, your tasks, and your notes are already there.
- **Approval gate.** Anything that changes something waits for your decision first.
- **Results stay on the canvas.** Steps and result cards live next to your browsing.
- **Your model, your endpoint.** Point Ask and Work at any OpenAI-compatible endpoint.

## Ask

Ask is a sidebar assistant that reads the page you are on. The button
label follows the model you configure in Settings, so it always shows
exactly which model answers.

## Browse

![Cariin browsing](assets/web.png)

### Fast and light

- **Native engine.** WebKitGTK renders pages, Rust runs the shell.
- **Sleeping tabs.** Inactive tabs sleep instead of eating RAM.
- **Built-in blocker.** Tracker blocking with a per-site Shield toggle.

### Designed to live in

- **Vertical tabs.** Pin, sleep, folder, split view, and reopen closed tabs.
- **Spaces and profiles.** Separate contexts, including private profiles.
- **Launcher.** Search the web, tabs, and tasks from one box, with search bangs: `!g`, `!d`, `!b`, `!br`.
- **Essentials.** Keep your everyday sites one click away in the sidebar.

## Built in

| Tasks | Time | Notes |
| --- | --- | --- |
| A task list tied to the pages you found them on, with a Today view on the new tab. | Focus rounds and time by domain, counted on your device. | Markdown notes in a side panel, saved as `.md`. |

## Private by default

- **No account.** Profiles, history, tasks, and notes stay on your machine.
- **Private profiles.** A separate profile that keeps nothing after you close it.
- **Your AI endpoint.** Ask and Work talk to the endpoint you configure, nothing else.

## Settings

![Cariin settings](assets/settings.png)

Theme, search engine, privacy, focus, AI endpoint and model, sites,
performance, and account, each section with real controls.

## Features

- Vertical tabs with pin, sleep, folders, split view, reopen closed
- Spaces and local profiles, including private profiles
- Essentials and bookmarks in the sidebar
- Launcher with search bangs (`!g`, `!d`, `!b`, `!br`)
- Built-in tracker blocker with per-site Shield toggle
- History and downloads
- Tasks, notes, and a focus timer with time by domain
- Ask sidebar and Work canvas on your own AI endpoint
- Settings with real controls per section, light and dark themes
- Agent control over a Unix socket, see cariin-cli below

## Agent CLI

[cariin-cli](https://github.com/DDGXO/cariin-cli) is the agent CLI, in
its own repo. With Cariin open, it drives this window over a Unix
socket: open pages, snapshot element refs, click, list tabs. Without
the GUI, it browses headless on its own, literally CLI only.

GUI commands for agents:

- `eval <js>` runs JavaScript in the active page and prints the JSON
  result.
- `screenshot [path]` saves a PNG of the visible page.
- `watch [url] [--frames N] [--interval secs] [--out folder]` plays a
  video in the window, saves PNG frames at the interval, and writes
  the caption track as a timestamped transcript, so an agent can look
  at the frames one by one and read what was said. No URL watches the
  active page.

- Agent cursor: off by default, so agent clicks fire immediately
  with no glide delay. `click --cursor <ref>` from cariin-cli
  (or `CARIIN_AGENT_CURSOR=1`) shows the amber Agent cursor
  gliding to the target before the click fires, so a human can
  follow along. It never takes the user's own clicks.
- Agent tab: `open --agent <url>` from cariin-cli opens a separate
  tab labeled Agent beside the user's tab. Agent page, click,
  eval, and screenshot act on that tab; the user's tab is
  untouched.

`eval` and `screenshot` need this GUI window. Headless `watch` only
works for a direct media URL with ffmpeg installed.

## Build from source

**Prerequisites:** Rust via rustup, GTK 3 and WebKitGTK 4.1 development libraries.

```sh
git clone https://github.com/DDGXO/cariin-linux.git
cd cariin-linux
cargo build --release
WEBKIT_DISABLE_DMABUF_RENDERER=1 ./target/release/cariin-linux
```

## What's next

- More settings depth and editable themes
- EasyList-based blocking
- Import from other browsers
- Notes as real `.md` files on disk

## Architecture

- Untrusted pages run in native WebKit webviews, separate from the privileged shell UI.
- The core is Rust: tabs, spaces, profiles, tasks, notes, and settings live in one state model.
- Intents flow from the shell UI to the Rust engine over WebKit message handlers.
- The agent CLI talks to the same engine over a Unix socket.

## License

Cariin is licensed under the MIT License. See [LICENSE](LICENSE).
