#!/usr/bin/env bash
# Build a native Linux archive, a Debian binary package or an AppImage.
set -euo pipefail
cd -- "$(dirname -- "$0")/../.."
root="$PWD"
format="${1:-archive}"
exe="${SENTRIX_BIN:-$root/target/release/sentrix-app}"
case "$format" in
    archive|deb|appimage) ;;
    *) echo "Usage: bash packaging/linux/build.sh [archive|deb|appimage]" >&2; exit 2;;
esac
[[ -f "$exe" && -x "$exe" ]] || { echo "Build sentrix-app --release for Linux first" >&2; exit 1; }
exe="$(realpath -- "$exe")"
header="$(LC_ALL=C readelf -h "$exe")"
case "$header" in
    *"Advanced Micro Devices X86-64"*) arch=x86_64; debarch=amd64;;
    *"AArch64"*) arch=aarch64; debarch=arm64;;
    *) echo "Unsupported ELF architecture" >&2; exit 1;;
esac
version="$(awk -F '"' '/^version[[:space:]]*=/ {print $2; exit}' crates/sentrix-app/Cargo.toml)"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 1
mkdir -p target/packaging dist
stage="$(mktemp -d "$root/target/packaging/linux.XXXXXXXX")"
name="SENTRIX-$version-linux-$arch"
pkg="$stage/$name"
install -Dm755 "$exe" "$pkg/sentrix"
install -m644 packaging/linux/sentrix.desktop "$pkg/"
install -m644 assets/logo.svg "$pkg/sentrix.svg"
install -m755 packaging/linux/{install,uninstall}.sh "$pkg/"
install -d "$pkg/notices"
install -m644 assets/fonts/*-OFL.txt "$pkg/notices/"
for notice in docs/THIRD_PARTY_LICENSES.md docs/DEPENDENCIES.md; do
    if [[ -f "$notice" ]]; then install -m644 "$notice" "$pkg/notices/"; fi
done
install -m644 packaging/notices/*-only.txt "$pkg/notices/"
install -m644 assets/icons/LICENSE "$pkg/notices/lucide-LICENSE.txt"

case "$format" in
    archive)
        output="dist/$name.tar.gz"
        if [[ "$(stat -c %a "$pkg/sentrix.svg")" == 644 ]]; then
            tar --owner=0 --group=0 -C "$stage" -czf "$output" "$name"
        else
            fakeroot -- bash -euc '
                find "$1/$2" -type d -exec chmod 0755 {} +
                find "$1/$2" -type f -exec chmod 0644 {} +
                chmod 0755 "$1/$2/sentrix" "$1/$2/"*.sh
                tar --owner=0 --group=0 -C "$1" -czf "$3" "$2"
            ' _ "$stage" "$name" "$output"
        fi
        ;;
    deb)
        app="$stage/deb"
        install -Dm755 "$pkg/sentrix" "$app/usr/bin/sentrix"
        install -Dm644 "$pkg/sentrix.desktop" "$app/usr/share/applications/sentrix.desktop"
        install -Dm644 "$pkg/sentrix.svg" "$app/usr/share/icons/hicolor/scalable/apps/sentrix.svg"
        install -d "$app/usr/share/doc/sentrix" "$stage/debian" "$app/DEBIAN"
        install -m644 "$pkg"/notices/* "$app/usr/share/doc/sentrix/"
        printf 'Source: sentrix\n\nPackage: sentrix\nArchitecture: any\n' > "$stage/debian/control"
        deps="$(cd "$stage" && dpkg-shlibdeps -O -e"$app/usr/bin/sentrix")"
        deps="${deps#shlibs:Depends=}"
        [[ -n "$deps" && "$deps" != *$'\n'* ]] || { echo "Could not derive shared library dependencies" >&2; exit 1; }
        cat > "$app/DEBIAN/control" <<EOF
Package: sentrix
Version: $version
Section: utils
Priority: optional
Architecture: $debarch
Maintainer: SENTRIX contributors
Depends: $deps, qml6-module-qtcore, qml6-module-qtqml-workerscript, qml6-module-qtquick, qml6-module-qtquick-controls, qml6-module-qtquick-window, qml6-module-qtquick-effects, qml6-module-qtquick-layouts, qml6-module-qtquick-templates, qt6-image-formats-plugins, libqt6svg6, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libwayland-client0
Recommends: xdg-desktop-portal, gnome-keyring | kwalletmanager
Description: Native desktop workspace for defensive security analysis
 Analyze local captures, logs and evidence without running as root.
EOF
        chmod 0644 "$app/DEBIAN/control"
        output="dist/sentrix_${version}_${debarch}.deb"
        if [[ "$(stat -c %a "$app/DEBIAN/control")" == 644 ]]; then
            dpkg-deb --root-owner-group --build "$app" "$output"
        else
            # DrvFS may report 0777 for every file. Set package permissions
            # inside a temporary fakeroot session without modifying the host.
            fakeroot -- bash -euc '
                find "$1" -type d -exec chmod 0755 {} +
                find "$1" -type f -exec chmod 0644 {} +
                chmod 0755 "$1/usr/bin/sentrix"
                dpkg-deb --root-owner-group --build "$1" "$2"
            ' _ "$app" "$output"
        fi
        dpkg-deb --info "$output"
        ;;
    appimage)
        app="$stage/SENTRIX.AppDir"
        install -Dm755 "$pkg/sentrix" "$app/usr/bin/sentrix"
        install -m644 "$pkg/sentrix.desktop" "$app/"
        install -m644 assets/logo.png "$app/sentrix.png"
        install -d "$app/usr/share/doc/sentrix"
        install -m644 "$pkg"/notices/* "$app/usr/share/doc/sentrix/"
        ln -s usr/bin/sentrix "$app/AppRun"
        ln -s sentrix.png "$app/.DirIcon"
        output="dist/$name.AppImage"
        opts=(--no-appstream
            --mksquashfs-opt=-root-mode --mksquashfs-opt=0755
            --mksquashfs-opt=-action '--mksquashfs-opt=mode(0755)@type(d)'
            --mksquashfs-opt=-action '--mksquashfs-opt=mode(0644)@type(f)'
            --mksquashfs-opt=-action '--mksquashfs-opt=mode(0755)@type(f)&&name(sentrix)')
        if [[ -n "${SENTRIX_RUNTIME:-}" ]]; then opts+=(--runtime-file "$SENTRIX_RUNTIME"); fi
        ARCH="$arch" "${SENTRIX_APPIMAGETOOL:-appimagetool}" "${opts[@]}" "$app" "$output"
        ;;
esac
(cd dist && sha256sum "$(basename "$output")" > "$(basename "$output").sha256")
printf 'Built %s\n' "$output"
