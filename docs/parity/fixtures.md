# Matched upstream fixtures

Development-only reference rendering for matched native/WASM comparison, per
[section 5.1](ui-design-plan.md) of the UI design plan: the exact pinned
HeroUI packages (`@heroui/react` 3.2.7 as resolved by this repository's
`web/pnpm-lock.yaml`) render reference compositions that mirror keyed
specimens from the native gallery, so an upstream capture and a port capture
show the same content under the same framing.

The route is private. It is not linked from any nav, sitemap, or footer, and
`web/src/app/fixtures/page.tsx` renders `notFound()` unless
`process.env.NODE_ENV === "development"` — production builds have no working
fixtures page.

## Running

```bash
pnpm --dir web dev
```

then open, for example:

```
http://localhost:3000/fixtures?fixture=button-usage&theme=light&w=640&h=360
```

Query parameters:

| Parameter | Meaning | Default |
| --- | --- | --- |
| `fixture` | Registry name | first fixture (`button-usage`) |
| `theme` | `light` or `dark` | `light` |
| `w` | Stage width in CSS px | 640 |
| `h` | Stage height in CSS px | 360 |

`w` clamps to 200–1600 and `h` to 120–1200; absent or empty falls back to the
default, and a fixture's own stage size (the open Modal) is the default for
that fixture until an explicit `w`/`h` overrides it. A non-numeric size,
an unknown fixture name, or an unknown theme renders an inline error listing
every valid value — still behind the development gate.

## Fixtures

| Fixture id | Mirrors | Port source |
| --- | --- | --- |
| `button-usage` | `btn-usage` — Button Usage row: default (Primary) variant, label "Click me", default pill corners | `gallery/src/pages/components/buttons.rs` |
| `select-usage` | `sel-main` — Select Usage specimen at rest: label "State", placeholder "Select one", the six states from `state_items()`, closed and unselected | `gallery/src/pages/components/pickers.rs` |
| `select-clearable` | `sel-clear` — Select With Clear Button: initialized to California with `Select.ClearButton` visible | `gallery/src/pages/components/pickers.rs` |
| `calendar-usage` | `cal-default` — Calendar Default Value: fixed `2025-02-14` month grid | `gallery/src/pages/components/date_and_time.rs` |
| `modal-open` | `md-size-md` — Modal Sizes, Md, rendered open: title "Size: Md", close trigger, one-line body | `gallery/src/pages/components/overlays.rs` |
| `sheet-open` | `sheet-basic` — Sheet Usage rendered open: title "Sheet Title", drag handle, close trigger, Cancel/Confirm actions | `gallery/src/pages/components/sheet.rs` |

Each fixture renders inside a fixed stage that frames the composition the way
the gallery's `preview_wrapper` does: centered on the `--background` token,
nothing else. The evidence strip above the stage records the fixture name,
theme, stage size, the resolved `@heroui/react` version from
`web/package.json`, and the SHA-256 of `web/pnpm-lock.yaml` (truncated to 16
hex chars), computed at request time. Crop captures below the strip.

## Determinism contract

Every resting capture must be reproducible. The fixture page holds the line on:

- **Fixed stage size** in exact CSS pixels, `overflow: hidden`, explicit
  background. The inline background fallbacks are this site's own resolved
  token values (porabuild moon `#eaf0fb` in light, night `#070709` in dark),
  so even a stylesheet-loading race cannot change the crop.
- **Wrapper-scoped theme.** The root layout sets a `dark` class on
  `documentElement` from localStorage or the system preference; the fixture
  page re-declares the theme class on both the page wrapper and the stage, so
  token resolution follows the `theme` parameter only — never the browser
  profile capturing it.
- **Pinned font.** The stage sets `font-family: var(--font-sans, …)` — the
  token `@heroui/styles` defines in its theme layer and the token this site's
  body text already resolves to.
- **Fixed collections and explicit initial state.** The state list, labels,
  placeholder, and variant are literals mirrored from the gallery sources; the
  Select starts unselected because that is the port specimen's seeded state.
- **No live content.** No network fetches, no randomness, no moving dates, no
  timers inside the fixture compositions.

## Capture rules

- Set the browser viewport to the stage size plus the evidence strip height
  (the strip is a bordered `data-fixtures-strip` bar above the stage; measure
  it once per dev-server run and record the value). Crop captures to the stage
  rect below the strip.
- Record the device-pixel-ratio in the capture notes and compare in logical
  pixels, per the plan's acceptance policy.
- `modal-open` is the one fixture whose panel escapes the stage: React Aria
  portals the modal to `document.body` and centers it against a
  viewport-fixed backdrop, so the comparison frame for this fixture is the
  **full browser viewport** (stage size plus strip height), backdrop dimming
  of the strip included. Retain the uncropped context, as the plan requires —
  anchoring and clipping are part of the evidence.
- The port's open-overlay resting state is web-reachable without input: append
  `overlays=1` (or `overlays=true`) to the gallery deep link — e.g.
  `?page=Modal&preview=component&section=Sizes&specimen=md-size-md&overlays=1`
  — and the constructed example starts open. This is the browser spelling of
  the native `HEROGPUI_OPEN_OVERLAYS` variable; any other value is ignored. It
  lifts the one-click requirement for resting open-state captures recorded in
  [matched-modal-open](evidence/matched-modal-open/README.md) — but it is
  state construction, not interaction evidence: proving a trigger actually
  opens the overlay still requires a real input event.
- Interaction captures must use real input events (trusted browser input, e.g.
  CUA-driven). The served WASM gallery ignores synthetic JavaScript events —
  a scripted replay dispatched synthetic events at `(0, 0)` and swallowed
  chunked wheels until it was removed
  ([ui-design-progress.md](ui-design-progress.md)) — so synthetic dispatch
  cannot prove a shared wasm path either.
- Keep style-only probes separate from interaction evidence, per the plan:
  a forced data attribute or computed-style read may inspect a CSS endpoint,
  but it does not prove the component reached that state. Name probe files
  `*-probe.json` (or similar) and never present them as interaction captures.

## Provenance

Every evidence set under `docs/parity/evidence/<name>/` must record, from the
strip in each capture or its notes: the fixture name, theme, stage size, the
`@heroui/react` version, and the lockfile hash shown in the strip — alongside
the upstream source hashes and observed-behaviour table that
[select-clear](evidence/select-clear/README.md) established with its
`contract.json`. A capture whose strip values cannot be restated in the set's
contract is not usable evidence: if the lockfile hash differs between two
captures, they were not rendered from the same dependency tree.

## Adding a fixture

1. Name the matching port specimen key (`btn-usage`, `sel-main`, `md-size-md`,
   …) and read its gallery source first.
2. Mirror the composition — same labels, same variants, same collection
   content, same seeded initial state — in
   `web/src/app/fixtures/registry.tsx`, verifying every component and prop
   against the installed `@heroui/react` type declarations, not docs or memory.
3. Add the matching id, label, and any stage-size override to `FIXTURES` in
   `web/src/app/fixtures/page.tsx` (the registry is a client module, so the
   server-side strip cannot read it; the two lists must stay in step).
4. Extend this page's fixture table.

## Offline comparison of the tagged gallery

The separate [capture tool](../../.shots/reference/capture.mjs) mounts TSX demos
from the checked-in HeroUI archive. Run it from the repository root with
Node 24, Chrome, Python 3.11 or later and Pillow. Install the locked dependencies
first. Create a new directory for each run and use the same display scale
for all three surfaces.

```sh
pnpm --dir web install --frozen-lockfile
npm ci --prefix .shots/reference --ignore-scripts
python3 -B -m unittest discover -s .shots/reference
mkdir -p target/comparison
node .shots/reference/capture.mjs target/comparison/upstream 1024x681@2
bash .shots/build-wasm.sh --no-opt
node web/scripts/gallery-smoke.mjs --viewport 1024x681@2 --metal --all-dark \
  --shots target/comparison/web --record target/comparison/smoke.json
python3 .shots/native_capture.py --all-examples target/comparison/native \
  --window-size 1024x681 --theme light --theme dark --motion reduce \
  --overlays 0 --settle-ms 0 --ack-timeout-ms 90000
python3 .shots/reference/compare.py target/comparison/upstream \
  target/comparison/native target/comparison/web target/comparison/pixels.json
```

These commands use macOS Metal. See the [native driver](../../.shots/native_capture.md)
for alternative capture modes. For focused development, append a demo directory
name such as `typography` to the reference capture command. The comparator
requires a full reference manifest. Pass `--group typography` to limit which
gallery screenshots it reads.

For a second set of raw comparisons against the solid HeroUI background,
pass `--plain-stage` to both `gallery-smoke.mjs` and `native_capture.py`,
using separate output directories. This removes the decorative grid from
the preview before painting, leaving theme colors, layout and controls
unchanged. Check `stage` in the smoke report and `capture.stage` in the
native image sidecars before pairing them. Pointer replays read the same
setting from the native capture. Older captures default to dotted. Keep
the regular dotted run to detect differences in the production gallery.

The renderer verifies the source hashes in the interaction inventory and the
installed HeroUI, React Aria and Stately pins. The date picker and date range
picker no-SSR wrappers both load their own sibling format-options demo. The
manifest records these client aliases separately. The renderer uses the gallery
Inter faces, en-US locale, UTC and reduced motion. The browser date defaults
to noon UTC on 2026-12-13. Set `REFERENCE_UTC` to an ISO timestamp with a
timezone to choose another date. Check date-dependent gallery values against
the reference clock before reviewing them. Timed effects settle at
their end time, looping effects pause at zero and scroll timelines follow the
actual scroll offset. Two consecutive PNGs must agree. This checks stillness
within a mount. A separate run is needed to detect varying dates, data and
initial states. Network images and remote data are blocked. Each still
records visible image elements, image error events and blocked image
requests, including detached avatar preloads. A stable fallback is useful
for inspecting loading behavior. It gives no evidence for a successful
image load. Inspect `referenceImages` in the comparison before judging
content. Older runs without this instrumentation report `unobserved`.

[Candidate pairs](../../.shots/reference/candidates.json) link section IDs to
tagged sources for review. Check labels, controls, content, geometry and state
before relying on a pair. The report keeps unmatched entries on both sides,
and measures native against WASM even without an upstream candidate. It counts
any changed RGB pixel in the entire viewport, including stage dots and glyph
edges. Bounds use physical pixels with exclusive right and bottom edges.
The absolute error sums the unsigned channel differences. The comparator
rejects missing, blank, mis-sized or unstable inputs and checks paired upstream
PNG hashes. It records the port hashes for subsequent review. Success means
the measurements were collected. It leaves every review open and supplies
no evidence about transition paths or frames outside the viewport.

## Supplemental gallery compositions

Run the [local React examples](../../.shots/reference/supplemental) separately
against the same native and WASM frames. Each file mirrors the gallery
section named by its relative path and uses the pinned packages. These
are resting-state comparisons for sections without a direct candidate.
Check each example's content and state before drawing conclusions.

```sh
node .shots/reference/capture.mjs target/comparison/local 1024x681@2 --supplemental
python3 .shots/reference/compare.py target/comparison/local \
  target/comparison/native target/comparison/web target/comparison/local.json --supplemental
```

The capture and comparison must use the same corpus. The supplemental
reader rejects unknown gallery sections, empty files and duplicate
coverage of a direct candidate. It records the TSX digest and the
gallery section title. A new direct pairing requires retiring the
corresponding local example. Keep supplemental measurements separate
from tagged counts and from interactive or keyboard evidence.

Some local examples exercise compositions that have no HeroUI counterpart.
For example, the tree examples use the pinned React Aria tree, Sidebar uses
HeroUI list sections, and the panel layouts use separators. These can show
differences in the initial arrangement. They cannot establish equivalent
resizing, native window behavior, virtualization, or focus management.
Compare toast and overlay triggers separately from their open states.
Toast Setup displays Rust installation code and a copy action. Keep that
recipe out of the React image corpus and test its code and copy action in
the gallery.

## Replay pointer and keyboard transitions

Install the same dependencies and build the local WASM gallery as above.
Use a new output directory for each replay. The native driver requires a
macOS Metal window and the browser driver runs Chrome headlessly.

```sh
python3 .shots/native_capture.py --page Button --section Usage \
  --preview component --window-size 800x280 --theme light --motion full \
  --input 'move:400,140 wait:130 down:400,140 wait:260 up:400,140 wait:340 move:-1,-1 exit' \
  --frames --fps 60 --settle-ms 260 --ack-timeout-ms 90000 \
  --out-template target/button-motion.png
python3 .shots/reference/replay.py target/button-motion.png target/button-replay
```

For the interrupted hover and press regression, use separate output paths
for full and reduced motion. The checker compares one solid fill point
above the text on each frame, including release and pointer exit. Keep
the complete RGB differences for geometry and text review.

```sh
for mode in full reduce; do
  prefix="target/button-interrupt-$mode"
  python3 .shots/native_capture.py --skip-build --page Button --section Usage \
    --preview component --window-size 320x160 --theme light --motion "$mode" \
    --input 'move:-1,-1 exit wait:50 move:160,80 down:160,80 wait:33 up:160,80 move:-1,-1 exit' \
    --plain-stage --frames --fps 60 --settle-ms 340 --ack-timeout-ms 90000 \
    --out-template "$prefix.png" || exit 1
  python3 .shots/reference/replay.py "$prefix.png" "$prefix" || exit 1
  python3 .shots/reference/check_button_motion.py "$prefix.png" "$prefix" || exit 1
done
```

For Tag Group, press nine logical pixels above the center of the first
custom remove icon. This lies outside the glyph and inside its expanded
target. The check expects the visual change at press to stay inside the
icon region and the custom row to shorten only on release.

```sh
python3 .shots/native_capture.py --skip-build --page "Tag Group" --section "With Remove Button" \
  --preview component --window-size 1024x681 --theme light --motion reduce \
  --input 'move:-1,-1 exit wait:50 move:339,384 wait:50 down:339,384 wait:33 up:339,384 move:-1,-1 exit' \
  --plain-stage --frames --fps 60 --settle-ms 130 --ack-timeout-ms 90000 \
  --out-template target/tag-remove.png
python3 .shots/reference/replay.py target/tag-remove.png target/tag-remove
python3 .shots/reference/check_tag_removal.py target/tag-remove.png target/tag-remove
```

Use an exact gallery heading with a candidate in `candidates.json`.
The driver reads the input, recorded dimensions and clock from the PNG's
sibling JSON and frame index. It accepts integer coordinates for `move`,
`drag`, `down`, `up` and `click`, plus whole millisecond waits. To exit,
use `move:-1,-1 exit`. Chrome emits the leave on that out-of-bounds move.
Confirm the same point hits the same control in all three initial images.
An unmatched label or control requires separate review even if its box
has the expected dimensions.

For keyboard transitions use a complete key press per step. Supported
`key:` values are `tab`, `shift-tab`, `enter`, `space`, `escape`, `left`,
`right`, `up`, `down`, `home`, `end`, `pageup` and `pagedown`. For example,
on Checkbox Usage at 360 × 240, replay
`move:-1,-1 exit key:tab wait:100 key:space wait:300 key:space wait:120 key:space`
with `--plain-stage --frames --fps 60 --settle-ms 340`. This interrupts
the second transition before it settles. Check the logged key pairs,
focus targets, checked states and animation durations in `browser.json`
against the pixels. Native Metal input is synthetic. Verify actual macOS
window focus separately before drawing accessibility conclusions.

For editable fields, click the editor or its associated label before a
`type:ab` step. Use lowercase ASCII letters, digits and underscores. An
underscore enters a space. For example, `click:300,92 wait:80 type:ab
wait:240 type:c wait:260` exercises the Username threshold in Text Field /
Validation at 800 × 360. Each text step inserts its characters in order
on one frame. The driver checks the input events on both browser surfaces.
Inspect the native frames and the final values separately. This measures
text insertion and the resulting transitions. Keyboard shortcuts, physical
key events and IME composition require their own tests.

The browser driver waits for boot and fonts before freezing the performance
clock and queuing animation callbacks. A positive-delay timeout or interval
registered after the lock runs at its scheduled deadline, even between two
recorded frames. The driver lets queued microtasks and zero-delay wakeups
scheduled during timer delivery finish before advancing time again. Run
`node --test .shots/reference/replay-timers.test.mjs` to check short presses,
holds and cancellation. At each indexed time the driver delivers due timers,
advances existing CSS transitions, dispatches any new input and steps the
queued animation callbacks. Two real frames give the compositor time to present.
The replay records request details in `plan.json`, browser events, transition
times, callback counts (`callbacks` and `timerCallbacks`) and screenshot hashes
in `browser.json`, and raw pixel
differences for every pair in `comparison.json`. The latter includes the
full stage. No resampling, alignment or pixel masks are applied.

For a passive loop use `--motion full` and an input such as
`move:-1,-1 exit wait:1700` during native capture. Pass `--sync-loop` to
`replay.py` for Spinner Usage, indeterminate Progress Bar and Progress Circle,
or the tagged Skeleton examples listed in `enable_loop_sync`. The web
gallery warms up on Button Usage, then switches
to the requested preview at time zero. The driver pauses the tagged CSS
animations, resets their time and steps both browsers three times at zero
before saving frame zero. Inspect the first frame and verify a complete
cycle using the recorded duration and elapsed times. A run can end before
one cycle if the wait is too short. The driver rejects pointer interactions
and reduced motion in this mode.

For Skeleton Usage, capture the plain component at 360 × 240 points, 2×,
60 or 120 Hz with a 260 ms settle and `move:-1,-1 exit wait:2100`.
After replaying with `--sync-loop`, run
`python3 .shots/reference/check_skeleton_motion.py <native.png> <replay-directory>`.
This measures when the highlight crosses five strips of the large placeholder.
It rejects a missing highlight or a crossing more than one frame away from
the CSS timing. Continue to compare the raw pixels in `comparison.json`
independently. For the same capture of Text Content, add
`--text-content-initial` to the checker. It compares all three RGB images
at time zero and checks the centered column, individual line widths,
heights, spacing and colors. This result covers only the initial frame.
See the [motion measurements](evidence/0.16.3-motion/README.md#skeleton-shimmer-and-static-captions).

Repeat using `--motion reduce` and different frame rates or interruption
points. This driver covers interactions following mount. It does not
synchronize mount animations, timers scheduled before lock, unrelated
zero-delay tasks, browser caret blinking, civil time, network
responses or scroll timelines. Real-time responsiveness, dropped presentation
frames and accessibility focus require separate testing. The regular WASM
smoke pass now uses reduced motion for stills and checks a loading spinner
through live changes of the browser motion preference.

## Labeled comparison sheets

Use a sheet for visual review. Leave the five original captures unchanged
and run pixel measurements on those originals. Supply the title, context,
crop in physical pixels (x,y,width,height), a new output PNG, then the
pinned HeroUI 3.2.7 reference, macOS before and after, and WASM before and
after. Use the same theme, dimensions, scale and input frame for every panel.

```sh
node .shots/reference/comparison_sheet.mjs "Button · With icons" "360 × 640 · Light · 2×" \
  0,466,720,348 target/icons-review.png target/reference.png \
  target/mac-before.png target/mac-after.png target/web-before.png target/web-after.png
```

The tool uses the smoke driver's headless Chrome. It repeats the reference
beside each pair, prints the renderer and phase on the sheet, and rejects
mismatched dimensions or a crop outside the images.
