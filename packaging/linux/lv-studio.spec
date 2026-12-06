# Binary package: wraps an already built lv-studio binary (see build-packages.sh).
%global debug_package %{nil}
%global __os_install_post %{nil}
AutoReqProv: no

Name:       lv-studio
Version:    %{lvs_version}
Release:    1
Summary:    Visual UI designer for LVGL
License:    MIT
URL:        https://georgewoodall82.github.io/lv-studio/
Requires:   glibc >= %{glibc_min}, libxkbcommon, mesa-libGL, libX11, libXcursor, libXi, libXrandr, libwayland-client

%description
LV Studio is a visual UI designer for LVGL 9. The canvas is rendered by the real LVGL
library, and the project exports clean C code for LVGL 9.0 to 9.6. It includes an MCP
server so AI agents can design alongside you.

%install
mkdir -p %{buildroot}
cp -a %{lvs_stage}/. %{buildroot}/

%post
update-mime-database /usr/share/mime >/dev/null 2>&1 || :
update-desktop-database -q /usr/share/applications >/dev/null 2>&1 || :
gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor >/dev/null 2>&1 || :

%postun
update-mime-database /usr/share/mime >/dev/null 2>&1 || :
update-desktop-database -q /usr/share/applications >/dev/null 2>&1 || :

%files
%license /usr/share/doc/lv-studio/LICENSE
/usr/bin/lv-studio
/usr/share/applications/lv-studio.desktop
/usr/share/icons/hicolor/*/apps/lv-studio.png
/usr/share/mime/packages/lv-studio.xml
/usr/share/lv-studio/examples
/usr/share/doc/lv-studio/LICENSE
