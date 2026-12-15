# Web gallery (wasm32) build

Read this guide when a task touches `crates/herogpui-web`, `.shots/build-wasm.sh`,
the wasm CI jobs, or `web/` gallery embedding. Other tasks do not need it.

## One copy of every component

`crates/herogpui-web` is an ordinary workspace member that links the
`herogpui-gallery` library (`gallery/src/lib.rs`, also used by
`gallery/src/main.rs`) and compiles for `wasm32-unknown-unknown`. The browser
runs the same sources as the native binary; do not add wasm-specific component
code.

## Artifact

The artifact is not committed. CI's `wasm` job builds it when wasm build inputs
change on a pull request and on every master push, and `wasm-publish` publishes
it as a GitHub prerelease `gallery-<key16>`, keyed by the hash of every wasm
build input. The Vercel build (`pnpm run build` in `web/`) downloads the
artifact for its own checkout and verifies its SHA-256 before `next build`.

To build locally (the site build then uses the local copy):

```bash
rustup target add wasm32-unknown-unknown   # once
cargo install -f wasm-bindgen-cli --version <the wasm-bindgen in Cargo.lock>
# binaryen version_133's wasm-opt on PATH, or pass --no-opt
bash .shots/build-wasm.sh          # -> web/public/gallery/ (gitignored)
```

After a Rust change, run `bash .shots/regen.sh --only wasm`: it records the
artifact key (`inputsSha256`) and every gallery example body in
`web/src/data/wasm-parity.json`, and `bash .shots/regen.sh --check` fails when
they part company with the tree. No artifact rebuild is needed for that; CI
builds and publishes the artifact for the new key.

## Constraints that are easy to get wrong

- The wasm32 target builds on `rust-toolchain.toml`'s stable. The workspace sets
  `default-features = false` on the `gpui_platform` edge, which keeps
  `gpui_platform_web`'s `multithreaded` default (and with it the
  `#![feature]` crate `wasm_thread`) out of the graph. `crates/herogpui-web`
  starts the app with `gpui_platform::single_threaded_web()`.
- The opt-in `multithreaded` feature on the `herogpui` facade brings
  `wasm_thread` back and with it a nightly requirement; it is off by default.
  Nothing uses the multi-threaded platform: it needs web workers over shared
  wasm memory, which a browser grants only in a cross-origin-isolated context,
  and the Vercel-hosted site (`web/DEPLOYMENT.md`) sends no COOP/COEP headers.
  See `docs/upstream/gpui-web-multithreaded.md`.
- Never set `RUSTFLAGS` for this target. `.cargo/config.toml` states
  `rustflags = []` deliberately and the environment variable replaces that
  list; `.shots/build-wasm.sh` refuses to run with it set.
- The `wasm-bindgen` CLI version must match the `wasm-bindgen` crate in
  `Cargo.lock`; a mismatch fails on a descriptor schema neither side names.
- `wasm-opt -O1` (binaryen version pinned in the script and, with its archive
  digest, in CI) is the level that shrinks the compressed transfer as well as
  the raw module (`web/DEPLOYMENT.md` section 6).
- Known web limitations vanilla GPUI accepts: shift+wheel reaches horizontal
  scrollers through `util::shift_wheel_scroll_x`, while the IME-mirror resync
  after paste still waits upstream
  (`docs/upstream/gpui-web-scroll-and-ime.md`).
