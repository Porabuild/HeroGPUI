# HeroGPUI agent guide

HeroGPUI is a native Rust/GPUI port of HeroUI v3.2.7. The repository targets
Rust 1.100 and the official published `gpui` and `gpui_platform` crates pinned in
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

1. Run `git status --short` and inspect the relevant diff. Preserve unrelated
   work in this frequently dirty checkout.
2. Read the target implementation, its callers, and its focused tests before
   changing it. Keep fixes narrow.
3. Use HeroUI v3.2.7 and its pinned React Aria/Stately versions for parity work.
   Do not infer behavior from HeroUI v2, latest docs, or a newer GPUI checkout.
4. Read the task guide below before acting. Scoped `AGENTS.md` files under
   `.shots/`, `crates/herogpui-components/`, and `gallery/` add local rules.

## Core commands

```powershell
cargo check --workspace
cargo test -p herogpui-components
cargo fmt --all -- --check
bash .shots/lint.sh
```

`.shots/lint.sh` is the lint gate CI runs: workspace-lint inheritance, clippy
with warnings denied, and cargo-deny when installed.
For Windows shells, `.shots/lint.ps1` only forwards to `.shots/lint.sh`.

Use a focused test binary while iterating. After a component or gallery change,
build with `.shots/rebuild.ps1`; the gallery executable is often locked after a
smoke or capture run. Select gates from the workflow matrix; reserve the full
CI-shaped set for release-facing code changes or an explicit request.

## Task guides

- [Workflow and architecture](docs/agents/workflow.md) — repository map,
  source hierarchy, scope discipline, and change-to-verification matrix.
- [Component implementation](docs/agents/components.md) — pinned GPUI state,
  events, focus, overlays, layout, and behavior-test patterns.
- [Parity and audits](docs/agents/parity.md) — pinned upstream contract,
  audit selection, omission rules, and audit-reader integrity.
- [Gallery and visual verification](docs/agents/gallery.md) — rebuild, smoke,
  deep links, off-screen input, screenshots, and focus-sensitive capture.

`llms.txt` is the public component API reference. It supplements the
task guides; it does not replace reading the implementation and tests.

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
subsets, Lucide set, parity inventory and coverage report) with
`bash .shots/regen.sh`, and verify with `bash .shots/regen.sh --check`; it runs
the generators in dependency order (`--list`, `--only a,b`). Do not hand-edit
generated files.

## The web gallery is built from this workspace

There is one copy of every component, and it needs no wasm-specific code.
`crates/herogpui-web` is an ordinary workspace member that links the
`herogpui-gallery` library (`gallery/src/lib.rs`, which `gallery/src/main.rs`
also uses) and compiles for `wasm32-unknown-unknown`, so the browser runs the
same sources the native binary does. Earlier layouts built the artifact from a
second checkout pinned to an older commit and kept the two trees in step by
hand; nothing of that survives, and no tool reports a component as behind.

The artifact is **not committed**. CI's `wasm` job builds it when wasm build
inputs change on a pull request and on every master push, and `wasm-publish` publishes it as its own GitHub
prerelease, `gallery-<key16>`, keyed by the hash of every wasm build input
(assets are attached while it is a draft, so immutable releases are fine);
the Vercel build (`pnpm run build` in `web/`) downloads the artifact for its
own checkout and verifies its SHA-256 before `next build`. To build
it locally instead (the site build then uses the local copy):

```bash
rustup target add wasm32-unknown-unknown   # once, for the pinned toolchain
cargo install -f wasm-bindgen-cli --version <the wasm-bindgen in Cargo.lock>
# binaryen version_133's wasm-opt on PATH, or pass --no-opt
bash .shots/build-wasm.sh          # -> web/public/gallery/ (gitignored)
```

The wasm32 build runs on `rust-toolchain.toml`'s pinned stable like every
other target. That became possible after `zed#65289` (historically in `gpui-pre`
0.3.10, carried into official `gpui` / `gpui_platform` 0.3.0): upstream's
`gpui_platform` now forwards `gpui_platform_web`'s `multithreaded` default instead of
forcing it (zed#65289), and this workspace sets `default-features = false`
on the `gpui_platform` edge, so `wasm_thread` — the `#![feature]` crate that
used to fail stable with `error[E0554]` from a dependency this repository
does not own — stays out of the wasm32 graph. `crates/herogpui-web` starts
the app with `gpui_platform::single_threaded_web()`. Two facts about how,
because both are easy to get wrong:

- The opt-in `multithreaded` feature on the `herogpui` facade
  (`gpui_platform/multithreaded`) brings `wasm_thread` back and with it the
  nightly requirement, plus the atomics/bulk-memory target features a
  build-std wasm build needs; it is inert on native and off by default.
- Nothing uses the multi-threaded platform even when it is built: it runs
  its background executors on web workers over shared wasm memory, which a
  browser grants only in a cross-origin-isolated context — and the gallery
  is served by the Vercel-hosted website (`web/DEPLOYMENT.md`), whose
  `web/next.config.ts` sends no COOP/COEP headers. Historically verified in a
  browser at `gpui-pre` 0.3.3, when the since-retired fork still built this target on
  stable: that single-threaded artifact booted, rendered, pressed, focused,
  took keyboard input and resolved a `background_executor().timer()`,
  indistinguishably from the nightly/`multithreaded` artifact, which was
  23 KB larger. So the single-threaded default costs nothing; actually
  starting the multi-threaded platform needs a deployment that can use web
  workers (why cross-origin isolation for it is not worth it is in
  `docs/upstream/gpui-web-multithreaded.md`).

Never set `RUSTFLAGS` for this target —
`.cargo/config.toml` states `rustflags = []` there deliberately, and the
environment variable replaces that list rather than adding to it
(`.shots/build-wasm.sh` refuses to run with it set). Use the `wasm-bindgen`
CLI whose version matches the `wasm-bindgen` crate in `Cargo.lock`; a
mismatch fails on a descriptor schema neither side names. The script also
runs binaryen's `wasm-opt -O1` (version pinned in the script and, with its
archive digest, in CI); `-O1` is the level that shrinks the compressed
transfer as well as the raw module (`web/DEPLOYMENT.md` section 6).
The standalone gallery stays single-threaded; why cross-origin isolation for
the multi-threaded platform is not worth it is in
`docs/upstream/gpui-web-multithreaded.md`.

After a Rust change, run `bash .shots/regen.sh --only wasm` (or the full
script): it records the artifact key (`inputsSha256`) and every gallery example
body in `web/src/data/wasm-parity.json`, and `--check` fails when they have
parted company with the tree. No artifact rebuild is needed for that; CI
builds and publishes the artifact for the new key.
`docs/upstream/gpui-web-scroll-and-ime.md` covers the retired source fork of
that crate (+9/-5 lines in `src/events.rs`, kept under
`docs/upstream/retired-patches/` and as a ready-to-submit patch under
`docs/upstream/prs/`) and the known web limitations vanilla accepts:
shift+wheel reaches horizontal scrollers through `util::shift_wheel_scroll_x`,
while the IME-mirror resync after paste still waits upstream.
