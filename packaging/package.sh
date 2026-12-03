#!/usr/bin/env bash
# Usage: bash packaging/package.sh deb|rpm SOURCE_DIR OUTPUT_DIR
# SOURCE_DIR must contain a locked release build of the tagged application.
set -euo pipefail
kind=${1:?}; src=$(realpath "${2:?}"); out=$(realpath -m "${3:?}")
here=$(dirname "$(realpath "$0")")
version=$(cargo metadata --manifest-path "$src/Cargo.toml" --locked --no-deps --format-version 1 | jq -er '.packages[] | select(.name=="wdisplays") | .version')
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
if [[ -n ${RELEASE_TAG:-} && $RELEASE_TAG != "v$version" ]]; then exit 1; fi
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir -p "$out"
root="$tmp/root"
install -Dm755 "$src/target/release/wdisplays" "$root/usr/bin/wdisplays-rs"
install -Dm644 "$here/wdisplays-rs.desktop" "$root/usr/share/applications/wdisplays-rs.desktop"
install -Dm644 "$src/LICENSE" "$root/usr/share/doc/wdisplays-rs/copyright"
install -Dm644 "$src/README.md" "$root/usr/share/doc/wdisplays-rs/README.md"
case "$kind" in
  deb)
    mkdir -p "$root/DEBIAN" "$tmp/debian"
    # dpkg-shlibdeps needs a Debian source-tree marker to resolve ELF dependencies.
    cat > "$tmp/debian/control" <<'EOF'
Source: wdisplays-rs
Section: x11
Priority: optional
Maintainer: Marenz <Marenz@users.noreply.github.com>

Package: wdisplays-rs
Architecture: any
Description: Wayland monitor layout editor
EOF
    deps=$(cd "$tmp" && dpkg-shlibdeps -O -e"$root/usr/bin/wdisplays-rs")
    [[ $deps == shlibs:Depends=* ]]
    arch=$(dpkg --print-architecture)
    cat > "$root/DEBIAN/control" <<EOF
Package: wdisplays-rs
Version: $version-1
Architecture: $arch
Maintainer: Marenz <Marenz@users.noreply.github.com>
Section: x11
Priority: optional
Depends: ${deps#shlibs:Depends=}
Homepage: https://github.com/Marenz/wdisplays-rs
Description: Graphical Wayland monitor layout editor written in Rust
 Arrange monitors using live previews and confirm changes with timed rollback.
EOF
    dpkg-deb --root-owner-group --build "$root" "$out/wdisplays-rs_${version}-1_${arch}.deb"
    ;;
  rpm)
    rpmbuild -bb "$here/wdisplays-rs.spec" --define "_topdir $tmp/rpm" --define "app_version $version" --define "payload $root"
    cp "$tmp"/rpm/RPMS/*/wdisplays-rs-"$version"-1.*.rpm "$out/"
    ;;
  *) exit 2;;
esac
