# Packaging

How a version of Patchcord reaches the user: which packages are made, for which distributions,
from what, what they hold, and how they are checked. Here a *version* is Patchcord's
(`X.Y.Z`, PROC-7); a *distribution's release* is one of a distribution's, such as Ubuntu 24.04.

## TARGETS

### INTEGRATION-PACKAGING-TARGETS-01 — Which distributions

Every version of Patchcord MUST come as:

- a `.deb` for every Ubuntu LTS release still in its standard support, and for Debian stable;
- an `.rpm` for every Fedora release still supported;
- a PKGBUILD for Arch;
- a Flatpak, for every other distribution;

each for amd64 and arm64. A distribution's release MAY be left out only as an exception named
with its reason, where the release workflow lists the releases (INTEGRATION-PACKAGING-TARGETS-02).

Cases:
- Ubuntu 22.04: left out, an exception: its PipeWire 0.3.48 is older than the `pipewire`
  crate builds against;
- Linux Mint, Pop!_OS: Ubuntu's `.deb`; Manjaro: the PKGBUILD; Fedora Silverblue, openSUSE,
  NixOS: the Flatpak.

Acceptance: the release workflow's list (INTEGRATION-PACKAGING-TARGETS-02); by hand, before a
release: the list set against the releases Ubuntu, Debian and Fedora announce as supported.
Seen: every one supported is in it, or named as an exception with its reason.

### INTEGRATION-PACKAGING-TARGETS-02 — The list, and a release past its support

The distributions' releases a version is made for MUST be listed once, in the release
workflow: for each, its image, its package's format, the day its support ends as the
distribution announces it, and what it needs to build that the others don't. A version MUST NOT
be released while a release in the list is past the day its support ends: the workflow stops
and names it. A distribution's new release is added to the list by hand.

Cases:
- Fedora 43 past its end: the release stops, «Fedora 43: support ended 2026-12-09; take it
  out of the list».

Acceptance: the release workflow, run with a release's end set to yesterday: it stops, naming
that release.

## BUILD

### INTEGRATION-PACKAGING-BUILD-01 — With what the distribution has

A distribution's package MUST be built in that distribution's release, with its own compiler,
tools and libraries, as its own packages install them; a compiler or library MUST NOT be
carried with Patchcord or fetched from elsewhere to build it. Where a release has more than one
compiler, the package MAY name the one it needs.

Cases:
- Ubuntu 24.04: its `rustc-1.97`, not its `rustc` 1.75; Debian 13: its `rustc-web`, not its
  `rustc` 1.85.

Acceptance: the release workflow: each package built in its release's image, installing only
from that release's archive.

### INTEGRATION-PACKAGING-BUILD-02 — From one source, without the network

Every package of a version MUST be built from one source archive, `patchcord-X.Y.Z.tar.xz`:
Patchcord's source with every crate it builds with (`cargo vendor`), as `Cargo.lock` names
them. A package MUST be built from it without the network, `Cargo.lock` unchanged.

Acceptance: the release workflow: the archive made once, each package built from it with
`cargo build --release --offline --frozen`.

### INTEGRATION-PACKAGING-BUILD-03 — Made with every version

Every package and the source archive MUST be made by the release workflow, from the version's
tag, with nothing done by hand. The version MUST be released only once every one of them is
made and checked (INTEGRATION-PACKAGING-CHECK-01); otherwise none is.

Acceptance: the release workflow, on a tag.

## CONTENT

### INTEGRATION-PACKAGING-CONTENT-01 — What a package holds

A `.deb` or an `.rpm` MUST be named `patchcord`, its version `X.Y.Z-1`, the number after the
dash its own revision, then what tells the distribution's release apart, as that distribution's
rules have it: `X.Y.Z-1~ubuntu24.04`, `X.Y.Z-1~debian13`, `X.Y.Z-1.fc44`. It MUST hold:

| What | Where |
|---|---|
| Patchcord | `/usr/bin/patchcord` |
| its desktop entry | `/usr/share/applications/io.github.bewzaalex.Patchcord.desktop` |
| its icon | `/usr/share/icons/hicolor/scalable/apps/io.github.bewzaalex.Patchcord.svg` |
| its metainfo | `/usr/share/metainfo/io.github.bewzaalex.Patchcord.metainfo.xml` |
| a short manual: how it starts, its keys, its files | `/usr/share/man/man1/patchcord.1` |
| its licence, and the texts of the licences of all built into it: each crate's built for Linux | where the distribution keeps licences |
| the README | where the distribution keeps documentation |

Its description MUST say that Patchcord runs on Wayland only (INTEGRATION-DESKTOP-WINDOW-01).
The Arch package MUST hold the same; the Flatpak its desktop entry, icon, metainfo and licences,
under `/app/share` as Flatpak has them.

Acceptance: the release workflow: each package's file list checked against this table.

### INTEGRATION-PACKAGING-CONTENT-02 — What it needs

A package MUST depend on every library Patchcord needs, those it opens itself as it runs
included, which the distribution's tools don't find: Wayland's client and EGL libraries,
`xkbcommon`, the Vulkan loader, EGL, fontconfig. Where the distribution's fontconfig brings no
font, it MUST depend on one as the distribution has it (Arch: `ttf-font`); where it brings no
monospace font, it MUST recommend the distribution's own (Fedora: `default-fonts-core-mono`).
It MUST recommend, not depend on, a Vulkan driver and the PipeWire server: a user may have a
driver of their own, and Patchcord installs without PipeWire running.

Acceptance: the release workflow, for each package: installed into a clean container of its
release from its archive alone (INTEGRATION-PACKAGING-CHECK-01), then given what a desktop
gives, never a library Patchcord needs: PipeWire and WirePlumber running, a session bus, Weston
with no screen (`--backend=headless`), and the drivers the package recommends. Patchcord started
in Weston: within `start-check` its process still runs, PipeWire lists its client, and Weston
shows its window, a screenshot of it not Weston's ground alone.

### INTEGRATION-PACKAGING-CONTENT-03 — Its version, asked

`patchcord --version` MUST print «Patchcord X.Y.Z» on its standard output and exit with 0,
opening no window and reaching for no PipeWire.

Acceptance: test `integration_packaging_content_03`.

## CHECK

### INTEGRATION-PACKAGING-CHECK-01 — Installed and started

Every package MUST, before its version is released, be installed into a clean container of
its distribution's release from its archive alone, and there `patchcord --version` MUST answer
(INTEGRATION-PACKAGING-CONTENT-03); the distribution's checker (`lintian`, `rpmlint`,
`namcap`, and for the Flatpak `flatpak-builder-lint`) MUST find no error in it. Patchcord's
tests MUST pass where it is built. For the Flatpak the two errors of Flathub's own hosting are
left out, screenshots copied to it (`appstream-external-screenshot-url`,
`appstream-screenshots-not-mirrored-in-ostree`): the Flatpak is handed out on GitHub alone
(HANDED-01), and its screenshots stay where they are, so a software centre finds them.

Acceptance: the release workflow, for each package.

## HANDED OUT

### INTEGRATION-PACKAGING-HANDED-01 — On the release

A version's packages, its source archive, its PKGBUILD and its Flatpak MUST be put on its
GitHub release, with a file of their SHA-256 sums. They are not published elsewhere: no apt or
dnf repository, no AUR, no Flathub. Each file MUST be named as its kind's standard has it
(`.deb`: `package_version_architecture.deb`; `.rpm`: `name-version-release.architecture.rpm`),
but for a `~`, which GitHub doesn't keep in a file's name, written `_`; the version inside the
package stays as it is (CONTENT-01).

Cases:
- Ubuntu 26.04's `.deb`, version `0.9.0-1~ubuntu26.04`: on the release as
  `patchcord_0.9.0-1_ubuntu26.04_amd64.deb`, its sum under that name.

Acceptance: the release workflow; by hand: the release's files listed. Seen: each package,
the archive, the PKGBUILD, the Flatpak, the sums.

### INTEGRATION-PACKAGING-HANDED-02 — One record of what each version brings

`CHANGELOG.md`, at the repository's root, MUST be the one record of every version's notes,
each an entry as `appstreamcli news-to-metainfo` reads Markdown: `Version X.Y.Z` underlined,
`Released: YYYY-MM-DD`, then its notes, the newest first. A version's GitHub release MUST
carry its entry as its notes, and the metainfo its packages hold MUST carry every entry as its
releases, made from the record as they are built. A version released MUST have its entry.

Cases:
- a version tagged with no entry for it: the release workflow fails, nothing released.

Acceptance: the release workflow.
