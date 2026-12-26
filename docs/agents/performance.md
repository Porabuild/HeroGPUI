# Performance

Read this guide before adding an animation, doing work inside `render`, changing CI
caches or test steps, or making anything "faster". The general rules and the
measuring method are in the
[performance skill](../../skills/herogpui-performance/SKILL.md); this guide adds
what is specific to this repository.

## Rules and the check behind each

| Rule | Check |
|---|---|
| Spin an svg with `Svg::with_timed_transformation`, capped at `anim::MOVING_FPS`. | `spinners_turn_without_rendering_their_view` in `tests/feedback.rs` |
| Every other endless animation comes from `anim::endless(ms, fps)`, or is stepped and says why in an `#[expect]`. | `clippy.toml` bans `Animation::repeat` and `repeat_synced`; add the component to `endless_animations_render_no_faster_than_their_cap`. `staggered_endless_animations_share_their_frames` covers many at once |
| A calendar grid builds one heading per month shown, not one per day. | `gregorian_cells_build_one_heading_per_month_shown` in `calendar.rs` |
| The gallery formats and highlights each snippet once. | `a_redraw_reuses_each_formatted_snippet` in `gallery/src/pages/mod.rs` |
| Only `master` saves a `rust-cache`. Copies saved by pull requests evict it. | `workflow_audit.py` |
| No CI step repeats tests another step already ran. The workspace run covers the theme's `serde` tests because the gallery turns the feature on. | `theme_serde_audit.py` |

A stepped animation queues no frame callback, so a test cannot tell from
`simulate_next_frame` that it is running. A new period must not divide the
interaction sweep's `SELF_CHECK_MS` samples.

A new rule needs its own check and an entry in [misses.json](misses.json).

## Measuring

- Do not benchmark the dev profile. Build with `--release`, and keep the old
  executable next to the new one so that runs can alternate.
- For redraw cost without a display, open the view with
  `gpui::HeadlessAppContext` and `gpui_platform::bench_text_system()`, notify it
  in a loop and compare medians. Benchmarks are scratch code: keep them out of
  the workspace.
- For idle cost on Windows, run
  `pwsh .shots/idle_cpu.ps1 -Exe old.exe,new.exe -Page Spinner`. It alternates the
  builds and prints the refresh rate, which the result depends on. GPUI limits an
  inactive window to 30 frames a second, so an inactive one hides this cost; the
  script keeps the window active.
- **Never start the gallery directly from a script or a tool call.** It opens
  mid-screen, and its console window takes the user's focus;
  `HEROGPUI_UNFOCUSED=1` prevents neither. `idle_cpu.ps1` uses a hidden desktop.
  For captures use the drivers in [gallery](gallery.md).
- Compare what CI steps ran, not only how long they took, before removing one.
- State what was not measured: other hosts, GPU load, other refresh rates.

## Tried elsewhere, not worth repeating

Do not retry these without a new reason: a global `target-cpu` or AVX2 build,
`opt-level = 3` for JSON helpers only, hand-written SIMD, rewriting hot code in
another language, and caching an unpacked package store in CI.
