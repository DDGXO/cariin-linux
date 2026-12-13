# Changelog

All notable changes to Cariin Linux are documented here.
Format follows Keep a Changelog.

## [0.3.5] - 2026-12-13

### Added
- Settings gains an Agent section matching the CLI: Vault
  entries from `~/.dgxo/cariin/vault.json` with add/remove
  (passwords are never shown), Record and Monitor buttons
  running the same cariin-cli commands, and an Agent Cursor
  toggle. CLI `--cursor` / `--no-cursor` still win over the
  toggle. The agent socket gains `settings [section]`.
- Trusted agent clicks only send native mouse events inside
  the webview; the user's real pointer is never moved.

### Fixed
- Settings section stays in sync when opened from the agent
  socket or the settings navigation.
- Agent page operations bring the agent tab forward even
  while Settings is open, so Record captures real frames.
- Form focus and typed values survive UI re-renders.

## [0.3.4] - 2026-12-13

### Fixed
- Agent page clicks now send a real native mouse press/release
  into the webview by default, so pages see a trusted event
  (`event.isTrusted === true`) and strict players accept clicks
  such as ad Skip. `click --no-trusted <ref>` forces the plain
  DOM click; the reply reports `trusted` and `via`.

## [0.3.3] - 2026-12-13

### Changed
- Agent cursor is off by default: page and shell agent clicks
  fire immediately with no glide delay. `click --cursor <ref>`
  or `CARIIN_AGENT_CURSOR=1` shows the amber cursor gliding to
  the target first.

## [0.3.2] - 2026-12-13

### Fixed
- The Agent tab now shows alone as the active tab when the agent
  works. It no longer opens in a split pane beside the user's
  tab; user tabs stay in the sidebar.
- Every agent command (open, click, page, eval, screenshot,
  watch) works only in the agent tab by default. Agent refs
  never point at user tabs, and there is no fallback to the
  user's active tab.

## [0.3.1] - 2026-12-13

### Fixed
- The agent cursor is now a large amber arrow with an Agent label
  that glides for about 1.4 seconds, and the Agent tab comes to
  the front when the agent works so the cursor is actually
  visible instead of hidden behind the user's tab.

## [0.3.0] - 2026-12-13

### Added
- A visible second cursor: when an agent clicks, an amber Agent
  cursor glides to the target control or page element before the
  click fires, then fades. It never takes the user's clicks.
- Agent tab: `open-agent <url>` opens a separate tab labeled
  Agent beside the user's tab. Agent page, click, eval, and
  screenshot act on the Agent tab; the user's tab is untouched.

## [0.2.4] - 2026-12-13

### Fixed
- The window no longer stays white on X11 (XWayland). GBM buffer
  allocation fails on some GPU drivers there, so the DMA-BUF
  renderer now hands frames over in shared memory
  (`WEBKIT_DMABUF_RENDERER_FORCE_SHM=1`) unless the user already
  chose a renderer setting. Video playback keeps working and the
  GBM errors are gone from the log.

## [0.2.3] - 2026-12-13

### Fixed
- Video playback no longer segfaults the shell. The DMA-BUF renderer
  was force-disabled, which crashes media playback on some stacks;
  the GUI now prefers X11 (XWayland) with DMA-BUF on when an X
  display is reachable, and only disables DMA-BUF on pure Wayland.
- Sync no longer reloads the same URL on a nav bump, touches widget
  visibility only on change, and registers the UI script handler
  once, so load events stop churning the web process.

## [0.2.2] - 2026-12-13

### Fixed
- UI script messages are read as the JSCValue WebKitGTK 4.1 passes,
  instead of corrupting memory and eventually segfaulting during
  long watch sessions.
- Agent eval no longer calls eval(), so pages with a strict CSP
  still run it; statement scripts retry through eval().
- A terminated web process is reported in the status bar instead of
  taking the shell down, and redirect loads no longer reload.

## [0.2.1] - 2026-12-13

### Changed
- README documents the agent `eval`, `screenshot`, and `watch`
  commands and shows the current version.

## [0.2.0] - 2026-12-13

### Added
- Built-in client accepts `watch`, delegating frame capture and
  transcript handling to cariin-cli.

## [0.1.0] - 2026-12-13

### Added
- Agent socket `eval <js>` runs JavaScript in the active page and
  replies with the JSON result.
- Agent socket `screenshot <path>` saves a PNG snapshot of the visible
  page and replies with path, width, height, and bytes.
- Built-in client accepts `eval` and `screenshot` too.

### Changed
- Release binary builds against an older glibc baseline, so it runs on
  older distributions without glibc version warnings.

## [0.0.7] - 2026-12-13

### Fixed
- Built-in agent client click waits for the destination page to load
  before returning its URL and title. Clicks that do not navigate
  return after a short grace period.

## [0.0.6] - 2026-12-13

### Fixed
- Page collection for agents includes text and images with stable @p refs.

## [0.0.5] - 2026-12-13

### Fixed
- Release workflow runs once per push to main, with queued runs
  serialized so releases cannot collide.

## [0.0.4] - 2026-12-13

### Changed
- Neutral naming across public surfaces and user-facing strings.

## [0.0.3] - 2026-12-13

### Added
- GitHub Actions release workflow: every push to main publishes a
  GitHub Release with the `cariin-linux-x86_64` binary.

## [0.0.2] - 2026-12-13

### Changed
- Data directory is ~/.local/share/cariin.

### Added
- Explicit feature list and cariin-cli section in the README.
- Working settings sections with real controls per category.
- Neutral theme-aware shell UI following light and dark themes.

## [0.0.1] - 2026-12-13

### Added
- First public alpha: vertical tabs, spaces, profiles, launcher with
  search bangs, tracker blocker, tasks, notes, focus timer, Ask
  sidebar, Work canvas, and agent CLI over a Unix socket.
