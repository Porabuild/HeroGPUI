# HeroGPUI stabilization checkpoint • 14 December 2026

[Continuation prompt](CONTINUE.md) · [Release plan](../../release-0.16.3.md) · [PR #59](https://github.com/Porabuild/HeroGPUI/pull/59) · [Measurements](measurements.csv)

This is an implementation checkpoint for integration into master. The measurement batches end at `9b98585d`. The base is `7e26c2bc` (v0.16.2). Check GitHub for the actual merge and CI outcome. A squash will give master a new commit ID. No release candidate has been frozen, no exceptions have been accepted and version numbers remain at 0.16.2. A master push can update the website and its WASM artifact independently of package releases.

## 14 December integration follow-up

After the screenshot batches, PR #59 corrected solid hover overrides, invalid picker height, browser listbox focus and ToastViewport unwind compatibility. The gallery changes cover editable validation examples, date and time segments, color picker defaults and metadata. The audit readers now follow local demo helpers and updated design and interaction code. The previous screenshots predate these changes. Recheck affected cases on the next measured tree.

The next CI run exposed two sequence-dependent regressions. Button and ToggleButton now preserve custom press paint when no explicit hover color is supplied. Switching the web preview releases the previous control’s focus only when the story or section changes. The focused button tests and full Chrome live-controls sequence passed locally, including Card password submission followed by ListBox keyboard selection and virtualization. Retain that order in future tests. Running the list in isolation missed the failure.

The [inventory summary](../coverage-report.md) covers 69 components and 825 sections. All 1,026 tracked specimens remain outstanding on the refreshed fingerprint. Of these, 192 have measured gaps, 9 are implemented but unverified and 825 await review. Earlier measurements remain historical evidence. Do not carry verified status across changed inputs without reproducing it.

## Milestone ledger

| Milestone | Work recorded | Remaining exit criteria |
| --- | --- | --- |
| 1. Coverage and capture | Added read-only triage, separate tagged and supplemental references, capture provenance, focus checks, fixed-clock Metal capture and WASM accessibility observation. See [stills](../evidence/0.16.3-stills/README.md) and [motion](../evidence/0.16.3-motion/README.md). | Reconcile both directions against the final tree. Validate conflicts, reference assets, overflow, changes in source and missing states. The historical estimate of 231 supplemental examples plus Toast Setup needs recounting. |
| 2. Shared rendering and examples | Corrected Inter baselines, paragraph wrapping, button measurements, disabled fills, focus, responsive sizing, table layout and scrolling, date and number fields, selection, overlay composition, provider queues, icons and accessibility. | Finish remaining layout, state, API and accessibility differences across all supported options. Investigate independent native/web regressions. |
| 3. Interactions and motion | Added pointer and keyboard replays, fixed interruption and timing issues, exercised selected gestures, keyboard paths, validation and nested overlays. | Prove each action reaches its expected state. Compare every required transition frame, including reversed, interrupted and reduced motion. Historical samples cannot establish full coverage. |
| 4. Qualification and release | Plan and gates documented. | Freeze a candidate only after implementation is stable. Run the complete matrix and packaging checks once, resolve every finding, obtain independent review and explicit exception acceptance, then follow the release plan. |

## Recent measured progress

Each batch used the same HeroUI 3.2.7 reference on both sides of a change. Values are percentage reductions in summed absolute RGB channel differences across whole images. Negative numbers mean **more** difference. These are local development samples at 2×, light and dark, 360 × 640 and 1024 × 681 logical pixels. They measure resting states. No number here represents a percentage of the release completed.

| Batch | Examples and change | Cases | HeroUI vs macOS | HeroUI vs web | macOS vs web |
| --- | --- | ---: | ---: | ---: | ---: |
| 183 | Slider captions, marks, vertical geometry and decimal values | 44 | 84.43% | 79.99% | −0.22% |
| 185 | Typography Usage, Prose, Primitives and Render Props | 16 | 70.61% | 35.07% | 0.08% |
| 187 | Ten Sheet demos, four placements, form, occupation picker, nested sheets | 40 | 97.09% | 95.75% | −54.05% |
| 189 | Modal sizes and scrolling, AlertDialog sizes, Drawer placement | 16 | 89.72% | 88.89% | −48.02% |
| 190 | Fractional widths for standalone auto-sized Button labels | 28 | 53.63% | 42.50% | 0.00% |

The CSV records 144 observations, with overlap between batches. Batch 190 reuses three Sheet baselines from 187 and four overlay baselines from 189. The earlier data includes different text and control counts. For each pair compute 100 × (1 − sum(after) / sum(before)). Do not add percentages or combine these rows into coverage. Batch 187's direct difference is concentrated in text rows. Batch 189's increase comes from Scroll Behavior, where a radio group replaced two buttons. Batch 190 did not change the direct error. Compare unchanged content and inspect glyphs and boxes separately. The CSV and sheets preserve observations, not raw evidence sufficient for release.

### Labeled comparisons

[Slider marks](marks-labeled.png) · [Vertical Slider](vertical-steps-and-marks.png) · [Prose](prose.png) · [Detached Sheet](detached.png) · [Occupation picker](professions-picker.png) · [Modal sizes](modal-sizes.png) · [Drawer placement](drawer-placement.png)

The last two sheets span batches 189 and 190. Other sheets show their original batch. The images are crops for inspection. The measurements use the original full frames.

### Verification scope

- Slider had 34 focused checks across the geometry, indicator, gallery, numeric and accessibility filters. Browser observations included keyboard steps, range clamping, controlled and disabled values.
- Typography and Sheet preview routing and snippet compilation passed. The web checks opened ten Sheets, filtered and reopened the occupation picker, tested non-dismissable behavior and backed out of three nested dialogs one level at a time.
- Overlay routing and snippet tests passed. Web checks covered all six Modal sizes, both scroll modes, four Drawer placements and one medium AlertDialog. Wheel input produced visible changes. The scroll explanation currently lives in the body, so check its position during scrolling against the tagged header. Size descriptions do not yet reproduce inline code styling.
- The final Button change passed 11 geometry tests, formatting of touched Rust files and website extraction checks. The comparison covered seven examples. Earlier interaction checks predate that change. The full release gates have not been run on this tree.

For future work append a dated row per batch. Keep stable IDs, revisions, capture inputs, checks, three-way error totals, regressions, remaining work and evidence paths together. Preserve historical rows.

| Date | Revision and scope | Inputs and evidence | Checks and three-way result | Remaining work |
| --- | --- | --- | --- | --- |
| 2026-12-14 | 9b98585d, batches 183–190 | [CSV](measurements.csv), linked sheets above | See per-batch results | Reconcile references, reproduce residuals, qualify candidate |

The final probe correction checks four grid midpoints instead of sampling the stage dot through disabled Color Area. Both tagged HeroUI and CI captures passed the unchanged tolerance in both themes. At y=903 the red channel still differs by 2 in light and 3 in dark. Keep that difference open. Check PR #59 for final CI and merge status before continuing.
| 2026-12-14 | 21d4d4cd + batch 191 (SearchField aria_label; Sheet Professions Picker aria-label + empty-state icon) | [Resting sheet](batch191-sheet-professions.png), [empty-state macOS before/after](batch191-sheet-empty.png); inputs target/batch191 (local) | Headless a11y test names the search box "Search occupations"; resting sums unchanged vs batch 190 (hero-mac 255945, hero-web 383938, mac-web 176795, light 1024×681); empty-state macOS diff 1844746 (added magnifier) | Chip Variants icon geometry; Calendar/Range multiple months; Date/Time validation; master CI recheck |
| 2026-12-14 | batch 192 (Chip Variants icon: verbatim gravity-ui CircleDashed filled path replaces stroke-dash approximation) | [Labeled sheet](batch192-chip-variants.png); inputs target/batch192 (local) | Zoom shows dash shape/angles now match reference; summed abs error +0.7% on both surfaces (mac 12090656→12176770, web 14084345→14187597) — gpui SVG rasterizer AA vs browser on identical path data; totals dominated by text glyph rasterization across 60 chips. Geometry fixed by construction, pixel sum honestly slightly worse. | Calendar/Range multiple months; Date/Time validation |
| 2026-12-14 | batch 193 (Calendar + Range Calendar Multiple Months measurement; no code change) | [Labeled sheet](batch193-calendar-multiple.png); inputs target/batch193 (local) | Same-day (2026-12-13) final46 baseline ref-mac 6146903 vs today 6633211: delta is the capture-date highlight moving Dec 13→14 plus glyph AA noise; layout/geometry visually identical, mac-web today 2026423 ≈ historical 2023886. Residual classified as Metal-vs-browser glyph rasterization, not a calendar defect. Date-pinned capture remains open infrastructure work. | Date/Time Field validation; PR #60 CI |
| 2026-12-14 | batch 194 (Date/Time Field Validation measurement; no code change) | [Labeled sheet](batch194-date-validation.png); inputs target/batch194 (local) | Vs final46 same-day baseline: date ref-mac 6525163→5887449, ref-web 6454339→5798521, mac-web 488808→488790; time ref-mac 5791778→5635819. Border geometry within 1 logical px (centering); 25 focused validation tests pass. Residual = glyph rasterization. | Overlay gaps (Modal scroll header, Slider marks 2× glyph); PR #60 CI |
| 2026-12-14 | batch 195 (Modal::header_child; scroll-behavior explanation pinned in header) | [Labeled sheet](batch195-modal-scroll.png); inputs target/batch195 (local) | Headless pinning test passes (header bounds unchanged after body scroll). macOS open-rest before/after abs diff 2798864 (explanation moves body→header), scrolled diff 7372946. Web after resting-open captured; CDP mouseWheel did not scroll the wasm gallery (scrolled web unverified). No upstream open+scrolled capture exists in corpus; composition taken from demo source. | Slider/Sheet 2× glyph diffs; PR #60 CI |
| 2026-12-14 | batch 196 (Slider marks + Modal radios mac/web glyph diff classification; no code change) | [Labeled sheet](batch196-slider-marks.png); inputs target/batch196 (local) | Marks labels: identical ink bboxes (±1px), macOS ink ~20% heavier (215 vs 178 px on "Off") — CoreText vs canvas stem darkening on the same Inter, geometry unchanged. Sums identical to batch 183 after-values (ref-mac 521967, ref-web 642267, mac-web 223560). Modal scroll radios show the same class (mac-web 288995 = batch 189/190 value). | Explicit acceptance decision needed before counting as platform-limited |

### Platform rasterizer differences (recorded, not accepted)

- **Region:** text glyphs at 2× (slider mark labels, modal radio labels, sheet triggers) on macOS Metal vs WASM canvas.
- **Cause:** GPUI platform text rasterizers (CoreText stem-darkening vs canvas) drawing the same Inter faces at identical geometry; verified by ink-bbox comparison (±1 physical px) on Slider Marks.
- **Impact:** glyph edge pixels only; no layout, wrapping or legibility difference measured.
- **Reproducer:** `target/batch196` captures (Slider Marks, Modal Scroll Behavior closed) plus this sheet.
- **Status:** measured-gap remains; requires explicit acceptance per the release plan before it may be counted platform-limited.
| 2026-12-14 | batch 197 (disabled ColorArea texture 256→1024) | [Labeled sheet](batch197-color-disabled.png); inputs target/batch197 (local) | Light ref diff 215631→190508 (-12%), dark 309558→288052 (-7%); mac-web identical before and after (0). Residual vs browser = texture filtering rounding (±1-2/channel, max at thumb ring top edge y441-469). 11 color_area tests pass. | Explicit acceptance for rasterizer residuals; PR #60 CI |
| 2026-12-14 | batch 198 (narrow 360px Sheet professions picker verification; no code change) | target/batch198/mac (local captures) | 360×640 open sheet: full-width panel, search field and empty-state magnifier+copy fit without overflow/clipping | Remaining overlay gaps; interaction/motion matrix sampling |
| 2026-12-14 | batch 199 (ColorSlider vertical + HSL lightness inspection; no code change) | [Labeled sheet](batch199-color-slider-hsl.png); inputs target/batch199 (local) | Vertical: ref diff 183146 both surfaces, mac-web 0. HSL channels: track samples match ref within 1/channel; totals are gradient rounding + label glyphs (mac-web 579752). No defect to fix. | Toast Setup mono check; interaction/motion sampling |
| 2026-12-14 | batch 200 (Toast Setup mono inspection; no code change) | target/batch200/mac/setup-light.png (local) | Code sample lines align on a uniform mono advance; Copy button wired to write_to_clipboard; gallery code_block tests pass | Interaction/motion matrix sampling |
| 2026-12-14 | batch 201 (Button interruption replay re-verification; no code change) | target/batch201/button-interrupt-{full,reduce} (local) | Native capture → browser replay: 34 frames each surface, 34 matching fill samples in both full and reduced motion | Continue interaction/motion sampling (Checkbox keyboard, Tag removal) |
| 2026-12-14 | batch 202 (Checkbox keyboard + Tag removal replays; no code change) | target/batch202/checkbox-keyboard, target/batch202/tag-remove (local) | Checkbox: 60 frames/surface, checked timeline identical hero↔web (false→true→false→true through the interrupted transition). Tag: off-glyph press/release passed its checker. | Continue interaction/motion sampling |
| 2026-12-14 | batch 203 (Skeleton loop-sync replays; no code change) | target/batch203/skeleton-usage, skeleton-text-replay (local) | Usage: shimmer crossings hero/native/web within 1ms (508.8/750.2/1000.3/1249.5-1250.2/1491). Text Content initial frame passed its checker. 145 frames/surface each. | Continue interaction/motion sampling |
| 2026-12-14 | batch 203b (Spinner loop replay; no code change) | target/batch203/spinner-replay (local) | 121 frames/surface; ring phase aligned all surfaces (diff confined to ring bbox, 660-749px); web gradient AA differs (ref-web 24544 vs ref-mac 9638 at frame 60) — rasterizer class of batch 196 | Continue interaction/motion sampling |
| 2026-12-14 | batch 204 (Button::is_pressed for owned triggers; Accordion/Popover pointer replays) | target/batch204 (local) | Popover trigger fill now [53,146,248] on both ports = HeroUI [53,146,249] while open (was [4,133,246]); remaining ref diff is shadow-blur rasterization over the halo (104k px, bbox 445,245-1155,560). Accordion web diff = fractional glyph positioning (no integer shift; icons identical). Focused forced-press test passes. | Remaining pointer-sequence specimens (Table cluster) |
| 2026-12-14 | batch 205 (Table Usage pointer replay; no code change) | target/batch205/table-usage-replay (local) | 58 frames/surface; frame0 visually identical all surfaces (diff = text glyph rasterization over 16 cells, ref-web 3171053 / ref-mac 1548956 / mac-web 2116155) | Remaining measured-gap clusters |
| 2026-12-14 | batch 206 (Progress Bar/Circle indeterminate loop replays; no code change) | target/batch206 (local) | Circle: mac-web 0 at all sampled frames, ref diff ≤9517 (ring AA). Bar: phase aligned (ref-mac 19367 mid-loop), constant mac-web 86770 confined to label+bar bbox = glyph class of batch 196. 121 + 85 frames/surface. | Remaining animation-loop clusters (Surface) |
| 2026-12-14 | batch 207 (Surface pointer replay + rests; no code change) | target/batch207 (local) | Pointer replay constant across frames (static surface, no press affordance): ref-mac 666606, ref-web 938820, mac-web 578974 — text glyphs over two lines; frames visually identical. Rest captures at 1024 light taken for Usage/Variants. | Remaining measured-gap clusters (Switch/Checkbox/Toggle pointer) |
