Name: wdisplays-rs
Version: %{app_version}
Release: 1
Summary: Graphical Wayland monitor layout editor written in Rust
License: GPL-3.0-or-later
URL: https://github.com/Marenz/wdisplays-rs
%global debug_package %{nil}

%description
Arrange monitors using live previews and confirm changes with timed rollback.

%install
mkdir -p "%{buildroot}"
cp -a "%{payload}/." "%{buildroot}/"

%files
/usr/bin/wdisplays-rs
/usr/share/applications/wdisplays-rs.desktop
%dir /usr/share/doc/wdisplays-rs
%license /usr/share/doc/wdisplays-rs/copyright
%doc /usr/share/doc/wdisplays-rs/README.md
