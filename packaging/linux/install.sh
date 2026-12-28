#!/usr/bin/env bash
# Install only this archive for the current desktop user.
set -euo pipefail
cd -- "$(dirname -- "$0")"
base="$HOME/.local"
data="$base/share"
desktop="$data/applications/sentrix.desktop"
binary="$base/bin/sentrix"
icon="$data/icons/hicolor/scalable/apps/sentrix.svg"
docs="$data/doc/sentrix"
[[ "$HOME" == /* && "$HOME" != / && "$HOME" != *[$'\r\n"$%\x60\\']* ]] || { echo "Unsupported HOME path" >&2; exit 1; }
[[ -x ./sentrix && -s ./sentrix.desktop && -s ./sentrix.svg && -s ./uninstall.sh ]] || { echo "Run from an extracted SENTRIX Linux archive" >&2; exit 1; }
for dest in "$desktop" "$binary" "$icon" "$docs"; do
    if [[ -e "$dest" || -L "$dest" ]]; then
        printf 'Refusing to overwrite %s. Uninstall the previous copy first.\n' "$dest" >&2
        exit 1
    fi
done
install -Dm755 ./sentrix "$binary"
install -Dm644 ./sentrix.svg "$icon"
install -d -m755 "$docs" "$(dirname -- "$desktop")"
install -m644 ./notices/* "$docs/"
install -m755 ./uninstall.sh "$docs/uninstall.sh"
while IFS= read -r line || [[ -n "$line" ]]; do
    if [[ "$line" == Exec=* ]]; then
        printf 'Exec="%s"\n' "$binary"
    else
        printf '%s\n' "$line"
    fi
done < ./sentrix.desktop > "$desktop"
printf 'Installed %s\nUninstall with bash "%s/uninstall.sh"\n' "$binary" "$docs"
