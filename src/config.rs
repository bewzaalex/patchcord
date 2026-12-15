//! What Patchcord keeps between runs: the user's settings, which it reads and never writes once
//! the file is there, and its own state, written when it quits (spec/behavior/config.md).

use crate::tokens::{FONT_SIZE, FONT_SIZE_LEAST, FONT_SIZE_MOST, UNDO_STEPS};
use crate::tokens::{INSPECTOR_WIDTH, MESSAGE_TIME, UTH_HEIGHT};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;
use toml::{Table, Value};

/// Where the two files are (BEHAVIOR-CONFIG-FILES-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths {
    pub settings: PathBuf,
    pub state: PathBuf,
}

impl Paths {
    /// From the environment as XDG says: `$XDG_CONFIG_HOME` and `$XDG_STATE_HOME`, or under
    /// `$HOME` when they aren't set; a variable empty or not an absolute path counts as not set.
    /// None without a home at all.
    pub fn from_env(var: impl Fn(&str) -> Option<OsString>) -> Option<Paths> {
        let absolute = |name: &str| var(name).map(PathBuf::from).filter(|p| p.is_absolute());
        let home = absolute("HOME");
        let base = |name: &str, under_home: &str| {
            absolute(name).or_else(|| home.as_ref().map(|h| h.join(under_home)))
        };
        Some(Paths {
            settings: base("XDG_CONFIG_HOME", ".config")?.join("patchcord/config.toml"),
            state: base("XDG_STATE_HOME", ".local/state")?.join("patchcord/state.toml"),
        })
    }

    /// From this process's environment.
    pub fn here() -> Option<Paths> {
        Paths::from_env(|name| std::env::var_os(name))
    }
}

/// What the user can set (BEHAVIOR-CONFIG-SETTINGS-01).
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// `undo.steps`
    pub undo_steps: usize,
    /// `messages.time`
    pub message_time: Duration,
    /// `font.sans`: a family named, or the system's `sans-serif`
    pub font_sans: Option<String>,
    /// `font.mono`: a family named, or the system's `monospace`
    pub font_mono: Option<String>,
    /// `font.size`
    pub font_size: f32,
    /// `text.hinting`
    pub text_hinting: bool,
    /// `render.shadows`
    pub render_shadows: bool,
    /// `render.scene_light`
    pub render_scene_light: bool,
    /// `render.smoothing`
    pub render_smoothing: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            undo_steps: UNDO_STEPS,
            message_time: MESSAGE_TIME,
            font_sans: None,
            font_mono: None,
            font_size: FONT_SIZE,
            text_hinting: false,
            render_shadows: true,
            render_scene_light: true,
            render_smoothing: true,
        }
    }
}

/// The settings file Patchcord writes when there is none: every setting commented out, with
/// its default and what it is.
pub fn settings_template() -> String {
    format!(
        "# Patchcord's settings. Each one is shown commented out, with its default; to set one,\n\
         # take its # away and change the value. Patchcord reads this file when it starts and\n\
         # never writes it again.\n\
         \n\
         [undo]\n\
         # how many steps of undo are kept, a whole number from 1\n\
         # steps = {}\n\
         \n\
         [messages]\n\
         # how long a notice stays, in seconds from 1\n\
         # time = {}\n\
         \n\
         [font]\n\
         # the family of the font for names and words, one installed in the system; the\n\
         # system's sans-serif when empty\n\
         # sans = \"\"\n\
         \n\
         # the family of the font for ids, ports and titles, one installed in the system; the\n\
         # system's monospace when empty\n\
         # mono = \"\"\n\
         \n\
         # how large the window's text is, in pixels from {} to {}; the graph's follows its zoom\n\
         # size = {}\n\
         \n\
         [text]\n\
         # whether text is fitted to the screen's pixels: true may look sharper at scale 1, but\n\
         # every zoom step then takes some four times longer, and on a big graph zooming stutters\n\
         # hinting = false\n\
         \n\
         [render]\n\
         # whether what stands over the graph, the panels and Devices' lists, casts a soft shadow\n\
         # shadows = true\n\
         \n\
         # whether the graph's room is lit, brighter a little above its middle: false shows it\n\
         # in its background colour alone\n\
         # scene_light = true\n\
         \n\
         # whether edges of lines and frames are smoothed: false shows them stepped, but takes\n\
         # about half the GPU memory and draws somewhat faster\n\
         # smoothing = true\n",
        UNDO_STEPS,
        MESSAGE_TIME.as_secs(),
        FONT_SIZE_LEAST,
        FONT_SIZE_MOST,
        FONT_SIZE
    )
}

/// The value at a dotted key, `undo.steps`, if the file has it.
fn at<'a>(table: &'a Table, key: &str) -> Option<&'a Value> {
    let mut parts = key.split('.');
    let mut value = table.get(parts.next()?)?;
    for part in parts {
        value = value.as_table()?.get(part)?;
    }
    Some(value)
}

/// Sets the value at a dotted key, making the tables on the way.
fn set(table: &mut Table, key: &str, value: Value) {
    let mut parts: Vec<&str> = key.split('.').collect();
    let last = parts.pop().expect("a key");
    let mut table = table;
    for part in parts {
        let entry = table
            .entry(part)
            .or_insert_with(|| Value::Table(Table::new()));
        if !entry.is_table() {
            *entry = Value::Table(Table::new());
        }
        table = entry.as_table_mut().expect("a table");
    }
    table.insert(last.to_string(), value);
}

/// A number, whole or not, as the file has it.
fn number(value: &Value) -> Option<f64> {
    value
        .as_integer()
        .map(|i| i as f64)
        .or_else(|| value.as_float())
}

/// A file as a message says it: its whole path, the home directory written «~», so the user's
/// name stays out of what is shown (UI-MESSAGES-TEXT-06..09, P-6).
pub fn file_said(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// `file_said` with this user's home directory.
pub fn said(path: &Path) -> String {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    file_said(path, home.as_deref().filter(|h| h.is_absolute()))
}

/// A setting that can't be used: UI-MESSAGES-TEXT-06.
fn setting_set_aside(
    path: &Path,
    key: &str,
    value: &Value,
    allowed: &str,
    default: &str,
) -> String {
    format!(
        "In {}, {key} = {value} can't be used: it must be {allowed}. Patchcord uses {default} \
         until you change it.",
        said(path)
    )
}

/// A family the settings name that the system doesn't have, set aside when the fonts are
/// chosen: UI-MESSAGES-TEXT-06 (INTEGRATION-DESKTOP-FONTS-01).
pub fn fonts_set_aside(path: &Path, set_aside: &[(&str, String)]) -> Vec<String> {
    set_aside
        .iter()
        .map(|(key, family)| {
            let generic = if *key == "font.sans" {
                "sans-serif"
            } else {
                "monospace"
            };
            setting_set_aside(
                path,
                key,
                &Value::String(family.clone()),
                "a font family installed in the system",
                &format!("the system's {generic}"),
            )
        })
        .collect()
}

/// Settings that can't be read: UI-MESSAGES-TEXT-07.
fn settings_unread(path: &Path, reason: &str) -> String {
    format!(
        "{} can't be read: {reason}. Patchcord uses its default settings until you fix the file.",
        said(path)
    )
}

/// A value in the state that can't be used: UI-MESSAGES-TEXT-08.
fn state_set_aside(path: &Path, key: &str, value: &Value, default: &str) -> String {
    format!(
        "Patchcord's saved state in {} has {key} = {value}, which it can't use: {default} is \
         used, and the state is written anew when Patchcord quits.",
        said(path)
    )
}

/// A state that can't be read: UI-MESSAGES-TEXT-09.
fn state_unread(path: &Path, reason: &str) -> String {
    format!(
        "Patchcord's saved state in {} can't be read: {reason}. It starts as on its first run, \
         and writes the state anew when it quits.",
        said(path)
    )
}

/// Why a text isn't TOML, as the TOML reader says it, with where: «invalid table header at
/// line 5, column 1».
fn toml_reason(text: &str, e: &toml::de::Error) -> String {
    let what = e.message().lines().next().unwrap_or("not TOML").trim();
    match e.span() {
        Some(span) => {
            let before = &text[..span.start.min(text.len())];
            let line = before.matches('\n').count() + 1;
            let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
            format!("{what} at line {line}, column {column}")
        }
        None => what.to_string(),
    }
}

/// A file as text, or why it can't be read: the system's reason, or the TOML reader's.
fn read_table(path: &Path) -> Result<Option<Table>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    text.parse::<Table>()
        .map(Some)
        .map_err(|e| toml_reason(&text, &e))
}

/// What reading a file came to: its values, and what the user is to be told of it.
pub struct Read<T> {
    pub values: T,
    pub notices: Vec<String>,
}

/// Reads the settings; with no file, writes the commented one first. A value that doesn't do
/// is set aside for its default, and said; the file itself is never changed
/// (BEHAVIOR-CONFIG-SETTINGS-01, BEHAVIOR-CONFIG-BAD-01, BEHAVIOR-CONFIG-UNKNOWN-01).
pub fn read_settings(path: &Path) -> Read<Settings> {
    let mut settings = Settings::default();
    let mut notices = Vec::new();
    let table = match read_table(path) {
        Ok(Some(table)) => table,
        Ok(None) => {
            if let Err(e) = write_new(path, &settings_template()) {
                crate::stderr::say(&crate::stderr::settings_unwritten(&said(path), e));
            }
            return Read {
                values: settings,
                notices,
            };
        }
        Err(reason) => {
            notices.push(settings_unread(path, &reason));
            return Read {
                values: settings,
                notices,
            };
        }
    };
    // a section that isn't a table, as `undo = 5`: its settings can't be read from it
    // (BEHAVIOR-CONFIG-BAD-01)
    for section in ["undo", "messages", "font", "text", "render"] {
        if let Some(v) = table.get(section)
            && !v.is_table()
        {
            notices.push(setting_set_aside(
                path,
                section,
                v,
                &format!("a table, [{section}]"),
                "each key's default",
            ));
        }
    }
    if let Some(v) = at(&table, "undo.steps") {
        match v.as_integer().and_then(|n| usize::try_from(n).ok()) {
            Some(n) if n >= 1 => settings.undo_steps = n,
            _ => notices.push(setting_set_aside(
                path,
                "undo.steps",
                v,
                "a whole number from 1",
                &UNDO_STEPS.to_string(),
            )),
        }
    }
    if let Some(v) = at(&table, "messages.time") {
        match number(v) {
            // a second or more, and no longer than a Duration holds
            Some(s) if s >= 1.0 && Duration::try_from_secs_f64(s).is_ok() => {
                settings.message_time = Duration::from_secs_f64(s)
            }
            _ => notices.push(setting_set_aside(
                path,
                "messages.time",
                v,
                "a number of seconds from 1",
                &MESSAGE_TIME.as_secs().to_string(),
            )),
        }
    }
    for (key, family) in [
        ("font.sans", &mut settings.font_sans),
        ("font.mono", &mut settings.font_mono),
    ] {
        if let Some(v) = at(&table, key) {
            // empty: the system's own, as when not set
            match v.as_str().map(str::trim) {
                Some("") => *family = None,
                Some(name) => *family = Some(name.to_string()),
                None => notices.push(setting_set_aside(
                    path,
                    key,
                    v,
                    "the name of a font family",
                    if key == "font.sans" {
                        "the system's sans-serif"
                    } else {
                        "the system's monospace"
                    },
                )),
            }
        }
    }
    if let Some(v) = at(&table, "font.size") {
        match number(v) {
            Some(s) if (FONT_SIZE_LEAST as f64..=FONT_SIZE_MOST as f64).contains(&s) => {
                settings.font_size = s as f32
            }
            _ => notices.push(setting_set_aside(
                path,
                "font.size",
                v,
                &format!("a number of pixels from {FONT_SIZE_LEAST} to {FONT_SIZE_MOST}"),
                &FONT_SIZE.to_string(),
            )),
        }
    }
    if let Some(v) = at(&table, "text.hinting") {
        match v.as_bool() {
            Some(b) => settings.text_hinting = b,
            None => notices.push(setting_set_aside(
                path,
                "text.hinting",
                v,
                "true or false",
                "false",
            )),
        }
    }
    if let Some(v) = at(&table, "render.shadows") {
        match v.as_bool() {
            Some(b) => settings.render_shadows = b,
            None => notices.push(setting_set_aside(
                path,
                "render.shadows",
                v,
                "true or false",
                "true",
            )),
        }
    }
    if let Some(v) = at(&table, "render.scene_light") {
        match v.as_bool() {
            Some(b) => settings.render_scene_light = b,
            None => notices.push(setting_set_aside(
                path,
                "render.scene_light",
                v,
                "true or false",
                "true",
            )),
        }
    }
    if let Some(v) = at(&table, "render.smoothing") {
        match v.as_bool() {
            Some(b) => settings.render_smoothing = b,
            None => notices.push(setting_set_aside(
                path,
                "render.smoothing",
                v,
                "true or false",
                "true",
            )),
        }
    }
    Read {
        values: settings,
        notices,
    }
}

/// A new file, its folder made if need be; never over one that is there.
fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    use std::io::Write;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(text.as_bytes())
}

/// A panel's state: the inspector's or Under the hood's.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub on: bool,
    /// The inspector's width, Under the hood's height, in pixels at a scale of 1.
    pub size: f32,
    /// The tab shown, as the state names it: `info`, `pw-top` and the like.
    pub tab: String,
}

/// The inspector's tabs, then Under the hood's, as the state names them; the first is the one
/// shown the first time.
pub const INSPECTOR_TABS: [&str; 3] = [tab::INFO, tab::PROPS, tab::PARAMS];
pub const UTH_TABS: [&str; 6] = [
    tab::SYSTEM,
    tab::OBJECTS,
    tab::PW_TOP,
    tab::EVENTS,
    tab::PROBLEMS,
    tab::MESSAGES,
];

/// Each tab as the state names it, so a tab is only ever named here (UI-ENGINE-INSPECT-03,
/// UI-ENGINE-UTH-01).
pub mod tab {
    pub const INFO: &str = "info";
    pub const PROPS: &str = "props";
    pub const PARAMS: &str = "params";
    pub const SYSTEM: &str = "system";
    pub const OBJECTS: &str = "objects";
    pub const PW_TOP: &str = "pw-top";
    pub const EVENTS: &str = "events";
    pub const PROBLEMS: &str = "problems";
    pub const MESSAGES: &str = "messages";
}

/// What Patchcord keeps of itself (BEHAVIOR-CONFIG-STATE-01).
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub inspector: Panel,
    pub under_the_hood: Panel,
    /// Whether Devices is on (BEHAVIOR-ENGINE-DEVICES-01).
    pub devices: bool,
    /// The file as read, so keys Patchcord doesn't know are written back as they were
    /// (BEHAVIOR-CONFIG-UNKNOWN-01).
    read: Table,
}

impl Default for State {
    /// As each panel is the first time (BEHAVIOR-ENGINE-INSPECT-06, BEHAVIOR-ENGINE-UTH-05).
    fn default() -> State {
        State {
            inspector: Panel {
                on: false,
                size: INSPECTOR_WIDTH,
                tab: INSPECTOR_TABS[0].into(),
            },
            under_the_hood: Panel {
                on: false,
                size: UTH_HEIGHT,
                tab: UTH_TABS[0].into(),
            },
            devices: false,
            read: Table::new(),
        }
    }
}

/// A panel's three keys from the state, each set aside for its default when it doesn't do.
fn read_panel(
    path: &Path,
    table: &Table,
    key: &str,
    size_key: &str,
    tabs: &[&str],
    panel: &mut Panel,
    notices: &mut Vec<String>,
) {
    let on = format!("{key}.on");
    if let Some(v) = at(table, &on) {
        match v.as_bool() {
            Some(b) => panel.on = b,
            None => notices.push(state_set_aside(path, &on, v, &panel.on.to_string())),
        }
    }
    let size = format!("{key}.{size_key}");
    if let Some(v) = at(table, &size) {
        match number(v) {
            Some(s) if s > 0.0 && s.is_finite() => panel.size = s as f32,
            _ => notices.push(state_set_aside(path, &size, v, &panel.size.to_string())),
        }
    }
    let tab = format!("{key}.tab");
    if let Some(v) = at(table, &tab) {
        match v.as_str().filter(|t| tabs.contains(t)) {
            Some(t) => panel.tab = t.to_string(),
            None => notices.push(state_set_aside(
                path,
                &tab,
                v,
                &format!("\"{}\"", panel.tab),
            )),
        }
    }
}

const INSPECTOR: &str = "engine.inspector";
const UTH: &str = "engine.under-the-hood";
const DEVICES_ON: &str = "engine.devices.on";

/// Reads the state; with no file, the state of a first start (BEHAVIOR-CONFIG-STATE-01,
/// BEHAVIOR-CONFIG-BAD-01).
pub fn read_state(path: &Path) -> Read<State> {
    let mut state = State::default();
    let mut notices = Vec::new();
    let table = match read_table(path) {
        Ok(Some(table)) => table,
        Ok(None) => {
            return Read {
                values: state,
                notices,
            };
        }
        Err(reason) => {
            notices.push(state_unread(path, &reason));
            return Read {
                values: state,
                notices,
            };
        }
    };
    // a value where a table of keys belongs, as `engine = 5`: the keys it would hold taken as
    // their defaults, said once (BEHAVIOR-CONFIG-BAD-01)
    for key in ["engine", INSPECTOR, UTH, "engine.devices"] {
        if let Some(v) = at(&table, key)
            && !v.is_table()
        {
            notices.push(state_set_aside(path, key, v, "each key's default"));
        }
    }
    read_panel(
        path,
        &table,
        INSPECTOR,
        "width",
        &INSPECTOR_TABS,
        &mut state.inspector,
        &mut notices,
    );
    read_panel(
        path,
        &table,
        UTH,
        "height",
        &UTH_TABS,
        &mut state.under_the_hood,
        &mut notices,
    );
    if let Some(v) = at(&table, DEVICES_ON) {
        match v.as_bool() {
            Some(b) => state.devices = b,
            None => notices.push(state_set_aside(path, DEVICES_ON, v, "false")),
        }
    }
    state.read = table;
    Read {
        values: state,
        notices,
    }
}

impl State {
    /// The state as it is written: the file as read, Patchcord's own keys as they are now.
    pub fn to_toml(&self) -> String {
        let mut table = self.read.clone();
        for (key, size_key, panel) in [
            (INSPECTOR, "width", &self.inspector),
            (UTH, "height", &self.under_the_hood),
        ] {
            set(&mut table, &format!("{key}.on"), Value::Boolean(panel.on));
            set(
                &mut table,
                &format!("{key}.{size_key}"),
                Value::Float(f64::from(panel.size)),
            );
            set(
                &mut table,
                &format!("{key}.tab"),
                Value::String(panel.tab.clone()),
            );
        }
        set(&mut table, DEVICES_ON, Value::Boolean(self.devices));
        toml::to_string(&table).expect("a table writes as TOML")
    }

    /// Writes the state, whole or not at all: to a file beside it first, then put in its place.
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // written whole beside it, on the disk, then put in its place: a crash or a power cut
        // leaves the old state or the new, never an empty one
        let new = path.with_extension("toml.new");
        let mut file = std::fs::File::create(&new)?;
        std::io::Write::write_all(&mut file, self.to_toml().as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&new, path)
    }
}
