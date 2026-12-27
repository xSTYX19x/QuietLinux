//! `quietlinux`: command line tool for the be quiet! Light Mount keyboard.

mod calibrate;
mod json;
mod report;

use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

use clap::{CommandFactory as _, Parser, Subcommand};
use quietlinux_core::Rgb;
use quietlinux_core::device::{self, fmt_version};
use quietlinux_core::info::{Action, Colors};
use quietlinux_core::keymap::{self, Form, Key, Layout};
use quietlinux_core::layout::{self, Zone};
use quietlinux_core::profile::{self, Profiles};
use quietlinux_core::protocol::Led;
use quietlinux_core::{config, macros, settings, state};

use crate::calibrate::Answer;

#[derive(Debug, Parser)]
#[command(
    name = "quietlinux",
    version,
    about = "Configure the be quiet! Light Mount keyboard"
)]
struct Cli {
    /// USB path of the keyboard to use when several are plugged in (see `quietlinux status`)
    #[arg(long, global = true, value_name = "PATH")]
    usb_path: Option<String>,

    /// Allow writing to a firmware version this tool was never tested with
    #[arg(long, global = true)]
    allow_unknown_firmware: bool,

    /// Keycap legends, and with them which keys there are: uk, de, fr (ISO) or us
    /// (ANSI, experimental). Default: the layout the keyboard reports, else uk
    #[arg(long, global = true)]
    layout: Option<Layout>,

    /// Print JSON (status, info, keys, zones, macro list/show, profile list, light layout list)
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Show the keyboard, its firmware version and its lighting mode (read-only)
    Status,
    /// Show everything the keyboard reports: features, layout, lighting, game mode,
    /// quick tap, key bindings (read-only)
    Info,
    /// Show key presses the keyboard reports, with their key IDs (read-only; Ctrl+C to stop)
    ///
    /// Shows what you type on the Light Mount while it runs: do not type anything private.
    Events {
        /// Stop after this many events
        #[arg(long)]
        count: Option<usize>,
    },
    /// List the lighting zones and their LED indexes (does not touch the keyboard)
    Zones,
    /// List the keys: LED index, name and legend (does not touch the keyboard)
    Keys,
    /// Change the lighting
    #[command(subcommand)]
    Light(Light),
    /// Change what a key does (stored in the keyboard)
    ///
    /// Examples: quietlinux bind M2 key ctrl+KeyC; quietlinux bind M3 media stop;
    /// quietlinux bind --fn F1 media play-pause; quietlinux bind CapsLock disable;
    /// quietlinux bind CapsLock default. Keys: see `quietlinux keys`, plus KnobLeft
    /// and KnobRight for the knob's turns.
    Bind {
        /// Change the Fn layer (the key pressed together with Fn)
        #[arg(long = "fn")]
        fn_layer: bool,
        /// Allow changing Enter
        #[arg(long)]
        force: bool,
        /// Key name, e.g. CapsLock, M1, KnobLeft (see `quietlinux keys`)
        key: settings::BindKey,
        #[command(subcommand)]
        action: BindAction,
    },
    /// Macros stored in the keyboard: list, show, create, edit, delete, record
    ///
    /// Events: KeyA taps a key, ctrl+KeyC a combination, +shift / -shift press /
    /// release a key, 250ms sets the pause after the previous event (default
    /// --delay after each event, none after the last).
    /// Example: quietlinux macro create select-copy ctrl+KeyA 50ms ctrl+KeyC
    #[command(subcommand)]
    Macro(MacroCommand),
    /// Save the keyboard's key bindings, game mode shortcuts and macros to a file (read-only)
    ///
    /// `-` writes to standard output. The effect cannot be read from the Light Mount;
    /// the file contains a template to add one.
    Backup {
        /// File to write (TOML), or `-`
        file: PathBuf,
        /// Overwrite an existing file
        #[arg(long)]
        force: bool,
    },
    /// Write the settings of a backup file to the keyboard
    ///
    /// Only what differs is sent. Sections missing from the file are left alone; in
    /// [bindings], keys not listed get their factory binding back, except bindings
    /// QuietLinux cannot recreate.
    Apply {
        /// Backup file to apply (TOML)
        file: PathBuf,
        /// Show the changes without making them
        #[arg(long)]
        dry_run: bool,
    },
    /// Profiles: named settings (key bindings, macros, game mode shortcuts, lighting)
    ///
    /// Kept in ~/.config/quietlinux/profiles, not in the keyboard. Switching saves the
    /// keyboard's settings to the active profile first, then writes the other
    /// profile (only what differs). Keys bound to `profile next`, `profile previous`
    /// or `profile NAME` switch with the background service (quietlinux-daemon).
    #[command(subcommand)]
    Profile(ProfileCommand),
    /// Choose the shortcuts game mode blocks (stored in the keyboard; Fn+Pause toggles game mode)
    GameMode {
        /// `none` or a comma-separated list of shift-tab, alt-f4, win, alt-tab, caps-lock
        #[arg(long, value_name = "SHORTCUTS")]
        block: settings::GameModeBlocks,
    },
    /// Light the keys one by one to check the key map
    ///
    /// Press Enter when the lit key is the one shown, otherwise type what is lit.
    /// The previous lighting mode is restored at the end.
    Calibrate {
        /// Start at this LED index (hex, see `quietlinux keys`)
        #[arg(long, value_name = "HEX", value_parser = parse_hex_u8)]
        start: Option<u8>,
    },
    /// Print a completion script for your shell (does not touch the keyboard)
    ///
    /// Examples: quietlinux completions fish > ~/.config/fish/completions/quietlinux.fish;
    /// quietlinux completions bash > ~/.local/share/bash-completion/completions/quietlinux
    Completions {
        /// bash, zsh or fish
        shell: Shell,
    },
}

/// Shells `completions` writes scripts for.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum Shell {
    Bash,
    Zsh,
    Fish,
}

#[derive(Debug, Subcommand)]
enum ProfileCommand {
    /// List the profiles; * marks the active one (does not touch the keyboard)
    List,
    /// Save the keyboard's settings, the effect and the lighting as a profile
    ///
    /// The profile becomes the active one. An existing profile other than the
    /// active one is only replaced with --force.
    Save {
        /// Profile name: 1 to 16 characters A-Z, a-z, 0-9, - and _
        name: String,
        /// Replace an existing profile
        #[arg(long)]
        force: bool,
    },
    /// Switch to a profile: NAME, next or previous (alphabetical order)
    ///
    /// Saves the keyboard's settings to the active profile first. Switching to the
    /// active profile writes it again (undoing changes made since it was saved).
    Switch {
        /// Profile name, next or previous
        target: profile::Target,
        /// Show the changes without saving or writing anything
        #[arg(long)]
        dry_run: bool,
    },
    /// Delete a profile (does not touch the keyboard)
    Delete {
        /// Profile name
        name: String,
    },
    /// Import profiles of IO Center for Windows (does not touch the keyboard)
    ///
    /// FILE is IO Center's backup (.zip) or one profile (.ioprofile). What QuietLinux
    /// does not know yet is listed and left out. Switch to an imported profile with
    /// `quietlinux profile switch NAME`.
    Import {
        /// IO Center backup (.zip) or profile (.ioprofile)
        file: PathBuf,
        /// Name of the new profile (only for a single profile; default: IO Center's name)
        #[arg(long)]
        name: Option<String>,
        /// Replace existing profiles of the same name
        #[arg(long)]
        force: bool,
        /// Show what would be imported without writing anything
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Subcommand)]
enum BindAction {
    /// A key or key combination, e.g. KeyA, ctrl+KeyC, ctrl+shift+F13
    Key {
        /// Modifiers (ctrl, shift, alt, win, rctrl, rshift, altgr, rwin) and one
        /// key, joined with `+`
        combo: settings::KeyCombo,
    },
    /// volume-up, volume-down, mute, mic-mute, next-track, previous-track, play-pause, stop
    Media {
        #[arg(value_parser = one_of(settings::MediaAction::all(), settings::MediaAction::name))]
        action: settings::MediaAction,
    },
    /// A mouse button: left, right, middle, forward, back
    Mouse {
        #[arg(value_parser = one_of(settings::MouseButton::all(), settings::MouseButton::name))]
        button: settings::MouseButton,
    },
    /// next-effect, previous-effect, brighter, darker
    Lighting {
        #[arg(value_parser = one_of(settings::LightingAction::all(), settings::LightingAction::name))]
        action: settings::LightingAction,
    },
    /// A Windows shortcut (calculator, task-manager, …): the keyboard may send a
    /// matching key itself; QuietLinux does not perform it
    ///
    /// Known so far: calculator sends the Calculator key, which the desktop may open
    /// its calculator for. The others are not tested on Linux; be careful with
    /// shut-down, sleep and hibernate, they may do what they say.
    Shortcut {
        #[arg(value_parser = one_of(settings::Shortcut::all(), settings::Shortcut::name))]
        name: settings::Shortcut,
    },
    /// A macro stored in the keyboard, by its ID; the keyboard plays it itself
    Macro {
        /// Macro ID (see `quietlinux macro list`)
        id: u16,
    },
    /// Switch profiles: next, previous or a profile's name; the background
    /// service (quietlinux-daemon) switches when the key is pressed
    Profile {
        /// next, previous or a profile name (see `quietlinux profile list`)
        target: profile::Target,
    },
    /// Open a website (http or https, at most 51 characters); the background
    /// service (quietlinux-daemon) opens it when the key is pressed
    Website {
        /// Address starting with http:// or https://
        #[arg(value_parser = parse_website)]
        url: String,
    },
    /// The key does nothing
    Disable,
    /// Back to the factory binding
    Default,
}

impl BindAction {
    /// The action to store, or `None` for the factory default.
    fn action(&self) -> Option<Action> {
        Some(match self {
            BindAction::Key { combo } => Action::StandardKey {
                modifiers: combo.modifiers,
                usage: combo.usage,
            },
            BindAction::Media { action } => Action::Media(action.0),
            BindAction::Mouse { button } => Action::MouseButton {
                button: button.0,
                flags: 0,
                auto_fire: 0,
            },
            BindAction::Lighting { action } => Action::Backlight {
                action: action.0,
                effect: None,
            },
            BindAction::Shortcut { name } => Action::WindowsShortcut(name.0),
            BindAction::Macro { id } => Action::Macro(*id),
            BindAction::Profile { target } => match target {
                profile::Target::Next => Action::Profile(quietlinux_core::info::PROFILE_NEXT),
                profile::Target::Previous => {
                    Action::Profile(quietlinux_core::info::PROFILE_PREVIOUS)
                }
                profile::Target::Name(name) => Action::ProfileSelect(profile::id(name)),
            },
            BindAction::Website { url } => Action::OpenWebsite(url.clone()),
            BindAction::Disable => Action::Disabled,
            BindAction::Default => return None,
        })
    }
}

#[derive(Debug, Subcommand)]
enum MacroCommand {
    /// List the macros: ID, name, repeat mode, number of events (read-only)
    List,
    /// Show a macro's events, in the syntax of `macro create` (read-only)
    Show {
        /// Macro ID (see `quietlinux macro list`)
        id: u16,
    },
    /// Store a new macro in the keyboard; bind it with `quietlinux bind KEY macro ID`
    Create {
        /// Name of the macro
        name: String,
        /// Events (see `quietlinux macro --help`); options go before them
        #[arg(required = true, allow_hyphen_values = true)]
        events: Vec<String>,
        /// once, while-held or repeat
        #[arg(long, default_value = "once")]
        repeat: macros::RepeatMode,
        /// Pause after each event, in ms
        #[arg(long, default_value_t = macros::DEFAULT_DELAY_MS)]
        delay: u16,
    },
    /// Change a macro's name, repeat mode or events
    Edit {
        /// Macro ID (see `quietlinux macro list`)
        id: u16,
        /// New name
        #[arg(long)]
        name: Option<String>,
        /// once, while-held or repeat
        #[arg(long)]
        repeat: Option<macros::RepeatMode>,
        /// New events, replacing all (see `quietlinux macro --help`); give it last
        #[arg(long, num_args = 1.., allow_hyphen_values = true)]
        events: Option<Vec<String>>,
        /// Pause after each new event, in ms
        #[arg(long, default_value_t = macros::DEFAULT_DELAY_MS)]
        delay: u16,
    },
    /// Delete a macro (refused while a key is bound to it)
    Delete {
        /// Macro ID (see `quietlinux macro list`)
        id: u16,
    },
    /// Record a macro by typing it on the Light Mount; Enter in this terminal stops
    ///
    /// Uses the keyboard's own recording (as IO Center for Windows). Prints the
    /// events in the syntax of `macro create`, or stores them with --create.
    Record {
        /// Pauses between the events: none (50 ms), recorded, or a number of ms
        #[arg(long, default_value = "recorded")]
        pause: macros::Pause,
        /// Store the recording as a new macro with this name
        #[arg(long, value_name = "NAME")]
        create: Option<String>,
        /// Repeat mode of the new macro: once, while-held or repeat
        #[arg(long, default_value = "once", requires = "create")]
        repeat: macros::RepeatMode,
    },
}

/// Record until a line is read from standard input.
fn record<T: device::Transport>(
    session: &mut device::Session<T>,
) -> Result<Vec<macros::Recorded>, Box<dyn std::error::Error>> {
    let (stop_tx, stop) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = io::stdin().lock().read_line(&mut String::new());
        let _ = stop_tx.send(());
    });
    eprintln!("Recording: type the macro on the Light Mount, then press Enter here.");
    let mut recorded = macros::record(session, |_| stop.try_recv().is_err())?;
    macros::drop_stopping_enter(&mut recorded);
    Ok(recorded)
}

fn run_macro<T: device::Transport>(
    session: &mut device::Session<T>,
    command: MacroCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    let lines = match command {
        MacroCommand::List => macros::list(session)?,
        MacroCommand::Show { id } => macros::show(session, id)?,
        MacroCommand::Create {
            name,
            events,
            repeat,
            delay,
        } => {
            let events = macros::parse_events(&events, delay)?;
            let count = events.len();
            let id = macros::create(session, &name, repeat, events)?;
            vec![format!(
                "Macro {id} {name:?} stored ({count} event(s)). Bind it: quietlinux bind KEY macro {id}"
            )]
        }
        MacroCommand::Edit {
            id,
            name,
            repeat,
            events,
            delay,
        } => {
            let events = events
                .map(|e| macros::parse_events(&e, delay))
                .transpose()?;
            if name.is_none() && repeat.is_none() && events.is_none() {
                return Err("nothing to change: give --name, --repeat or --events".into());
            }
            let changes = macros::Changes {
                name,
                repeat,
                events,
            };
            macros::edit(session, id, changes)?;
            vec![format!("Macro {id} changed.")]
        }
        MacroCommand::Delete { id } => {
            macros::delete(session, id)?;
            vec![format!("Macro {id} deleted.")]
        }
        MacroCommand::Record {
            pause,
            create,
            repeat,
        } => {
            let recorded = record(session)?;
            let events = macros::from_recording(&recorded, pause);
            if events.is_empty() {
                return Err("nothing was recorded".into());
            }
            let text = macros::events_text(&events, macros::DEFAULT_DELAY_MS);
            match create {
                Some(name) => {
                    let id = macros::create(session, &name, repeat, events)?;
                    vec![
                        format!("Events: {text}"),
                        format!("Macro {id} {name:?} stored. Bind it: quietlinux bind KEY macro {id}"),
                    ]
                }
                None => vec![
                    format!("Events: {text}"),
                    "Store it with: quietlinux macro create NAME <events>, or record again with --create NAME"
                        .to_owned(),
                ],
            }
        }
    };
    for line in lines {
        println!("{line}");
    }
    Ok(())
}

#[derive(Debug, Subcommand)]
enum Light {
    /// Static color effect, stored in the keyboard
    Static {
        /// Color as 6 hex digits, e.g. ff2a00
        color: Rgb,
        /// Brightness in percent
        #[arg(long, default_value_t = 100, value_parser = clap::value_parser!(u8).range(0..=100))]
        brightness: u8,
    },
    /// Effect stored in the keyboard: static, color-wave, tornado, breathing, reactive, matrix
    ///
    /// Examples: quietlinux light effect breathing; quietlinux light effect static --color ff1493.
    /// Static has one color and no speed.
    Effect {
        /// static, color-wave, tornado, breathing, reactive or matrix
        #[arg(value_parser = one_of(settings::Effect::all(), settings::Effect::name))]
        effect: settings::Effect,
        /// One color (default for static: e63000; for the others IO Center's rainbow gradient)
        #[arg(long, conflicts_with_all = ["gradient", "dual"])]
        color: Option<Rgb>,
        /// Two colors, e.g. e63000,ffffff
        #[arg(long, value_name = "COLOR,COLOR", conflicts_with = "gradient")]
        dual: Option<settings::DualColor>,
        /// Gradient: colors spread evenly (ff0000,0000ff) or with positions (ff0000@0,0000ff@100)
        #[arg(long)]
        gradient: Option<settings::Gradient>,
        /// Brightness in percent
        #[arg(long, default_value_t = 100, value_parser = clap::value_parser!(u8).range(0..=100))]
        brightness: u8,
        /// Speed in percent (default 50; static has none)
        #[arg(long, value_parser = clap::value_parser!(u8).range(0..=100))]
        speed: Option<u8>,
        /// color-wave, matrix: up (default), down, left, right; tornado: clockwise
        /// (default), counterclockwise; the other effects do not move
        #[arg(long, value_parser = one_of((0..=5).map(settings::Direction).collect(), settings::Direction::name))]
        direction: Option<settings::Direction>,
    },
    /// Show the effect stored in the keyboard again (leaves realtime mode or "off")
    Stored,
    /// Switch the lighting off, like IO Center's on/off switch; `light stored` switches it on
    Off,
    /// Per-LED colors by zone or key (volatile: lost when the keyboard is unplugged)
    ///
    /// LEDs not given are switched off; later pairs win.
    /// Example: quietlinux light set keys=ff2a00 top=f4dbae KeyW=00ff00
    Set {
        /// TARGET=COLOR pairs. Targets: zones (all, top, knob, keys, left, right)
        /// or key names (see `quietlinux keys`)
        #[arg(required = true, value_name = "TARGET=COLOR")]
        assignments: Vec<Assignment>,
        /// Scale all colors (0.0 to 1.0): per-LED colors have no brightness setting
        #[arg(long, default_value_t = 1.0)]
        dim: f32,
    },
    /// Per-key color layouts saved under a name (~/.config/quietlinux/layouts)
    #[command(subcommand)]
    Layout(LayoutCommand),
}

#[derive(Debug, Subcommand)]
enum LayoutCommand {
    /// List the saved layouts (does not touch the keyboard)
    List,
    /// Save the per-key colors QuietLinux showed last (`light set`, the window) under a name
    Save {
        /// Layout name: 1 to 32 characters A-Z, a-z, 0-9, - and _
        name: String,
        /// Replace an existing layout
        #[arg(long)]
        force: bool,
    },
    /// Show a saved layout on the keyboard (volatile, like `light set`)
    Load {
        /// Layout name (see `quietlinux light layout list`)
        name: String,
    },
    /// Delete a saved layout (does not touch the keyboard)
    Delete {
        /// Layout name
        name: String,
    },
}

/// One of the names of `values` (the shell completions offer them), parsed as `T`.
fn one_of<T>(
    values: Vec<T>,
    name: fn(T) -> Option<&'static str>,
) -> impl clap::builder::TypedValueParser<Value = T>
where
    T: FromStr<Err = String> + Clone + Send + Sync + 'static,
{
    use clap::builder::TypedValueParser as _;
    clap::builder::PossibleValuesParser::new(values.into_iter().filter_map(name))
        .try_map(|s: String| s.parse::<T>())
}

fn parse_website(s: &str) -> Result<String, String> {
    if quietlinux_core::info::website_ok(s) {
        Ok(s.to_owned())
    } else {
        Err(quietlinux_core::info::WEBSITE_RULES.to_owned())
    }
}

fn parse_hex_u8(s: &str) -> Result<u8, String> {
    u8::from_str_radix(s.trim_start_matches("0x"), 16)
        .map_err(|_| format!("expected a hex byte like 2e, got {s:?}"))
}

/// Target of a `TARGET=COLOR` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    All,
    Zone(Zone),
    /// A single key's LED, by key name; the LED depends on the form.
    Key(&'static str),
}

impl Target {
    fn contains(self, index: u8, form: Form) -> bool {
        match self {
            Target::All => true,
            Target::Zone(zone) => zone.leds(form).any(|i| i == index),
            Target::Key(code) => keymap::by_code(code, form).is_some_and(|k| k.led == index),
        }
    }
}

impl FromStr for Target {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "all" {
            return Ok(Target::All);
        }
        if let Ok(zone) = s.parse() {
            return Ok(Target::Zone(zone));
        }
        // a key with an LED on some form; leds_for checks it is on this keyboard
        keymap::known_code(s)
            .filter(|code| {
                Form::ALL
                    .iter()
                    .any(|&f| keymap::by_code(code, f).is_some())
            })
            .map(Target::Key)
            .ok_or_else(|| {
                format!(
                    "unknown target {s:?}: use a zone (all, top, knob, keys, left, right) \
                 or a key name like Escape or KeyW (see `quietlinux keys`)"
                )
            })
    }
}

#[derive(Debug, Clone, Copy)]
struct Assignment {
    target: Target,
    color: Rgb,
}

impl FromStr for Assignment {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (target, color) = s
            .split_once('=')
            .ok_or_else(|| format!("expected TARGET=COLOR, got {s:?}"))?;
        Ok(Self {
            target: target.parse()?,
            color: color.parse().map_err(|e| format!("{e}"))?,
        })
    }
}

/// One color per LED of a keyboard of this form; later assignments win, LEDs
/// not assigned are off. An error for a key the keyboard does not have.
fn leds_for(assignments: &[Assignment], dim: f32, form: Form) -> Result<Vec<Led>, String> {
    for a in assignments {
        if let Target::Key(code) = a.target {
            settings::BindKey { name: code }.key_id(form)?;
        }
    }
    Ok(layout::all_leds(form)
        .map(|index| {
            let color = assignments
                .iter()
                .rev()
                .find(|a| a.target.contains(index, form))
                .map_or(Rgb::BLACK, |a| a.color.scaled(dim));
            Led::new(index, color)
        })
        .collect())
}

/// How to reach the keyboard: the global options.
#[derive(Debug, Clone, Copy)]
struct Connection<'a> {
    usb_path: Option<&'a str>,
    allow_unknown_firmware: bool,
    /// `--layout`: used instead of the layout the keyboard reports.
    layout: Option<Layout>,
}

impl Connection<'_> {
    /// An identified session (`03:01`), with `--layout` applied.
    fn open(&self) -> Result<(device::Keyboard, device::Session<device::Hidraw>), device::Error> {
        let (keyboard, mut session) = device::open(self.usb_path, self.allow_unknown_firmware)?;
        if let Some(layout) = self.layout {
            session.set_keyboard_layout(layout);
        }
        Ok((keyboard, session))
    }

    /// Like [`Self::open`], with a session opened like IO Center Web (`01:01`).
    fn open_session(&self) -> Result<device::Session<device::Hidraw>, device::Error> {
        let (_, mut session) = self.open()?;
        session.open_session()?;
        Ok(session)
    }
}

/// Tell the user (on stderr) when the keyboard's form is supported experimentally.
fn note_experimental(form: Form) {
    if let Some(note) = form.note() {
        eprintln!("note: {note}");
    }
}

/// The keyboard's legends (the reported ones, `--layout`, else uk), with the
/// note for an experimental form.
fn legends_of<T: device::Transport>(session: &mut device::Session<T>) -> Layout {
    let layout = session.keyboard_layout().unwrap_or_default();
    note_experimental(layout.form());
    layout
}

/// The keyboard's form, with the note for an experimental one.
fn form_of<T: device::Transport>(session: &mut device::Session<T>) -> Form {
    legends_of(session).form()
}

/// Ask on the terminal about one lit key.
fn ask_terminal(key: &Key, layout: Layout) -> Answer {
    print!(
        "{:02x}  {:<15} {:<8} ",
        key.led,
        key.code,
        layout.legend(key.code)
    );
    let _ = io::stdout().flush();
    let mut line = String::new();
    match io::stdin().lock().read_line(&mut line) {
        Ok(0) | Err(_) => Answer::Stop, // end of input (Ctrl+D)
        Ok(_) => match line.trim() {
            "" => Answer::Match,
            "q" => Answer::Stop,
            other => Answer::Lit(other.to_owned()),
        },
    }
}

/// The commands `--json` works with.
fn json_supported(command: &Command) -> bool {
    matches!(
        command,
        Command::Status
            | Command::Info
            | Command::Keys
            | Command::Zones
            | Command::Macro(MacroCommand::List | MacroCommand::Show { .. })
            | Command::Profile(ProfileCommand::List)
            | Command::Light(Light::Layout(LayoutCommand::List))
    )
}

// One arm per command: splitting the dispatch would not make it clearer.
#[allow(clippy::too_many_lines)]
fn run(cli: Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let conn = Connection {
        usb_path: cli.usb_path.as_deref(),
        allow_unknown_firmware: cli.allow_unknown_firmware,
        layout: cli.layout,
    };
    let as_json = cli.json;
    // the legends of commands that do not touch the keyboard
    let offline_layout = cli.layout.unwrap_or_default();
    if as_json && !json_supported(&cli.command) {
        return Err(
            "--json works with status, info, keys, zones, macro list, macro show, \
                    profile list and light layout list"
                .into(),
        );
    }
    match cli.command {
        Command::Zones if as_json => {
            note_experimental(offline_layout.form());
            json::print(&json::zones(offline_layout.form()));
        }
        Command::Keys if as_json => {
            note_experimental(offline_layout.form());
            json::print(&json::keys(offline_layout));
        }
        Command::Status if as_json => {
            let (keyboard, mut session) = conn.open()?;
            let mode = session.lighting_mode()?;
            json::print(&json::status(
                &keyboard.usb_path,
                &keyboard.vendor_node().display().to_string(),
                session.identity(),
                mode,
            ));
        }
        Command::Info if as_json => {
            let mut session = conn.open_session()?;
            json::print(&json::snapshot(&config::read_snapshot(&mut session)?));
        }
        Command::Macro(MacroCommand::List) if as_json => {
            let mut session = conn.open_session()?;
            json::print(&json::macro_list(&session.read_macros()?));
        }
        Command::Macro(MacroCommand::Show { id }) if as_json => {
            let mut session = conn.open_session()?;
            let ids = session.macro_ids()?;
            if !ids.contains(&id) {
                return Err(format!("the keyboard has no macro {id} (macros: {ids:?})").into());
            }
            json::print(&json::macro_detail(&session.read_macro(id)?));
        }
        Command::Profile(ProfileCommand::List) if as_json => {
            json::print(&json::profiles(&profiles()?));
        }
        Command::Light(Light::Layout(LayoutCommand::List)) if as_json => {
            let layouts =
                state::Layouts::standard().ok_or("no home folder: set HOME or XDG_CONFIG_HOME")?;
            json::print(&json::layouts(&layouts));
        }
        Command::Zones => {
            let form = offline_layout.form();
            note_experimental(form);
            println!("Zones of {form} keyboards:");
            for zone in Zone::ALL {
                let leds: Vec<u8> = zone.leds(form).collect();
                let (first, last) = (leds[0], leds[leds.len() - 1]);
                println!(
                    "{:<6} {:3} LEDs  {first:02x}-{last:02x}",
                    zone.name(),
                    leds.len()
                );
            }
        }
        Command::Keys => {
            let layout = offline_layout;
            note_experimental(layout.form());
            println!(
                "LED  {:<15} LEGEND ({layout}, {} keyboard)",
                "NAME",
                layout.form()
            );
            for key in keymap::keys(layout.form()) {
                println!(
                    "{:02x}   {:<15} {}",
                    key.led,
                    key.code,
                    layout.legend(key.code)
                );
            }
        }
        Command::Status => {
            let (keyboard, mut session) = conn.open()?;
            let identity = session.identity().clone();
            println!(
                "Light Mount at USB {} ({})",
                keyboard.usb_path,
                keyboard.vendor_node().display()
            );
            let tested = if identity.known() {
                "tested"
            } else {
                "untested, read-only"
            };
            println!(
                "Firmware version: {} ({tested})",
                fmt_version(&identity.version)
            );
            println!("Lighting mode:    {}", session.lighting_mode()?);
        }
        Command::Info => {
            let (keyboard, mut session) = conn.open()?;
            println!(
                "{:<15} USB {} ({})",
                "Light Mount:",
                keyboard.usb_path,
                keyboard.vendor_node().display()
            );
            for line in report::info_lines(&mut session) {
                println!("{line}");
            }
        }
        Command::Events { count } => {
            let (_, mut session) = conn.open()?;
            let layout = legends_of(&mut session);
            eprintln!(
                "Press keys on the Light Mount (Ctrl+C to stop). Only keys the keyboard reports appear."
            );
            report::watch(&mut session, count, layout, |line| println!("{line}"))?;
        }
        Command::Light(Light::Static { color, brightness }) => {
            let (_, mut session) = conn.open()?;
            session.set_static(color, brightness)?;
            remember_effect(&config::EffectSetting {
                effect: settings::Effect::STATIC,
                direction: settings::Direction(0),
                brightness,
                speed: quietlinux_core::protocol::SPEED_DEFAULT,
                colors: Colors::Single(color),
            });
        }
        Command::Light(Light::Effect {
            effect,
            color,
            dual,
            gradient,
            brightness,
            speed,
            direction,
        }) => {
            let colors = match (color, dual, gradient) {
                (Some(c), _, _) => Colors::Single(c),
                (None, Some(settings::DualColor(a, b)), _) => Colors::Dual(a, b),
                (None, None, Some(g)) => Colors::Gradient(g.0),
                (None, None, None) if effect == settings::Effect::STATIC => {
                    Colors::Single(Rgb::new(0xe6, 0x30, 0x00))
                }
                (None, None, None) => Colors::Gradient(settings::rainbow()),
            };
            // checked before the keyboard is opened
            let direction = effect.direction(direction)?;
            effect.check_colors(&colors)?;
            if speed.is_some() && !effect.has_speed() {
                return Err(format!("{effect} has no speed: leave out --speed").into());
            }
            let speed = speed.unwrap_or(quietlinux_core::protocol::SPEED_DEFAULT);
            let mut session = conn.open_session()?;
            session.set_effect(effect.0, direction.0, brightness, speed, &colors)?;
            remember_effect(&config::EffectSetting {
                effect,
                direction,
                brightness,
                speed,
                colors,
            });
        }
        Command::Bind {
            fn_layer,
            force,
            key,
            action,
        } => {
            if key.name == "Enter" && !force {
                return Err(Box::new(device::Error::Unsupported(
                    "changing Enter could leave you unable to confirm commands: add --force"
                        .to_owned(),
                )));
            }
            let mut session = conn.open_session()?;
            if let BindAction::Macro { id } = action {
                let ids = session.macro_ids()?;
                if !ids.contains(&id) {
                    return Err(format!("the keyboard has no macro {id} (macros: {ids:?})").into());
                }
            }
            if let BindAction::Profile {
                target: profile::Target::Name(name),
            } = &action
            {
                if !profiles()?.exists(name) {
                    eprintln!(
                        "note: there is no profile {name:?} yet: save it with `quietlinux profile save {name}`"
                    );
                }
            }
            let key_id = key.key_id(form_of(&mut session))?;
            let prefix = if fn_layer { "Fn+" } else { "" };
            if let Some(action) = action.action() {
                session.set_binding(key_id, fn_layer, &action)?;
                println!("{prefix}{}: {action}", key.name);
            } else {
                session.clear_binding(key_id, fn_layer)?;
                println!("{prefix}{}: factory binding", key.name);
            }
        }
        Command::Backup { file, force } => {
            let to_stdout = file.as_os_str() == "-";
            if !to_stdout && file.exists() && !force {
                return Err(
                    format!("{} exists: add --force to overwrite it", file.display()).into(),
                );
            }
            let mut session = conn.open_session()?;
            let snapshot = config::read_snapshot(&mut session)?;
            let text = config::backup_text(&snapshot);
            if to_stdout {
                print!("{text}");
            } else {
                config::write_backup(&file, &text, force).map_err(|e| {
                    if e.kind() == std::io::ErrorKind::AlreadyExists {
                        format!("{} exists: add --force to overwrite it", file.display())
                    } else {
                        format!("{}: {e}", file.display())
                    }
                })?;
                let macros = snapshot.macros.as_ref().map_or_else(
                    || "macros not reported".to_owned(),
                    |m| format!("{} macro(s)", m.len()),
                );
                eprintln!(
                    "Saved to {}: {} binding(s), game mode shortcuts, {macros}. The effect is not \
                     included (the keyboard does not report it). The file holds what your macros \
                     type: keep it private.",
                    file.display(),
                    snapshot.bindings.len()
                );
            }
        }
        Command::Apply { file, dry_run } => {
            let text =
                std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            let settings = config::parse(&text).map_err(|e| format!("{}: {e}", file.display()))?;
            let mut session = conn.open_session()?;
            form_of(&mut session);
            let current = config::read_snapshot(&mut session)?;
            let plan = config::plan(&settings, &current);
            for note in &plan.notes {
                println!("  note: {note}");
            }
            if plan.ops.is_empty() {
                println!("Nothing to change.");
            } else {
                for op in &plan.ops {
                    println!("  {op}");
                }
                if dry_run {
                    println!("{} change(s); nothing written (--dry-run).", plan.ops.len());
                } else {
                    config::execute(&mut session, &plan)?;
                    if let Err(e) = config::remember(&settings, &plan) {
                        eprintln!("note: could not remember the effect and lighting: {e}");
                    }
                    println!("{} change(s) written.", plan.ops.len());
                }
            }
        }
        Command::GameMode { block } => {
            let mut session = conn.open_session()?;
            session.set_game_mode_blocks(block.0)?;
            let blocked = quietlinux_core::info::game_mode_blocks(block.0);
            println!(
                "Game mode blocks: {}",
                if blocked.is_empty() {
                    "nothing".to_owned()
                } else {
                    blocked.join(", ")
                }
            );
        }
        Command::Light(Light::Stored) => {
            let (_, mut session) = conn.open()?;
            session.show_stored_effect()?;
            remember_mode(state::Mode::Effect);
        }
        Command::Light(Light::Off) => {
            let (_, mut session) = conn.open()?;
            session.set_lighting_mode(device::LightingMode::Off)?;
            remember_mode(state::Mode::Off);
        }
        Command::Macro(command) => {
            let mut session = conn.open_session()?;
            run_macro(&mut session, command)?;
        }
        Command::Profile(command) => {
            run_profile(command, conn)?;
        }
        Command::Completions { shell } => {
            let shell = match shell {
                Shell::Bash => clap_complete::Shell::Bash,
                Shell::Zsh => clap_complete::Shell::Zsh,
                Shell::Fish => clap_complete::Shell::Fish,
            };
            // written at once: a closed pipe is an error, not a panic
            let mut script = Vec::new();
            clap_complete::generate(shell, &mut Cli::command(), "quietlinux", &mut script);
            io::stdout().write_all(&script)?;
        }
        Command::Light(Light::Layout(command)) => {
            run_layout(command, conn)?;
        }
        Command::Light(Light::Set { assignments, dim }) => {
            let (_, mut session) = conn.open()?;
            let leds = leds_for(&assignments, dim, form_of(&mut session))?;
            session.set_leds(&leds)?;
            let lighting = state::Lighting {
                mode: state::Mode::PerKey,
                leds: leds.iter().map(|l| (l.index, l.color)).collect(),
            };
            if let Err(e) = state::save(&lighting) {
                eprintln!("note: could not remember the colors: {e}");
            }
        }
        Command::Calibrate { start } => {
            let (_, mut session) = conn.open()?;
            let layout = legends_of(&mut session);
            let keys: Vec<&Key> = keymap::keys(layout.form())
                .filter(|k| k.led >= start.unwrap_or(0))
                .collect();
            println!(
                "{} keys of an {} keyboard, one at a time ({layout} legends). Enter = the lit \
                 key is the one shown, otherwise type what is lit; q = stop.",
                keys.len(),
                layout.form()
            );
            let report =
                calibrate::calibrate(&mut session, &keys, |key| ask_terminal(key, layout))?;
            for m in &report.mismatches {
                println!(
                    "{:02x} {}: expected {:?}, lit: {:?}",
                    m.key.led,
                    m.key.code,
                    layout.legend(m.key.code),
                    m.lit
                );
            }
            println!(
                "{} checked, {} mismatch(es)",
                report.checked,
                report.mismatches.len()
            );
            if report.colors_lost {
                println!(
                    "Realtime colors were cleared: set them again with `quietlinux light set`."
                );
            }
            if !report.mismatches.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// The profile folder.
fn profiles() -> Result<Profiles, &'static str> {
    Profiles::standard().ok_or("no home folder: set HOME or XDG_CONFIG_HOME")
}

fn run_profile(
    command: ProfileCommand,
    conn: Connection,
) -> Result<(), Box<dyn std::error::Error>> {
    let profiles = profiles()?;
    match command {
        ProfileCommand::List => {
            let names = profiles.names();
            if names.is_empty() {
                println!("No profiles yet: save one with `quietlinux profile save NAME`.");
            }
            let active = profiles.active();
            for name in names {
                let mark = if active.as_ref() == Some(&name) {
                    '*'
                } else {
                    ' '
                };
                println!("{mark} {name}");
            }
            eprintln!("Folder: {}", profiles.dir().display());
        }
        ProfileCommand::Save { name, force } => {
            profile::check_name(&name)?;
            if profiles.exists(&name) && !force && profiles.active().as_ref() != Some(&name) {
                return Err(format!(
                    "profile {name:?} exists and is not the active one: add --force to replace it"
                )
                .into());
            }
            let mut session = conn.open_session()?;
            let snapshot = profiles.save(&mut session, &name, &profile::Remembered::load())?;
            println!(
                "Profile {name:?} saved ({} binding(s), {}, effect and lighting) and active.",
                snapshot.bindings.len(),
                snapshot.macros.as_ref().map_or_else(
                    || "macros not reported".to_owned(),
                    |m| format!("{} macro(s)", m.len())
                ),
            );
        }
        ProfileCommand::Switch { target, dry_run } => {
            // checked before the keyboard is opened
            profiles.load(&profiles.resolve(&target)?)?;
            let mut session = conn.open_session()?;
            form_of(&mut session);
            let switch = profiles.switch(&mut session, &target, true, dry_run)?;
            if let Some(saved) = &switch.saved {
                println!("Settings saved to profile {saved:?}.");
            }
            for note in &switch.plan.notes {
                println!("  note: {note}");
            }
            for op in &switch.plan.ops {
                println!("  {op}");
            }
            let count = switch.plan.ops.len();
            let name = &switch.name;
            if dry_run {
                println!(
                    "Profile {name:?}: {count} change(s); nothing saved or written (--dry-run)."
                );
            } else {
                println!("Switched to profile {name:?}: {count} change(s) written.");
            }
        }
        ProfileCommand::Import {
            file,
            name,
            force,
            dry_run,
        } => import_profiles(&profiles, &file, name, force, dry_run)?,
        ProfileCommand::Delete { name } => {
            profile::check_name(&name)?;
            if !profiles.exists(&name) {
                return Err(format!("no profile {name:?}").into());
            }
            profiles.delete(&name)?;
            println!("Profile {name:?} deleted.");
        }
    }
    Ok(())
}

fn run_layout(command: LayoutCommand, conn: Connection) -> Result<(), Box<dyn std::error::Error>> {
    let layouts =
        state::Layouts::standard().ok_or("no home folder: set HOME or XDG_CONFIG_HOME")?;
    match command {
        LayoutCommand::List => {
            let names = layouts.names();
            if names.is_empty() {
                println!("No layouts yet: save one with `quietlinux light layout save NAME`.");
            }
            for name in names {
                println!("{name}");
            }
            eprintln!("Folder: {}", layouts.dir().display());
        }
        LayoutCommand::Save { name, force } => {
            config::check_name("layout", &name, state::MAX_LAYOUT_NAME)?;
            if layouts.exists(&name) && !force {
                return Err(format!("layout {name:?} exists: add --force to replace it").into());
            }
            let lighting = state::load();
            if lighting.leds.is_empty() {
                return Err(
                    "no per-key colors to save: set some with `quietlinux light set` or the window"
                        .into(),
                );
            }
            layouts.save(&name, &lighting.leds)?;
            println!(
                "Layout {name:?} saved ({} LED color(s)).",
                lighting.leds.len()
            );
        }
        LayoutCommand::Load { name } => {
            let colors = layouts.load(&name)?;
            let (_, mut session) = conn.open()?;
            // every LED: those not in the layout are switched off
            let leds: Vec<Led> = layout::all_leds(form_of(&mut session))
                .map(|i| Led::new(i, colors.get(&i).copied().unwrap_or(Rgb::BLACK)))
                .collect();
            session.set_leds(&leds)?;
            let lighting = state::Lighting {
                mode: state::Mode::PerKey,
                leds: colors,
            };
            if let Err(e) = state::save(&lighting) {
                eprintln!("note: could not remember the colors: {e}");
            }
            println!("Layout {name:?} shown.");
        }
        LayoutCommand::Delete { name } => {
            if !layouts.exists(&name) {
                return Err(format!("no layout {name:?}").into());
            }
            layouts.delete(&name)?;
            println!("Layout {name:?} deleted.");
        }
    }
    Ok(())
}

fn import_profiles(
    profiles: &Profiles,
    file: &std::path::Path,
    name: Option<String>,
    force: bool,
    dry_run: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut list = quietlinux_core::iocenter::read(file)?;
    if let Some(name) = name {
        profile::check_name(&name)?;
        let [single] = list.as_mut_slice() else {
            return Err(format!(
                "the file has {} profiles: --name only works for one",
                list.len()
            )
            .into());
        };
        single.name = name;
    }
    let mut written = 0;
    for imported in &list {
        let settings = config::parse(&imported.text)?;
        let count = |n: usize, what: &str| format!("{n} {what}");
        println!(
            "{:?} from IO Center's {:?}: {}, {}{}",
            imported.name,
            imported.source,
            count(settings.bindings.as_ref().map_or(0, Vec::len), "binding(s)"),
            count(settings.macros.as_ref().map_or(0, Vec::len), "macro(s)"),
            if settings.effect.is_some() {
                ", effect"
            } else {
                ""
            }
        );
        for note in &imported.notes {
            println!("  not imported: {note}");
        }
        if profiles.exists(&imported.name) && !force {
            println!(
                "  skipped: profile {:?} exists (add --force to replace it)",
                imported.name
            );
            continue;
        }
        if !dry_run {
            profiles.write(&imported.name, &imported.text)?;
            written += 1;
        }
    }
    if dry_run {
        println!("Nothing written (--dry-run).");
    } else {
        println!(
            "{written} profile(s) written to {}. Switch with `quietlinux profile switch NAME`.",
            profiles.dir().display()
        );
    }
    Ok(())
}

/// Remember the effect for the GUI (the keyboard does not report it); the
/// lighting shows the effect now.
fn remember_effect(e: &config::EffectSetting) {
    if let Err(err) = config::save_last_effect(e) {
        eprintln!("note: could not remember the effect: {err}");
    }
    remember_mode(state::Mode::Effect);
}

/// Remember what the lighting shows, for the background service.
fn remember_mode(mode: state::Mode) {
    if let Err(err) = state::save_mode(mode) {
        eprintln!("note: could not remember the lighting: {err}");
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("quietlinux: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_definition() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn macro_events_on_the_command_line() {
        let cli = Cli::try_parse_from([
            "quietlinux",
            "macro",
            "create",
            "--repeat",
            "while-held",
            "x",
            "+shift",
            "KeyA",
            "-shift",
            "50ms",
        ])
        .unwrap();
        let Command::Macro(MacroCommand::Create { events, repeat, .. }) = cli.command else {
            panic!()
        };
        assert_eq!(events, ["+shift", "KeyA", "-shift", "50ms"]);
        assert_eq!(repeat, macros::RepeatMode(1));
        let cli = Cli::try_parse_from([
            "quietlinux",
            "macro",
            "edit",
            "3",
            "--events",
            "-ctrl",
            "KeyC",
        ])
        .unwrap();
        let Command::Macro(MacroCommand::Edit { events, .. }) = cli.command else {
            panic!()
        };
        assert_eq!(events.unwrap(), ["-ctrl", "KeyC"]);
    }

    #[test]
    fn profile_bindings_and_targets() {
        let action = |target: &str| {
            let cli = Cli::try_parse_from(["quietlinux", "bind", "M5", "profile", target]).unwrap();
            let Command::Bind { action, .. } = cli.command else {
                panic!()
            };
            action.action()
        };
        assert_eq!(action("next"), Some(Action::Profile(3)));
        assert_eq!(action("previous"), Some(Action::Profile(4)));
        assert_eq!(
            action("work"),
            Some(Action::ProfileSelect(profile::id("work")))
        );
        assert!(Cli::try_parse_from(["quietlinux", "bind", "M5", "profile", "a b"]).is_err());
        let cli = Cli::try_parse_from(["quietlinux", "profile", "switch", "--dry-run", "previous"])
            .unwrap();
        assert!(matches!(
            cli.command,
            Command::Profile(ProfileCommand::Switch {
                target: profile::Target::Previous,
                dry_run: true
            })
        ));
    }

    #[test]
    fn assignment_parsing() {
        let a: Assignment = "keys=ff2a00".parse().unwrap();
        assert_eq!(
            (a.target, a.color),
            (Target::Zone(Zone::Keys), Rgb::new(0xff, 0x2a, 0))
        );
        assert_eq!(
            "all=000000".parse::<Assignment>().unwrap().target,
            Target::All
        );
        assert_eq!(
            "Escape=000000".parse::<Assignment>().unwrap().target,
            Target::Key("Escape")
        );
        // keys of either form; knob turns have no LED
        assert!("IntlBackslash=000000".parse::<Assignment>().is_ok());
        assert!("KnobLeft=000000".parse::<Assignment>().is_err());
        assert!("keys".parse::<Assignment>().is_err());
        assert!("wheel=ff0000".parse::<Assignment>().is_err());
        assert!("escape=ff0000".parse::<Assignment>().is_err());
        assert!("keys=red".parse::<Assignment>().is_err());
    }

    #[test]
    fn hex_byte() {
        assert_eq!(parse_hex_u8("2e"), Ok(0x2e));
        assert_eq!(parse_hex_u8("0x9D"), Ok(0x9d));
        assert!(parse_hex_u8("100").is_err());
    }

    #[test]
    fn later_assignments_win() {
        let assignments = [
            "all=111111".parse().unwrap(),
            "knob=ff0000".parse().unwrap(),
            "KeyW=00ff00".parse().unwrap(),
        ];
        let leds = leds_for(&assignments, 1.0, Form::Iso).unwrap();
        assert_eq!(leds.len(), 166);
        for led in leds {
            let expected = match led.index {
                0x2d => Rgb::new(0xff, 0, 0),
                0x57 => Rgb::new(0, 0xff, 0),
                _ => Rgb::new(0x11, 0x11, 0x11),
            };
            assert_eq!(led.color, expected, "LED {:02x}", led.index);
        }
    }

    #[test]
    fn unassigned_leds_are_off() {
        let leds = leds_for(&["knob=ff0000".parse().unwrap()], 0.5, Form::Iso).unwrap();
        assert!(leds.iter().all(|l| l.color
            == if l.index == 0x2d {
                Rgb::new(0x80, 0, 0)
            } else {
                Rgb::BLACK
            }));
    }

    #[test]
    fn keys_follow_the_form() {
        let backslash = ["Backslash=00ff00".parse().unwrap()];
        let lit = |form| -> Vec<u8> {
            leds_for(&backslash, 1.0, form)
                .unwrap()
                .into_iter()
                .filter(|l| l.color != Rgb::BLACK)
                .map(|l| l.index)
                .collect()
        };
        assert_eq!(lit(Form::Iso), [0x77]);
        assert_eq!(lit(Form::Ansi), [0x62]);
        assert_eq!(leds_for(&backslash, 1.0, Form::Ansi).unwrap().len(), 165);
        let err =
            leds_for(&["IntlBackslash=ff0000".parse().unwrap()], 1.0, Form::Ansi).unwrap_err();
        assert!(err.contains("only ISO keyboards"), "{err}");
    }
}
