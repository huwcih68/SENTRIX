#!/usr/bin/env bash
# Validate package contents offline. Do not launch the application or its installer.
set -euo pipefail
cd -- "$(dirname -- "$0")/../.."
exe="${SENTRIX_BIN:-$PWD/target/release/sentrix-app}"
[[ -x "$exe" ]] || { echo 'Missing native Linux executable' >&2; exit 1; }
[[ $# -gt 0 ]] || { echo 'Pass package paths relative to the project root' >&2; exit 2; }
expected="$(sha256sum "$exe" | cut -d' ' -f1)"
for file in "$@"; do
    [[ -f "$file" && -f "$file.sha256" ]] || { echo "Missing package/checksum: $file" >&2; exit 1; }
    (cd "$(dirname -- "$file")" && sha256sum --check "$(basename "$file").sha256")
    case "$file" in
        *.deb)
            digest="$(dpkg-deb --fsys-tarfile "$file" | tar -xOf - ./usr/bin/sentrix | sha256sum)"
            ;;
        *.tar.gz)
            member="$(tar -tzf "$file" | grep -E '^[A-Za-z0-9._-]+/sentrix$')"
            digest="$(tar -xOzf "$file" "$member" | sha256sum)"
            ;;
        *.AppImage)
            # A type-2 AppImage appends a SquashFS filesystem to the runtime.
            # The runtime can itself contain the SquashFS magic, so locate the
            # end of the ELF section header table instead of scanning for magic.
            offset="$(LC_ALL=C readelf -h "$file" | awk '
                /Start of section headers:/ {start=$5}
                /Size of section headers:/ {size=$5}
                /Number of section headers:/ {count=$5}
                END {if (start && size && count) print start + size * count}
            ')"
            [[ "$offset" =~ ^[0-9]+$ ]] || { echo 'Missing SquashFS header' >&2; exit 1; }
            digest="$(unsquashfs -o "$offset" -cat "$file" usr/bin/sentrix | sha256sum)"
            ;;
        *) echo "Unknown package format: $file" >&2; exit 2;;
    esac
    [[ "${digest%% *}" == "$expected" ]] || { echo "Executable differs in $file" >&2; exit 1; }
    printf 'Verified native payload in %s\n' "$file"
done
