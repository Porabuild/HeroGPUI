# Visual follow-up to v0.16.1

These local measurements cover changes after the [release](https://github.com/Porabuild/HeroGPUI/releases/tag/v0.16.1).
The [earlier comparison](pixel-review-2026-12-12.md) describes the baseline.
The [interaction sweep](interaction-sweep.json) and [browser smoke test](wasm-smoke.json)
cover functional checks separately.

## Stills

The follow-up rerendered ColorArea and ScrollShadow in light and dark at
1024 × 681 points, 2×. All other stills in the local viewer use the earlier
captures. Each pixel contributes its largest absolute RGB channel difference.
The table sums those differences across both themes. Comparisons to the
pinned HeroUI 3.2.7 build remove the gallery grid only where the gallery
pixel is unchanged from the empty stage. No image was aligned or rescaled.

| Example | Pair | Earlier sum | Follow-up sum |
| --- | --- | ---: | ---: |
| ColorArea disabled | macOS / web | 7,216,382 | 0 |
| ColorArea disabled | macOS / HeroUI | 12,459,169 | 680,895 |
| ColorArea disabled | web / HeroUI | 14,701,898 | 680,895 |
| ScrollShadow usage | macOS / web | 6,186,109 | 5,390,662 |
| ScrollShadow usage | macOS / HeroUI | 28,490,276 | 5,395,854 |
| ScrollShadow usage | web / HeroUI | 29,631,572 | 7,976,595 |

Disabled ColorArea now applies opacity to a single composited plane. The
neutral end of the saturation axis no longer leaks the hue underneath.
The two GPUI captures agree exactly for this example. The HeroUI comparison
still includes translucent stage details and differences at rounded edges.

ScrollShadow schedules a redraw when layout first reveals overflow. Its
usage example moves padding into the scrollport and uses 16px body text
with 24px leading. The web gallery uses a static instance of Inter at
optical size 16 for this copy. The same words wrap on each line in this
example. Differences in glyph shape, weight and baseline remain visible.

## Reference coverage

Recovering the four keyboard sources from the pinned tag increased the
number of heading or fixture matches to 584. Another 51 examples use custom
resting compositions built locally with the pinned React package. That
leaves 180 gallery examples without a paired reference. A heading match
alone does not establish equivalent state, content or behavior. External
image requests were blocked.

## Animation traces

The [Metal trace driver](../../../.shots/native_capture.md) captured one
example per component in both themes. Each run moved the pointer to the
target, pressed, held and released. The local frame viewer pairs 2,837
driver draws with 1,503 WebAssembly and 1,321 React compositor frames
across 136 runs. Each comparison uses the latest available browser image
at the corresponding elapsed time within that input phase. If no image is
available yet, it uses the earliest one. Timestamps include readback cost.
The viewer reports frame age and raw pixel differences.

Chrome can skip frames or hold a static image. In 27 React runs only one
frame was recorded. Some targets may not react to the probe. These traces
do not establish identical timing, complete state coverage or visual
sign-off. The images, raw measurements and viewers remain local under
`target/pixel/`. Running Cargo clean removes those artifacts.
