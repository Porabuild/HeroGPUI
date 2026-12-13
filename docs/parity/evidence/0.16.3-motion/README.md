# 0.16.3 development motion review

[Replays](replays.json) records measured differences. Each record is an
individual pointer sequence, editing sequence or animation loop in the named section.
For Spinner, Skeleton, indeterminate Progress Bar and Progress Circle, the final browser
sample records the CSS animation name, elapsed time, duration and delay.
These samples span at least one cycle and all three surfaces changed.
This alone does not establish matching phases or easing.
The names describe the intended action. For example, a dismissal attempt
does not establish that the popup actually closed. These pointer traces include
the Tag Group focus and Date Range Picker layout fixes. The historical foreground check in foreground.json predates the layout change. The input coordinates are logical points.
Image bounds are physical pixels.

See the sequence keys and frame counts in the replay file. The collection
includes pointer probes, text editing and continuous loops.
The additional 28 pointer probes use Usage in light mode at 60 Hz.
Thirteen stayed static on all three surfaces, including Typography and
Avatar. Label & Messages and Table changed only in the tagged demo.
Inspect the down targets and the actual compositions before drawing a
conclusion about a control. For example, a pointer landing on the Form
container says nothing about its submit action. The Progress Bar trace
spans 2,000 ms of a 1,500 ms cycle at 560 × 320. Coverage of a family
leaves its other variants, states and transition paths open.

Use the [pointer replay instructions](../../fixtures.md#replay-pointer-transitions)
with `--plain-stage`, the recorded viewport, input, motion, theme, frame rate and 260 ms
settle time. Use the gallery title from the catalog for `--page`. The CLI
expects `--motion reduce` for a reduced-motion replay. Use one fresh output
directory per sequence.

For the four full-motion loops, also use `--sync-loop` during replay.
[Loop timing](loop-clock.json) compares the same native frames with
browser captures taken before and after synchronizing the start. The
original web preview was already moving during the 460 ms warm-up.
Chrome could also present a frame from before the CSS animation reset.
Starting both at zero raised exact native/web matches from 8 to 115 of
145 Skeleton frames and from 0 to 46 of 85 Progress Circle frames.
This baseline predates the Skeleton layout fixes below.
Replaying the same native sequences in fresh browser sessions produced
identical comparison files for all four loops. The 418 browser frames on
each surface repeated exactly. This checks the replay clock and browser
output only. The repeat reused the original native frames.

Progress Bar `centerLine` records elapsed microseconds, then the native,
original web, synchronized web and synchronized HeroUI fill spans in
that order. Inspect physical y = 344 from x = 304 through 815 on the
560 × 320 light stage at 2×. Each span is relative to 304, excludes
its right endpoint and covers pixels with blue minus red over 128.
A null span has no such pixels. Native and web agreed on the span in
4 of 121 frames before synchronization and 121 after. Native and HeroUI
agreed in 105. All full-frame comparisons retain text and edge pixels.

- Each change index is the zero-based first frame whose PNG hash differs
  from the preceding frame. A hash change can include a cursor or background
  effect. It gives no information about missed real-time frames.
- `sequenceSha256` hashes the concatenation of the binary SHA-256 digests of
  all PNGs in frame order. `clockSha256` hashes the compact UTF-8 JSON encoding
  of the plan's frame array with no spaces or trailing newline.
- Each peak is the first frame with the largest sum of absolute RGB
  differences for that pair. Raw comparisons include every pixel on the
  solid stage. No antialiasing tolerance or text mask is applied.
- All replays use the same local WASM and JS bytes. Each replay retains its
  input hash. The local build skipped wasm-opt.
- Browser `timerCallbacksByFrame` entries give the zero-based frame index
  and number of delivered callbacks. A wakeup can check a released control
  without changing its value. Use the images to confirm actual changes.

### Skeleton layout and loop timing

[Skeleton measurements](skeleton-layout.json) compare the previous gallery
with the rebuilt examples. Use the plain stage at 2×, both themes and the
tagged demos named in the file. For Usage, the tagged fixture has no
matching shadow rule for `shadow-panel`. Drawing a shadow on the transparent
wrapper darkened the light gap at physical (1032, 749) from RGB 245 to 208
on the 1024 × 681 stage. The regression check samples the cover, this gap,
the three Grid cells and the transparent gutters in both grid examples.
The single shimmer now crosses the group once over stationary children.

Across the seven paired examples, each renderer matched six of fourteen
stills at each width. Total absolute RGB error against HeroUI fell by more
than 98% on each renderer at each width. The native/web error rose from
210,587 to 276,490 at each width, all in the Animation Types captions.
Changed rows at 2× are 503–522 at 1024 points, and 46–65, 463–481 and
879–897 at 360 points, inclusive. The 12 px text uses a 16 px line box.
At the wide width, light caption ink spans rows 503–522 on macOS, 504–521
in WASM and 502–521 in Chrome rendering the React example. Preserve the
shared CSS metrics and compare shaping and glyph placement in the pinned
text backends before attempting a platform-specific offset.

For `animationTypeBreakpoints`, capture Animation Types with reduced
motion at 639, 640, 641, 1023, 1024 and 1025 points wide by 681 high.
Use 2× with the plain stage. On each renderer, mark pixels where any RGB
channel differs by more than two from the top-left pixel. Take contiguous
occupied rows taller than 100 physical pixels and measure horizontal spans
at their midpoints. All three 160-pixel-tall blocks share the same bounds
on all three renderers, with one, two and three columns at the expected
breakpoints. The threshold is solely for locating the blocks. Full-frame
pixel counts retain every difference.

Replay Usage at 512 × 360, light theme, 2× and 60 Hz with
`move:-1,-1 exit wait:2100` and `--sync-loop`. Both builds used identical
HeroUI frames. In that earlier build, native and web agreed on 143 of 145
frames. Only two frames per renderer matched HeroUI exactly. GPUI inset
the moving band by the corner radius. The follow-up below replaces the
inset and checks the travel distance.

The separate `loopChecks` use 420 × 240 at 2×, 260 ms settle and the
recorded input for each story. Run each theme at 60 and 120 Hz with
full motion and `--sync-loop`, then at 60 Hz with reduced motion and
without synchronization. Join the two full-motion traces by exact
`elapsed_us` within each renderer. All 828 common timestamps matched
in decoded RGB on each renderer. This tests sampling consistency. It
does not measure display refresh, dropped frames or agreement between
renderers. Both ports stayed still under reduced motion. The tagged
Skeleton produced 121 distinct frames per theme even in this mode.
Keep the accessible static behavior pending review of that difference.

### Skeleton shimmer and static captions

[Shimmer comparisons](skeleton-shimmer.json) retain each frame sequence
as a SHA-256 of the ordered binary PNG digests. Each comparison includes
all RGB channels. The PNG hashes check repeatability within each renderer.
The cross-renderer counts compare decoded pixels without tolerances.
Reproduce Usage with the current gallery and local WASM build, the
reference dependencies in [fixtures](../../fixtures.md) and Pillow.

```sh
python3 .shots/native_capture.py --skip-build --plain-stage --page Skeleton \
  --section Usage --preview component --window-size 360x240 --theme dark \
  --motion full --input 'move:-1,-1 exit wait:2100' --settle-ms 260 \
  --frames --fps 120 --ack-timeout-ms 90000 --out-template target/check.png
python3 .shots/reference/replay.py target/check.png target/check-trace --sync-loop
python3 .shots/reference/check_skeleton_motion.py target/check.png target/check-trace
```

Use fresh output paths for each row of `recordings`. Repeat at 60 Hz and
in light mode. Use 180 × 640 for Animation Types to fit the frame buffer
limit. The additional wide Usage recordings use 512 × 360 at 60 Hz.
For reduced motion omit `--sync-loop`. The tagged CSS continues to animate
while both ports stay still. Leave this difference open. A fixed-clock
replay does not measure display performance.

The pinned `skeleton.css` applies a static −100% translation alongside
the 200% keyframe in the shared theme. The highlight travels two widths
in two seconds. `earlier.before-*` shows the inset gap. Removing just
the inset (`after-*`) exposed the three-width sweep. Compare the temporal
centroids of red intensity in five eight-pixel strips across the cover
with the expected times in milliseconds, 500 + 1000 × x / 436, where x
is the physical strip center. Each current crossing falls within one
frame of the target. The largest timing error was 1.30 ms rounded up.
The raw RGB totals still include the edge differences. For Animation
Types, compare the Pulse and None blocks at physical (180, 616) and
(180, 1032) every 250 ms from zero through two seconds. Both ports
matched each other at these samples. Pulse returned to its starting
color after a symmetric fade. None stayed still. For example, in dark
mode the tagged Pulse reached RGB (17, 17, 19) at one second and both
ports reached (17, 18, 19).

For Single Shimmer the children share the parent's clock and position.
Compare `grouptrial-*` (ordinary band), `group-*` (bright gutters) and
`color-*` (varying RGB stops) with the current alpha gradient. The
intermediate bright-gutter version had lower total light-mode error but
lacked the correct dark backdrop and produced a seam at fractional
boundaries. GPUI 0.3.0's Metal shader mixes the default stops directly.
The WGPU shader applies conversion functions around the mix. Both dither
gradients. See `prepare_background` and the following gradient code in
`gpui_platform_apple/src/shaders.metal` and `gpui_renderer_wgpu/src/shaders.wgsl`.
Holding RGB constant reduces drift between the two ports. The overlay
approximation assumes the theme background and solid child fills. A
custom backdrop, antialiased corners and the browser's blend and dither
can still differ. Inspect the left rounded edge at 500 ms in dark mode.

For Text Content use `--text-content-initial` on the checker. The
`textContentInitial` entries compare all pixels at time zero at both
rates, plus the frozen 360 × 640 and 1024 × 681 stills. The five lines
occupy 6, 5, 4, 6 and 3 sixths of a centered column capped at 448 points.
Only these initial layouts are verified. Later frames retain their own
measurements. The stills also include the local Loading example, which
has no tagged comparison.

For `accessibility`, inspect AXStaticText values on macOS and StaticText
names in Chrome at 1024 × 681 in each motion preference. The intermediate
build omitted the captions. Both ports now expose Shimmer, Pulse and
None in order without focusing them. Decorative previews add no caption.
The browser's IME textbox now has a name even on an empty first tree.
This checks the exposed trees. Spoken output and caption rasterization
remain separate review items.

### Number Field repeat

Capturing frames previously allowed real time to advance the repeat timer
between screenshots. In one short-press replay the web field went from
1024 to 1031 while the native field stopped at 1025. Both browser targets
now advance delayed callbacks from their own deadlines. The web GPUI
dispatcher also uses zero-delay wakeups to resume a waiting future.

The two 60 Hz traces request 80 and 680 ms waits. Input events occupy
frames too. The actual down and up frames are 8 and 14 for the short
press and 8 and 50 for the hold, giving 100 and 700 ms between events.
All three surfaces end at 1025 for the short press. For the hold, the
captured values agree at frames 32, 36, 40, 43, 47 and 50, from 1026
through 1031. The last frame still shows 1031 after release.

[Number formatting measurements](number-grouping.json) compare the
original ungrouped text with the default decimal formatter. All three
surfaces now show the thousands separator, including during the hold.
The narrow image error decreased and the wide image error increased.
The glyphs still have different widths and positions. The two builds
differ in the listed Number Field images only for the plain 2× still runs.

## Responsive fields and Clear search

[Input layout measurements](input-layout.json) start at the grouped build
above and compare it with the first responsive input build. Both are
historical snapshots. Compare each named build by its own hashes. Match
the same tagged demo and theme and sum absolute RGB differences over
the entire plain 2× frame. The Usage records give the two values in
chronological order. The totals include all changed examples with a
candidate for that pairing, even when the demo content differs.

At 360 points, Chrome moved closer to HeroUI on all eight Usage examples
in both themes. Across all 222 changed frames with tagged counterparts,
Chrome improved on 69 and regressed on 153. The largest increases include
Surface with Form Components and Text Area Rows and Resizing. The gallery
showed a prefilled biography where the tagged examples showed placeholders.
Increasing the font size also increased differences between native and
web text, including in examples where both moved closer to the reference.
At 1024 points, total error against HeroUI fell on both platforms.
These measurements do not clear the visual gate.

To reproduce the Clear action, open Search Field Usage at the recorded
widths, enter `AxTest`, activate the named Clear search button, then
insert `New`. The field must be empty after the action, the button must
disappear, and the next edit must contain only `New`. Check the active
textarea in Chrome and invoke AXPress in the native tree. The foreground
800-point macOS run also verified that Search retained focus through the
action. The background runs check values and actions only. This exercise
does not test screen-reader speech.

## TextArea height, resize and focus

[TextArea measurements](textarea-resize.json) compare the responsive
input build above with the build using the tagged field layouts and the
resize grip. Every changed plain 2× frame is listed, including those
without a direct reference. Each error pair is in chronological order.
For increases, the report includes the physical rectangle containing all
changed gallery pixels between builds, with exclusive right and bottom
edges. The figures include the entire frame.

To reproduce, open Text Area Full Width on a fresh light stage at height
640. Test widths 360, 639, 640, 641 and 1024. Drag from six points inside
the bottom right corner down 50 points, release, then click the field and
type `Test`. Check the initial, dragged and edited heights in both
accessibility trees. The input stays empty during the drag and holds the
new value afterward. An omitted row count gives two lines in the pinned
browser implementation. The original port reserved 76 points even at a
width of 639, where the reference uses 64. The tagged field itself is 400 points
wide even at 360. Its grip falls beyond the viewport and the same pointer
input leaves it at 64 points. The port caps the width to the viewport so
the grip stays reachable. This mobile layout difference is open for
release review. At the other four widths the tagged drag also adds 50
points. The tagged wrapper measures 6.5 points taller than the textarea,
which accounts for the vertical offset when centering this fixture.

For the 60 Hz resize replay, use the recorded 800 × 360 viewport. The old
driver set the pressed button mask but reported no button on drag. Blink
left the textarea at 56 points. Sending the left button on drag moves all
three surfaces from 56 to 66, 86 and 106 points on frames 9, 13 and 17.
Measure the continuous field fill through physical x = 920, taking the
pixel at y = 360 as the fill sample. The reference starts six physical
pixels higher. Both port surfaces still expand with long content and do
not provide the browser's inner scrollbar.

All five wide increases against HeroUI are confined to the new 16 × 16
physical pixel grip marks. Input Group With TextArea uses a different
composition and its tagged prompt disables resizing. Text Field TextArea
had a different label and description in this build. The next comparison
uses the tagged copy. Text Area Usage in dark mode still
has a grip position and color difference. At the narrow size, Text Field
TextArea also has a larger native versus browser difference. These cases
remain open.

[Active window checks](active-window.json) from the first Tabs and field
build repeat Tab, arrows, Space and
Enter on Tag Group and List Box and record the focused native element.
For Rows and Resizing, click the Short feedback label, type `Notes`,
then Tab and type `Details`. The tree exposes each value on the intended
field. The Sheet check follows focus from Open Sheet to Sheet Title and
back after Escape. Date Range Picker and Card record a press and release
without a crash. Empty focus results are observations only. The 1600 × 1304
window images include the title bar above the 800 × 620 point client.
The observations do not establish speech or rotor behavior.

## Tabs hit targets and focus

[Tabs and field measurements](tabs-and-fields.json) compare the TextArea
build with the updated gallery. At each width, 54 plain 2× frames with
tagged references changed across both themes. Against HeroUI, full-frame
absolute RGB error decreased in 38 and stayed equal in 16 on each platform.
Between the two port surfaces, error decreased in 12, stayed equal in 22
and increased in 20. The counts refer to total error. The number of pixels
that changed can increase even where total error falls.

The original 1024 × 501 Usage trace pressed at (432, 220). That point was on
Overview in HeroUI and Analytics in the port. The revised Usage example
divides the strip into equal targets. All three surfaces now retain
Overview at that coordinate. At 800 × 360, press Analytics at
(348, 150) and Overview at (238, 150). Compare frames 35 and 88 with
full and reduced motion. For the keyboard path, start at Overview, press
Right, Left and Tab. The selected tab follows the arrows and focus lands
in the Overview panel, exposed as AXGroup on macOS and tabpanel on web.
The tab list is named Options. The glyphs and indicator still differ.

## Field validation and editing

Tab through Password, Age, Email, Website and Phone in Input Types.
The foreground macOS and browser checks agree on the order. In Validation,
click the Username label and type `ab`, then `c`. Tab to Bio and type
`abc`, then `defghijklmnopqrst`. Chrome exposes invalid at two and three
characters respectively and clears it at three and twenty. In Controlled,
enter `anna` and `hi there`. The separate 60 Hz pointer and typing replays
use the recorded coordinates and require the expected input events in
both browsers. These replays cover simple text entry only.

For the 800 × 360 validation replay at 2×, sample physical pixel (542, 248)
for Username and (542, 460) for Bio. The intermediate build in
`ringBaseline` jumped to the final ring color on frames 23 and 60. With
the 150 ms transition, all three surfaces change on frames 24 through 32
and 61 through 69. Reduced motion changes immediately on frames 23 and 60.
In the first transition build the settled focus pixel was RGB (4, 133, 247) in HeroUI, (18, 139, 246) in
macOS and (15, 138, 246) in WASM. That build animated the tint and opacity
of a fixed-width band with a soft edge. Matching change frames does not
establish matching spread or color.

Both port surfaces reproduced every reduced-motion frame from the intermediate
build across these two editing sequences. Repeating the tagged capture changed
15 of 93 Validation frames and 12 of 57 Controlled frames. The reference
caret blinks and a dotted underline is visible in only one of the two
captures at Validation frame 71. The comparisons include these differences.

## Focus ring geometry and panel typography

[Ring and type measurements](ring-and-type.json) start at the transition
build above. The updated overlay draws a crisp rounded stroke and grows
it outward on focus. Its spread is quantized in eighths of a point to
limit the number of cached masks per size. Shadow-based fallbacks for
asymmetric corners still blur. The updated Tabs Usage panel sets the
gallery body family for regular 16px copy, including the static optical
size 16 instance on web.

Repeat both 93-frame Validation traces above. Compare frames 22–35 for
Username and 59–72 for Bio. All 56 RGB readings on each platform now
equal the corresponding HeroUI samples. For each trace the table gives
the percent decrease in summed absolute RGB error over all pixels and
frames. Each run uses its own tagged capture, including the blinking
caret and any spelling marks. The macOS to web comparison is independent
of both reference captures.

| Motion | macOS vs HeroUI | Web vs HeroUI | macOS vs web |
| --- | ---: | ---: | ---: |
| Full | 33.6% | 27.6% | 19.3% |
| Reduced | 32.2% | 26.7% | 21.3% |

The field and left-edge rectangles in the file are separate diagnostics,
in physical pixels with exclusive right and bottom edges. They overlap.
The two four-pixel-wide strips match across the port for all reduced
frames. Differences remain during the full transition and against HeroUI.
Passing the single-pixel probes does not clear the full ring or field.

Across all plain 2× stills, the only changed sections at either width were
Tabs Usage and Input OTP Filled & Active, in both themes. The latter has no
direct tagged counterpart. For Tabs, group consecutive rows of non-stage
pixels at least nine physical pixels high. Take the bounding rectangle of
each group. At 1024 points the web panel line narrowed from 706 to 699
physical pixels, matching macOS and HeroUI. At 360 the web first line
narrowed from 582 to 576, matching HeroUI. Native dark text spans 577.
Both port baselines still place the first ink row one physical pixel below
HeroUI. The narrow final line also differs in width by a pixel.

## Input OTP edit path before platform input support

The two 800 × 360 Input OTP Usage replays click (286, 190), enter `123`,
wait 300 ms, then enter `456`. Both browsers report all six input events.
In the ring and type build the web preview stays empty, while macOS and
the tagged demo show 123 and then 123456. Compare frames 23 and 42.
A separate Chrome check starting with direct insertion of 123 followed
by physical key events for 456 exposes only 456 in the Verify account
control. The hidden browser text area still contains 123. The direct
insertion path is a measured gap even though the browser dispatched
input events.

## Input OTP after platform input support

[Input OTP editing measurements](otp-editing.json) compare WASM input
keys `62bf85e3ae13da5b` and `e8adb2f444ee98e8`. Repeat the sequence above
at 60 Hz with full and reduced motion. In both modes all three surfaces
show 123 in frame 23 and 123456 in frame 62. The fourth slot receives
focus after the first insertion. Over 68 full-motion frames, absolute RGB
error against the tagged demo fell from 486,582,320 to 99,564,208 on web
and from 536,007,551 to 70,522,710 on macOS. The two port renderers still
differ in glyphs, including the weight of the Resend link.

In Chrome, use direct text insertion for 123 and physical keys for 456.
The accessible textbox reports 123456. Backspace and insert 12 together.
The textbox correctly stops at 123451, but the platform's hidden text
area holds 1234512 until the next Backspace. The subsequent steps in the
record include clicks on either side of the separator, arrow navigation,
composition and commit. The mirror discrepancy remains open.

Only the 24 Input OTP stills changed at each width. Removing the empty
layout item moves the slots into alignment with the row. Of 20 paired
images, error against the tagged demo increased for eight at 1024 points
and seven at 360 on each renderer. On Complete, for instance, shows
explanatory text in the gallery where the tagged example has a label,
separator and Verify Code button. In Surface and With Validation also
use different compositions. For the two Usage themes the total difference
between renderers increased by 570,146 at each width, even though both
renderers moved closer to the tagged example. Keep these cases open.

## Accessible names and linear tracks

[Name and pixel comparisons](accessible-names.json) use the same isolated
preview procedure as the accessibility review below. Compare the earlier
WASM input key `e8adb2f444ee98e8` with `b9920e6d12fb95a7`. In 78 changed
section and role pairs, macOS and Chrome now expose the same sets of
names, including 111 previously unnamed nodes per platform. These
include 42 radio groups, 23 tab lists, 16 list boxes, 12 toolbars,
nine meters and nine progress bars. Compare the labels of the groups
separately from those of their children. Tests in `a11y_deep.rs` cover
both visible and accessible-only names. Grid, tree and dialog naming,
among other roles, still needs review.

At each tested width, all 16 changed stills have lower absolute RGB
error against the tagged demo on both surfaces. Restoring the labels
and values in Sizes and Colors exposes text differences between macOS
and web in eight formerly identical pairs. The unlabeled examples now
preserve the empty first row's 4px grid gap. Without the gap the centered
tracks were two points too high. The test
`unlabeled_tracks_keep_the_empty_grid_row_gap` checks a total height
of 12 points. The two port renderers match for both unlabeled tracks,
but in light mode 26 edge pixels per capture still differ from HeroUI.

## Still images

[Release example review](release-examples.json) records the two equivalent
client imports and four distinct release compositions. The image hashes for
the imports are those of the named client exports. The initial comparison lacked
counterparts for the four distinct examples.

[Release compositions and scrolling](release-and-scroll.json) adds paired
captures for Button Outline Variant, Chip Vibrant Palette, List Box Scrollbar
Modes and Date Range Picker Input Container. It also covers changes to
Calendar, Range Calendar and Scroll Shadow. The three successive builds
record 24, 56 and 8 full-frame comparisons across 77 unique combinations.
When a key repeats, the later run supersedes the earlier one. Each `before`
is the original tagged comparison if one existed. All measurements use the
solid stage, reduced motion and 2× pixels. The runs predate the keyboard
fixes. They retain discrepancies, including text and image fallbacks.

The interaction records use the light theme at 1024 × 681. Tab, Shift+Tab
and Space followed the same Outline Variant sequence on all three surfaces.
On macOS, editing the start hour left the end hour unchanged. Escape returned
from the calendar to End Date. The native list exposed unnamed static text
for focus in this sample. On web the subsequent build exposed Fox as selected
and focused, preserved separate start and end groups, and updated both scroll
captions without an extra wheel event. Its open calendar still reported the
keyboard proxy. A later focused Rust regression covers the calendar grid and
header focus handles. The browser recording predates that correction.

[Choices, overlays and lists](choices-overlays-and-lists.json) covers three
successive builds with 80, 24 and 44 captures per port. Keeping the last
measurement per case leaves 128 combinations. Four Variable Row Heights
captures compare the ports only. Across the other 124, total absolute error
against the tagged images fell from 2,207,529,240 to 428,756,439 on macOS
and from 2,164,874,697 to 502,810,716 on web. Between ports it rose from
82,726,207 to 159,334,349. Restoring missing copy also exposes differences
in text rendering and wrapping. None of the 124 native frames matched exactly.

The new browser recording follows the edited Start Date through End Date
into the February 2026 calendar and back to End Date on Escape. The overlay
recordings exercise both controlled triggers. Escape returns focus from
Modal, Drawer and Sheet. Alert Dialog stays open on Escape and returns focus
after Tab and Space activate Cancel. The List Box recordings retain the
browser's reported selection flags, including implicit focus selection.

[Full-frame comparisons](stills.json) cover reduced motion in both themes
at 1024 × 681 and 360 × 640 points at 2×. Follow the [capture instructions](../../fixtures.md)
at each size. The comparison digest identifies the local output of
`compare.py`. Each reference pair is a candidate. Some show different data,
labels, icons or controls. The numbers include all background pixels and
cannot establish equivalent layout by themselves. Repeat both captures
without `--plain-stage` for the dotted `productionStage` measurements.

[Reference review](reference-review.json) repeats the tagged captures
with image-load observations and measures the [supplemental examples](../../fixtures.md#supplemental-gallery-compositions)
separately. Each comparison reuses the same solid-stage captures at the
matching width. All previously paired tagged PNG hashes repeated. The
image review lists the affected gallery section, demo and theme. For
example, Disclosure Usage displays the QR image fallback in the offline
reference. Its screenshot cannot establish parity with a loaded QR code.
The supplemental count covers initial compositions only. It excludes
unpaired sections and does not change any tagged result. The fixture digest
is SHA-256 over Python's `json.dumps(manifest["demos"], sort_keys=True)`
encoded as UTF-8.

[Typography Scale](scale.json) compares the solid stage at 360 × 640
before and after preserving the metadata column and accounting for trailing
whitespace when wrapping headings. The first three H1 lines and first two
H3 lines have ink bounds relative to x = 384 through the right edge.
The H1 strips start at y = 40, 120 and 200 and span 80 pixels each. The H3
strips start at y = 662 and 726 and span 64 pixels each. Run
`.shots/visual_regression.py --narrow` on the captures to check the wrap.
The H3 sample now breaks after “your” on both platforms. In light mode the
sum of absolute RGB errors against HeroUI fell from 69,252,055 to 2,652,529
on macOS and from 66,336,084 to 5,599,422 in Chrome. The error between
macOS and Chrome increased from 3,748,259 to 4,043,503. Glyph edges and
spacing remain open.

To isolate the residual difference, compare the same H1 and H3 strips
with fixed font bytes and scale. Inspect glyph advances, positions and
line breaks before comparing alpha coverage of coincident glyphs. In
the pinned 0.3.0 sources, `gpui_platform_apple/src/text_system.rs` builds
Core Text lines. `gpui_platform_web/src/text_system.rs` delegates bundled
fonts to CosmicTextSystem and can use a canvas for fallback. A component
font setting cannot select a common rasterizer. Keep geometry fixes here
and propose a shared shaping and rasterization option upstream for the
remaining coverage differences. Repeat on each OS before attributing
individual differences to a platform. No text regions are excluded.

[Custom SVG progress rings](rings.json) compares the centered 264 × 56
physical pixel rectangle at both widths. The example now uses the same
28 point diameter with strokes of 2, 4 and 6 SVG units. The macOS and
Chrome rectangles match in both themes with and without dots. On the solid
stage, 711 pixels still differ from HeroUI in light mode and 770 in dark
mode. The test
`progress_circle_strokes_scale_with_the_view_box_and_keep_the_svg_dash_length`
covers radius, scaling and the dash fraction.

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

[Individual previews](individual-ax.json) compares tree presence in each
light, reduced-motion section. On macOS use the plain stage, reset per
section and query the window by PID until two consecutive trees agree.
Read AXExpanded as well as role, subrole and name. Exclude window buttons,
nodes without a subrole and unnamed AXGroup wrappers. On Chrome use
the regular stage and the same preview messages as below. Wait three
frame pairs before querying. Exclude ignored nodes, generic containers,
the page root, canvas, static text, inline text and gallery keyboard input.
Empty trees can be expected for decorative previews. Only Separator showed
different presence under these filters. Matching presence does not mean
that roles, names and values match.

Disclosure reports expansion in the AccessKit test and Chrome tree. The
macOS window returned no AXExpanded attribute for those buttons. The
pinned accesskit_macos 0.26.3 adapter does not forward this property.
Keep this separate from the missing native separator role.

Reproduce expansion with
`disclosure_buttons_report_live_expansion_without_marking_plain_buttons`,
then inspect AXExpanded before and after pressing the same trigger.
The pinned adapter's `src/node.rs` provides selection attributes but no
expansion selector. A fix needs the adapter to expose expanded state
only for expandable nodes and announce changes. Separately, AccessKit's
Splitter maps to an adjustable macOS splitter. Substituting it for a
static separator would misrepresent the control. Request a static role
and orientation mapping upstream, then retest the five missing previews
and verify that decorative rules stay silent in VoiceOver.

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
checks the password mirror and tree after text insertion. It verifies
Disclosure expansion by keyboard and the horizontal and vertical separator
roles, excluding decorative rules. AccessKit 0.24 has no static separator
role, so this native gap remains open. The first-example report retains each observed tree and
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

[Disclosure focus](disclosure-focus.json) records Tab, Space and Enter in
Usage with the light theme, reduced motion and an 800 × 620 point window.
The window-only image includes the title bar. Take the bounding rectangle
of pixels matching the sampled focus blue within the recorded strip.
Opening the panel previously stretched the ring from 422 to 1,208 physical
pixels. A click at x = 350 in a 400 point left-aligned heading also toggled
the panel outside the button. The heading now positions an inline button.
The ring stays 422 pixels wide in all three captures. AX reports the same
206 point button width while the panel button disappears and reappears.
The tests `disclosure_panel_does_not_enlarge_the_inline_trigger` and
`centered_disclosure_only_activates_inside_the_trigger` exercise the
click targets. The QR and icon composition and macOS expansion attribute
remain separate issues.

The corresponding Chrome probe sends a pointer click 15 points left of
the trigger, then two clicks at its live center. At both widths, the
outside click leaves the panel open. The first inside click closes it
and the second opens it. The reported trigger stays 206 points wide.
At 360 points in light mode, the new layout increases the macOS to Chrome
absolute RGB error from 848,724 to 1,009,112. Four text regions account
for 1,007,290 of the latter total. Their physical rectangles, using
exclusive right and bottom coordinates, are (181, 440, 495, 488),
(58, 549, 660, 636), (94, 659, 626, 705) and (190, 749, 530, 795).
The two paragraphs now wrap identically. Keep the full-frame comparison
open for the remaining letter and edge differences.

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

## Popover and Tag Group

[Panel and resting measurements](popover-layout.json) compare two stages
of the fix. The resting baseline is the preceding gallery build. The motion
baseline already has the centered triggers and the four-button grid. It
still adds an extra 12 points for the arrow and uses the default panel
width for Placement. Left and Right both flipped to the wrong side at
800 × 480. React Aria 3.53.1 uses the offset to place the panel edge and
the arrow size to constrain cross-axis alignment. The port now follows
that offset rule. The gallery uses the short labels' measured widths.

Replay the recorded actions in light mode at 60 Hz, viewport 800 × 480
at 2×. Frame 25 is the open sample and frame 78 follows the outside press.
The white panel detector and its thresholds are described in the JSON.
The last frame of each recording has no detected panel. Open body bounds
agree between native and WASM and differ from Chrome's HeroUI reference
by up to four physical pixels at the measured edges. The full-frame
comparison still counts the shadow, arrow, glyphs and background. The
corrected side placements uncover text in the middle of the grid, so
absolute native versus web error rose in those traces even though both
moved closer to HeroUI.

For the resting rows, use the light and dark plain-stage captures at
both widths, 2× and reduced motion. The numeric pair values are the
sums of absolute RGB channel differences. The frame hashes refer to
unaltered PNG files. Tag Group Disabled now has individual disabled tags
and a disabled key present in its list. The controlled selection and
validation example have separate state. The full-page macOS name checks
are distinct from isolated tree sampling. Button Disabled State required
a second isolated observation with a longer settle window. Its nodes were
identical on retry.

### Tag Group and Color Picker follow-up

[Focused measurements](tag-group-layout.json) compare the gallery at
3787c33e with the subsequent Tag Group and Color Picker fixes. The full
stills, accessibility sweep and animation replays above belong to the
earlier build. The focused runs identify their own binaries. No result
from the earlier build establishes a pass on the later build.

For the resting cases, use a plain stage at 2× with reduced motion in
both themes. The tagged Tag Group PNGs stay fixed between runs. Selection
Modes follows the initially unselected rows in the tagged demo. With
Error Message keeps the helper and error in separate padded lines. With
List Data, With Prefix and With Remove Button use the corresponding
member, category and framework data. The port uses initials for avatars
and local icons. Both ports moved closer to the reference in aggregate.
The larger examples also increased the total native versus web RGB
error. Check each pair separately.

The local Color Picker and Sidebar reference compositions changed.
For Color Picker, compare `before.sameFixture` with `after` to hold the
updated reference constant. At 360 × 640 the old panel flipped above its
trigger. An explicit 16px readout line height lets the 272px light panel
fit below. The Sidebar comparison measures a local ListBox composition.
Neither example has a corresponding tagged demo.

To reproduce the interaction checks, replay `macSteps[].request` on a
1024 × 681 light component preview. Use separate macOS windows for the
accessibility tree and hidden Metal frames. In Chrome, click the names
in `webSteps` after loading each section. Compare the group descriptions,
row names and enabled states, and the individual remove button names.
The first three steps toggle Laundry and restore the initial error.
The final removal retains the Team description on the empty group.
The Chrome tree reports selected rows. macOS returned no AXSelected
value for these rows. These checks do not establish VoiceOver speech.

The `expandedTargets` recordings use 720 × 480 at 2×. At 60 Hz, press
at (187, 193) and (187, 301), about nine points below the button centers.
These points are outside the 12px glyphs and inside the 24px targets.
The tagged browser delivered both pointer presses to buttons. In both
themes all three final frames show Travel, Gaming and Shopping above
Vue, Angular and Svelte. These recordings used GPUI window event
dispatch and Metal capture. They do not exercise external macOS click
injection. Their input key predates the new CI icon check. The rebuilt
WASM and JavaScript glue have identical SHA-256 hashes, and the focused
browser screenshots and accessibility tree were rechecked on the new key.

## Repeat captures

[Gallery host checks](host.json) compare captures across the change to
accessibility node ordering. The WASM, JavaScript glue and native binary
hashes stayed fixed. Each run hashes its sorted relative PNG paths in UTF-8,
each followed by a zero byte and the binary SHA-256 digest of that file.
The original and updated hosts produced identical PNGs in these still runs.
The still-image metrics therefore apply to both builds.

Opening Disclosure directly at 1024 points previously put the panel action
before the trigger in DOM order. At 360 points the trigger already came
first. The current host puts the trigger first at both widths and preserves
it through collapse and expansion. Chrome's accessibility tree dump listed
the trigger first in both builds. This checks DOM order separately from the
tree dump and makes no claim about spoken order.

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

## Accordion FAQ and Surface

[Focused measurements](faq-surface-layout.json) compare the resting examples
from 3787c33e with the builds identified in `after`. The tagged HeroUI 3.2.7
reference is fixed across each pair. Both sizes use a plain stage at 2× in
light and dark. The FAQ now uses independent groups, a wrapping Licensing
trigger and separators that overlay the last pixel of each non-final row.
Surface shows the variant labels, descriptions and transparent border.
The larger examples reduced total RGB error against the tagged demos but
increased total RGB error between the two ports. Inspect text weight and
glyph edges on both surfaces. No text is masked.

Run `.shots/visual_regression.py WIDE --narrow NARROW` on the corresponding
gallery captures. The narrow checks cover the question lines, chevron,
Support trigger and two Surface labels. In Surface Variants at 360 × 640,
wheel down at (180, 310) by 400 points. The bottom view shifted 76 physical
pixels on both ports. Every overlapping pixel matched the original within
its own renderer. Scrolling up restored the original Chrome image.

The six FAQ steps at 1024 × 681 use the named controls in Chrome and native
button centers from the macOS accessibility tree. Compare the Chrome
expanded names with changes in distance between adjacent native buttons.
The native tree supplied names and bounds. The measurements do not
establish spoken announcements or native expanded-state reporting.

For motion, replay the recorded pointer steps on FAQ Layout at 360 × 640
with `.shots/native_capture.py --frames` and `.shots/reference/replay.py`.
Use a plain stage at 2×, 180 ms settling time and the rate and motion setting
in the sequence name. The intermediate build predates the separator and
answer-wrap corrections. The subsequent `beforePanelFix` build includes
both corrections. It briefly painted the whole answer while measuring it.
The final panel starts the opening clock with its body clipped. The headless
test records every prepaint, including redraws before the clock advances.

The heading measurement is the first physical row in the top-left 550 × 110
crop with over 20 pixels differing from the top-left background by more
than 100 in any RGB channel. Maxima compare native with web, native with
HeroUI, then web with HeroUI. The answer line ends are the rightmost ink
pixels in x = 32 through 687 in 38-row strips starting at y = 906, 946 and
986, using contrast over 55 against x = 31. The open sample precedes the
second press. Each sequence hash covers the raw comparison JSON. These
fixed-clock measurements cover the recorded interactions only.

## Button Group and Card

[Button Group and Card comparisons](button-group-card.json) use the same
tagged 3.2.7 images for the earlier 3787c33e baseline and the new galleries.
Danger Soft has its own section and a separate local React fixture. It is
excluded from the tagged comparison. Both galleries now show the labeled
groups, the explicit enabled child and the four stacked 320px cards.
The changed examples have less error against the tag and more text pixels
that differ between ports.

The macOS and Chrome control arrays agree on names, order and enabled
states. In Disabled State the last button alone is enabled. The visual
comparison still shows disabled ink differences. At 1024 × 681, inspect
the First label in physical x = 807 through 883 and y = 610 through 643.
The brightest light-theme label pixel is RGB (189, 221, 249) on the two
ports and (249, 249, 249) in the tagged capture. In dark mode the values
are (129, 161, 190) and (129, 129, 129). GPUI multiplies opacity for
individual paint operations, leaving part of the accent fill visible
through the text. CSS applies opacity to the composited button.

## Alert action placement

[Alert Usage](alert-responsive.json) compares the archived 3787c33e layout
with the responsive version and the tagged HeroUI 3.2.7 demo. The two
additional widths straddle the 640px breakpoint and cover the new build
only. Below that breakpoint Refresh and Retry follow the description and
its list. At larger widths the action occupies the trailing slot. Each alert
renders one action button.

Action bounds measure the high-chroma button interiors in physical pixels.
In the plain 2× captures, select blue minus red over 120 for Refresh and
red minus blue over 100 for Retry. Take the longest consecutive run of
rows with over 70 matching pixels, then columns with over 25 matches in
that run. The upper bounds are exclusive. These measurements match between
ports and differ by at most one pixel from HeroUI. Text, icons and shadow
edges still differ in the full-frame comparison.

At 360 × 640 in light mode, scroll down 1000 points at (180, 310). Both
ports stop at 304 physical pixels of travel. Compare the first 976 rows
of the bottom view to the last 976 rows of the top view on each renderer.
Both overlaps are exact. Scrolling back up restored the original web frame.

## Table sizing and accessibility

[Table comparisons](table-tracks.json) cover both themes at 360 × 640
and 1024 × 681 with a 2× plain stage and reduced motion. The baseline is
the 3787c33e archive used above. Each record distinguishes a tagged demo
from a supplemental composition. The latter is a local reference and
cannot establish upstream example parity.

Usage and Secondary Variant share the tagged four-column roster. For
these two examples the header measurement takes the leftmost ink in
each group of header glyphs. Use the first 35 physical rows starting at
the first red-channel sample below 180 in light mode or above 113 in
dark mode. Split columns on gaps over 25 pixels. The two ports agree
on those positions within one pixel of the tagged examples. Across the
eight frames, summed absolute RGB error fell 93.35% on macOS and 88.21%
on web against the tagged reference.

Replay the light Usage example at 360 × 640. Apply a horizontal wheel
delta of −1000 at (180, 310) in GPUI or +1000 in Chrome. The 600px grid
travels 248 logical pixels inside a 352px viewport on all three targets.
Compare the overlapping 208 physical columns in the grid, rows [420, 852)
and columns [504, 712) before scrolling against [8, 216) after scrolling.
Changes remain at the rounded edges. The right endpoint is also compared
directly with the tagged frame. The browser returned to its original
pixels after the reverse wheel gesture and pointer exit. With the pointer
still over the second row the change spans physical columns [8, 712) and
rows [582, 672). See `scroll.web.rowHover`.

The accessibility record compares a macOS AX tree traversal with
Chrome's accessibility tree at desktop width. It retains direct cell
names separately from names taken from a child checkbox. Chrome derives
the container name from the checkbox, while macOS reports it on the child.
The Variants example traverses the two grids in different orders. The
multiset of names including nested checkbox labels matches for every
example. Web positions are DOM ARIA properties. None of these checks
measures screen reader speech.

A separate foreground sequence compares Sorting and Selection. Start in
light mode at 1024 × 681 with reduced motion. Click Name, press Enter,
Down and PageUp. Name takes focus, the order reverses, Enter restores
ascending order, Down focuses Emily Davis and PageUp returns to Name on
all three surfaces. A native regression test also covers multiple row
headers. Chrome reports the live sort direction through `aria-sort`.
GPUI lacks a native sort-direction builder.

Reproduce the window check with the [foreground capture command](../../../../.shots/native_capture.md#check-keyboard-focus-in-the-foreground).
The title bar adds 32 points to the captured window. The foreground
gallery reported one AXFocused row named Emily Davis, with the application
reporting AXWindow for AXFocusedUIElement. The window hash and both roles
are under `foregroundCapture`. Only the plain-stage Metal frames enter
the pixel comparison.

Click the first checkbox in the body, then click the header checkbox
twice. Row selections match through single, all and cleared. The web
header reports mixed after selecting one row, matching HeroUI. macOS
reports true at that step. The pinned accesskit_macos 0.26.3 adapter
converts every toggled value except False to a boolean true in
`src/node.rs`. The first checkbox also has a repeated row name in the
tagged demo and the header differs in capitalization. Keep these
differences visible in `keyboardAndSelection`.

In Pagination, click Next and Previous at desktop width. The original
column widths return on both ports, including the Role column after its
longer second-page entries. At 360px, scroll all the way right and click
Next in Chrome. The footer stays in place and all four new records match
the tagged example. The port labels the back button Previous and renders
Prev. Clipped columns in the web accessibility proxy can have zero width.

In Column Resizing, drag the first divider 40px right from three pixels
inside its trailing edge. All three grids start with four 254px columns
and finish with a 294px Name column. The other columns measure 241, 240
and 241px in the reference and 240.5, 241 and 240.5px in both ports.
The gallery also reports the saved width below the grid after the drag.
See `paginationAndResize` for the exact inputs, names and measurements.

In Async Loading, scroll to the end at (350, 352) and wait for the 1.5s
request. Repeat twice. The last scroll reaches the end without another
batch. Compare the initial view and each scroll before and after the wait.
At every checkpoint the ordered names match across macOS AX, the browser
proxy and React. The body stays 244px tall below its 36px header. At 2×
the tray spans physical rows 397 through 964 on all three surfaces.
Chrome also checks the first and last loaded names in its accessibility
tree after each response. The loader can mount below the visible area.
The `asyncLoading` measurements cover seven checkpoints, without proving
frame synchronization or matching spinner motion.

In Expandable Rows, start with Documents open. Expand Project and
Photos, collapse and reopen Documents, then collapse Project and Photos.
At each step the ordered cell names, toggle sizes and row heights match
the tagged demo at both widths. The browser exposes the position and size
of each sibling group and matches the tagged expansion state. The native
AX adapter still lacks the expanded attribute. Each renderer returns to
its own initial pixels. See `expandableRows` for dimensions and RGB errors.

For the motion comparison use the 360 × 640 plain stage at 2×, a 120ms
settle and the input in `expandableMotion.actions`. Record at 60 and
120 Hz with full motion and 60 Hz with reduced motion in both themes.
After `.shots/reference/replay.py` run
`python .shots/reference/check_tree_motion.py <native.png> <replay-directory>`.
The check estimates orientation from the icon's principal axis. It
rejects the intermediate implementation that snapped to the end on
release because the button remounted the animation. During normal
motion the largest measured differences from the tagged rotation are
1° on macOS and 2.2° on web. The 3° regression tolerance covers raster
variation in this small icon. It does not establish pixel identity.
Reduced motion in GPUI lands immediately, while the tagged transition
still runs for 150ms. The check verifies the immediate GPUI result in
that mode and reports the difference from HeroUI.

In Custom Cells start at desktop width in light mode. Press Copy ID for
Emily Davis, select her checkbox, reverse the Member sort and press Edit
in the last row. Then sort by Role, Status and Worker ID. All twenty
button names and the five worker IDs in order match at each checkpoint.
The same worker stays selected. The tagged buttons have no action handlers.
The port stops their presses from selecting a row. The reference shows
avatar initials in the capture environment. Remote images remain untested.
The tagged row header name includes the nested Copy ID action. The port
exposes the ID on the header and names the button separately. See
`customCells` for the raw names and mixed checkbox difference.

In `customCells.selectionPaint`, compare the intermediate port with
an opaque body to the version with an opaque surface on each idle cell.
The latter lets the tray show through during hover and selection. At
physical (400, 480) on the selected first row both ports changed from
white to RGB (241, 241, 241). HeroUI reads (241, 241, 242). The header
divider at (86, 390) now reads (228, 228, 231) on all three surfaces.
The focused tests in `table_extras.rs` check the painted layers and
verify that hovering a frozen cell also changes the scrolling portion.

Virtualization uses the tagged 1,000-person data set and three columns.
The 300px table reserves a 42px header band and a 258px viewport. The
header is row 1 and the rendered data rows expose indices 2 through
1001 on web. At (180, 310), scroll down 250px, right 500px and down
50,000px. Scroll back left and up in separate events 80ms apart. See
`virtualization.viewports` for the inputs and the names visible at each
step. On all three surfaces the horizontal wheel kept James Smith at the
top, the last row was Benjamin Martinez and the final frame matched the
initial pixels on the same surface. The narrow columns stayed at 230,
230 and 240px. At desktop width the columns now take 339, 338 and
339px. Stately rounds cumulative track edges in CSS pixels. A live
browser resize previously kept the old widths until the next input.
The accessibility smoke test checks the first track at 1024, 360 and
1024px before sending any wheel events.

In the first six names the 12px top inset replaces a 10.5px inset in
rows with a bottom rule. In light mode, using red values below 170 in
physical columns [20, 380), the ink spans offsets 33 through 53 from
each row top on macOS and in the tagged demo, 32 through 53 on web.
The first row starts at y=461 at desktop width and y=420 at narrow
width. The regression test in `.shots/visual_regression.py` checks
both themes using contrast against the stage. The previous captures
fail it. The full RGB comparison retains the glyph differences.

Variable Row Heights uses a supplemental HeroUI composition. Its
320px grid reserves 36px for the header. Rows with a caption measure
61px and ordinary rows measure 45px including the rule. The loading
row follows the last record inside the measured list. The 44px height
estimate also lets the first large wheel gesture travel past the
initially measured rows. At (180, 310), scroll down 250px, then
100,000px twice and back up 100,000px. The same names appear in order
on all three surfaces, and each returns to its initial pixels. The
supplemental reference paints text behind the sticky header during
scrolling. The ports clip that text. The first jump to the end also
leaves different offsets while row estimates settle, and the loading
label and spinner differ. See `variableRows` for positions and errors.
Against d53690cc, resting error for this local composition fell
96.52% on macOS, 91.59% on web and 3.20% between the ports.

Across the full Table set, summed web-to-native absolute RGB error fell
37.49% from the archive. No full frame matched exactly. Against the tagged
demos, error fell 94.39% on macOS and 91.11% on web. The resting error
reductions for individual examples are shown below.

| Example | macOS vs HeroUI | Web vs HeroUI |
| --- | ---: | ---: |
| Empty State | 98.13% | 97.45% |
| Sorting | 96.15% | 93.23% |
| Selection | 88.88% | 87.89% |
| Async Loading | 95.77% | 92.47% |
| Column Resizing | 97.17% | 93.71% |
| Pagination | 94.82% | 91.38% |
| Expandable Rows | 95.89% | 94.34% |
| Custom Cells | 88.39% | 84.71% |
| Virtualization | 97.71% | 92.56% |

Sorting, Empty State, Pagination, Custom Cells and Column Resizing have
larger web-to-native errors than the archive. Relative to d53690cc, the
total web-to-native error fell 0.31% and tagged-reference errors fell
43.72% on macOS and 30.18% on web. Against the archived comparisons,
the supplemental Loading example worsened on both ports and Variants
on macOS. Content, row counts, custom controls and text rendering
still differ.

### Picker and field follow-up

`pickers-and-fields.json` preserves successive focused runs so a comparison
with the preceding build stays distinct from the archived baseline.
`local-compositions.json` records supplemental HeroUI compositions for
Danger Soft, Fixed Visibility and Variable Row Heights. These compositions
are separate from tagged examples. Toast Setup demonstrates a Rust code
block and has no equivalent tagged React specimen.

With the archived captures present, run
`python3.13 .shots/parity_triage.py --baseline target/final46` to join
the reports to live example IDs and interaction specs. A local build match
only identifies the captured artifact. The raw errors remain open for
review, including regressions between the two renderers.

A stale test file means the recorded digest differs from the current
driver or test source. Check the per-surface flags before recapturing a
fixture. Keep the historical digest with its original recording.
For a named run, both triage and verified specimen validation require
one unambiguous, nonempty record or sequence. They reject conflicting
theme, viewport, motion, frame rate and gallery section fields when
present. A resolved path does not establish that every field was captured
or that the interaction succeeded.

The Color Field follow-up compares the tagged fixtures with the updated
examples at 360×640 and 1024×681, 2×, in both themes. The form now shows an empty checkerboard swatch. Its border and
disabled label still differ. The channel editor now renders the hue unit
and accepts Page Up, Page Down, Home and End. With Hue focused, those keys
in sequence displayed 301°, 300°, 0° and 360° in Chrome. Form submissions
keep the numeric channel value. Glyph differences remain visible. Both ports moved closer to the tagged pixels in aggregate while the
sum of native-to-WASM errors grew. This is a regression to investigate.

For a web timing reproducer, open Color Field → Form Example in a headless
macOS Chrome target. Tab, type `#0485F7` and press Enter. Observe the
disabled Saving button, then the cleared Brand Color field and disabled
Save Color button after the 1500 ms task. Check visibility before drawing
conclusions from a stalled frame. A hidden target stopped producing frames
even with timer throttling disabled. The smoke launcher now emulates a
focused page by default. Pass `emulateFocus: false` for window blur tests.
This workaround supplies no evidence of OS focus or background rendering.

### Keyboard reversal

[Checkbox Usage](checkbox-keyboard.json) stores the full-frame and control
differences before and after shortening interrupted transitions. Follow the
[fixed-clock keyboard recipe](../../fixtures.md#replay-pointer-and-keyboard-transitions).
The crop covers physical x = 126 through 185 and y = 210 through 269 at
2×. The states are unchecked, focused, checked, unchecked and checked.
The two browser traces report the original key events and checkbox state.
Read the native Metal trace as visual evidence of synthetic input only.

The final selection now reaches its settled pixels on the same frame as
the pinned reference. The reference shortens its reversed fade to 150 ms.
The port computes remaining distance from the last painted state. This
leaves intermediate differences, including the control’s horizontal position
and the check stroke near reversal. The run covers a light, full-motion
checkbox at 60 Hz. It does not qualify other animations or real-time playback.

### Narrow layout review

The triage command attaches archived `referenceLayout` measurements by
corpus, viewport, theme, demo ID and PNG digest. A missing manifest or
changed digest leaves the layout unknown. Inspect
`reference-horizontal-overflow` together with the narrow error ranking.
The flag covers both a wider scroll area and boxes outside the viewport.
It never removes a case or changes the pixel metric.

For Color Area → Color Space & Channels at 360 × 640, the tagged example
uses a 448px horizontal selector row. The native and web gallery wrap the
selectors. Compare the entire selector row at a width where it fits and
test keyboard reachability at the narrow width. Reproducing the clipped
reference would hide part of the Y Axis control. This difference remains
open for review.

### Navigation, layout and dismissal

[Navigation and layout measurements](navigation-and-layout.json) retain
the build and image hashes for successive development runs. Compare the
earliest `before` for each case with its last `after` to avoid counting
a repeated capture twice. Reproduce the sections named in the case keys
on a plain stage with reduced motion at 2×, in light and dark, at 1024×681
and 360×640. Use the pinned demo named by `demo`. The comparisons include
every pixel. No run qualifies the other sections on its build.

* On Accordion → Controlled, an icon could have a button role and a name
  while its SVG was invisible. Compare runs 98 and 99. Use Next twice,
  then Previous. The boundary buttons disable and only one panel opens.
* On Tabs → Vertical and Secondary Variant Vertical at 360px, the width
  floor alone left the last letter of Notifications on a second line.
  Compare runs 100 and 101. The narrow checks in
  `.shots/visual_regression.py` cover both labels and both navigation icons.
* Separator → With Surface shows all four surfaces. The web body font
  improved Usage but increased the heading error in With Surface, so
  the semibold titles retain the variable family. Text edges, baseline
  positions and shadows still differ.
* Card → With Form uses a local toast for submission. No credentials are
  sent, and the password recovery link has no external destination.
  Sheet → Placements uses the four secondary triggers. The sheet's side
  width and grip still use the component defaults.
* Modal → Dismiss Behavior blocks only the indicated action. Alert Dialog
  defaults to blocking both. The Modal close callbacks use the owner's
  state. The browser smoke checks exercise dismissal, footer actions,
  navigation, password masking and keyboard submission. The resting
  captures do not establish open-panel or motion parity.

Run 102 checks regular 16/24 body paragraphs in Scroll Shadow, Tabs and
Separator against the preceding captures. In Scroll Shadow → Usage at
1024×681 and 2×, the first line previously ended at physical y=516
(exclusive). The reference and both new captures end at y=515.
The top of the ink still varies by one pixel. Check the light and dark
first-line crops with `.shots/visual_regression.py`. All three comparisons
use the original images. The baseline correction improves both reference
comparisons and leaves small native versus web differences in the fades.

### Interrupted keyboard motion in Tabs and Accordion

[Navigation keyboard traces](navigation-keyboard.json) store full-frame
errors, digests, browser states and application clock times. To reproduce
a run, pass the exact page, section, viewport, theme and space-joined
actions from its contract to the fixed-clock instructions in
[the fixture guide](../../fixtures.md). Use 60 Hz, 2×, a plain stage,
full motion and 340ms settling. Each frame index starts at zero.
The browser records the focused element, selected tab, expanded controls
and disabled states alongside the pixels. These DOM observations do not
measure native screen-reader speech.

In Accordion → Controlled, the two Space presses activate Next item.
Core Concepts expands on frame 10 and Advanced Usage on frame 19.
The old chevrons finished early because their 250ms constant was unused.
The panel now varies height and opacity on independent curves and shortens
the return trip on interruption. The final image first persists on frame
34 across the three renderers. At the disabled Next boundary, browser
focus moves to the document or the gallery keyboard proxy on different
frames. This remains a focus difference.

In Tabs → Disabled Tab, Right skips Disabled to select Available on
frame 10. Left returns to Active on frame 17 during the indicator slide.
The focus shadow now animates independently of the indicator. Inspect
the original frame metrics for remaining label color, indicator position,
corner antialiasing and focus differences. The matched actions cover
these two keyboard paths in light mode only.

The Tabs slide still settles one frame earlier on both ports (31 versus
32), and the native-to-web sum increased slightly in both traces.
The two browser runs produced matching reference image hashes at each
timestamp. The new regression tests check focus transfer, ring lifetime
and panel timing separately.

### Date controls and forms

Runs 106 and 107 in [the comparison data](navigation-and-layout.json)
cover Disabled, Controlled, Validation, Form Example and Custom Indicator
in Date Picker and Date Range Picker. Both themes at 360×640 and 1024×681,
plain stage at 2×, use 2026-12-13 as the local date. These replace the
earlier empty disabled specimens. Across 40 views the absolute RGB error
against the tagged references fell from 295,752,995 to 59,574,485 on Mac
and from 291,863,293 to 67,649,659 on WASM. Direct Mac–WASM error rose
from 7,328,812 to 20,624,824. Narrow segment size, trigger rendering and
foreground opacity over a disabled button still differ in these captures.

The two gallery submission tests exercise validation and delayed reset.
Chrome's checkDateExamples checks the disabled Calendar and Submit states
and changes the controlled month segments with Clear and Set today or Set week.

### Narrow date and time typography

Run 109 uses the same 360×640 conditions as 106 and 107, plus Date Field
Usage and Granularity and Time Field Usage and Controlled. The inner
segments follow `text-base sm:text-sm` while the shell remains 36px.
The 28 views improved by 2.6% on Mac and 2.7% on WASM against HeroUI,
while direct error rose 4.2%. The breakpoint regression resizes from
639 to 640 and back to 360. Filled dates still drift horizontally with
each successive segment. The final digit in the 360px light Controlled
range ends at pixel 493 on both ports and 481 in HeroUI.

### Button release during hover

[Button frame data](button-interruption.json) covers Button Usage at 320×160,
plain light stage, 2×. Use the fixed-clock replay at 60 fps with a 340ms
settle and the recorded actions. The 33ms wait is between the down and up
actions. The reference reports pressed on frames 7 through 9. All 34 full
motion reference frames have matching hashes across the two runs.

The transform used to restart the nested fill when released. The fill
now follows its own clock across press and release. The sample at physical
(320,139) agrees across all three renderers in all 34 frames of each
motion setting. Full motion settles on frame 17 instead of frame 10 in
the port. Reduced motion settles on frame 11 across all surfaces.
Full-motion absolute RGB error summed over every frame fell from
4,604,956 to 1,393,805 on Mac and 5,812,246 to 2,526,983 on WASM.
Mac versus WASM fell from 1,831,416 to 1,791,586. Text and transformed
edges still differ. These measurements cover one interrupted pointer
action, without asserting exact parity or complete button coverage.

### Segment advances and the calendar glyph

Run 111 measures both widths and themes for the same examples as 109.
For each view the comparison uses the most recent prior capture available
(109 at 360, 106 and 107 for the wide pickers, the original wide captures
for Date Field and Time Field). The aggregate is a comparison with those
observations, not an isolated estimate of a single change. Absolute RGB
error fell 47.2% against HeroUI on Mac, 37.9% against HeroUI on WASM and
0.1% between the ports. GPUI rounds intrinsic text widths upward for
each run. Keeping the fractional advances of built-in segments puts the
last digit of the narrow light controlled range at x=481 on both ports,
matching the tagged demo. The default 1em icon now uses 14px within the
16px slot. Custom indicators keep their own size.

The narrow visual check uses the empty Date Range Picker form in en-US
to avoid a dependency on today's digits. It rejected the previous four
port captures and passed on both themes of all three renderers. In Date
Field Granularity at 360px, the reference clips the right side of the
selector. The gallery wraps that selector to keep it reachable. The
difference remains unapproved. Glyph edges also still differ.

### Close controls and tag removal

Runs 113 and 114 use the same pinned reference hashes at both widths and
themes. The gallery and the shipped asset now use the path from the 3.2.7
CloseIcon. Across 24 views total absolute error fell from 25,732,518 to
25,621,716 on Mac and 30,904,965 to 30,766,851 on WASM. The direct error
fell from 11,534,671 to 11,530,255. Search Field Controlled did not
change. Select With Clear Button got slightly worse on Mac and better on
WASM. The 14px custom SVG regression checks its pressed size at 2× and
recovery on cancellation. It does not cover arbitrary nested children.
Two adjacent clear targets previously overlapped by four points.

The [off-glyph replay](tag-interruption.json) uses the
[Tag Group pointer recipe](../../fixtures.md#replay-pointer-and-keyboard-transitions).
The pointer at (339,384) removes React and leaves Vue, Angular and Svelte.
The previous builds lacked the pressed state at frame 10. The updated
builds show it on frames 10–12 and reflow the remaining tags at frame 13.
The check rejected the prior trace and passed all three new sequences.
Summed error across 24 frames fell from 79,446,039 to 79,136,172 on Mac
and 95,656,633 to 95,332,552 on WASM. Direct error rose from 31,297,938
to 31,335,606. This uses the native gallery input driver, not OS-level
pointer injection. The browser smoke check modal:open-url also opens
Sizes / Md from the URL, dismisses with Escape, reopens from the keyboard
and checks that Escape returns focus to Md.

### Responsive Button icons

Compare runs 115 and 117 of [the gallery observations](navigation-and-layout.json).
Button Variants and With Icons wrap from the leading edge of the row.
GPUI 0.3.0 checks the SVG's own text color before painting. The shared
Button and ToggleButton path supplies the missing color and responsive
dimensions for unstyled direct SVG children. Explicit sizes and tints
remain available. The four examples also include Icon Only and Full
Width. Across 16 views, absolute RGB error against HeroUI dropped 83.5%
on Mac and 82.7% on WASM. Direct error rose 1.0%. All 32 port screenshots
matched the intermediate gallery implementation byte for byte after
moving those styles into the library. The narrow With Icons regression
checks the first and last button positions and the Search glyph. It
rejects the old layout on both platforms in both themes.

The 400px Full Width reference runs outside the 360px viewport. The
gallery caps the width to keep both ends visible. This remains an open
difference, along with glyph coverage and fractional button widths.
These measurements precede the render callback extension.

### Toggle Button

Runs 118 and 119 cover six examples at two widths in light and dark.
Use 119 for Controlled and 118 for the other five. Across these 24 views,
absolute RGB error against the tagged reference fell from 63,612,864 to
11,317,259 on macOS and from 62,986,808 to 12,306,331 on WASM.
Direct macOS–WASM error increased from 2,467,924 to 2,842,738.
Sizes had the largest increase (+521,772).

At 360px and 2× the first glyph of Controlled began at x=305 on both
ports in 118. Aligning the children to the start moved it to the reference
position of x=255. The focused check rejected all four narrow captures from
118 and passed all four from 119. The browser check exercised Space to
select Like, Enter to reverse it, retained focus, both disabled values and
the ghost Bookmark variant.

### Reading the development comparisons

The 240 resting views cover 60 examples at two sizes and two themes.
Compare the first baseline per view with the latest capture for that view.
For views first measured in 113 or 115, use that run's output as the
baseline for the subsequent icon changes. Keep the same HeroUI reference
hash throughout. Summed absolute RGB error fell 84.8% on macOS and 77.5%
on WASM against HeroUI, with 10 and 6 views respectively getting worse.
Direct macOS–WASM error rose 43.2%, increasing in 166 views. These are
selected development samples from multiple builds. Release verification
requires fresh evidence from a single candidate.
