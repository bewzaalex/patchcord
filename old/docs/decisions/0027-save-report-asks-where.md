# SAVE REPORT asks where, in the desktop's own file dialog

Status: accepted · 2026-11-28

## Context
Issue #17. SAVE REPORT wrote the report straight into the home folder
(`~/patchcord-report-<date>.txt`) and said where. It should ask instead, in the desktop's own
dialog: KDE's on KDE, GNOME's on GNOME. In the Flatpak the home folder is the sandbox's
(`~/.var/app/…`), where nobody finds the report, and neither `kdialog` nor `zenity` is there.

## Decision
**The XDG Desktop Portal's FileChooser** (`org.freedesktop.portal.FileChooser.SaveFile`, over
D-Bus with `zbus` 5, whose blocking API is used: the one for Rust 1.87):
- The call's options:
  - `current_name`: the report's name;
  - `current_folder`: the home folder;
  - `filters`: Text files `*.txt`;
  - `modal`: true;
  - `handle_token`: ours.
- `parent_window`: X11's window id. On Wayland it is "" for now: the handle needs xdg-foreign,
  which winit doesn't give, so the dialog stands alone there.
- The answer is the request's `Response` signal, which we listen for before asking.
  - `0`: the `file://` URI chosen is percent-decoded into a path, and the report is written
    there.
  - `1`: closed; nothing is written.
  - Anything else, or no portal at all: into the home folder, as before, and the status line
    says where.
- The call waits for the user, so it runs on a thread of its own (`patchcord-dialog`). Its
  answer wakes the event loop the way PipeWire's news does (`App::report_answered`).
- The report's text is made when the key is pressed. While the dialog is open, a second press
  only says so.
- Each desktop's portal backend draws its own dialog. In the Flatpak the portal is allowed with
  no new permission, and the chosen file is writable through the document portal.

## Rejected
- `kdialog` or `zenity`: one desktop each, and absent in the Flatpak.
- `rfd`: the most crates (it carries `ashpd`) for one dialog.
- `ashpd`: asynchronous, so it wants an executor.
- The `dbus` crate: a C library to build against.
- A dialog of Patchcord's own: not the desktop's, and the Flatpak couldn't write where it points.

## Links
Issue #17, ADR 0018 (reports). Code: `portal.rs` (`save_file`, `path_of_uri`, test
`a_file_uri_is_a_path`), `App::save_report`, `report_answered`, `write_report`.
