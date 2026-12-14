# HeroGPUI 0.16.3 release plan

[Implementation checkpoint and progress](parity/checkpoint-0.16.3/README.md) · [Next agent prompt](parity/checkpoint-0.16.3/CONTINUE.md)

Proposed 2026-12-13. Start from [v0.16.2](https://github.com/Porabuild/HeroGPUI/releases/tag/v0.16.2).
Make 0.16.3 the last planned 0.16.x release. Keep 0.16.2 in production
until the candidate passes. Fix any known in-scope defect in the candidate
before tagging. If a fix needs a breaking change, stop for a version decision.
Keep a recovery path for a newly discovered critical regression or security issue.

## What counts as finished

- [ ] Every supported component, public option, state and transition has an
  explicit outcome. No unexplained pixel differences, untested interactions,
  stale evidence or unresolved release defects remain.
- [ ] Compare the port with HeroUI **3.2.7** and compare native with WASM
  independently. Use the [pinned dependency contract](agents/parity.md)
  and published GPUI 0.3.0. Treat older design checklists as discovery material.
- [ ] Require exact pixels where rendering is deterministic. If an unavoidable
  platform difference or intentional extension remains, record the exact
  region, reason, reproducer, user impact and regression test. Require explicit
  acceptance before tagging and describe the exception in the release notes.
  Never count an exception as an exact match. Approval to ship 0.16.2 does
  not carry over.
- [ ] The same candidate passes the functional, visual, packaging and production
  checks below. A green build alone cannot close a visual review.

## 1. Establish coverage before changing shared rendering

1. Start with Typography as the first end-to-end comparison. Pin fonts,
   locale, time zone, sample data, assets, viewport, scale, theme, state
   and motion clock. Repeat identical captures to identify unstable inputs.
   Preserve the 0.16.2 baseline and separate raw images from any normalized diff.
2. Reconcile the [interaction inventory](parity/interaction-inventory.json)
   in both directions. Map each gallery example to the tagged demo, an
   equivalent [matched fixture](parity/fixtures.md), or an explicitly
   justified port-only case. Review every upstream demo and source delta
   for missing behavior. Record split and merged components. Compare actual
   content, options, dimensions and initial state before trusting a pairing.
3. Resolve the missing reference files for Button outline, Chip vibrant
   palette, DatePicker and DateRangePicker format options without SSR,
   DateRangePicker input container and ListBox scrollbar modes. Check whether
   each is a distinct example, a wrapper or an alias. Reuse a reference only
   with a recorded reason. Prioritize ListBox, Select, Table, Dropdown, Tabs
   and ComboBox for unmatched examples.
4. Expand gallery seeds into concrete specimen IDs for variants and applicable
   states, including options inside loops. Recheck the older Button geometry
   and press, Escape modality, Tabs wrapping, Select clear, Modal deep link
   and Tag removal records against 3.2.7. Rebuild the comparison tools from
   version-controlled sources in a clean checkout. Local capture caches must
   never be required to reproduce a result.

## 2. Fix in dependency order

| Order | Work | Required proof |
| --- | --- | --- |
| 1 | Typography, font fallback, shaping, optical size, tracking, baselines, line height and ellipsis | Compare line breaks, glyph bounds and control heights at wrap boundaries. Retest Typography scale and usage, Toast setup, DateField granularity and long table cells. |
| 2 | Shared layout and paint | Check spacing, hit targets, radii, clipping, shadows, disabled opacity, gradient seams, separators, icon paths and stroke weights. Recheck full-width groups, ColorArea, ColorSwatchPicker, Chip variants and scroll fades. |
| 3 | State, events and API | Exercise documented defaults and overrides, controlled and uncontrolled updates, callbacks and payloads, validation, reset, selection, focus restoration and disabled behavior. Verify that each public builder affects its intended part. |
| 4 | Inputs, collections and overlays | Cover typing, IME composition and paste, deletion, leading zeros, locale changes, wheel and drag, virtualized rows, disabled items, nested overlays, dismissal, anchoring and edge placement. Reproduce the DateRangePicker settled-state mismatch. Preserve TimeField stepper accessibility while comparing like-for-like compositions. |
| 5 | Motion and accessibility | Compare transition paths and focus behavior as described below. Verify semantic roles, names, values, expanded and selected states, errors, keyboard navigation and screen-reader output. |
| 6 | Full regression and performance | Rerun all affected siblings after each shared fix. Compare startup, idle redraws, input latency, dropped frames, memory after repeated mount and teardown, and WASM transfer size against 0.16.2 on the same hardware without the recorder. Investigate regressions beyond measured run-to-run variation. |

For every defect, save the smallest failing case, attach before and after
evidence, add a regression test and verify the fix on each affected platform.
Keep Rust examples, reference metadata, public documentation and generated
web data synchronized. Preserve existing supported API behavior unless the
specific change is documented and compatible with a patch.

## 3. Run the comparison matrix

- **Surfaces.** Compare the pinned React fixture, the GPUI web gallery and
  actual native windows. Start with macOS Metal and Chrome at 1024 × 681
  points and 2×. Include Windows and Linux native rendering, browser font
  and input differences, and the production-style embedded preview. Use
  light and dark themes, 1× and 2×, 360 px narrow layouts, wide layouts,
  and widths immediately around responsive breakpoints. Exercise supported
  scaling, long translations, RTL and custom themes where applicable.
- **Interaction.** Test rest, hover, pointer down, hold, release inside and
  outside, cancel, keyboard focus, activation, blur, selection, mixed,
  loading, read-only, invalid, empty, overflow and disabled states. Assert
  the state actually reached using events or semantics. Include combinations
  such as disabled + selected and focus + invalid. Test mouse and keyboard
  separately and touch where supported.
- **Focus.** Use [hidden Metal captures](../.shots/native_capture.md) for idle
  pixels and a dedicated active-window session for focus-visible, Tab order,
  Escape and restoration. Repeat ListBox and TagGroup with Tab, arrows,
  Space and Enter. Check DateRangePicker and Card after release. Compare the
  visible window with the captured client area at the same scale. Refresh
  native accessibility and route evidence, including the browser IME and
  horizontal scrolling cases in the [platform notes](upstream/gpui-web-scroll-and-ime.md).
- **Motion.** Enumerate each transition, including entry, exit, reversal,
  interruption, rapid repeats, overshoot, loops and reduced motion. Advance
  a controlled clock at each frame time from input through settlement or a
  complete loop. Check position, size, opacity, color, easing, duration,
  focus, hit testing, cleanup and callback order. Verify real-time playback
  separately. Reacquire missing frames. A held screenshot or a single-frame
  trace cannot prove a changing transition. Keep unsupported captures open.
- **Differences.** Retain full-frame and component crops with maximum channel
  error, changed-pixel counts, changed bounds and timing. No blanket text
  masks or global tolerance. Compare platform-specific rasterization against
  repeated same-platform controls and still require matching geometry,
  wrapping, contrast, legibility and behavior. Investigate each regression
  even when the aggregate improves.

## 4. Freeze and qualify the release

1. Keep one candidate branch. Exercise an internal build, fix findings and
   repeat. Do not publish trial versions to crates.io. Resolve the withdrawn
   lockfile versions of pin-project-lite and the Serde family, test clean
   dependency resolution, and preserve exact GPUI pins. Check the GitHub
   release immutability setting with the maintainer before publication.
2. Prepare the version, changelog, migration notes, examples, licenses and
   generated data **before** final evidence collection. Follow
   [RELEASING.md](../RELEASING.md) and the [workflow gates](agents/workflow.md).
   Run patch compatibility checks against 0.16.2 for each library, package
   lists, publish dry run, clean consumer builds and CLI installation.
3. Run the [parity audits and reader tests](agents/parity.md), workspace
   tests, formatting, lint, cargo-deny, feature combinations, docs, gallery
   sweep, accessibility pass, browser smoke and visual matrix in CI.
   Include negative tests for missing evidence, stale captures, shifted
   geometry, wrong states and incomplete animation sequences.
4. Refresh the inventory and [coverage report](parity/coverage-report.md)
   after the last input change. Each verified specimen needs hashed,
   repository-backed upstream, native, WASM and test evidence bound to the
   current fingerprint. Resolve every outstanding review. Keep approved
   deviations, platform limits and genuinely inapplicable cases individually
   justified. Fail release qualification on missing, unreviewed, stale,
   measured-gap or implemented-but-unverified cases. A changed fingerprint
   requires renewed review.
5. Have a second reviewer reproduce the release checks from a clean checkout.
   Exercise upgrade from 0.16.2 and fresh installs on each supported OS.
   Verify the proposed rollback before merging. Any new defect reopens the
   candidate. No known fix is assigned to 0.16.4.

## 5. Publish once and verify

After sign-off, merge the tested tree. Verify master CI and the exact
production gallery artifact against the merge before pushing the annotated
tag. Follow the [production checks](../web/DEPLOYMENT.md), including lazy
loading, live example switching, search focus, deep links and theme changes.
Verify release workflow success, binary attestations, licenses, clean launches
and all registry versions from an empty consumer project. Check the public
site again after publication and monitor initial reports.

If deployment fails, restore the last good website and investigate the
failed stage. Never move a published tag or replace registry contents.
Escalate a genuinely necessary emergency fix rather than promising that
unknown future defects cannot occur.
