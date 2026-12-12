# Migrating from 0.15 to 0.16

This guide covers the changes in 0.16 that can break a 0.15 build or affect
downstream code using GPUI directly through `herogpui`. The full list is in
[`CHANGELOG.md`](../CHANGELOG.md).

Update the dependency first:

```toml
herogpui = "0.16"
```

## Updating to 0.16.2

Horizontal full-width toggle groups now stretch icon-only buttons to fill
their slots. Remove any workaround that enlarged the hit regions manually.
On the web, check time fields with your supported browser languages. Set an
explicit hour cycle if the display must stay fixed across locales.

Review snapshots of disabled color areas, initial scroll shadows and gallery
typography. Text wrapping and icon shapes can still vary across renderers.
The [visual review](parity/runs/visual-candidate-2026-12-12.md) describes the
remaining differences.

## Upgrade checklist

Work through these as you bump the dependency:

- **Build changes** — your code or manifest may stop compiling:
  [Rust 1.100 and official GPUI 0.3.0](#rust-1100-and-official-gpui-030),
  [proc-macro callers require `gpui = "=0.3.0"`](#crates-invoking-gpui-proc-macros-need-gpui--030),
  and [async `cx.open_window`](#cxopen_window-is-now-async).
- **Test-harness changes** — if your tests inspect painted quads:
  [`Window::insert_quad` splits rounded and bordered quads](#windowinsert_quad-splits-rounded-and-bordered-quads).

## Rust 1.100 and official GPUI 0.3.0

The workspace (and the published crates' `rust-version`) moved from Rust 1.99
to 1.100 because `gpui-macros 0.3.0` uses `str::trim_prefix`, which stabilized
in Rust 1.100.

The re-exported GPUI crates moved from the third-party prerelease `gpui-pre` /
`gpui-pre-platform` `=0.3.11` (`zed@f816e1f`) to the official crates.io `gpui`
and `gpui_platform` `=0.3.0` (`zed@d68056d`) packages. Code that consumes
HeroGPUI through `use herogpui::*;` still sees the same facade re-exports,
with no `[patch.crates-io]` overrides or setup steps.

## Crates invoking GPUI proc-macros need `gpui = "=0.3.0"`

In `gpui-macros 0.3.0`, attribute and derive macros (`#[gpui::test]`,
`#[derive(IntoElement)]`, `#[derive(Render)]`, `#[derive(Action)]`,
`#[derive(AppContext)]`, `#[derive(VisualContext)]`) expand to leading-`::`
`::gpui::...` paths rather than relative `gpui::...` paths.

Ordinary applications using HeroGPUI components and `herogpui::actions!` (which
expands via `$crate::Action`) still need only `herogpui` in `[dependencies]`.
Crates that invoke GPUI proc-macros directly must also list `gpui = "=0.3.0"`
in `[dependencies]` or `[dev-dependencies]`:

```toml
# 0.15 — `use herogpui::*;` satisfied `gpui::...` paths in dev/tests
[dev-dependencies]
herogpui = { version = "0.15", features = ["test-support"] }

# 0.16 — crates invoking `#[gpui::test]` or `#[derive(IntoElement)]` add `gpui`
[dev-dependencies]
gpui = "=0.3.0"
herogpui = { version = "0.16", features = ["test-support"] }
```

## `cx.open_window` is now async

In GPUI 0.3.0, `App::open_window` (and `AsyncApp::open_window`) returns
`Task<anyhow::Result<WindowHandle<V>>>` instead of returning
`anyhow::Result<WindowHandle<V>>` synchronously.

If your startup closure does not need the `WindowHandle`, schedule it with
`.detach_and_log_err(cx)`:

```rust
// 0.15
cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| MyRoot))
    .expect("failed to open window");

// 0.16
cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| MyRoot))
    .detach_and_log_err(cx);
```

If you need the `WindowHandle` after the window opens, spawn an async task and
await `cx.open_window(...).await`:

```rust
// 0.15
let window = cx
    .open_window(WindowOptions::default(), |_, cx| cx.new(|_| MyRoot))
    .unwrap();
setup(window, cx);

// 0.16
cx.spawn(async move |cx: &mut gpui::AsyncApp| {
    let window = cx
        .open_window(WindowOptions::default(), |_, cx| cx.new(|_| MyRoot))
        .await
        .unwrap();
    cx.update(|cx| {
        setup(window, cx);
    });
})
.detach();
```

## `Window::insert_quad` splits rounded and bordered quads

In GPUI 0.3.0, `Window::insert_quad` splits quads that have rounded corners,
borders, or non-solid border styles into an interior background quad (clipped by
`content_mask` with `corner_radii` and `border_widths` zeroed) plus up to four
perimeter/corner strip quads sharing the same outer `bounds`.

Tests that only render components or query layout bounds are unaffected. Tests
that inspect `window.painted_quads()` directly for a box's `corner_radii`,
`border_widths`, or quad count will see the split primitives instead of one
unsplit `Quad` unless they filter for strip quads or coalesce split quads that
share the same outer `bounds`.
