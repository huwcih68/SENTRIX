#!/usr/bin/env bash
# Leave evidence, workspace databases, settings and stored credentials untouched.
set -euo pipefail
[[ "$HOME" == /* && "$HOME" != / ]] || exit 1
data="$HOME/.local/share"
docs="$data/doc/sentrix"
[[ -f "$docs/uninstall.sh" && ! -L "$docs" ]] || { echo "No per-user SENTRIX installation found" >&2; exit 1; }
rm -f -- "$HOME/.local/bin/sentrix" "$data/applications/sentrix.desktop" \
    "$data/icons/hicolor/scalable/apps/sentrix.svg" \
    "$docs/bevietnampro-OFL.txt" "$docs/jetbrainsmono-OFL.txt" \
    "$docs/lucide-LICENSE.txt" "$docs/THIRD_PARTY_LICENSES.md" "$docs/DEPENDENCIES.md" \
    "$docs/LGPL-3.0-only.txt" "$docs/GPL-3.0-only.txt" "$docs/uninstall.sh"
rmdir --ignore-fail-on-non-empty -- "$docs"
echo "SENTRIX removed. Personal data retained."
