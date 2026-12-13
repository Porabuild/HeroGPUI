# Initial 0.16.3 still comparisons

[Measurements](measurements.json) compare light-theme captures from the saved
0.16.2 run and the development build against the same tagged source. The
captures use the hidden GPUI Metal window and Chrome Metal at 1024 × 681
points, 2×. To reproduce, run the [offline comparison](../../fixtures.md#offline-comparison-of-the-tagged-gallery)
with a separate pair of native and web output directories per version.
Use the same upstream directory for both comparisons. Each entry includes
the SHA-256 of the original PNGs. The checked-in report contains hashes and
measurements only. Capture files remain local.

The error sums absolute RGB channel differences over the full, unmodified
viewport. It includes the gallery dot pattern. Changing which content is shown
can reduce that error without making the shared renderer more accurate.

- Typography Usage and Prose retain the visible line breaks at this width.
  Glyph rasterization still differs. Scale extends below the viewport and
  needs another comparison after scrolling.
- Color Area now exposes space and axis controls. In the Color Space & Channels
  preview, select RGB and drag the plane. The defaults should be Blue and Green
  and the readout should follow the pointer.
- The Sizes picker should fit every XL swatch on its own size row when the
  viewport is wide enough. In Controlled, inspect physical pixel (772, 640)
  inside the selected rose, away from its checkmark. A selection shadow on
  top of the fill darkened it. The expected color is #F43F5E.
- Chip Variants now shows the size and color matrix. Inspect the icon paths,
  text and narrow scrolling separately.

These comparisons cover visible resting content. States, motion, other
viewports and remaining glyph differences still require review.

## What to check next

Use the full comparison report to order the next pass by `nativeWeb.absoluteError`.
The largest differences in the first run included DateField Granularity,
Toast Setup and Typography Scale.

- DateField Granularity is a composition mismatch. The tagged demo has one
  Appointment Date field beside a granularity selector and help tooltip.
  The gallery displays several precision levels and a separate twelve-hour
  example. Keep the individually keyed field examples reachable when restoring
  the selector. Test changes between day and time precision and edited values.
- Toast Setup includes a code sample. Check mono advances and line positions
  before changing toast placement or timing.
- For Typography Scale and Card With Images, the reference scroll height
  exceeds the viewport. Compare the lower rows after scrolling. Check the
  image load state separately because remote requests are blocked.

The `avatar/fallback` and `dropdown/custom-trigger` references wait for the
tagged delayed fallback. A still captured before that delay is a different
state. The static pass does not exercise a successful remote image load.
