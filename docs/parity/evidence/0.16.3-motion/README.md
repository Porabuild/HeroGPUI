# 0.16.3 development motion review

[Replays](replays.json) records measured differences. Each record is an
individual pointer sequence in the Usage section of the indicated component.
The names describe the intended action. For example, a dismissal attempt
does not establish that the popup actually closed. These pointer traces predate the Tag Group focus fix. The separate
foreground check below uses the rebuilt native binary. The input coordinates
are logical points. Image bounds are physical pixels.

Use the [pointer replay instructions](../../fixtures.md#replay-pointer-transitions)
with the recorded viewport, input, motion, theme, frame rate and 260 ms
settle time. Use the gallery title from the catalog for `--page`. The CLI
expects `--motion reduce` for a reduced-motion replay. Use one fresh output
directory per sequence.

- Each change index is the zero-based first frame whose PNG hash differs
  from the preceding frame. A hash change can include a cursor or background
  effect. It gives no information about missed real-time frames.
- `sequenceSha256` hashes the concatenation of the binary SHA-256 digests of
  all PNGs in frame order. `clockSha256` hashes the compact UTF-8 JSON encoding
  of the plan's frame array with no spaces or trailing newline.
- Each peak is the first frame with the largest sum of absolute RGB
  differences for that pair. Raw comparisons include all pixels, including
  the port's dotted stage. No antialiasing tolerance or text mask is applied.
- The CI capture list changed during this run. The workflow participates in
  the web input hash. The two local builds have identical WASM and JS bytes.
  Each replay retains its actual input hash. Neither artifact used wasm-opt.

## Findings

[Before and after](changes.json) uses the same upstream input and frame times
for each pair. The Color Slider previously interpolated its position for
250 ms after a pointer sample. The tagged transform transition does not
apply to left or top. The painted thumb now follows both pointer samples
immediately. The headless regression exercises horizontal and vertical
travel in `color_geometry_deep.rs`.

Select Usage maps to `select/default`. Both show a 256px State picker with
the Select one placeholder and the same six state IDs in order. The gallery
also controls opening and closing. With the picker open, the first row
aligned but each successive row drifted by four more points. HeroUI's
`.list-box > * + *` applies a 4px margin to direct siblings. Natural options
now have that gap. The virtualizer owns the positions of its rows.
`control_slots.rs` covers explicit zero, the gap hit target and virtual
scrolling through the final option.

The comparison still detects glyph and shadow differences. The Button press
and release do not follow the same pixel path as the CSS transform. The
reduced-motion Checkbox changes immediately in GPUI while the reference
continues animating the checkmark. These runs do not establish keyboard
focus, speech, effective hit targets throughout each animation, real-time
latency or complete motion coverage.

## Browser accessibility

[Chrome observations](chrome-ax.json) record the first gallery example on
each page of the rebuilt WASM gallery after the Tag Group fix. To reproduce, enable Chrome's Accessibility
domain, open the standalone gallery in component preview at 1024 × 681,
2×, with reduced motion, then send the same `herogpui:preview-section`
messages as the browser smoke test. After rendering, call
`Accessibility.getFullAXTree` and inspect the role and accessible name of
each node with `ignored === false`. Check Button Usage for a named button
and Checkbox Usage for a named checkbox before relying on the page.

Chrome exposes a canvas and the input mirror. Interactive GPUI controls
are missing. In registry GPUI 0.3.0 the default `PlatformWindow::a11y_init`
and `a11y_tree_update` methods are empty. The `WebWindow` implementation in
`gpui_platform_web` does not override them. The macOS AccessKit checks do
not cover this surface. An adapter needs to publish the live semantic tree,
reflect focus and state changes, and return accessibility actions to GPUI.
The report stores the observed roles and names along with each local
screenshot digest. It does not retain the raw protocol responses.

## Active macOS window

[Foreground observations](foreground.json) record an 800 × 620 point
gallery window with reduced motion. Each Usage example was mounted on a
fresh root. Connect an AX client before sending the input tokens through the
[gallery control file](../../../../gallery/src/control.rs). The AX queries
and window captures target the gallery by PID. Image hashes identify the
original, local, window-only captures.

With AccessKit connected, Tab in Tag Group previously triggered GPUI's
`set_active_descendant called on the focused node` assertion. A row with
a roving focus handle now takes direct focus. The new
`tag_focus_roves_between_accessible_rows` test also checks skipping a disabled
row. The foreground retest showed the ring and AXRow focus moving from News
to Travel and Gaming. List Box moved from Bob to Fred and Martha. Escape
closed Select and kept the State trigger focused. Pointer release in the
Date Range Picker and Card examples produced a frame without an abort.
Those probes do not establish activation of a particular child control.

There is still a distinction between per-node and application-level focus.
The Button and Select targets reported AXFocused, but the application-level
AXFocusedUIElement returned the window. The strict target identity check
therefore remains open. No speech or rotor test is inferred from these results.

## Repeat captures

[Repeat measurements](repeats.json) use the rebuilt gallery, light and dark
themes, reduced motion and a 1024 × 681 viewport at 2×. The web rerun covers
the full gallery. The native repeat is a targeted subset selected because
those screenshots varied between development builds. Both measurements
compare the original PNGs on the same platform and build. Only changed
files have individual entries. The full list of image pairs stays local.

Disabled Time Field uses `jiff::Zoned::now()` in the gallery. Its displayed
value changed between captures on both platforms. The other native differences
were small per-channel changes in dark previews. Keep these distinct from
the persistent native versus web differences, and do not infer a general
tolerance from a single repeat.
