# Visual review for the proposed 0.16.2 release

The release remains open. The comparison targets HeroUI 3.2.7 and follows
the [first pass](pixel-review-2026-12-12.md) and [gradient and scroll fixes](pixel-follow-up-2026-12-12.md).
The [coverage report](../coverage-report.md) tracks formal specimen reviews.

## Method

The stills compare a hidden macOS gallery window and Chrome Metal at
1024 × 681 points and 2× scale. Both use the same Rust examples, fonts,
theme and reduced-motion settings. The native idle path moves the pointer
outside the component before capture. This removes accidental hover on
the table row underneath the desktop cursor.

For each pixel, take the largest absolute difference among its RGB
channels, then sum over the image and both themes. Lower is closer.
The desktop and web comparison includes every pixel. For HeroUI, replace
only pixels identical to the unoccupied GPUI stage with the reference
background. Translucent edges can still reveal the grid. No alignment,
rescaling or text mask was applied. The local before and after measurements keep
the same reference pairs, excluding newly added comparisons.


The gallery uses a separate semibold face with shortened advances for
tight headings. This approximates CSS tracking. Kerning, ligatures and
rasterization can still differ. The body and heading subsets are generated
by the font subsetting script. Time formatting now follows browser language
preferences. A browser language and the macOS regional setting may differ.

## Observations

* Full-width toggle groups previously left their icon controls square inside
  wider slots. The fixed row has continuous backgrounds and accepts presses
  near the end of each slot. The bold icon still differs in stroke weight.
* TimeField renders segmented monospaced text with accessible increase and
  decrease controls. The corresponding React composition lacks the steppers.
  Removing them would change pointer and accessibility behavior.
* ColorArea's color-space example shows two planes in the gallery. The React
  demo also has selectors. The two images cannot isolate a paint difference.
* Some gallery sections share a heading with a demo but use different
  labels, data or layouts. Supplemental React compositions exercise the
  pinned library with port-specific content. Neither label matching nor a
  locally written fixture establishes direct upstream equivalence.

## Motion and test scope

The motion traces use a representative example in each theme, captured
before the final full-width toggle fix. Each input phase starts on the first
requested native draw and at input dispatch in Chrome. Comparison holds
the last available browser frame until the next one arrives. The driver
can request every native draw in its sequence, but compositor capture may
skip frames. Some React traces have a single image. Timing includes
capture overhead and cannot measure normal rendering performance.

The separate state probes sample rest, Tab, hover, down, held, release,
settled and exit with Escape. A point can miss a control. The
[interaction sweep](interaction-sweep.json) and [web checks](wasm-smoke.json)
measure behavior and rendering availability. The CI pixel checks exercise
selected geometry, labels, scroll fades and disabled gradients in both
themes. These checks leave full visual equivalence unresolved.
