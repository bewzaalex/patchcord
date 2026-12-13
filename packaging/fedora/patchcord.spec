# Patchcord for Fedora (spec/integration/packaging.md). Built from the source archive, crates
# vendored, without the network (INTEGRATION-PACKAGING-BUILD-02); its version and its changelog
# are written into it by the release workflow, from Cargo.toml.

# built without debug information: nothing to make a debuginfo package of
%global debug_package %{nil}

Name:           patchcord
Version:        0.0.0
Release:        1%{?dist}
Summary:        PipeWire patchbay
# Patchcord's own MIT; the crates built into it, as THIRD-PARTY-LICENSES gives them. A licence
# added to packaging/licenses/about.toml is added here too.
License:        MIT AND Apache-2.0 AND (Apache-2.0 WITH LLVM-exception) AND BSD-3-Clause AND ISC AND Unicode-3.0 AND Zlib
URL:            https://github.com/bewzaalex/patchcord
Source0:        https://github.com/bewzaalex/patchcord/releases/download/v%{version}/%{name}-%{version}.tar.xz
ExclusiveArch:  x86_64 aarch64

# the distribution's own compiler (INTEGRATION-PACKAGING-BUILD-01)
BuildRequires:  cargo >= 1.93
BuildRequires:  rust >= 1.93
BuildRequires:  pipewire-devel
BuildRequires:  clang-devel
BuildRequires:  pkgconf-pkg-config
# the tests choose their fonts through fontconfig (INTEGRATION-DESKTOP-FONTS-01)
BuildRequires:  fontconfig

# what Patchcord opens itself as it runs, which rpm doesn't see
# (INTEGRATION-PACKAGING-CONTENT-02)
Requires:       libwayland-client.so.0()(64bit)
Requires:       libwayland-egl.so.1()(64bit)
Requires:       libxkbcommon.so.0()(64bit)
Requires:       libvulkan.so.1()(64bit)
Requires:       libfontconfig.so.1()(64bit)
# fontconfig brings Noto Sans alone: a monospace font for ids, ports and titles
Recommends:     default-fonts-core-mono
Requires:       libEGL.so.1()(64bit)
Recommends:     mesa-vulkan-drivers
Recommends:     pipewire

%description
Patchcord shows what is linked to what in PipeWire, and changes it: every node
with its ports and its links, as a block diagram, linked by hand.

It runs on Wayland only.

%prep
%autosetup

%build
cargo build --release --offline --frozen

%check
cargo test --release --offline --frozen

%install
install -Dm755 -s target/release/patchcord %{buildroot}%{_bindir}/patchcord
install -Dm644 assets/io.github.bewzaalex.Patchcord.desktop \
    %{buildroot}%{_datadir}/applications/io.github.bewzaalex.Patchcord.desktop
install -Dm644 assets/icons/io.github.bewzaalex.Patchcord.svg \
    %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/io.github.bewzaalex.Patchcord.svg
install -Dm644 assets/man/patchcord.1 %{buildroot}%{_mandir}/man1/patchcord.1
install -Dm644 assets/io.github.bewzaalex.Patchcord.metainfo.xml \
    %{buildroot}%{_metainfodir}/io.github.bewzaalex.Patchcord.metainfo.xml

%files
%license LICENSE THIRD-PARTY-LICENSES
%doc README.md
%{_bindir}/patchcord
%{_datadir}/applications/io.github.bewzaalex.Patchcord.desktop
%{_datadir}/icons/hicolor/scalable/apps/io.github.bewzaalex.Patchcord.svg
%{_mandir}/man1/patchcord.1*
%{_metainfodir}/io.github.bewzaalex.Patchcord.metainfo.xml

%changelog
* Wed Dec 09 2026 Alex Bevza <bewza_alex@ukr.net> - 0.0.0-1
- Patchcord 0.0.0.
