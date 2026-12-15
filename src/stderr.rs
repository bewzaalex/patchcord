//! What Patchcord writes on its standard error, and nothing else: each line in the words
//! UI-MESSAGES-STDERR-* give (INTEGRATION-DESKTOP-STDERR-01). Only this file writes there.

/// UI-MESSAGES-STDERR-01: Patchcord can't start, and what failed.
pub fn cannot_start(what: impl std::fmt::Display) -> String {
    format!("Patchcord can't start: {what}")
}

/// UI-MESSAGES-STDERR-02: an X11 session.
pub const NEEDS_WAYLAND: &str = "Patchcord needs Wayland: WAYLAND_DISPLAY is not set.";

/// UI-MESSAGES-STDERR-03: the commented settings file can't be written.
pub fn settings_unwritten(file: &str, reason: impl std::fmt::Display) -> String {
    format!(
        "{file} can't be written: {reason}. Patchcord uses its default settings, and tries to \
         write the file again when it next starts."
    )
}

/// UI-MESSAGES-STDERR-04: the state can't be written at quitting.
pub fn state_unwritten(file: &str, reason: impl std::fmt::Display) -> String {
    format!(
        "Patchcord's state can't be written to {file}: {reason}. It next starts from the state \
         written there before, or as on its first run if there is none."
    )
}

/// UI-MESSAGES-STDERR-05: the profiler's protocol not loaded into Patchcord's connection.
pub const NO_PROFILER_PROTOCOL: &str = "Patchcord can't load PipeWire's profiler protocol into \
     its connection: PW-TOP shows no figures, and PROBLEMS no driver's errors.";

/// UI-MESSAGES-STDERR-06: a failure drawing text.
pub fn text_undrawn(reason: impl std::fmt::Display) -> String {
    format!("Patchcord can't draw its text: {reason}")
}

/// Writes a line on standard error.
pub fn say(line: &str) {
    eprintln!("{line}");
}

/// A failure that may come again each frame: written once, and again only when its line
/// changes (INTEGRATION-DESKTOP-STDERR-01).
#[derive(Debug, Default)]
pub struct Once {
    last: Option<String>,
}

impl Once {
    /// The line to write now, if it is not the one written last.
    pub fn line(&mut self, line: String) -> Option<&str> {
        if self.last.as_ref() == Some(&line) {
            return None;
        }
        self.last = Some(line);
        self.last.as_deref()
    }

    /// Writes the line, unless it is the one written last.
    pub fn say(&mut self, line: String) {
        if let Some(line) = self.line(line) {
            say(line);
        }
    }
}
