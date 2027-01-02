# Changelog

All notable changes to QuietLinux. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## [0.3.4] - 2027-01-02

An update of zbus, the library the window uses to talk to the desktop over
D-Bus, for three security advisories. QuietLinux itself is unchanged.

### Security

- zbus is updated from 5.19.1 to 5.19.3, and zvariant, the part of it that reads
  the data in messages, from 5.15.1 to 5.15.3. Only the window
  (`quietlinux-gui`) contains them; the command line and the background service
  do not. None of this could change the keyboard or any files. Fixed are:
  - [RUSTSEC-2026-0740](https://rustsec.org/advisories/RUSTSEC-2026-0740) and
    [RUSTSEC-2026-0741](https://rustsec.org/advisories/RUSTSEC-2026-0741): an
    invalid message could end the program's connection to D-Bus, and a crafted
    one could take up a lot of memory. Another program running in your session
    could make the file chooser fail this way, or make the window stop following
    the desktop's settings, such as dark mode, until it was restarted
  - [RUSTSEC-2026-0752](https://rustsec.org/advisories/RUSTSEC-2026-0752): a
    deadlock in programs that offer services over D-Bus. The window offers none,
    so it was not affected

## [0.3.3] - 2026-12-28

An update of zbus, the library the window uses to talk to the desktop over
D-Bus, for a security advisory. QuietLinux itself is unchanged.

### Security

- zbus is updated from 5.19.0 to 5.19.1. It fixes
  [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724): a
  message with a header field or flag that zbus did not know ended the
  program's connection to D-Bus. This could affect the window
  (`quietlinux-gui`): another program running in your session could make the
  file chooser fail ("the file chooser did not answer"), and the window could
  stop following the desktop's settings, such as dark mode, until it was
  restarted. It could not change the keyboard or any files. The command line
  and the background service do not contain zbus

### Changed

- field-offset, a library Slint uses, is updated from 0.3.6 to 0.3.8: its
  authors withdrew (yanked) 0.3.6, and the dependency check refuses withdrawn
  releases. The new version checks that the references it makes are aligned.
  Only the window contains it

## [0.3.2] - 2026-12-27

A correction of the help and the documentation of Windows shortcuts, and an
update of two libraries the window is built with. What QuietLinux does is
unchanged.

### Fixed

- The help of `quietlinux bind` and the documentation said that Windows
  shortcuts (`bind KEY shortcut NAME`) do nothing on Linux. The keyboard sends a
  key itself for at least one of them: `calculator` sends the Calculator key,
  and the desktop may open its calculator
  ([#2](https://github.com/xSTYX19x/QuietLinux/issues/2)). The others are not
  tested on Linux. What `bind` writes to the keyboard is unchanged

### Added

- The documentation names `bind KEY website URL` as the binding for scripts that
  read the key presses: the keyboard reports the press and sends no key

### Changed

- owned_ttf_parser, a font library the window's decorations use, is updated
  from 0.25.1 to 0.25.3: its authors withdrew (yanked) 0.25.1, and the
  dependency check refuses withdrawn releases. The new version closes an access
  that allowed unsafe use. ab_glyph, which uses it, is updated from 0.2.32 to
  0.2.33 to match. Only the window (`quietlinux-gui`) contains them; the command
  line and the background service do not

## [0.3.1] - 2026-12-09

An update of serde_json, the library QuietLinux reads and writes JSON with,
for two security advisories. QuietLinux itself is unchanged.

### Security

- serde_json is updated from 1.0.154 to 1.0.157. It fixes
  [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650): a
  deeply nested JSON document could overflow the stack while it was read. This
  could affect QuietLinux: importing a crafted IO Center profile
  (`quietlinux profile import` or the window's import button) could crash the
  program. The crash could not change the keyboard or any files. Only a file
  that you chose to import yourself could trigger it
- It also fixes
  [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649):
  reading a `RawValue` from a map skipped the check that it is valid JSON.
  QuietLinux does not use `RawValue` and was not affected

### Changed

- serde 1.0.230 and pin-project-lite 0.2.19 replace versions that were
  withdrawn from crates.io (yanked)

## [0.3.0] - 2026-11-23

ANSI keyboards, **experimental**. The ANSI US key map comes from
[bbossa's lightmount](https://github.com/bbossa/keyboard_bequiet_lightmount_rgb)
0.3.0/0.3.1, where an owner of an ANSI US Light Mount confirmed it key by key
with `lightmount calibrate`. It has not been confirmed with QuietLinux yet:
QuietLinux says so wherever it is used. Reports from ANSI owners are welcome
(`quietlinux info` and `quietlinux calibrate`, see
[docs/contributing.md](docs/contributing.md#device-reports)). Nothing changes
for ISO keyboards.

### Added

- **ANSI keyboards (experimental)**: QuietLinux knows which keys an ANSI
  keyboard has: `Backslash` is the key above Enter (LED `62`), there is no
  `IntlBackslash`, Enter is flat and the left Shift long (110 keys with the
  knob, ISO: 111). US legends (`--layout us`)
- The form is read from the layout the keyboard reports (`07:01`); `--layout us`
  sets it when an ANSI keyboard is not recognized
- The command line prints a note on stderr when a command uses the keys of an
  ANSI keyboard; `info` shows `Layout: ANSI, US (experimental in QuietLinux)`
- The window draws the ANSI keyboard, shows "ANSI keyboard: experimental" in
  the title line and explains it on the Keys tab; `--demo-layout us` simulates
  an ANSI keyboard
- JSON: `info` has `form` (`ISO` or `ANSI`)

### Changed

- `--layout` now also decides which keys there are (`us`: ANSI) and replaces
  the reported layout for every command, not only for what is displayed
- `keys` and `zones` say which form they list; `calibrate` checks the keys of
  the keyboard's form
- Per-key colors are sent only to LEDs the keyboard has: a profile or layout
  from a keyboard of the other form shows what fits. `apply` and
  `profile switch` leave out bindings of keys the keyboard does not have, with
  a note

## [0.2.2] - 2026-11-23

An update of a library the window is built with, for a security advisory.
QuietLinux itself is unchanged.

### Security

- url, a library for web addresses that the window's toolkit Slint compiles
  in, is updated from 2.5.8 to 2.5.9: it fixes
  [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592)
  (GHSA-hrj5-67jp-wqp9), a crash (stack overflow) when asking a nested `blob:`
  address for its origin. QuietLinux was not affected in practice: the window
  opens no web addresses through Slint, and neither Slint nor the library that
  opens a browser for it ask an address for its origin. Only the window
  (`quietlinux-gui`) contains the crate; the command line and the background
  service do not

## [0.2.1] - 2026-11-05

Updates of two libraries the window is built with, one of them for a
security advisory. QuietLinux itself is unchanged.

### Security

- pulldown-cmark, a Markdown parser that the window's toolkit Slint compiles
  in, is updated from 0.13.5 to 0.13.6: it fixes
  [RUSTSEC-2026-0433](https://rustsec.org/advisories/RUSTSEC-2026-0433),
  slow (quadratic) parsing of nested image wikilinks. QuietLinux was not
  affected in practice: the window uses no Markdown text, and Slint parses
  Markdown without wikilinks. Only the window (`quietlinux-gui`) contains the
  crate; the command line and the background service do not

### Changed

- async-executor, part of the D-Bus library (zbus) the window uses for desktop
  settings and the file chooser, is updated from 1.14.0 to 1.14.1: its authors
  withdrew (yanked) 1.14.0, and the dependency check refuses withdrawn releases

## [0.2.0] - 2026-11-02

Profiles, the import of IO Center for Windows profiles and a live preview of
the effect. Tested with the Light Mount Silent Linear, German ISO layout,
firmware 2.3.0.

### Added

- **Profiles**: named sets of key bindings, macros, game mode shortcuts, effect
  and lighting, kept in `~/.config/quietlinux/profiles` (the keyboard holds
  none). `quietlinux profile list|save|switch|delete`; switching saves the
  keyboard's settings to the active profile first and writes only what differs
- Profile keys: `quietlinux bind KEY profile next|previous|NAME` (also in the
  window's key editor); the background service switches the profile
- The window: the active profile in the title line, profiles in the settings
- The window: a live preview of the effect on the effect page (animated in the
  window only; nothing is sent to the keyboard)
- Import of IO Center for Windows profiles: `quietlinux profile import FILE`
  (its backup `.zip` or an `.ioprofile`) and "Import from IO Center …" in the
  window. Key, media, lighting and macro bindings, macros, the static and
  reactive effects; what is not known yet is listed (see docs/iocenter.md)
- The window: the desktop's file chooser (XDG desktop portal) for backups
  ("Choose …", "Save as …") and the import
- Per-key color layouts saved under a name: `quietlinux light layout
  list|save|load|delete`, and in the window's per-key page
- `--json` for status, info, keys, zones, macro list/show, profile list and
  light layout list
- `qlcap diff A B`: what differs between two captures in which one setting
  was changed (for contributors); `qlcap` also takes folders of captures
- The parsers are fuzzed: random and damaged input in `cargo test`,
  cargo-fuzz targets (`fuzz/`) and a weekly CI job
- `quietlinux completions bash|zsh|fish`; `install.sh` and the packages install
  the completions
- Settings files may have a `[lighting]` section: the stored effect, per-key
  colors or off
- The command line offers the names of effects, directions, media actions,
  mouse buttons, lighting actions and shortcuts in `--help` and completions

### Changed

- Static has one color and no speed, as on the keyboard: two colors, a
  gradient and a speed are refused (command line, settings files) or greyed
  out (window); an older file's speed for static is left out
- `apply` remembers the lighting it sets, for the window and the background
  service

## [0.1.0] - 2026-10-28

The first version. Tested with the Light Mount Silent Linear, German ISO
layout, firmware 2.3.0; other firmware versions are read-only unless
`--allow-unknown-firmware` is given.

### Added

- **Command line tool** `quietlinux`:
  - `status`, `info`, `events`, `zones`, `keys`, `calibrate` (read-only, or
    restoring the lighting afterwards)
  - Lighting: the effects static, color wave, tornado, breathing, reactive and
    matrix with colors (one, two or a gradient), brightness, speed and direction;
    lighting off and on; per-key and light bar colors (`light set`)
  - Key bindings for every key on both layers, M1–M5 and the knob (press, turn
    left, turn right): keys and combinations, media, mouse buttons, lighting
    actions, macros, websites, disable, factory binding
  - Macros stored in the keyboard: list, show, create, edit, delete, and record
    them by typing (pauses: none, fixed or as recorded); every write is read
    back and compared
  - Game mode: the shortcuts it blocks
  - `backup` and `apply`: key bindings, game mode shortcuts and macros as a
    TOML file, with an optional effect; `apply --dry-run` shows the changes
- **Window** `quietlinux-gui`: lighting (effect and per-key colors with a color
  wheel, changes shown at once), key bindings on a keyboard view, macros with
  recording, game mode, backup and apply; light, dark or the system's theme;
  `--demo` with a simulated keyboard
- **Background service** `quietlinux-daemon` (optional, systemd user service):
  shows per-key colors again after replugging or sleep, and opens the websites
  of website keys
- The last effect and the per-key colors are remembered
  (`~/.config/quietlinux`), as the keyboard does not report them
- `install.sh` and `uninstall.sh`; udev rule giving the logged-in user access
  to the keyboard's vendor and LampArray interfaces only
- Documentation: installation, command line, window, troubleshooting,
  contributing, and the keyboard's protocol (`docs/protocol.md`)
- Capture tools for contributors: `qlcap`, a WebHID logger, a Windows capture
  script

### Security

- Runs without root; no network access; never sends firmware updates
- Backups are readable only by their owner (they contain what macros type)
- Website keys open only `http(s)` addresses, without a shell, at most one a
  second

[0.3.4]: https://github.com/xSTYX19x/QuietLinux/releases/tag/v0.3.4
[0.3.3]: https://github.com/xSTYX19x/QuietLinux/releases/tag/v0.3.3
[0.3.2]: https://github.com/xSTYX19x/QuietLinux/releases/tag/v0.3.2
[0.3.1]: https://github.com/xSTYX19x/QuietLinux/releases/tag/v0.3.1
[0.3.0]: https://github.com/xSTYX19x/QuietLinux/releases/tag/v0.3.0
[0.2.2]: https://github.com/xSTYX19x/QuietLinux/releases/tag/v0.2.2
[0.2.1]: https://github.com/xSTYX19x/QuietLinux/releases/tag/v0.2.1
[0.2.0]: https://github.com/xSTYX19x/QuietLinux/releases/tag/v0.2.0
[0.1.0]: https://github.com/xSTYX19x/QuietLinux/releases/tag/v0.1.0
