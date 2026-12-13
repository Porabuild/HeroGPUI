# 0.16.3 development motion review

[Replays](replays.json) records measured differences. Each record is an
individual pointer sequence in the Usage section of the indicated component.
The names describe the intended action. For example, a dismissal attempt
does not establish that the popup actually closed. These pointer traces include
the Tag Group focus and Date Range Picker layout fixes. The foreground check
below predates the layout change. The input coordinates are logical points.
Image bounds are physical pixels.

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
- All replays use the same local WASM and JS bytes. Each replay retains its
  input hash. The local build skipped wasm-opt.

## Still images

[Full-frame comparisons](stills.json) cover reduced motion in both themes
at 1024 × 681 and 360 × 640 points at 2×. Follow the [capture instructions](../../fixtures.md)
at each size. The comparison digest identifies the local output of
`compare.py`. Each reference pair is a candidate. Some show different data,
labels, icons or controls. The numbers include all background pixels and
cannot establish equivalent layout by themselves.

[Disabled Color Area](gradient.json) previously differed along one physical
column between macOS and Chrome. At 1024 × 681 the column was x = 800,
y = 481 through 880 in both themes. At 360 × 640 it was x = 136, y = 440
through 839 in light mode. The gradient now repeats its edge texels outside
the visible tile so bilinear filtering stays inside the image. The four
new native and web image pairs match exactly. This check covers only those
two renderers. See the regression test
`disabled_gradient_keeps_filter_samples_inside_its_tile`.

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

[Date Range Picker measurements](date-range-picker.json) compare the same
tagged references before and after changing the start field to its intrinsic
width. The separator previously moved by 20 points when the field grew
from 280 to 320 points. The new regression in `date_field_picker_deep.rs`
also checks that Tab and Shift+Tab reveal each date in a narrow field while
the trigger stays fixed.

The Usage example improved in both themes at both sizes. Differences increased
in some other comparisons. Custom Indicator has a different separator and
icon. Disabled has empty dates in the gallery and filled dates in HeroUI.
Form Example differs in field width, help text, validation and submit button.
Keep these cases open. The local field names `mac` and `web` identify the
standard viewport. `narrow` and `narrowweb` identify the 360 point viewport
on macOS and Chrome respectively.

The comparison still detects glyph and shadow differences. The Button press
and release do not follow the same pixel path as the CSS transform. The
reduced-motion Checkbox changes immediately in GPUI while the reference
continues animating the checkmark. These runs do not establish keyboard
focus, speech, effective hit targets throughout each animation, real-time
latency or complete motion coverage.

## Browser accessibility

[Chrome observations](chrome-ax.json) record the first gallery example on
each page of the rebuilt WASM gallery. To reproduce, enable Chrome's Accessibility
domain, open the standalone gallery in component preview at 1024 × 681,
2×, with reduced motion, then send the same `herogpui:preview-section`
messages as the browser smoke test. After rendering, call
`Accessibility.getFullAXTree` and inspect the role and accessible name of
each node with `ignored === false`. Check Button Usage for a named button
and Checkbox Usage for a named checkbox before relying on the page.

GPUI 0.3.0 skips Accessibility activation on WASM. The gallery registers an
observer on the shared controls and uses their painted bounds, ID paths and
semantic properties for a pointer-transparent DOM tree. Browser actions
resolve a live control ID before dispatch. The embedded preview still holds
focus until interaction. The bridge uses the platform textarea during text
entry. The Input handler returns masked UTF-16 units for password queries.

Run `node web/scripts/gallery-smoke.mjs --only checkbox --metal` on macOS
against the rebuilt artifact. Its `accessibility:live-controls` check reads
Chrome's tree, verifies focused and mixed checkboxes, checks that a disabled
click leaves the value unchanged, opens Select by keyboard and closes it
through a semantic action. It checks progress values on separate rings,
including the absence of a value during indeterminate progress. It opens
the custom triggers by keyboard, asserts dialog or menu focus, dismisses
the overlay and checks that focus returns. Alert Dialog intentionally
requires an explicit Cancel. In Dropdown, Space retains the open menu
for either selection mode and Enter commits and closes. The test also
checks the password mirror and tree after text insertion. The first-example report retains each observed tree and
its screenshot digest.

The browser check is partial. A node can have a name while remaining
unreachable by keyboard. The [active-window probe](keyboard.json) records the custom triggers,
single-selection menu and Tag Group. For each page and section, reset the
preview once, then apply its inputs in order. Compare the AXFocused nodes
at the end of each sequence. Both dropdown examples and the popover
reported focus on their panels and restored the trigger. The earlier Modal
and Alert Dialog panels exposed actionable children without a focused node
on opening.

The [panel retest](panel-focus.json) follows the same procedure with focus
attached to the named dialog itself. Tab and Enter opened Modal, Alert Dialog,
Drawer and Sheet. macOS reported a focused AXWindow named Settings, Delete
this item?, Drawer Title and Sheet Title respectively. Escape restored the
trigger except in Alert Dialog, where Escape kept the panel focused and
Tab then Enter activated Cancel. The image hashes are for post-input
observations only. These results do not establish VoiceOver output.

## Responsive controls

[Button, ToggleButton and Pagination](responsive.json) compare Usage at
360 × 640 in light mode with the corresponding tagged Basic demo. For each
fill, locate the columns containing pixels of the exact recorded RGB color.
Take the contiguous column interval with the most such pixels and measure
their bounding rectangle within that interval. The reported bounds are
physical pixels with exclusive right and bottom edges. The logical extent
divides by the display scale. This excludes some antialiased edge pixels.
Widths still differ. The measured height now follows the tagged stylesheet
below 768 px. The regression test `responsive_controls_follow_live_md_breakpoint`
resizes a live window across the breakpoint and checks explicit height too.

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
themes, reduced motion and a 1024 × 681 viewport at 2×. Both reruns cover
the full gallery. Both measurements
compare the original PNGs on the same platform and build. Only changed
files have individual entries. The full list of image pairs stays local.

The normal gallery uses local time. Hidden macOS captures and browser
previews with `referenceTime=1` use noon in the TimeField examples, matching
the pinned fixture. Both native and browser runs now repeat exactly,
including Time Field and the formerly unstable left edge of the disabled
Color Area. No tolerance is applied.
