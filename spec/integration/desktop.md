# Desktop

How Patchcord works with the desktop it runs in.

## WINDOW

### INTEGRATION-DESKTOP-WINDOW-01 — A Wayland program

Patchcord MUST run as a Wayland client.

Cases:
- an X11 session: Patchcord doesn't start, says on its standard error that it needs
  Wayland (UI-MESSAGES-STDERR-02), and exits with 1;
- a Wayland display named that can't be reached, or no GPU and no software renderer to draw
  with: Patchcord doesn't start, says on its standard error what failed
  (UI-MESSAGES-STDERR-01), and exits with 1.

Acceptance: test `integration_desktop_window_01`.

### INTEGRATION-DESKTOP-STDERR-01 — What goes on standard error

Patchcord MUST write on its standard error only what has no place in its window: that it
can't start, and what fails where no window or no toast can say it, each in the words
UI-MESSAGES-STDERR-* give, one line each. Nothing else: no progress, no debugging output. A
failure that comes again each drawn frame is written once, and again only when its reason changes.

Acceptance: test `integration_desktop_stderr_01`: every text the code writes on standard
error is one of UI-MESSAGES-STDERR-*, and a failure drawing text, the same for two drawn frames, is
written once.

### INTEGRATION-DESKTOP-WINDOW-02 — Quit by a key

Ctrl+Q MUST quit Patchcord as closing its window does: its state written
(BEHAVIOR-CONFIG-STATE-01), its own nodes and their links gone, the links it made between
others' nodes left (P-4). A link being carried is dropped, nothing made.

Acceptance: test `integration_desktop_window_02`;
`integration_desktop_window_02_a_made_link_lingers`: a link Patchcord makes asked to linger,
so it stays when Patchcord quits.

### INTEGRATION-DESKTOP-WINDOW-03 — Its size

Patchcord's window MUST open `window-size` big, unless the desktop gives it another size, and
MUST NOT be made lower than `window-least-height`, nor narrower than its toolbar allows
(UI-ENGINE-TOOLBAR-04).

Acceptance: test `integration_desktop_window_03`.

## SCALE

### INTEGRATION-DESKTOP-SCALE-01 — Sharp at any scale

At any scale of the screen, whole or fractional, Patchcord MUST draw at the screen's own
pixels: lines and text sharp, never a smaller picture stretched.

Cases:
- scale 1, 1.7, 2;
- the window moved to a screen of another scale: drawn again at that scale.

Acceptance: by hand: with the `stress` graph shown at zoom 100 %, the desktop's scale set to
1, then 1.7, then 2, a screenshot taken at each and looked at pixel for pixel; then the window
moved to a screen of another scale. Seen: lines and text sharp at each, never blurred as a
picture stretched; after the move, drawn again as sharp.

## RENDER

### INTEGRATION-DESKTOP-RENDER-01 — Drawn with what there is

Patchcord MUST draw with Vulkan; where there is no Vulkan, with OpenGL; where there is no
GPU, with a software renderer. The picture MUST be the same in each, within `render-alike`.

Cases:
- no Vulkan driver: OpenGL;
- no GPU at all: the software renderer, slower (QUALITY-PERFORMANCE-FRAME-02).

Acceptance: test `integration_desktop_render_01`: which renderer is chosen where there is
what; `typical` drawn by each, against Vulkan on a GPU. Measured on the reference machine:
OpenGL 0.004 %, the software renderer 0.001 % of pixels more than 8 levels apart.

### INTEGRATION-DESKTOP-RENDER-02 — Smoothed or not, as the user sets

The edges of what is drawn MUST be smoothed, `smooth-samples` a pixel, unless the setting
`render.smoothing` (`spec/behavior/config.md`) says not. Measured on `stress` on the reference
machine, at 1920 × 1080 with the panels open: GPU memory 100 MB smoothed, 54 MB not; a zoom
step's drawn frame 7.2 ms and 6.2 ms. On the software renderer smoothing costs more: its drawn
frames up to 37.5 ms smoothed and 22.6 ms not (QUALITY-PERFORMANCE-FRAME-02). Text is smoothed
by its own drawing either way.

Acceptance: test `integration_desktop_render_02`: the drawn frame with as many samples as the
setting says.

## FILES

### INTEGRATION-DESKTOP-FILES-01 — The desktop's own file dialog

When Patchcord asks for a file to open or to save, it MUST use the desktop's own dialog,
through the XDG Desktop Portal (`org.freedesktop.portal.FileChooser`).

Cases:
- no portal running: the action fails with a message, written into `spec/ui/messages.md`
  with the first action that asks for a file.

Acceptance: by hand, with each action that asks for a file: the action done, then done again
with the portal stopped (`systemctl --user stop xdg-desktop-portal`). Seen: the desktop's own
file dialog; with the portal stopped, the message, and nothing else happens.
No action asks for a file yet: nothing to check until the first does.

## CLIPBOARD

### INTEGRATION-DESKTOP-CLIPBOARD-01 — The desktop's clipboard

What Patchcord copies MUST go to the desktop's clipboard, and what it pastes MUST come from
it.

Cases:
- text copied in Patchcord pastes in another program, and the other way round.

Acceptance: by hand, with each thing Patchcord copies or pastes: copied in Patchcord, pasted
in a text editor; copied in the text editor, pasted in Patchcord. Seen: the same text in both.
Patchcord copies and pastes nothing yet: nothing to check until it first does.

## TEXT

### INTEGRATION-DESKTOP-TEXT-01 — Any language typed

A text field MUST take what the desktop's keyboard layout and input method give.

Cases:
- a Cyrillic layout; a compose key; an input method that composes a word before it's sent.

Acceptance: by hand, in the find field: «мікрофон» typed in a Ukrainian layout; «é» by the
compose key; a word by an input method that composes it first (fcitx5 or IBus). Seen: each as
typed; while the input method composes, what it composes shown in the field.

## CURSOR

### INTEGRATION-DESKTOP-CURSOR-01 — The desktop's cursor

The pointer MUST be drawn in the desktop's cursor theme and size.

Acceptance: by hand: the desktop's cursor theme changed and its size set to 48. Seen: over
Patchcord's window, the pointer in that theme and size, as over other programs.

### INTEGRATION-DESKTOP-CURSOR-02 — An edge that drags

Over an edge that drags to change a panel's size (the inspector's left edge, Under the hood's
top edge), and while it is dragged, the pointer MUST be the theme's resize cursor for that way:
`ew-resize` for an edge that moves left and right, `ns-resize` for one that moves up and down.
Anywhere else it MUST be the theme's default pointer. Patchcord draws no cursor of its own.

Acceptance: test `integration_desktop_cursor_02`.

## FONTS

### INTEGRATION-DESKTOP-FONTS-01 — The system's fonts

Patchcord MUST draw text in the fonts fontconfig gives, the system's own, and MUST carry none of
its own. `font-sans` MUST be fontconfig's best match for the family `font.sans` names, or for
`sans-serif` where it names none; `font-mono` for `font.mono`, or `monospace`; each face (as it
is, semibold, italic) the best match of that family at that weight and slant. A family named
that fontconfig doesn't have (its best match another family) MUST be set aside as a value that
doesn't do (BEHAVIOR-CONFIG-BAD-01): the system's used, the user told. A character the font
lacks MUST be drawn from the next font fontconfig sorts for it that has it. How wide text is
MUST be measured in the font it is drawn in, never assumed: a letter of one monospace font is
not as wide as another's.

Cases:
- nothing set: the fonts `fc-match sans-serif` and `fc-match monospace` name;
- `font.mono` an installed family: its faces;
- `font.sans` a family not installed: the system's `sans-serif`, the user told;
- a name in Chinese, or with an emoji: those characters from the next font that has them;
- a monospace font narrower than another: a port's pill, a group's title and Under the hood's
  columns as wide as its text in it.

Acceptance: test `integration_desktop_fonts_01`, on a fontconfig of its own (`FONTCONFIG_FILE`)
that knows only the fonts the tests and mockups are drawn with, Inter and JetBrains Mono, kept
in the repository for them alone and in no package;
`integration_desktop_fonts_01_measured`: a text measured in the font chosen, a port's pill as
wide as its name in it.

### INTEGRATION-DESKTOP-FONTS-02 — Hinted or not, as the user sets

Text MUST be drawn from the fonts' outlines as they are, not hinted, unless the setting
`text.hinting` (`spec/behavior/config.md`) asks for hinting. Hinting fits each glyph to the
screen's pixels, by a program in the font run for every glyph at every size; a zoom draws every
glyph at a new size. Measured on `stress` on the reference machine: a zoom step took 62 ms
hinted, over `frame-time` (QUALITY-PERFORMANCE-FRAME-01), and 15 ms not hinted. At a scale of
1.7 the two look the same; on a screen at scale 1, hinted text may look sharper.

Acceptance: test `integration_desktop_fonts_02`: every face the text is drawn in asks for
hinting as the setting says.

### INTEGRATION-DESKTOP-FONTS-03 — The window's text as large as the user sets

What the window shows over the graph MUST be drawn at `font-size`'s share of `font-size-base`,
as if zoomed: the toolbar, the inspector, Under the hood,
Devices and its lists, a tooltip and a toast, each with every size of its tokens and of its
drawing in that share, its text, its heights, its gaps and its least widths. A panel's width or
height MUST stay in the window's pixels, as it opens and as the user drags it; its least then is
its token's in that share, its most as it is. The graph MUST NOT follow: it, its blocks and their
text stay as large as the graph is zoomed.

Cases:
- `font.size` 11, or nothing set: the window as the tokens give it;
- `font.size` 15.4: the toolbar, a panel's text and its tabs 1.4 times their tokens; the
  inspector as wide as it was dragged; the graph's blocks and their text as they were.

Acceptance: test `integration_desktop_fonts_03`.

## ENTRY

### INTEGRATION-DESKTOP-ENTRY-01 — Known to the desktop

Patchcord MUST have the application id `io.github.bewzaalex.Patchcord`, and a desktop entry,
an icon and an AppStream metainfo of that name, so the desktop, the portals and the software
centres know it.

Acceptance: test `integration_desktop_entry_01`; reference `design/integration/desktop/icon.png`.

### INTEGRATION-DESKTOP-ENTRY-02 — Known to software centres

Its metainfo (`io.github.bewzaalex.Patchcord.metainfo.xml`, a `desktop-application`) MUST say
what stays as Patchcord grows, never a list of what it does: its name, Patchcord; its summary,
«PipeWire patchbay»; a description in the words its packages' descriptions have; the desktop
entry it launches, and that entry's categories; its licence, MIT, and its metadata's, CC0-1.0;
its developer; its home page and its issues; its colours, `selected` on light, `background` on
dark (tokens.md); its content rating, none (OARS); a pointer and a keyboard to use it; the
README's screenshots, at their place on `main`; and its releases, from `CHANGELOG.md`
(INTEGRATION-PACKAGING-HANDED-02). `appstreamcli validate` MUST find no warning nor error in
it, nor `desktop-file-validate` in the desktop entry.

Acceptance: the release workflow, each package's metainfo and desktop entry validated.

## Non-goals

- X11: Wayland is the default session of the desktops Patchcord is for; a second window
  system doubles the work and the tests.
- Screen readers: not yet; to be specified with Patchcord's own controls.
