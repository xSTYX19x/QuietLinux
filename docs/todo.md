# QuietLinux – Plan & TODO

Goal: a free, public Linux replacement for be quiet! **IO Center** for the
**be quiet! Light Mount** (USB `373f:0002`), with a **CLI** and a **GUI**,
well documented and with a clear notice about AI assistance.

Status (2027-01-02): **phases 0–6 done for the reference keyboard** (CLI,
GUI, background service, install script, docs); **0.1.0 to 0.3.3 tagged**
(0.2.0: profiles, IO Center import, effect preview, layouts, JSON,
completions, fuzzing; 0.3.0: ANSI keyboards, experimental; see below; 0.3.1:
a security update of serde_json, RUSTSEC-2026-0649 and RUSTSEC-2026-0650;
0.3.2: the help and docs of Windows shortcuts corrected, GitHub issue #2, and a
yanked library replaced; 0.3.3: a security update of zbus, RUSTSEC-2026-0724,
and a yanked library replaced). 0.3.4 prepared: a security update of zbus and
zvariant (RUSTSEC-2026-0740, RUSTSEC-2026-0741, RUSTSEC-2026-0752). The AUR
package waits: registering on aur.archlinux.org is not possible at the moment
(2026-11-02).

## 0.3.0

ANSI keyboards, **experimental** (2026-11-23): GitHub issue #1 points to
bbossa's lightmount, whose 0.3.0/0.3.1 added an ANSI US layout from an owner's
`lightmount calibrate` run (bbossa issue #1: 0 mismatches, LED `62` is the
backslash key; `77` and `7e` do not exist). The reporter is the owner of that
keyboard.

- [x] Core: the form (ISO/ANSI) next to the legends; one key table for both
  forms (`Backslash` is LED `77`/key ID `71` on ISO, LED `62`/key ID `30` on
  ANSI; no `IntlBackslash` on ANSI); LEDs per form; US legends
- [x] Detection from `07:01` (physical `0` = ANSI), asked once per session;
  `--layout us` replaces it; unknown: ISO, the reference keyboard
- [x] LEDs the keyboard lacks are never sent (`set_leds` leaves them out);
  `apply`/`profile switch` leave out bindings of keys the keyboard lacks
- [x] CLI: note on stderr for ANSI; `keys`, `zones`, `calibrate`, `bind`,
  `light set`, `light layout load` follow the form; `info` marks ANSI as
  experimental; JSON `info` has `form`
- [x] GUI: ANSI drawing (1.5 u backslash, flat Enter, long Shift), "ANSI
  keyboard: experimental" in the title line, the reason on the Keys tab;
  `--demo-layout us`; background service: note in its log
- [x] Docs (README, usage-cli, usage-gui, protocol, contributing), CHANGELOG
- [ ] Ask the reporter of issue #1 for `quietlinux info` (is `07:01` really
  `00 00`?) and `quietlinux calibrate` (110 keys, 0 mismatches)
- [ ] After a confirmation: drop "experimental" (`Form::experimental`), the
  notes and the docs' warnings
- [x] Release 0.3.0: tagged `v0.3.0` (2026-11-23)

## 0.2.0

Chosen for 0.2.0 (2026-11-02): profiles with profile keys, a live preview of
the effect, shell completions; then the IO Center import and a file chooser.
The AUR package comes later.

**Profiles** (2.4, 6.3, 6.5)
- [x] A profile is a settings file in `~/.config/quietlinux/profiles/NAME.toml`
  (format of `backup`, plus `[effect]` and a new `[lighting]` section: mode and
  per-key colors). Names: 1–16 characters `A-Z a-z 0-9 - _`, so that a name
  fits the 16-byte ID of a "select profile" binding; the active profile's name
  is in `profiles/active`
- [x] Switching applies the profile like `apply` (only what differs is
  written); the settings are saved to the active profile first, as IO Center
  does, so that changes made since are not lost
- [x] CLI: `profile list|save|switch|delete`; `switch next|previous`
  (alphabetical order)
- [x] Profile bindings (`08`, captured from the Windows app): `bind KEY profile
  next|previous|NAME`; the profile's name is the 16-byte ID (zero-padded); IO
  Center's UUIDs are kept as raw bindings
- [x] Background service: switches the profile when a profile key is pressed
  (one switch a second at most, read the binding if the event does not carry it)
- [x] Note when the profile switched to has no profile key left
- [x] GUI: profile choice in the title line, profiles in the settings (save,
  switch, delete), "Profile" in the key editor
- [x] Tests (core with the simulated keyboard, daemon events), docs
- [x] Tested on the reference keyboard (2026-11-02): `profile save`, `switch --dry-run`, `switch`
- [ ] Test on the reference keyboard: a profile key with the background service, the window's profile choice

**Live preview of the effect** (6.4)
- [x] Keyboard view on the effect page, animated in the window (no extra
  traffic to the keyboard): static, breathing, color wave, tornado, reactive,
  matrix with colors, brightness, speed and direction; an approximation of the
  keyboard's animation
- [x] Runs only while the effect page is shown; can be paused
- [x] Compared with the keyboard (2026-11-02): the animations match; tornado
  with one color turns that color and black; matrix runs drops with a tail in
  the direction; breathing with a gradient runs through the colors without
  going dark (all now in the preview too). Static has one color and no speed
  (now refused or greyed out)

**IO Center import** (2.4) and **file chooser** (6.4): see there.

**Next for 0.2.0** (chosen 2026-11-02)
- [x] Named per-key color layouts (6.4): `light layout list|save|load|delete`, in the window's per-key page
- [x] `--json` output for scripts (6.3): status, info, keys, zones, macro list/show, profile list, light layout list
- [ ] Try `--json` of status, info and macros on the reference keyboard
- [x] Fuzz the parsers (6.2, safety rule 10): see 6.2
- [x] Background service as the only reader of the keyboard (6.5): designed, moved to 0.3.0 (see 6.5)

**Shell completions** (6.3)
- [x] `quietlinux completions bash|zsh|fish` (clap_complete)
- [x] Installed by `install.sh`, the .deb/.rpm and the AUR package; the command line offers effect, direction, media, … names (fish completes option values only: a limit of clap_complete)

---

## 1. Starting point

### 1.1 Hardware

| Interface | Type | Endpoints | Purpose |
|---|---|---|---|
| 0 | HID boot keyboard | EP1 IN, 8 B | normal key presses |
| 1 | HID keyboard, system control, consumer, mouse | EP2 IN, 24 B | key presses, media keys, mouse actions |
| 2 | HID vendor (usage page `0xFF00`) | EP3 IN / EP4 OUT, 64 B | **vendor protocol** (lighting, key bindings, macros, …) |
| 3 | HID LampArray (usage page `0x59`) | EP5 IN, 4 B | Windows *Dynamic Lighting* / standard RGB |

Details in [protocol.md](protocol.md).

### 1.2 Prior work

**bbossa/keyboard_bequiet_lightmount_rgb** (Python, GPL-2.0-or-later, as of 2026-10-24)
- Decoded the packet format of the vendor interface: 64-byte packets
  `[len][idx|more][session][body…][CRC-16/MODBUS]`, fragmentation, sessions.
- Known commands: `03:01` version, `03:02` serial number, `10:01/10:02` read/set
  lighting mode, `10:06` effect (only "static" used), `10:0d` per-LED color
  (volatile), `11:02` key events (spontaneous, including the Fn layer).
- LED indexes: `00–2c` top bar (45), `2d` knob, `2e–9d` keys, `9e–a2` left,
  `a3–a7` right side strip.
- Good safety principles: only send verified frames, only write to known
  firmware, never update firmware.
- **Missing:** all other effects, key bindings, Fn layer, macros, profiles,
  game mode, quick tap, GUI.

**echtzeit-solutions/monsgeek-akko-linux** (Rust, GPL-3.0)
- Different chip (RongYuan RY5088/YC3121), **different protocol**: its code is
  not directly usable for us.
- Useful as a **model for structure and method**: separate transport / protocol /
  front ends, pcap analyzer, macro sequences, device database, feature map
  against the vendor software, protocol extraction from the web app's JavaScript.

### 1.3 Reuse

- **bbossa:** we build on it. The protocol layer (`protocol.py`), device
  discovery (`device.py`), LED indexes and test fixtures (reference frames from
  captures of the vendor software) are **ported to Rust**; the fixtures are reused
  unchanged as test vectors. Our code is therefore a derivative of bbossa's code:
  credit in README, `docs/protocol.md`, `NOTICE` and the header of each ported
  file, with a link to the repository.
- **monsgeek:** no code dependency. Only ideas for architecture and method,
  credited in the README as inspiration.
- **License:** **GPL-3.0-or-later**, compatible with both projects
  (GPL-2.0-*or-later* code may be used under GPL-3).

### 1.4 Decisions

| Topic | Decision |
|---|---|
| Name | **QuietLinux** (repository and project). Binaries: `quietlinux` (CLI), `quietlinux-gui`, `quietlinux-daemon`. "LightMountLinux" was rejected: too close to bbossa's tool `lightmount` and to the product name. |
| Language | **English** for everything in the repository: code, comments, docs, this file, commit messages, issues. |
| Stack | **Rust** for core, CLI and daemon; **Slint** for the GUI (reasons in 6.1) |
| Authorship | Maintainer as Git author (GitHub noreply address), Claude as `Co-Authored-By` in commits |
| Reference device | Light Mount **Silent Linear, German ISO** (L-shaped Enter, Ä/Ö/Ü), M1–M5, knob with push button. Other layouts are welcome through contributed key maps; ANSI US is supported experimentally since 0.3.0. |
| Firmware | **No** firmware update: never sent, captured or replayed |
| Windows captures | a real Windows PC (no VM), captured with USBPcap, files transferred to the development machine |
| Daemon | after the basic version (core, CLI, GUI): done, `quietlinux-daemon` |
| Upstream | bbossa is credited in the repository; no separate notification |

---

## 2. IO Center features (goal: parity)

Source: reviews (guru3d, HWBusters, igor'sLAB), to be checked against the real
Windows app and the web app in phase 2. ✔ = already known thanks to bbossa.

### 2.1 Lighting
- [x] Effects: static, color wave, tornado, breathing, matrix, reactive (ripple and effect "off" are TKL only); lighting off (`light off`)
- [x] Parameters per effect: color(s) / color mode (single, dual, gradient), brightness, speed, direction
- [x] Zones: keys, top bar, knob, left/right side strip, separately or as one group (`light set`, volatile)
- [ ] Custom mode: color per key/LED ✔ (volatile, "realtime" mode `03`). A **stored** variant exists: lighting mode `02` "custom" with layers and layer masks [web]; layer mask format still unknown
- [ ] Custom mode with up to 10 layers: `10:03`–`10:0a` (layers layout, config, mask, name) exist in the protocol [web]; the Windows app does not use it (its per-key lighting is realtime mode)
- [x] LED color calibration: not offered for the Light Mount (TKL and fans)
- [ ] Interaction with LampArray / Dynamic Lighting (interface 3)

### 2.2 Key bindings
- [x] Remap any key to: another key, key combination, media command, mouse button, macro, lighting control, disabled (profile switch: see 2.4)
- [x] Fn layer (second binding per key)
- [x] Knob: press, turn left, turn right, each assignable
- [x] Macro keys M1–M5
- [x] **Host-side actions**: websites through the background service (see 6.5); files, folders and profile keys still open
- [x] Restore the factory key bindings (`bind KEY default`, `apply`)

### 2.3 Macros
- [x] Macro library: events (key down/up, delays), names, repeat modes (the keyboard's limits are not known)
- [x] Repeat modes: once, while held, repeat [cap]
- [x] Find out: are macros stored in the device or played back by the host? Stored and played by the keyboard; write format captured from the Windows app (`12:02`–`12:08`, see protocol.md)
- [x] Bind a macro to a key (`bind KEY macro ID`, backup/apply); tested on the reference keyboard (2026-10-27)
- [x] Read a macro (`12:03`, `12:05`, `12:07`): captured from IO Center for Windows starting; reads match its writes byte for byte
- [x] `macro list|show|create|edit|delete`; every write is read back and compared; tested on the reference keyboard (2026-10-27), with `light off`
- [x] Macros in `backup`/`apply`
- [x] Recording a macro on the keyboard (`12:09` as IO Center sends it, `12:05` notifications): `macro record`, GUI Record/Stop; pauses none (50 ms), fixed or as recorded
- [x] Recording tested on the reference keyboard (2026-10-27): keys, Shift and the pauses come through; macros recorded this way play back
- [ ] Find out whether the recording ends with the session (no `12:0a` is sent)

### 2.4 Profiles
- [x] Find out how many profiles the device holds: none. IO Center for Windows keeps profiles on the PC and writes all settings when switching [cap]
- [x] Profile switching keys (binding type `08`): `bind KEY profile next|previous|NAME`, switched by the background service (0.2.0)
- [x] Export/import profiles as files (own documented format, e.g. TOML): `backup`/`apply`
- [x] Import IO Center for Windows backups (`.zip`) and profiles (`.ioprofile`): `profile import`, the window's "Import from IO Center …"; format in [iocenter.md](iocenter.md), a self-made fixture (0.2.0). Known so far: key, media, lighting and macro bindings, macros (played once), static and reactive effects
- [ ] IO Center import: the other effects, binding types, modifiers, playback modes and per-key lighting (needs an export with them, see contributing.md)
- [ ] Export to IO Center for Windows (needs the remaining format first)

### 2.5 Product settings
- [x] Show the firmware version (**read-only**, see 7)
- [x] Game mode: blocked shortcuts (`game-mode --block`); switched with Fn+Pause
- [x] Quick tap / SOCD: not offered for the Light Mount (TKL)
- [x] Any other setting found in the app: none (polling rate fixed at 1000 Hz)

---

## 3. Phase 0 – Project foundations

- [x] Settle the open questions
- [x] `git init`, `.gitignore` (captures, `*.pcapng`, VM images, firmware files, …)
- [x] Git identity with the GitHub noreply address only, no private data in commits
- [x] `LICENSE` (GPL-3.0-or-later), `NOTICE` with credits
- [x] `README.md` with
  - [x] **clear AI notice** at the top (section 8)
  - [x] "not affiliated with be quiet!, not official software, use at your own risk"
  - [x] credits/links to bbossa and monsgeek
- [x] Project structure (section 6)
- [x] Cargo workspace, port bbossa's protocol and fixtures, tests passing
- [x] CI (GitHub Actions): `cargo fmt`, `clippy`, tests without keyboard, `cargo deny`
- [x] Planning file in English
- [x] First commit
- [x] Key map with W3C key names and legends (uk, de, fr); same physical layout as bbossa's verified French ISO map
- [x] `calibrate` command that lights the keys one by one
- [x] Run `calibrate --layout de` on the reference keyboard: 111 of 111 keys and legends match (2026-10-27)

## 4. Phase 1 – Capture setup

Goal: reproducible, well-labeled captures to read the protocol from.

### 4.1 WebHID (IO Center Web in Chrome, directly on Linux)
- [x] udev rule so that Chrome (WebHID) and our tools can open hidraw without root (`packaging/udev/70-quietlinux.rules`, interfaces 2 and 3 only)
- [x] Install the rule on the development machine and remove conflicting older rules
- [x] Guide for usbmon + Wireshark/tshark in `docs/capturing.md`
- [x] **WebHID hook in DevTools** (`tools/webhid-logger.js`): small JS snippet that logs `HIDDevice.sendReport`, `sendFeatureReport`, `receiveFeatureReport` and `inputreport` (with timestamps and a plain-text note). Gives clean logs without USB overhead that can be matched with what was just clicked in the UI
- [x] Check whether the web app ships its command tables in its JavaScript: **yes**. Features, commands, status codes, enumerations, payload layouts and key IDs are documented in `protocol.md`, marked [web] until captured. Read only for interoperability, no code copied

### 4.2 Windows PC (IO Center.exe)
A real Windows PC is simpler and more reliable than a VM: no USB passthrough and
no reset problems when handing the device over.
- [x] Install Wireshark for Windows with **USBPcap** (included in the Wireshark installer)
- [x] Install IO Center, note the firmware version (read only)
- [x] **Disconnect the network while capturing** and never accept update prompts (section 7)
- [x] **Turn off Windows Dynamic Lighting** (Settings › Personalization › Dynamic Lighting), otherwise Windows takes over the lighting
- [x] Capture on the USBPcap root hubs (`windows-capture.ps1`), transfer with a note
- [x] Mind bbossa's warning: IO Center sessions may reset key bindings. Note the state beforehand (`quietlinux backup`); IO Center writes its profile when it starts
- [x] Write the step-by-step guide as `docs/capturing.md`, so that other users can contribute captures
- [x] `tools/windows-capture.ps1`: guided captures on Windows with USBPcapCMD (all root hubs); `qlcap` merges several files and tolerates a cut-off last packet
- [x] Run `windows-capture.ps1` on a real Windows PC (2026-10-27)

### 4.3 Analysis tools (`tools/`)
- [x] `qlcap frames`: pcap/pcapng (usbmon, USBPcap) or WebHID log → vendor messages (direction, time, `cmd:sub`, fragments reassembled, serial redacted)
- [x] `framediff`: `qlcap diff A B` compares two captures (files or folders) in which one setting was changed: without times, request IDs, sessions, keep-alives and key events; changed bytes marked (0.2.0)
- [x] `qlcap fixtures`: anonymized fixture lines (no `03:02` replies, no key events, no macro contents except `--macro ID`)

## 5. Phase 2 – Data collection

Method: **one change per capture**, each with a short note
(`captures/<area>/<nr>-<description>.pcapng` + `.md`). Captures stay local and
never enter the repository; only small anonymized fixtures do.

Since the IO Center Web analysis, captures mainly **confirm** what `protocol.md`
marks [web] before QuietLinux sends it, and fill the gaps (layer masks, the
Windows app's macros and profiles).

Checklist (extended while collecting):
- [x] Connection setup: everything the app sends when opened (`protocol.md`)
- [x] Each effect, then each parameter on its own (color, brightness, speed, direction, color mode)
- [x] Zones separate vs. together: not needed, per-LED colors cover every zone
- [x] Custom mode: IO Center's per-key lighting is realtime mode; the stored custom mode with layers is unused (2.1)
- [x] Remap a key to: key, combination, media, mouse, disabled, profile switch, lighting control
- [x] Fn layer, knob (3 actions), M1–M5
- [x] Create, change, delete, assign a macro; repeat modes (once, while held, repeat) → `windows.hex`
- [x] IO Center for Windows starting (reads macros) → `windows.hex`
- [x] Polling rate, quick tap, LED calibration: not offered for the Light Mount (fixed 1000 Hz; TKL and fan features)
- [x] Switch profiles: everything written again → `windows.hex`
- [x] Game mode (Fn+Pause; no switch in the app)
- [ ] Factory reset (only once the starting state is known for sure)
- [ ] Key events (`11:02`) for all special keys
- [ ] LampArray (interface 3): read the attributes

Result: **[protocol.md](protocol.md)**, the complete protocol description
(commands, fields, value ranges, examples, source of each finding).

## 6. Phases 3–7 – Implementation

### 6.1 Stack & architecture

**Why Rust + Slint** (requirements: little RAM/CPU, efficient, secure, maintainable):
- **Rust:** memory-safe without a garbage collector, starts instantly, small
  single binaries without a runtime. The vendor interface needs only
  `read`/`write` on `/dev/hidraw*` (no ioctl), so the core needs **no `unsafe`
  at all** (`unsafe_code = "forbid"`; in the GUI crate "deny", because the code
  Slint generates allows unsafe code for itself).
- **Slint:** lightweight declarative GUI (UI in `.slint` files, logic in Rust),
  native on Wayland, redraws only on changes, typically a few tens of MB of RAM
  instead of 100+ MB for Qt/Python or Electron. License: GPLv3 option,
  compatible with ours.
- **Daemon** (optional): waits in `poll` for key events, looks for the keyboard every 2 s when it is unplugged; almost no CPU, under 1 MB binary.
- **Rejected alternatives:** Python + PySide6 (bbossa's code usable as is, but
  Python runtime + Qt ≈ 100–150 MB RAM and slow start), Electron/Tauri (heavy,
  or a webview attack surface), GTK4-rs (good, but heavier than Slint and a
  weaker fit on KDE).

```
crates/
  quietlinux-core/     library
    protocol.rs        pure functions: build/parse frames, CRC, fragmentation (no I/O, ported from bbossa)
    device.rs          sysfs discovery, interface checks, hidraw transport, identified session
    device/fake.rs     simulated keyboard for tests (feature `fake`)
    hid_descriptor.rs  minimal HID report descriptor parser
    layout.rs          LED indexes per zone
    keymap.rs          physical keys: W3C names, LED index, position; keycap legends per layout
    color.rs           RGB colors
    settings.rs        names of effects, directions, actions for command lines and files
    macros.rs          macros as text; changing the stored macros
    config.rs          backup/apply file (serde, TOML)
    state.rs           what the lighting showed last (lighting.toml), for the daemon
  quietlinux-cli/      binary `quietlinux` (clap)
  quietlinux-gui/      binary `quietlinux-gui` (Slint, software renderer; `--demo` with the simulated keyboard)
  quietlinux-daemon/   binary `quietlinux-daemon`: per-key colors again after replug/resume, website keys
tools/qlcap/           capture decoder (pcap, pcapng, WebHID logs)
tools/webhid-logger.js DevTools snippet that logs WebHID reports
tools/windows-capture.ps1  guided USBPcap captures on Windows
packaging/udev/        udev rule
packaging/systemd/     user service of the daemon
packaging/desktop/     menu entry of the window
packaging/aur/         AUR package
packaging/dist.sh      release files (with nfpm.yaml, about.toml/.hbs)
install.sh, uninstall.sh
docs/
```

CLI, GUI and daemon share the core library. The GUI contains no protocol
logic. Dependencies stay few (core: rustix, serde, toml; CLI and daemon: clap;
GUI: Slint) and are checked in CI (`cargo deny`).

### 6.2 Phase 3 – Core library
- [x] Protocol layer + tests against bbossa's fixtures
- [x] Transport + device checks (VID/PID, interfaces, report descriptors, known firmware)
- [x] Protocol names from IO Center Web (features, commands, status codes); reply status checked; request ID never 0
- [x] Vendor key IDs (`KEY_ID2`) in the key map, and the knob's turn left/right (`KnobLeft`, `KnobRight`)
- [x] `quietlinux events`: show key IDs of pressed keys (read-only, from `11:02` notifications)
- [x] Run `quietlinux events` on the reference keyboard: every key press is reported (letters, modifiers alone), with the expected key IDs; no release events
- [x] Confirm K42/K45 (`Backslash`/`IntlBackslash`), M1–M5, knob and Fn combinations with `quietlinux events` (2026-10-27)
- [x] Read-only requests through an allowlist (`READ_ONLY`, `Session::query`), fragmented replies, `quietlinux info`
- [x] Run `quietlinux info` on the reference keyboard (2026-10-27): device info, QLink version, features, layout, polling rate, game mode flags, bindings match the [web] layouts; `10:0f` and `07:06` answer INVALID_STATE (probably need an opened session); `10:05` with layer 0 answers a single `00`
- [x] Use `07:01` layout to pick the keycap legends automatically (`events`, `calibrate`)
- [x] Capture IO Center Web's connection: `01:01` OpenSession and the whole connection sequence are captured and reproduced byte for byte in the tests (`connect-web.hex`)
- [x] `quietlinux info` opens a session first
- [x] Check whether the opened session makes `10:03`, `10:0e`, `10:0f`, `07:06` answer: no, INVALID_STATE stays
- [x] Captures of IO Center Web writing: effects, colors, gradient, brightness, speed (`10:06`), a media binding (`11:02`), game mode flags (`07:03`), keep-alive (`01:03`) → `writes-web.hex`, every request reproduced in the tests
- [x] CLI: `light effect`, `bind` (media actions on M1–M5 and the knob), `game-mode --block`; tested on the reference keyboard (2026-10-27)
- [x] Captures: key, combination, mouse, lighting, Windows shortcut, F13 bindings, Fn layer (`80`), disable, reset (`11:03`), dual color effect, game mode notifications → `bindings-web.hex`
- [x] `bind` for all keys and both layers: key/combination, media, mouse button, lighting action, shortcut, disable, default; `light effect --dual`; tested on the reference keyboard (2026-10-27)
- [x] Windows app captures (2026-10-27): effects, per-key lighting (realtime mode, not custom mode), macros, website and profile bindings, profiles → `windows.hex`, every request rebuilt in the tests; `qlcap` hides macro contents
- [x] Lighting on/off switch: lighting mode `00`/`01` (`light off`, `light stored`); there is no game mode switch in either app (Fn+Pause)
- [x] Protocol layer for every command confirmed in phase 2, with fixtures (every captured request is rebuilt byte for byte in the tests)
- [x] **Read** the device state first, write afterwards (macros, apply, lighting mode)
- [x] Backup/restore of what the keyboard reports (bindings, game mode); the effect is not readable from the Light Mount
- [x] Move the config file, the name tables and the macro text (`config`, `settings`, `macros`) into quietlinux-core for the GUI
- [x] Fuzz the parsers: entry points in `fuzzing.rs`, random and damaged input in `cargo test` (a long local run: about 4 million inputs, no panic), cargo-fuzz targets in `fuzz/`, a weekly CI job (0.2.0)
- [ ] Run the cargo-fuzz targets (nightly) and look at the first CI results

### 6.3 Phase 4 – CLI
- [x] `status`, `info`, `events`, `zones`, `keys`, `calibrate`, `light static`, `light stored`, `light set` (zones and single keys)
- [x] `backup FILE` and `apply FILE [--dry-run]` (TOML; bindings, game mode, optional effect)
- [x] `light effect …` for every effect
- [x] `keymap get|set|reset`: done as `info` (bindings), `bind KEY …` and `bind KEY default`
- [x] `macro list|show|create|edit|delete`, `bind KEY macro ID`, `light off`; tested on the reference keyboard (2026-10-27)
- [x] Named profiles (list, save, switch, delete) on top of backup files, also for the profile keys (2.4); export/import is `backup`/`apply` (0.2.0)
- [x] `game-mode --block` (quick tap: not on the Light Mount)
- [x] Shell completions (bash/zsh/fish) (0.2.0)
- [x] `--json` output for scripts (0.2.0)

### 6.4 Phase 5 – GUI
- [x] Keyboard view (schematic ISO layout, legends of the reported layout), click a key → its bindings; ANSI drawing (0.3.0, experimental)
- [x] Tabs: lighting (effect, colors, brightness, speed, direction, on/off), key bindings (both layers), macros (list, create, edit, delete)
- [x] Demo mode (`--demo`) with the simulated keyboard; offscreen screenshots for the docs (`--screenshot`)
- [x] Backup and apply in the window (a file name field; check before apply)
- [x] Game mode shortcuts in the window; game mode on/off shown in the title line (read every 2 s)
- [x] Knob: press, turn left and turn right in the key editor
- [x] Per-key colors in the window: brush with color wheel, click to paint, right-click to clear, light bar zones; sent at once (realtime, volatile)
- [x] Remember the last effect (CLI and GUI, `last-effect.toml`; the keyboard does not report it) and the painted per-key colors (`lighting.toml`); the window starts with them and with the view of the keyboard's lighting mode
- [x] Keep per-key colors shown: remembered in `lighting.toml`, shown again by the background service
- [x] Save and load several per-key color layouts as named files (0.2.0)
- [x] A file chooser for the backup and the IO Center import: the XDG desktop portal over D-Bus (zbus, already used by Slint's window system); the file name field stays (0.2.0)
- [ ] Try the file chooser on GNOME and KDE
- [ ] Screen reader support: Slint's "accessibility" feature is off because its D-Bus stack needs quick-xml 0.38 (RUSTSEC-2026-0194/-0195); turn it on once AccessKit moves to quick-xml 0.41+
- [ ] Remove the `cargo deny` ignores for unmaintained crates (ttf-parser, zvariant, zbus_names) when Slint/winit move on
- [x] Live preview of an effect (0.2.0)
- [x] Color wheel to pick colors (effect colors; later per-key colors), next to the hex field
- [x] Record a macro by typing it (the keyboard's own recording; interface 2's key events have no releases), with a choice of pauses
- [x] Light and dark theme, or the system's (saved in `~/.config/quietlinux/gui.toml`)
- [x] Own look, no imitation of be quiet! branding or logos

### 6.5 Phase 6 – Daemon (optional)
- [x] Evaluate keeping hidraw access to the daemon only, so that user processes cannot read key presses from interface 2. Design (2026-11-02): a broker as a system service with its own user `quietlinux` (sysusers; udev `GROUP=quietlinux` instead of `uaccess`), a Unix socket that accepts only the user of the active session (logind, as uaccess); CLI and window use it through a new `Transport`, so the session logic stays; it passes only allowlisted requests (never firmware) and never plain key presses, only website/profile key events; the user service keeps `xdg-open` and profiles. Costs: a system service in the installation, `quietlinux events` goes, macro recording needs a time-limited release (only a partial protection against a process of the same user). Decision: later, optional, for 0.3.0
- [ ] First find out whether the keyboard can stop reporting plain key presses (`11:04`/`11:05`, the `31` CONTROLS feature): captures needed; that would be much cheaper than the broker
- [ ] 0.3.0: the broker as an optional mode (`install.sh --broker`)
- [x] Website keys: `bind KEY website URL` (CLI, GUI, backup); the daemon listens to `11:02` and opens http(s) addresses with `xdg-open`
- [ ] Find out whether the `11:02` event of a website or profile key carries the address or profile ID (the daemon reads the binding if not)
- [x] Windows shortcuts: the keyboard sends the Calculator key itself for `calculator` (GitHub issue #2; confirmed on the reference keyboard, 2026-12-27); `bind` help, usage-cli and protocol corrected (they said nothing happens on Linux)
- [ ] Find out which of the other Windows shortcuts the keyboard sends as keys (interface 1, e.g. with `evtest`; not `shut-down`, `sleep` or `hibernate` with unsaved work), then list them in usage-cli and protocol
- [ ] Other host-side actions: open file/folder (`04`/`05`, not captured); profile keys done (0.2.0)
- [x] Reapply after replug/resume: `quietlinux-daemon` shows the per-key colors (or "off") from `lighting.toml` again; polls sysfs every 2 s, detects sleep by wall vs. monotonic clock
- [x] systemd user service (`packaging/systemd/quietlinux-daemon.service`)
- [x] Daemon tested on the reference keyboard (2026-10-27): per-key colors shown again after replugging, website key opens the browser
- [ ] Test the daemon after suspend/resume

### 6.6 Phase 7 – Release
- [x] Docs: `README.md`, `docs/installation.md`, `docs/usage-cli.md`, `docs/usage-gui.md`, `docs/protocol.md`, `docs/troubleshooting.md`, `docs/contributing.md`
- [x] Install script (`install.sh`, `uninstall.sh`): programs, menu entry and icon, udev rule, user service
- [x] Polish and security pass (2026-10-28): help for every argument, backups written with mode 600, website addresses limited to URL characters and one opened a second, install script refuses root and odd prefixes
- [x] Release workflow (`release.yml`, `packaging/dist.sh`): .deb and .rpm (nfpm), archive with prebuilt programs for `install.sh`, checksums, third-party licenses (cargo-about); a tag creates a draft release ([releasing.md](releasing.md))
- [x] AUR package (`packaging/aur/PKGBUILD`, built from source)
- [x] Issue templates (bug, device report, feature), `SECURITY.md`, `CHANGELOG.md`
- [x] Release workflow run: builds the packages, the archive and the draft release
- [x] First release (0.1.0, 2026-10-28), listed on GitHub
- [x] Release 0.2.0 (2026-11-02), listed on GitHub
- [x] Release 0.2.1 (2026-11-05), listed on GitHub
- [x] Release 0.2.2 (2026-11-23), tagged `v0.2.2`
- [x] Release 0.3.0 (2026-11-23), tagged `v0.3.0`
- [x] Release 0.3.1 (2026-12-09), listed on GitHub (2026-12-27)
- [x] Release 0.3.2 (2026-12-27), tagged `v0.3.2`; the archive tried on the reference keyboard: command line, calculator key, window
- [x] Release 0.3.3 (2026-12-28), tagged `v0.3.3` (zbus 5.19.1: RUSTSEC-2026-0724, a message with an unknown header field or flag ends the connection to D-Bus; reachable in the window only, from programs in the same session: the file chooser fails, desktop settings are no longer followed; field-offset 0.3.8 in place of a yanked version)
- [ ] Release 0.3.4 (zbus 5.19.3, zvariant 5.15.3: RUSTSEC-2026-0740 and RUSTSEC-2026-0741, an invalid message ends the connection to D-Bus or a crafted one takes up memory; reachable in the window only, from programs in the same session; RUSTSEC-2026-0752, a deadlock in D-Bus services, does not affect the window): push, tag `v0.3.4`, publish the draft release
- [ ] Slint 1.19 (needs Rust 1.95, the MSRV is 1.85): check whether it drops chrono (RUSTSEC-2026-0543, unmaintained) and spin_on/pin-utils (RUSTSEC-2026-0441), then remove their `deny.toml` exceptions
- [ ] Try the .deb and .rpm (e.g. in an Ubuntu and a Fedora VM or container)
- [ ] Publish the AUR package (registration on aur.archlinux.org closed as of 2026-11-02; the PKGBUILD is ready for 0.3.4)
- Not planned: AppImage, Flatpak (the udev rule and the background service need the host system)

## 7. Safety rules (apply to the whole project)

1. **Never send firmware updates or replay firmware-related frames.** Firmware updates are explicitly out of scope.
2. Only send frames whose format is backed by captures and documented. Exception: read-only requests documented by IO Center Web (allowlist `READ_ONLY`), which cannot change the keyboard.
3. Write only to known firmware versions, read-only otherwise (as bbossa does).
4. Before writing key maps or macros for the first time: know the way back (factory reset command or complete backup/restore).
5. Mind flash wear: frequent changes (preview, alerts) only through volatile commands.
6. No personal data in the repository: no serial numbers, no raw captures, no user names or home paths, no private email addresses.

**Security of the user's system:**

7. Runs entirely without root. A single udev rule (`TAG+="uaccess"`) gives the logged-in user access to interfaces 2 and 3 of `373f:0002` only; the standard keyboard interfaces stay root-only. No setuid, no polkit rules. Known limit: interface 2 also reports every key press (`11:02`), so processes of that user can read keystrokes from it (documented in `installation.md`).
8. No network access, no open ports, no web/gRPC server. If GUI and daemon need to talk: a Unix socket in `$XDG_RUNTIME_DIR` with mode `0600`, or the D-Bus session bus.
9. Start host-side actions (open program/URL) directly with an argument list, **never through a shell** (`sh -c`), so that config files cannot inject commands. Only run actions the user configured.
10. Treat everything coming from the keyboard as untrusted: check lengths and CRC, never panic on broken frames, fuzz the parsers.
11. `unsafe_code = "forbid"` in the workspace ("deny" in the GUI crate: Slint's generated code), few dependencies, `cargo deny` in CI.

## 8. AI notice (as used in the README)

> **AI notice:** This project is developed with the help of AI (Claude by
> Anthropic). Planning, protocol analysis, code and documentation are wholly or
> partly AI-generated. They are reviewed by the maintainer and tested on real
> hardware, but mistakes are possible. Use at your own risk.

In addition, commits with AI contributions carry a `Co-Authored-By: Claude …` line.
