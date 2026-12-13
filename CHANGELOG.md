# Changelog

All notable changes to Cariin Linux are documented here.
Format follows Keep a Changelog.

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
