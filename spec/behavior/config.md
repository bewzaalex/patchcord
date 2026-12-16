# Configuration

What Patchcord keeps between runs: settings, which the user sets, and state, which Patchcord
keeps itself. Two files, so Patchcord never writes over what the user wrote.

### BEHAVIOR-CONFIG-FILES-01 — Two files, where XDG says

Settings MUST be read from `$XDG_CONFIG_HOME/patchcord/config.toml` (`~/.config/patchcord/`
when the variable isn't set); state from `$XDG_STATE_HOME/patchcord/state.toml`
(`~/.local/state/patchcord/`). Both are TOML.

Acceptance: test `behavior_config_files_01`.

### BEHAVIOR-CONFIG-SETTINGS-01 — Settings

Patchcord MUST read its settings when it starts. With no settings file, it MUST write one with
every setting commented out, its default shown and a line saying what it is; once there, the
file is the user's: Patchcord never writes it again. A setting not set is its default. The
settings:

| Key | Default | What it is | Requirement |
|---|---|---|---|
| `undo.steps` | `undo-steps` | how many steps of undo are kept, a whole number from 1 | BEHAVIOR-ENGINE-UNDO-01 |
| `messages.time` | `message-time` | how long a notice stays, in seconds from 1 | BEHAVIOR-MESSAGES-LIFE-01 |
| `font.sans` | the system's `sans-serif` | the family of the font for names and words (`font-sans`), as fontconfig names it: one installed in the system | INTEGRATION-DESKTOP-FONTS-01 |
| `font.mono` | the system's `monospace` | the family of the font for ids, ports and titles (`font-mono`), as fontconfig names it: one installed in the system | INTEGRATION-DESKTOP-FONTS-01 |
| `font.size` | `font-size` | how large the window's text is, in pixels from `font-size-least` to `font-size-most`; the graph's follows its zoom | INTEGRATION-DESKTOP-FONTS-03 |
| `text.hinting` | false | whether text is fitted to the screen's pixels: `true` may look sharper at scale 1, but every zoom step then takes some four times longer, and on a big graph zooming stutters | INTEGRATION-DESKTOP-FONTS-02 |
| `render.shadows` | true | whether what stands over the graph, the panels and Devices' lists, casts a soft shadow (`shadow`) | UI-ENGINE-LINE-02, UI-ENGINE-DEVICES-04 |
| `render.scene_light` | true | whether the graph's room is lit (`scene-light`): `false` shows it in `background` alone | UI-ENGINE-LIGHT-01 |
| `render.smoothing` | true | whether edges of lines, block frames and group frames are smoothed: `false` shows them stepped, but takes about half the GPU memory and draws somewhat faster | INTEGRATION-DESKTOP-RENDER-02 |

Acceptance: test `behavior_config_settings_01`.

### BEHAVIOR-CONFIG-STATE-01 — State

Patchcord MUST write its state when it quits and read it when it starts; with no file, it
starts as each requirement says it does the first time. The state:

| Key | What it is | Requirement |
|---|---|---|
| `engine.inspector.on` | whether the inspector is on | BEHAVIOR-ENGINE-INSPECT-06 |
| `engine.inspector.width` | its width | BEHAVIOR-ENGINE-INSPECT-06 |
| `engine.inspector.tab` | the tab shown | BEHAVIOR-ENGINE-INSPECT-06 |
| `engine.under-the-hood.on` | whether Under the hood is on | BEHAVIOR-ENGINE-UTH-05 |
| `engine.under-the-hood.height` | its height | BEHAVIOR-ENGINE-UTH-05 |
| `engine.under-the-hood.tab` | the tab shown | BEHAVIOR-ENGINE-UTH-05 |
| `engine.devices.on` | whether Devices is on | BEHAVIOR-ENGINE-DEVICES-01 |

Acceptance: test `behavior_config_state_01`.

### BEHAVIOR-CONFIG-BAD-01 — A file or a value that doesn't do

A file that can't be read as TOML, or a value that doesn't do, MUST be taken as its default; the
rest MUST be read as written, and the user told what was set aside: for the settings
UI-MESSAGES-TEXT-06, 07, for the state UI-MESSAGES-TEXT-08, 09. The settings file MUST stay as
it was.
A value where a table of keys belongs (`engine = 5`) is a value that doesn't do: every key the
table would hold is taken as its default, and the user told once, its `{default}` «each key's
default».

Cases:
- `undo.steps = -5`: `undo-steps` steps, the user told;
- `engine = 5` in the state: the panels as on a first run, the user told once;
- a state width wider than the window allows is no value that doesn't do: it is used, held
  within `inspector-min` and `inspector-max` as the window allows (BEHAVIOR-ENGINE-INSPECT-02),
  nothing said.

Acceptance: test `behavior_config_bad_01`.

### BEHAVIOR-CONFIG-UNKNOWN-01 — Keys Patchcord doesn't know

A key Patchcord doesn't know MUST be left as it is: in the settings, untouched; in the state,
written back as read.

Acceptance: test `behavior_config_unknown_01`.
