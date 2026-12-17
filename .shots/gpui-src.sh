#!/usr/bin/env bash
# Print the source directory of a package at the version Cargo.lock pins.
#
#   bash .shots/gpui-src.sh            # gpui
#   bash .shots/gpui-src.sh gpui_platform
#
# The unpacked registry path depends on CARGO_HOME and the registry hash, so it
# is asked of cargo rather than guessed. `cargo fetch --locked` runs once when
# the directory is not unpacked yet. Exits non-zero for a package the lockfile
# does not contain.

set -u

cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 2

package="${1:-gpui}"

metadata() {
  cargo metadata --format-version 1 --locked 2>/dev/null
}

# Reads the metadata JSON on stdin; prints the manifest directory of every
# package with the requested name (one per line).
if [ -z "${PYTHON:-}" ]; then
  if command -v python3 >/dev/null 2>&1; then
    PYTHON=python3
  else
    PYTHON=python
  fi
fi

manifest_dirs() {
  "$PYTHON" -c '
import json, os, sys
name = sys.argv[1]
for pkg in json.load(sys.stdin)["packages"]:
    if pkg["name"] == name:
        print(os.path.dirname(pkg["manifest_path"]))
' "$package"
}

json="$(metadata)" || { echo "gpui-src: 'cargo metadata --locked' failed (is Cargo.lock in sync with the manifests?)" >&2; exit 2; }
dirs="$(printf '%s' "$json" | manifest_dirs)" || { echo "gpui-src: could not parse cargo metadata (needs python on PATH)" >&2; exit 2; }

if [ -z "$dirs" ]; then
  echo "gpui-src: package '$package' is not in Cargo.lock" >&2
  exit 1
fi

if [ "$(printf '%s\n' "$dirs" | wc -l)" -gt 1 ]; then
  echo "gpui-src: several versions of '$package' are locked; printing all" >&2
fi

if printf '%s\n' "$dirs" | while IFS= read -r dir; do [ -d "$dir" ] || exit 1; done; then
  :
else
  echo "gpui-src: sources not unpacked; running cargo fetch --locked" >&2
  cargo fetch --locked >&2 || { echo "gpui-src: cargo fetch --locked failed" >&2; exit 2; }
  json="$(metadata)" || exit 2
  dirs="$(printf '%s' "$json" | manifest_dirs)"
fi

printf '%s\n' "$dirs" | while IFS= read -r dir; do
  if [ ! -d "$dir" ]; then
    echo "gpui-src: $dir is still missing after cargo fetch" >&2
    exit 2
  fi
  echo "$dir"
done
