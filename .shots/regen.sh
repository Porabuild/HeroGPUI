#!/usr/bin/env bash
# One entry point for every checked-in generated artifact.
#
#   bash .shots/regen.sh                      regenerate everything, in order
#   bash .shots/regen.sh --check              non-mutating freshness table
#   bash .shots/regen.sh --only fonts,wasm    run a named subset
#   bash .shots/regen.sh --list               generators, inputs, outputs, order
#   bash .shots/regen.sh --allow-missing      report a missing tool as SKIPPED
#
# This is a thin orchestrator: each generator keeps its own script and its own
# --check. The order below is the dependency order, read from the generators:
#
#   lucide    -> writes crates/herogpui-components assets + icon.rs, which are
#                wasm build inputs
#   fonts     -> reads gallery/crates *.rs and llms.txt, writes the embedded font
#                subsets (wasm build inputs, hashed by the inventory)
#   web-data  -> reads gallery sources, llms.txt, CHANGELOG.md, docs/migration-*;
#                writes web/src/data/*.json (rust-examples.json is a wasm input)
#   wasm      -> hashes every wasm build input (so after lucide, fonts, web-data)
#                into web/src/data/wasm-{parity,sections}.json
#   feature-map -> reads web/src/data/{catalog,wasm-sections,reference}.json, the
#                gallery pages, reference metadata, component sources, tests/suite_*.rs
#                and the audit scripts (so after web-data and wasm); writes
#                docs/agents/feature-map.json. docs/ is outside every hash below.
#   inventory -> hashes .shots, crates, gallery, web/src and web/scripts (so after
#                everything above) into docs/parity/interaction-inventory.json
#   coverage  -> derived from the inventory
#
# Exit status: 0 when every selected generator passed (or was SKIPPED), 1
# otherwise. A missing required tool is an ERROR unless --allow-missing.

set -u

cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 2

ORDER=(lucide fonts web-data wasm feature-map inventory coverage)

# The generators print non-ASCII glyph names; a Windows console codepage would
# otherwise abort them mid-report.
export PYTHONUTF8=1

PY="${PYTHON:-}"
if [ -z "$PY" ]; then
  if command -v python >/dev/null 2>&1; then PY=python
  elif command -v python3 >/dev/null 2>&1; then PY=python3
  else PY=python; fi
fi

usage() {
  sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'
}

describe() {
  case "$1" in
    lucide)
      echo "tools:   python (regenerate also needs network)"
      echo "inputs:  .shots/lucide-icons.txt, lucide-static tarball (regenerate only)"
      echo "outputs: crates/herogpui-components/assets/lucide/, src/icon.rs, NOTICE, web/public/LICENSE-lucide.txt" ;;
    fonts)
      echo "tools:   python, uv"
      echo "inputs:  crates/ and gallery/ *.rs, llms.txt, *.source.ttf"
      echo "outputs: embedded font subsets (gallery/assets/fonts, crates/herogpui-web/fonts)" ;;
    web-data)
      echo "tools:   node, pnpm"
      echo "inputs:  gallery/src/pages, llms.txt, CHANGELOG.md, docs/migration-*.md, .shots shots"
      echo "outputs: web/src/data/{reference,catalog,rust-examples,releases,extensions,migrations}.json" ;;
    wasm)
      echo "tools:   node, pnpm"
      echo "inputs:  every wasm build input (crates/, gallery/, Cargo.*, ci.yml, build-wasm.sh), rust-examples.json"
      echo "outputs: web/src/data/wasm-parity.json, web/src/data/wasm-sections.json" ;;
    feature-map)
      echo "tools:   python"
      echo "inputs:  web/src/data/{catalog,wasm-sections,reference}.json, gallery/src/pages, component sources, tests/suite_*.rs, .shots audits"
      echo "outputs: docs/agents/feature-map.json" ;;
    inventory)
      echo "tools:   python"
      echo "inputs:  .shots, crates, gallery, web/src, web/scripts, lockfiles, pinned upstream archives"
      echo "outputs: docs/parity/interaction-inventory.json" ;;
    coverage)
      echo "tools:   python"
      echo "inputs:  docs/parity/interaction-inventory.json"
      echo "outputs: docs/parity/coverage-report.json, docs/parity/coverage-report.md" ;;
  esac
}

tools_for() {
  case "$1" in
    lucide|feature-map|inventory|coverage) echo "$PY" ;;
    fonts) echo "$PY uv" ;;
    web-data|wasm) echo "node pnpm" ;;
  esac
}

# Prints the command (one shell string) for a generator and mode.
command_for() {
  local name="$1" mode="$2"
  case "$name:$mode" in
    lucide:regen)     echo "$PY .shots/sync-lucide.py" ;;
    lucide:check)     echo "$PY .shots/sync-lucide.py --check" ;;
    fonts:regen)      echo "$PY .shots/subset-fonts.py" ;;
    fonts:check)      echo "$PY .shots/subset-fonts.py --check" ;;
    web-data:regen)   echo "cd web && pnpm run extract" ;;
    web-data:check)   echo "cd web && { pnpm run extract:test || exit 3; } && pnpm run extract:data:check" ;;
    wasm:regen)       echo "cd web && pnpm run wasm:manifest" ;;
    wasm:check)       echo "cd web && pnpm run wasm:check" ;;
    feature-map:regen) echo "$PY .shots/feature_map.py" ;;
    feature-map:check) echo "$PY .shots/feature_map.py --check" ;;
    inventory:regen)  echo "$PY .shots/interaction_inventory.py --refresh" ;;
    inventory:check)  echo "$PY .shots/interaction_inventory.py --check" ;;
    coverage:regen)   echo "$PY .shots/coverage_report.py --refresh" ;;
    coverage:check)   echo "$PY .shots/coverage_report.py --check" ;;
  esac
}

list_generators() {
  local i=1 name
  for name in "${ORDER[@]}"; do
    echo "$i. $name"
    describe "$name" | sed 's/^/   /'
    echo "   regen:   $(command_for "$name" regen)"
    echo "   check:   $(command_for "$name" check)"
    i=$((i + 1))
  done
}

mode=regen
only=""
allow_missing=0
while [ $# -gt 0 ]; do
  case "$1" in
    --check) mode=check ;;
    --list) list_generators; exit 0 ;;
    --allow-missing) allow_missing=1 ;;
    --only)
      shift
      if [ $# -eq 0 ]; then echo "regen: --only needs a comma-separated list" >&2; exit 2; fi
      only="$1" ;;
    --only=*) only="${1#--only=}" ;;
    -h|--help) usage; exit 0 ;;
    *) echo "regen: unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
  shift
done

selected=()
if [ -n "$only" ]; then
  IFS=',' read -r -a requested <<< "$only"
  for want in "${requested[@]}"; do
    found=0
    for name in "${ORDER[@]}"; do
      if [ "$name" = "$want" ]; then found=1; fi
    done
    if [ "$found" -eq 0 ]; then
      echo "regen: unknown generator '$want' (known: ${ORDER[*]})" >&2
      exit 2
    fi
  done
  # Run in dependency order regardless of the order given.
  for name in "${ORDER[@]}"; do
    for want in "${requested[@]}"; do
      if [ "$name" = "$want" ]; then selected+=("$name"); break; fi
    done
  done
else
  selected=("${ORDER[@]}")
fi

LOG_DIR="$(mktemp -d 2>/dev/null || echo "${TMPDIR:-/tmp}/regen.$$")"
mkdir -p "$LOG_DIR"
trap 'rm -rf "$LOG_DIR"' EXIT

names=()
results=()
details=()
failed=0

for name in "${selected[@]}"; do
  missing=""
  for tool in $(tools_for "$name"); do
    if ! command -v "$tool" >/dev/null 2>&1; then missing="$missing $tool"; fi
  done
  if [ -n "$missing" ]; then
    names+=("$name")
    if [ "$allow_missing" -eq 1 ]; then
      results+=(SKIPPED); details+=("missing tool:$missing")
    else
      results+=(ERROR); details+=("missing tool:$missing (pass --allow-missing to skip)"); failed=1
    fi
    continue
  fi

  cmd="$(command_for "$name" "$mode")"
  log="$LOG_DIR/$name.log"
  echo "== $name ($mode): $cmd" >&2
  bash -c "$cmd" >"$log" 2>&1
  code=$?
  # Show generator output as it would appear when run directly.
  cat "$log" >&2
  names+=("$name")
  if [ "$code" -eq 0 ]; then
    if [ "$mode" = check ]; then results+=(PASS); else results+=(DONE); fi
    details+=("")
  elif [ "$mode" = check ] && [ "$code" -eq 1 ]; then
    # Exit 1 is "stale" for every generator; the web scripts also exit 1 for an
    # uncaught exception, so require the word. (web-data's unit tests exit 3.)
    case "$name" in
      web-data|wasm)
        if grep -qi "stale" "$log"; then results+=(STALE); else results+=(ERROR); fi ;;
      *) results+=(STALE) ;;
    esac
    details+=("exit 1")
    failed=1
  else
    results+=(ERROR); details+=("exit $code"); failed=1
  fi
done

echo >&2
printf '%-12s %-8s %s\n' GENERATOR RESULT DETAIL
for i in "${!names[@]}"; do
  printf '%-12s %-8s %s\n' "${names[$i]}" "${results[$i]}" "${details[$i]}"
done

if [ "$failed" -ne 0 ]; then
  if [ "$mode" = check ]; then
    echo >&2
    echo "regen: stale or errored generators above; run 'bash .shots/regen.sh' (add --only <name>) and commit the result." >&2
  fi
  exit 1
fi
exit 0
