# HeroGPUI agent guide

HeroGPUI is a native Rust/GPUI port of HeroUI v3.2.7. This checkout pins
Rust 1.101.0 and the official published `gpui` and `gpui_platform` crates in
`Cargo.toml` and `Cargo.lock` at exactly `=0.3.0` (a snapshot of
`zed@d68056d`). The pin is exact (`=0.3.0`): GPUI is a 0.x crate whose
point releases can change renderer or API behavior, so a caret would let an
untested snapshot resolve in a downstream build. `.shots/package_audit.py`
rejects a non-`=` requirement.

## No setup step: vanilla registry GPUI

HeroGPUI builds on the published `gpui` / `gpui_platform` family as-is. There is no
`[patch.crates-io]` table, no generated source tree, and no materialization
command: a fresh clone (and rust-analyzer on it) runs `cargo` directly, and
a downstream app using HeroGPUI components and `herogpui::actions!` needs only
`herogpui` itself (crates invoking GPUI proc-macros like `#[gpui::test]` or
`#[derive(IntoElement)]` also list `gpui = "=0.3.0"`). The retired renderer,
accessibility, and web-platform deviations live under
`docs/upstream/retired-patches/` for the upstream-PR effort only; they are
not wired into any build. Component-level replacements for them live in
`crates/herogpui-components/src/` (`a11y.rs`, `util::shift_wheel_scroll_x`,
`util::inner_fill_radius`).

Use the unpacked registry sources for API evidence: `bash .shots/gpui-src.sh`
prints the directory of the `gpui` version locked in `Cargo.lock` (pass a
package name for another crate, e.g. `gpui_platform`), fetching it if needed.
The path depends on `CARGO_HOME`, so do not hard-code it. That tree is neither
a Zed git checkout, the earlier third-party `gpui-pre` / `gpui-unofficial`
republishes this replaced, nor the unrelated crates.io `gpui` 0.2.2 crate.

## Before editing

1. Follow "Start from the current checkout" in
   [workflow.md](docs/agents/workflow.md): check `git status --short`, preserve
   unrelated work, and read the target, its callers and its tests first.
2. Use HeroUI v3.2.7 and its pinned React Aria/Stately versions for parity work.
   Do not infer behavior from HeroUI v2, latest docs, or a newer GPUI checkout.
3. Read the task guide below before acting. Scoped `AGENTS.md` files under
   `.shots/`, `crates/herogpui-components/`, `gallery/`, and `web/` add local
   rules.

## Core commands

```powershell
cargo check --workspace
cargo test -p herogpui-components
cargo fmt --all -- --check
bash .shots/lint.sh
python3 .shots/check_changed.py   # before pushing, use --list to preview
```

Use Python 3.11+ (`python` on Windows). Each checkout isolates intermediates in
`target/`. Leave `CARGO_TARGET_DIR` unset to isolate finished binaries too.
`.shots/lint.sh` is the lint gate CI runs: workspace-lint inheritance, clippy
with warnings denied, and cargo-deny when installed.
For Windows shells, `.shots/lint.ps1` only forwards to `.shots/lint.sh`.

Iterate with a focused test from the [feature map](docs/agents/feature-map.json).
For captures use `python3 .shots/native_capture.py` (hidden Metal on macOS,
stamped launcher on Windows). Run `.shots/rebuild.ps1` before Windows drivers.
Select gates from the workflow matrix.

## Task guides

- [Workflow and architecture](docs/agents/workflow.md) — repository map,
  source hierarchy, scope discipline, and change-to-verification matrix.
- [Component implementation](docs/agents/components.md) — pinned GPUI state,
  events, focus, overlays, layout, and behavior-test patterns.
- [Parity and audits](docs/agents/parity.md) — pinned upstream contract,
  audit selection, omission rules, and audit-reader integrity.
- [Performance](docs/agents/performance.md) — animation, render costs, CI
  caches, test steps and benchmarking.
- [Gallery and visual verification](docs/agents/gallery.md) — native builds, smoke
  tests, deep links, off-screen input and capture.
- [Web gallery (wasm32) build](docs/agents/wasm.md) — browser embedding,
  build inputs, artifact verification and wasm CI.
- [Worktrees and local checks](docs/agents/worktrees.md) — build isolation,
  cache seeding and checks before pushing.

[llms.txt](llms.txt) supplements the implementation and tests. Keep the
[development skill](skills/herogpui/SKILL.md) aligned with it. For reference
edits run `python3 .shots/llms_audit.py` and `cargo test --doc -p herogpui`.
Check guide links and versions with `python3 .shots/agent_docs_audit.py`.

## Keep component surfaces in sync

When a component's public API, behavior, reference status, or gallery example
changes, update the complete affected surface in the same change:

- the implementation and focused behavior tests under
  `crates/herogpui-components/`;
- the matching Rust gallery example and `reference_metadata` entry;
- `llms.txt` when the public Rust API or behavior changed; and
- the generated website component data in `web/src/data/reference.json` and
  `web/src/data/rust-examples.json`.

Regenerate every generated artifact (website data, wasm manifest, font
subsets, Lucide set, feature map, parity inventory and coverage report) with
`bash .shots/regen.sh`, and verify with `bash .shots/regen.sh --check`; it runs
the generators in dependency order (`--list`, `--only a,b`). Do not hand-edit
generated files.
