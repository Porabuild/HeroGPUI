# Pixel comparison on macOS and web

Run on 2026-12-12 against HeroUI React and styles 3.2.7. The local web
artifact key was `92c59ecd0ca1219c`. The [browser run](wasm-smoke.json)
and [headless interaction sweep](interaction-sweep.json) record separate
functional checks. This diagnostic run does not grant visual sign-off.

## Coverage and method

- 68 components, 815 gallery examples in light and dark. Each of the
  1,630 comparisons used the full 2048 × 1362 RGB image at 2×. The hidden
  macOS window used GPUI Metal readback with a fresh root and reduced
  motion. Chrome used the local WASM gallery with Metal and its normal
  animation clock. See the [capture commands](../../../.shots/native_capture.md).
- 699 pinned React demos and three repository fixtures per theme, rendered
  locally with the bundled fonts. The capture harness used the full viewport
  without a documentation strip. External image loads were blocked. The
  local demo archive lacked four Kbd examples covering navigation keys,
  inline usage, instructional text and special keys.
- 580 gallery headings per theme had an upstream candidate or a matching
  fixture. The other 235 had no direct match in this comparison. A matching
  heading can still have different data, arrangement or controls. For
  controlled comparisons use the [three fixtures](../fixtures.md).
- Each pixel contributes the maximum absolute difference among its R, G
  and B channels, on a scale of 0 to 255. No alignment or resizing was
  applied. Desktop versus web uses every pixel. For the gallery versus
  React metric, only exact unchanged gallery background pixels were
  replaced with the solid stage color. Raw differences retain the grid.

## Findings

58 desktop and web pairs were identical. 1,089 pairs had the same content
bounds using a difference greater than 5 against the blank stage. The median
pair had 1,783 pixels with a channel difference greater than 32. Across the
1,628 pairs common to the intermediate and final runs, summed maximum
channel error fell from 790,057,694 to 525,028,016 (33.5%). The intermediate
run already used the shared font files. Content changes and capture timing
also affect this number.

The default Button occupied 180 × 72 pixels across all three renderers.
The default Color Area matched exactly between desktop and web in both
themes. Disabled Color Area still differed, particularly in the lower
part of the translucent gradient. Text rasterization and wrapping remain
visible in Typography, Date Field and Scroll Shadow. No full gallery
image matched its React candidate exactly after grid normalization.

## Input and animation samples

One Usage example per component and theme yielded 136 sequences per
renderer. The comparisons covered rest and seven input samples, with a
separate baseline after keyboard input. Each cell below counts sequences
where at least one RGB channel changed by more than 8 from the baseline.

| Sample | macOS | WASM | React |
| --- | ---: | ---: | ---: |
| Tab | 102 | 88 | 110 |
| Hover | 41 | 51 | 40 |
| Press | 85 | 99 | 91 |
| Held | 84 | 95 | 90 |
| Release | 98 | 100 | 103 |
| Settled | 97 | 99 | 103 |
| Exit and Escape | 69 | 97 | 104 |

The press and hold frames differed in 62, 55 and 38 sequences respectively.
Release and settled frames differed in 76, 65 and 37. These two comparisons
count any RGB change. A probe may miss its control, target a static example
or catch unrelated motion. Browser input and native dispatch run on separate
clocks. Delayed native sequences were repeated in small batches, retaining
the run with the shorter maximum press and release capture time. These
samples cannot establish frame-by-frame equivalence.

The local viewer at `target/pixel/index.html` and measurement files
`latest.jsonl`, `probes.jsonl` and `fixture-results.json` are build outputs
in the review workspace. They are outside version control and will be
removed by a clean build-directory purge.
