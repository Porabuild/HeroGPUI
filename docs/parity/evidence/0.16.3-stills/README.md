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

## Segmented fields and color sliders

[Follow-up measurements](fields-and-sliders.json) compare the development
build at `f4c2923a` and the next field and slider changes using the same
reference PNGs. Group totals sum full-frame absolute RGB error across both
themes. Reference totals include only candidate pairs. The native vs web
totals include all examples of that component. Samples retain all three
hashes and measurements for each side.

The date and time segment groups now inherit the parent font and align
with the tagged example's 14px text and 20px line boxes. For Granularity,
change day to minute, edit a value, then switch back. Check the tooltip and
the individually keyed precision examples too. Zoned times still need a
like-for-like fixture. The ColorSlider examples align more closely with
upstream, but cross-platform error increased. Inspect the vertical and HSL
lightness ramps before accepting that change.

## Button motion

[Frame measurements](button-traces.json) use the 3.2.7 Basic demo, Button
Usage on the two ports, and an 800 × 180 point stage at 2×. The native trace
defines the input steps and times for all three surfaces. To reproduce the
native light run, use the [capture driver](../../../../.shots/native_capture.md).

```sh
python3 .shots/native_capture.py --page Button --section Usage --preview component \
  --window-size 800x180 --motion full --frames --fps 60 --settle-ms 140 \
  --input 'move:400,90 wait:130 down:400,90 wait:260 up:400,90 wait:260 move:-1,-1 exit' \
  --out-template target/button-full60.png
```

The browser experiment froze CSS playback after boot, advanced active
transitions by elapsed time, and stepped the gallery's animation callbacks
and performance clock to each native frame. This measures interpolation,
not playback speed. The browser experiment is exploratory. The Web Animations
timeline and GPUI dispatcher are different clocks. Each comparison uses
unmodified, full PNGs. The additional fill probe uses a physical pixel within
the button clear of the label. It cannot describe the rest of the button.

The original WASM hover stayed on after pointer exit. The browser regression
test reproduced that on the original gallery copy and passed after the host
fix. Normal motion now tracks the native fill at the probe. Pressed glyphs
and fractional edge coverage differ from the CSS transform. Reversals differ
in timing, and the browser's reduced motion preference did not suppress the
WASM animation in this run. These traces remain open.

## What to check next

Use the full comparison report to order the next pass by `nativeWeb.absoluteError`.
The largest differences in the first run included DateField Granularity,
Toast Setup and Typography Scale.

- Toast Setup includes a code sample. Check mono advances and line positions
  before changing toast placement or timing.
- For Typography Scale and Card With Images, the reference scroll height
  exceeds the viewport. Compare the lower rows after scrolling. Check the
  image load state separately because remote requests are blocked.

The `avatar/fallback` and `dropdown/custom-trigger` references wait for the
tagged delayed fallback. A still captured before that delay is a different
state. The static pass does not exercise a successful remote image load.
