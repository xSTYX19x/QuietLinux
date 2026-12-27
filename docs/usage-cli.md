# Command line usage

```text
quietlinux [--usb-path PATH] [--allow-unknown-firmware] [--layout LAYOUT] <command>
```

`quietlinux --help` and `quietlinux <command> --help` show every option.

## Global options

| Option | Meaning |
|---|---|
| `--usb-path PATH` | Pick one keyboard when several are plugged in. `PATH` is the USB port path shown by `quietlinux status`, e.g. `1-2` or `3-1.4`. |
| `--allow-unknown-firmware` | Allow writing to a firmware version that was never tested. Without it, such keyboards are read-only. |
| `--layout LAYOUT` | Keycap legends, and with them which keys there are: `uk`, `de`, `fr` (ISO) or `us` (ANSI, **experimental**, see [ANSI keyboards](#ansi-keyboards-experimental)). Default: the layout the keyboard reports, otherwise `uk`. Given, it replaces the reported layout for every command: for an ANSI keyboard it also decides which key `Backslash` is and which LEDs are written. |
| `--json` | Print JSON instead of text, for scripts: `status`, `info`, `keys`, `zones`, `macro list`, `macro show`, `profile list`, `light layout list`. Other commands refuse it. See [JSON output](#json-output). |

## Key names

Keys are named by their **physical position**, with the W3C
[`KeyboardEvent.code`](https://www.w3.org/TR/uievents-code/) names, so the same
name works on every layout: `KeyQ` is the key right of Tab, whether it reads Q
(English, German) or A (French). Keys without a W3C name are `M1`–`M5`, `Fn`
and `Knob`. Names are case-sensitive. `quietlinux keys` lists them all.

## ANSI keyboards (experimental)

ANSI keyboards have the same keys as ISO ones except three, and QuietLinux
supports them **experimentally**: the key map comes from an owner's
calibration with bbossa's lightmount and is not yet confirmed with QuietLinux.

| | ISO (`uk`, `de`, `fr`) | ANSI (`us`) |
|---|---|---|
| `Backslash` | the key left of Enter (`# ~`, `# '`), LED `77` | the key above Enter (`\ \|`), LED `62` |
| `IntlBackslash` | the key right of the short left Shift (`\ \|`, `< >`), LED `7e` | none |
| Keys (with the knob) | 111 | 110 |

QuietLinux reads the form from the layout the keyboard reports (`info` shows
it: `Layout: ANSI, US (experimental in QuietLinux)`), and prints a note on
stderr whenever a command depends on the keys of an ANSI keyboard. If the
keyboard reports something else, `--layout us` sets the form for that command.
Settings files may come from a keyboard of the other form: `apply` and
`profile switch` leave out bindings of keys the keyboard does not have (with a
note), and per-key colors of LEDs it lacks are not sent.

## `status`

Reads the keyboard's identity and lighting mode. Sends only read requests.

```console
$ quietlinux status
Light Mount at USB 1-2 (/dev/hidraw6)
Firmware version: 02 00 01 01 00 00 03 02 (tested)
Lighting mode:    effect
```

Lighting modes:

- `effect`: the effect stored in the keyboard runs (set with `light static`, IO Center or Fn+←/→).
- `realtime`: per-LED colors are shown (set with `light set`), until the keyboard is unplugged.
- `custom`: stored per-key colors (set with IO Center; not supported by QuietLinux yet).
- `off`: lighting off.

## `info`

Opens a session like IO Center does (`01:01`, changes no setting), then reads
everything the keyboard reports, with read-only requests only:

```console
$ quietlinux info
Light Mount:    USB 1-2 (/dev/hidraw6)
Session:        2 (timeout 3)
Model:          Light Mount (0x0002), revision 1
Firmware:       2.3.0 (tested)
QLink:          …
Features:       root v1, device info v1, keyboard v1, lighting v1, USB device v1, bindings v1
Layout:         ISO, German
Polling rate:   1000 Hz
Lighting mode:  effect
Layers:         …
Global layers:  …
Layer 0:        static, colors e63000, brightness 100, speed 50, direction up
Calibration:    …
Game mode:      off, blocks nothing
Quick tap:      no pairs
Key bindings:   on, 15 of 15 decoded
  M1                   media: play/pause
  KnobLeft             media: volume down
  Fn+ArrowUp           lighting: brighter
  …
Macros:         IDs 1, 2 (for `quietlinux bind KEY macro ID`)
```

(Values above are examples.) A line reads `unavailable (…)` when the keyboard
refuses or ignores a request; please report such lines in an issue together
with the firmware version.

## `events [--count N]`

Shows the key presses the keyboard reports on its vendor interface, with the
key name, the legend in brackets, the key ID and the action (the HID usage the
key sends, named like on a US keyboard), until Ctrl+C (or `N` events). The
keyboard reports every key press, no releases. Switching game mode with
Fn+Pause shows up too. Useful to check key
IDs and to see what the keyboard sends for special keys.

```console
$ quietlinux events
Press keys on the Light Mount (Ctrl+C to stop). Only keys the keyboard reports appear.
KeyY [Z] (28)            key Y                                [28 00 01 01 00 1c]
Fn+ArrowRight [→] (5c)   lighting: previous effect                [5c 80 01 09 03]
game mode on                                                  [11 01]
```

It shows what you type on the Light Mount while it runs: do not type anything
private. Nothing is stored or sent anywhere.

## `zones`

Lists the lighting zones and their vendor LED indexes. Does not touch the keyboard.

```console
$ quietlinux zones
Zones of ISO keyboards:
top     45 LEDs  00-2c
knob     1 LEDs  2d-2d
keys   110 LEDs  2e-9d
left     5 LEDs  9e-a2
right    5 LEDs  a3-a7
```

`--layout us` lists the zones of ANSI keyboards (109 key LEDs).

## `keys`

Lists every key with its LED index, name and legend. Does not touch the keyboard.

```console
$ quietlinux keys --layout de
LED  NAME            LEGEND (de, ISO keyboard)
2d   Knob            Knob
2e   Escape          Esc
…
75   Semicolon       Ö
76   Quote           Ä
77   Backslash       # '
…
```

## `light static COLOR [--brightness PERCENT]`

Switches to effect mode and sets a static color. **Stored in the keyboard**:
it survives a replug.

```sh
quietlinux light static ff2a00                  # orange, full brightness
quietlinux light static 00a0ff --brightness 30
```

Colors are 6 hex digits (`rrggbb`, a leading `#` is allowed). Brightness is
0 to 100 (default 100).

## `light set TARGET=COLOR... [--dim FACTOR]`

Switches to realtime mode and sets colors per zone or per key. **Volatile**: lost
when the keyboard is unplugged, then it shows its stored effect again.

```sh
quietlinux light set keys=ff2a00 top=f4dbae knob=ffffff
quietlinux light set all=ff0000 knob=00ff00     # later pairs win
quietlinux light set keys=202020 KeyW=00ff00 KeyA=00ff00 KeyS=00ff00 KeyD=00ff00
quietlinux light set all=ffffff --dim 0.3       # 30 % brightness
quietlinux light set all=000000                 # everything off
```

- Targets: the zones `all`, `top`, `knob`, `keys`, `left`, `right`, or a
  [key name](#key-names).
- LEDs not given are switched off.
- Realtime mode has no brightness setting, so `--dim` (0.0 to 1.0) scales the colors.
- The Fn+←/→ effect keys switch back to effect mode and clear the colors.
- The colors are remembered in `~/.config/quietlinux/lighting.toml`: the
  background service shows them again after replugging or sleep, and the
  window shows them under Lighting › Per key.

Tip: too much green looks yellow on this keyboard (`ff6a00` looks yellow,
`ff2a00` orange), and pure white is harsh on the strips.

## `light effect EFFECT [options]`

Sets the effect stored in the keyboard (like IO Center's lighting page). It
survives a replug. Switches to effect mode if another mode is active.

```sh
quietlinux light effect breathing                         # IO Center's rainbow gradient
quietlinux light effect static --color ff1493 --brightness 40
quietlinux light effect color-wave --speed 80 --direction left
quietlinux light effect breathing --gradient ff0000,0000ff
quietlinux light effect breathing --dual e63000,ffffff
quietlinux light effect tornado --gradient ff0000@0,ffff00@30,0000ff@100
```

| Option | Values | Default |
|---|---|---|
| `EFFECT` | `static`, `color-wave`, `tornado`, `breathing`, `reactive`, `matrix` | |
| `--color` | one color, `rrggbb` | static: `e63000` (factory color); others: rainbow |
| `--dual` | two colors, `rrggbb,rrggbb`; for `reactive` the first lights a pressed key, the second is the background; not for `static` | |
| `--gradient` | 2–12 colors, evenly spread or with positions `@0`–`@100`; not for `static` | |
| `--brightness` | 0–100 | 100 |
| `--speed` | 0–100; not for `static` | 50 |
| `--direction` | `color-wave`, `matrix`: `up`, `down`, `left`, `right`; `tornado`: `clockwise`, `counterclockwise` | the first one |

`static` shows one color and has no speed: two colors, a gradient and
`--speed` are refused (an older settings file's speed for static is left out).
With one color, `tornado` turns that color together with black (as with
`--dual COLOR,000000`). `breathing` with one or two colors goes dark between
them (color 1, black, color 2, black); with a gradient it runs through the
colors without going dark.

`static`, `breathing` and `reactive` do not move and take no `--direction`;
a direction an effect does not move in is refused before anything is sent.

The keyboard does not report its effect, so `light effect` and `light static`
(and `apply` with an `[effect]`) remember the last one in
`~/.config/quietlinux/last-effect.toml`. The graphical interface shows it
when it opens; the file is a settings file `apply` takes as it is.

## `light layout list | save | load | delete`

Per-key color layouts saved under a name (`~/.config/quietlinux/layouts/NAME.toml`).

```sh
quietlinux light set keys=000000 KeyW=e63000 KeyA=e63000 KeyS=e63000 KeyD=e63000
quietlinux light layout save wasd     # the colors QuietLinux showed last
quietlinux light layout list
quietlinux light layout load wasd     # shows them again (volatile, like light set)
quietlinux light layout delete wasd
```

- `save NAME` saves the per-key colors QuietLinux showed last (`light set`, a
  layout, the window); `--force` replaces an existing layout. Names: 1 to 32
  characters `A-Z a-z 0-9 - _`.
- `load NAME` shows a layout; LEDs it does not list are off. Like `light set`,
  the colors are volatile; the background service shows them again after a
  replug or sleep.
- The file has a `[leds]` table by LED index, like `[lighting.leds]` in a
  profile (`2e = "ff0000"`).

## `light stored`

Leaves realtime mode: the effect stored in the keyboard shows again. Use it to
undo `light set` without unplugging the keyboard, or to switch the lighting on
after `light off`.

## `light off`

Switches the lighting off, like IO Center's on/off switch. The effect stays
stored; `light stored` switches it on again.

## `bind [--fn] KEY ACTION`

Changes what a key does. Stored in the keyboard.

```sh
quietlinux bind M2 key ctrl+KeyC          # a key combination
quietlinux bind M2 key F13                # F13–F24 work too
quietlinux bind M3 media stop
quietlinux bind M4 mouse middle
quietlinux bind M5 lighting next-effect
quietlinux bind CapsLock disable
quietlinux bind CapsLock default          # back to the factory binding
quietlinux bind --fn F1 media play-pause  # Fn+F1
quietlinux bind --fn F1 default
quietlinux bind KnobRight media next-track
quietlinux bind M5 macro 2                # a macro stored in the keyboard
quietlinux bind --fn M1 profile next      # switch profiles (background service)
quietlinux bind --fn M2 profile gaming
```

| Action | Values |
|---|---|
| `key COMBO` | modifiers `ctrl`, `shift`, `alt`, `win`, `rctrl`, `rshift`, `altgr`/`ralt`, `rwin` and at most one key name (`KeyA`, `Digit1`, `F1`–`F24`, `Enter`, `ArrowUp`, …, see `quietlinux keys`), joined with `+` |
| `media ACTION` | `volume-up`, `volume-down`, `mute`, `mic-mute`, `next-track`, `previous-track`, `play-pause`, `stop` |
| `mouse BUTTON` | `left`, `right`, `middle`, `forward`, `back` |
| `lighting ACTION` | `next-effect`, `previous-effect`, `brighter`, `darker` |
| `shortcut NAME` | Windows shortcuts (`calculator`, `task-manager`, `lock-pc`, …). The keyboard may send a matching key itself: `calculator` sends the Calculator key, and the desktop may open its calculator. The others are not tested on Linux (careful with `shut-down`, `sleep` and `hibernate`: they may do what they say). QuietLinux does not perform them |
| `macro ID` | a macro stored in the keyboard; `quietlinux info` lists their IDs. The keyboard plays it itself |
| `website URL` | open a website (`http://` or `https://` and a host, at most 51 characters, no spaces or quotes). The keyboard only reports the press: the [background service](installation.md#background-service-optional) opens it |
| `profile TARGET` | switch [profiles](#profile-list--save--switch--delete--import): `next`, `previous` or a profile's name. The keyboard only reports the press: the background service switches |
| `disable` | the key does nothing |
| `default` | back to the factory binding |

- `KEY`: any key name from `quietlinux keys`, plus `KnobLeft` and `KnobRight`
  for the knob's turns. `Fn` cannot be bound; `Enter` only with `--force`.
- `--fn` changes the Fn layer: what the key does while Fn is held.
- Factory bindings: M1 play-pause, M2 next-track, M3 previous-track, M4 stop,
  M5 mic-mute, Knob mute, KnobLeft volume-down, KnobRight volume-up; Fn+↑/↓
  brighter/darker, Fn+←/→ previous/next effect.
- `quietlinux info` lists all bindings that differ from the factory ones.
- Macros are created with [`macro create`](#macro-list--show--create--edit--delete).
- For a script of your own that reads the key presses (`quietlinux events`),
  bind the key to `website URL`: the keyboard reports the press and sends no key
  to the PC. If the background service runs, it opens the address as well.
- Not yet: opening files and folders (performed on the PC; their bindings are
  not captured), performing the Windows shortcuts the keyboard sends no key for,
  cycling profiles, selecting an effect, mouse double click and auto fire.

## `macro list | show | create | edit | delete`

Macros are stored in the keyboard and played by it: a key bound to one (`bind
KEY macro ID`) types it, on any computer, without QuietLinux running.

```sh
quietlinux macro list                        # ID, name, repeat mode, number of events
quietlinux macro show 3                      # the events of macro 3
quietlinux macro create select-copy ctrl+KeyA 50ms ctrl+KeyC
quietlinux macro create --repeat while-held --delay 30 spam KeyA
quietlinux macro edit 3 --name copy --events ctrl+KeyC
quietlinux macro edit 3 --repeat repeat
quietlinux macro delete 3
quietlinux macro record                      # type it on the Light Mount, then Enter
quietlinux macro record --pause none --create greeting
```

`macro record` uses the keyboard's own recording, like IO Center: type the
macro on the Light Mount, then press Enter in the terminal (an Enter typed on
the Light Mount to stop is left out of the macro). `--pause` sets the pauses
between the events: `recorded` (as you typed, default), `none` (50 ms) or a
number of ms. Without `--create` the events are printed in the syntax of
`macro create`; nothing is stored. The keys you type also reach the program
in front, as always: record in a terminal or an empty text field.

Events, separated by spaces (or commas):

| Token | Meaning |
|---|---|
| `KeyA` | tap a key: press and release |
| `ctrl+KeyC` | tap a combination: modifiers down, key down and up, modifiers up |
| `+shift`, `-shift` | press, release a key (modifiers or key names) |
| `250ms` | the pause after the previous event (0–65535) |

- Options go before the events (`--events` last in `edit`): everything after
  the first event is read as events.
- Key names as in `bind` (`quietlinux keys`); modifiers `ctrl`, `shift`, `alt`,
  `win`, `rctrl`, `rshift`, `altgr`, `rwin`.
- Each event is followed by `--delay` milliseconds (default 100, as IO Center
  records), the last one by none, unless a pause token says otherwise.
- The events are HID key codes: what they type depends on the keyboard layout
  of the computer, like the keys themselves.
- `--repeat`: `once` (default), `while-held` (repeats while the key is held),
  `repeat` (IO Center's "repeat").
- Names: up to 32 ASCII characters.
- `create` takes the smallest free ID, like IO Center.
- Every change writes **all** macros again (the keyboard's protocol has no other
  way): QuietLinux reads them all first, writes them, and reads them back to
  check. `delete` is refused while a key is bound to the macro.
- `show` prints what the macro types: mind who can see your screen.

## `game-mode --block SHORTCUTS`

Chooses which shortcuts game mode blocks. Stored in the keyboard; game mode
itself is switched with Fn+Pause.

```sh
quietlinux game-mode --block win,alt-tab
quietlinux game-mode --block none
```

Shortcuts: `shift-tab`, `alt-f4`, `win`, `alt-tab`, `caps-lock`.

## `backup FILE [--force]`

Saves the key bindings that differ from the factory ones, the game mode
shortcuts and the macros to a TOML file. Read-only (it opens a session like IO Center, which
changes no setting). `-` writes to standard output; an existing file is only
overwritten with `--force`.

```sh
quietlinux backup ~/lightmount.toml
```

```toml
version = 1

# What the keyboard reported. `apply` does not change these.
[keyboard]
model = "Light Mount"
firmware = "2.3.0"
layout = "ISO, German"
polling_rate = 1000
lighting_mode = "effect"
game_mode = "off"
bindings_enabled = true

[game_mode]
blocks = ["shift-tab", "alt-f4", "win", "alt-tab", "caps-lock"]

[bindings]
M1 = "media mic-mute"
M2 = "key F13"
"Fn+F1" = "media play-pause"
M5 = "macro 2"
"Fn+Home" = "raw 08 03"  # profile: next: QuietLinux cannot write this yet; `apply` keeps it

[[macros]]
id = 2
name = "select-copy"
repeat = "once"
events = "+ctrl KeyA -ctrl 50ms +ctrl KeyC -ctrl"

# [effect]
# effect = "static"
# ...
```

- The Light Mount does not report its effect, so a backup cannot contain it.
  The file ends with a commented-out `[effect]` section: remove the `#` signs
  and fill it in to have `apply` set an effect.
- Bindings use the syntax of `bind` (`key …`, `media …`, `mouse …`, `lighting …`,
  `shortcut …`, `website …`, `macro …`, `profile …`, `disable`, `default`);
  `"Fn+KEY"` is the Fn layer. Bindings QuietLinux cannot write yet (files, IO
  Center's profiles, …) are stored as `raw` bytes.
- Macros are stored with their events in the syntax of `macro create`
  (`+ctrl KeyA -ctrl` is the same as `ctrl+KeyA`). Events without a name are
  stored as `raw_events` (4 hex bytes each), a config `apply` has no name for
  as `config`.
- **The file contains what your macros type.** QuietLinux creates it readable
  only by you (mode 600); keep it private and do not attach it to an issue.

## `apply FILE [--dry-run]`

Writes a backup file (or one you wrote yourself) to the keyboard. Only what
differs is sent; `--dry-run` lists the changes without making them.

```console
$ quietlinux apply ~/lightmount.toml --dry-run
  note: Fn+Home: kept (profile: cycle); QuietLinux cannot recreate it, `quietlinux bind --fn Home default` resets it
  M3: media: next track
  CapsLock: factory binding
2 change(s); nothing written (--dry-run).
```

- Sections missing from the file are left alone (no `[bindings]` section: no
  binding is touched).
- With a `[bindings]` section, the file describes all changed keys: keys not
  listed get their factory binding back, **except** bindings QuietLinux cannot
  recreate (they are kept, with a note).
- A binding to a macro the keyboard does not have (and the file does not
  create) is skipped, with a note.
- With `[[macros]]` (or `macros = []`, which the backup of a keyboard without
  macros contains), the file lists all macros: `apply` writes them all, deletes
  those not listed, and reads them back to check. A macro a key stays bound to
  is not deleted (note). Without macros in the file, they are left alone.
  Macros are written before the bindings, so a binding can name a new macro.
- `[keyboard]` is information only.
- `[effect]` (optional): `effect`, one of `color`, `dual` (two colors) or
  `gradient` (list like `["ff0000@0", "0000ff@100"]`), `brightness`, `speed`,
  `direction`, with the values and defaults of `light effect`.
- `[lighting]` (optional, written into profiles): `mode` is `effect` (the stored
  effect), `per-key` or `off`; `[lighting.leds]` holds per-key colors by LED
  index (`2e = "ff0000"`, see `quietlinux keys` and `zones`). Per-key colors are
  sent every time (the keyboard does not report them; they are volatile).
- If keys switch profiles now and none would afterwards, a note says so.
- The whole file is checked before anything is sent; errors name the line's key.

## `profile list | save | switch | delete | import`

A profile is a set of settings: key bindings, macros, game mode shortcuts, the
effect and the lighting (per-key colors or off). The Light Mount holds no
profiles: like IO Center for Windows, QuietLinux keeps them on the PC
(`~/.config/quietlinux/profiles/NAME.toml`) and writes a profile to the keyboard
when you switch to it.

```console
$ quietlinux profile save work
Profile "work" saved (6 binding(s), 2 macro(s), effect and lighting) and active.
$ quietlinux bind CapsLock disable
$ quietlinux profile save gaming --force
$ quietlinux profile list
* gaming
  work
$ quietlinux profile switch work
Settings saved to profile "gaming".
  CapsLock: factory binding
  lighting: the stored effect
Switched to profile "work": 2 change(s) written.
```

- `save NAME` saves what the keyboard reports, the last effect and the lighting
  QuietLinux set, and makes the profile the active one. Names: 1 to 16
  characters `A-Z a-z 0-9 - _`. An existing profile other than the active one
  is only replaced with `--force`.
- `switch NAME|next|previous` first saves the keyboard's settings to the active
  profile (so that changes made since are kept, as in IO Center), then writes
  the other profile like [`apply`](#apply-file---dry-run): only what differs.
  `next` and `previous` go through the profiles in alphabetical order.
  Switching to the active profile writes it again: that undoes changes made
  since it was saved. `--dry-run` shows the changes and saves nothing.
- `list` marks the active profile with `*`; `delete NAME` deletes one. Neither
  touches the keyboard.
- `import FILE` reads the profiles of IO Center for Windows: its backup
  (`.zip`, all profiles) or one `.ioprofile` file. Each becomes a profile named
  after IO Center's (`Profil 1` → `Profil-1`; `--name NAME` for a single one);
  existing profiles are only replaced with `--force`; `--dry-run` writes
  nothing. Only part of IO Center's format is known yet
  ([iocenter.md](iocenter.md)): what is left out is listed, also at the top of
  the profile file. Import does not touch the keyboard; `switch` writes the
  profile.
- **Profile keys:** `quietlinux bind KEY profile next` (or `previous`, or a
  profile's name) makes a key switch profiles; the
  [background service](installation.md#background-service-optional) does the
  switching. Keep a profile key in every profile (`profile next` on the same
  key, for example), or you need the window or `profile switch` to get back;
  `switch` warns when no profile key is left.
- A profile file has the format of a [backup](#backup-file---force), with
  `[effect]` and `[lighting]`. A backup copied into the profile folder as
  `NAME.toml` is a profile too.
- Like backups, profiles contain what your macros type; they are readable only
  by you.

## `calibrate [--start HEX]`

Lights the knob and the keys one at a time, everything else off, and shows the
name and legend of the key that should be lit. Use it to check the key map on
your keyboard, or to contribute the legends of another layout.

```console
$ quietlinux calibrate --layout de
111 keys of an ISO keyboard, one at a time (de legends). Enter = the lit key is the one shown, otherwise type what is lit; q = stop.
2d  Knob            Knob
2e  Escape          Esc
2f  F1              F1
…
111 checked, 0 mismatch(es)
```

- **Enter**: the lit key is the one shown.
- Anything else, then Enter: the lit key is a different one; type what you see.
- **q** (or Ctrl+D): stop.
- `--start 6a` resumes at an LED index.

At the end the previous lighting mode is restored. If the keyboard was in
realtime mode before, its colors cannot be read back: set them again with `light set`.
Exit status `1` if there was any mismatch.

On an ANSI keyboard (experimental) it checks 110 keys, the backslash key above
Enter (LED `62`) included. A run with 0 mismatches is what confirms the ANSI
key map with QuietLinux: please post its result in a
[device report](contributing.md#device-reports).

## `completions SHELL`

Prints a completion script for `bash`, `zsh` or `fish`. `install.sh` and the
packages install them; by hand:

```sh
quietlinux completions bash > ~/.local/share/bash-completion/completions/quietlinux
quietlinux completions fish > ~/.local/share/fish/vendor_completions.d/quietlinux.fish
quietlinux completions zsh > ~/.local/share/zsh/site-functions/_quietlinux
```

For zsh, the folder must be in `fpath` (in `~/.zshrc`, before `compinit`):
`fpath=(~/.local/share/zsh/site-functions $fpath)`.

## JSON output

With `--json`, the read-only commands print JSON (indented) instead of text.
Fields are added in later versions, never renamed or removed.

```console
$ quietlinux status --json
{
  "firmware": "2.3.0",
  "lighting_mode": "effect",
  "node": "/dev/hidraw5",
  "tested": true,
  "usb_path": "1-2"
}
```

| Command | JSON |
|---|---|
| `status` | `usb_path`, `node`, `firmware`, `tested`, `lighting_mode` |
| `info` | `model`, `firmware`, `layout`, `form` (`ISO`, or `ANSI`: experimental), `polling_rate`, `lighting_mode`, `game_mode` (`on`, `blocks`), `bindings_enabled`, `bindings` (list of `key`, `key_id`, `fn`, `action` in the syntax of `bind` or `null`, `description`, `raw` bytes), `macros` (as `macro list`, or `null` if not reported) |
| `keys` | list of `led` (hex), `name`, `legend`, for the form of `--layout` (default ISO) |
| `zones` | list of `name`, `leds` (hex), for the form of `--layout` (default ISO) |
| `macro list` | list of `id`, `name`, `repeat`, `events` (count) |
| `macro show ID` | `id`, `name`, `repeat`, `events` (text, as `macro create` takes it) |
| `profile list` | `active` (or `null`), `profiles`, `folder` |
| `light layout list` | `layouts`, `folder` |

`info --json` reads what `backup` reads, not every line of `info`.

## Exit status

`0` on success, `1` on any error. Errors go to standard error, e.g.:

| Message | Fix |
|---|---|
| `Light Mount not found` | Keyboard unplugged or another model: `lsusb -d 373f:0002`. |
| `/dev/hidrawN: permission denied` | Install the udev rule, see [installation](installation.md#permissions-udev-rule). |
| `untested firmware version …, nothing written` | Please open an issue with the `quietlinux status` output. `--allow-unknown-firmware` forces writing. |
| `several Light Mount keyboards` | Choose one with `--usb-path`. |
| `no reply to 03:01` | Another program (e.g. an IO Center Web tab) is talking to the keyboard: close it and retry. |
| `… failed: BUSY` (or another status name) | The keyboard refused the request; the name says why (see [protocol.md](protocol.md#status-codes-web)). |
