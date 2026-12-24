# Changelog

All notable changes to HeroGPUI are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). One
version covers `herogpui`, `herogpui-core`, `herogpui-theme`,
`herogpui-components` and `herogpui-gallery`.

## [Unreleased]

### Changed

- The minimum supported Rust version is now 1.101 (`rust-toolchain.toml` pins 1.101.0). Nothing in the public API changes.

## [0.17.1] - 2026-12-24

### Changed

- Endless animations no longer render the whole enclosing view on every display frame. `Spinner` turns through GPUI's scene-level `Svg::with_timed_transformation` and renders nothing to do so; spinners with the same duration now turn in step. `Skeleton` advances 40 times a second and indeterminate `ProgressBar` / `ProgressCircle` 80 times, on a shared clock so that many cost no more than one, and the text caret blinks in 50ms steps.
- Gregorian `Calendar` and `RangeCalendar` grids build one localized month heading per month shown instead of one per day cell.

## [0.17.0] - 2026-12-22

Upgrading from 0.16: see the
[migration guide](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.17.md)
for each breaking or additive change, with before/after code.

### Added

- Serializable component recipes (`ThemeDocument::components`, `ComponentThemesDocument`, `ThemeDocument::from_theme`, `ThemeSerializeError`, and `ThemeBuilder::refine_components`) across all 19 `ComponentThemes` style documents (`serde` feature).
- Newly supported HeroUI v3.2.7 props and native AccessKit semantics: `Modal::role`, `Drawer::role`, and `AlertDialog::role` (`DialogRole`), `InputGroup::role` (`InputGroupRole`), `Calendar::format` and `RangeCalendar::format` (`DateFormatOptions`), AccessKit `SortDirection` (`aria-sort`) on sorted `Table` column headers, and AccessKit `HasPopup` on owned popup-opening controls (`Select`, `Autocomplete`, `ComboBox`, `DatePicker`, `DateRangePicker`, `ColorPicker`, `Sheet`, `MenuBar`, and `Menu` submenus).
- Semantic headless UI test helpers in `herogpui::test` (`SemanticNode`, `TestWindowExt::{semantic_nodes, by_role, get_by_role, click_by_role}`, and re-exported `Role`, `HasPopup`, `SortDirection`, `Toggled`).
- Desktop integration helpers: `MenuBar::{menus, to_os_menus}` and `MenuBarMenu::{key, label, to_os_menu}` for native OS menu bars, `extend::record_focus_bounds` (wired into `Calendar` and `RangeCalendar` active day cells for keyboard `ContextMenu` anchoring), and the `examples/desktop-workbench` multi-pane reference example.
- `Tabs` & theme foreground tokens (#66): `TabTriggerState` and `TabItem::trigger_fn` for stateful custom/icon-only tab triggers; optional foreground tokens on `TabsStyle` (`tab_foreground`, `tab_hover_foreground`, `selected_foreground`), `SelectStyle` (`row_foreground`, `row_hover_foreground`, wired across `Select`, `ComboBox`, and `Autocomplete`), and `TableStyle` (`row_foreground`, `row_hover_foreground`, `selected_row_foreground`) with matching `ThemeDocument` / JSON schema fields; and `herogpui_core::composite_over` for Porter-Duff source-over color compositing.

### Changed

- **Breaking (`herogpui-components`):** `anim::hover_fade` now takes 6 parameters with a `HoverFadeSpec` parameter struct (`anim::hover_fade(el, id, HoverFadeSpec::new((idle, hovered)), round_corners, window, cx)`) instead of 8 positional parameters, eliminating the `clippy::too_many_arguments` suppression.
- Replaced remaining Rust source-text pin assertions with behavioral tests (`docs/parity/source-pins.json` baseline burned down to 0) and split the `input`, `select`, `slider`, `table`, and `util` modules into focused submodules.

### Fixed

- Gallery and design token consistency (`REFERENCE_TODAY` `2025-12-25` determinism across native and web previews, tokenized scrollbar/skeleton/calendar surfaces, and refreshed upstream GPUI `=0.3.0` patch notes under `docs/upstream/prs/`).
- `Tabs`, `ScrollShadow`, `ToggleButton`, and shared hover/tint paths (#66): dark translucent `Tabs` trays composite over the opaque backdrop before applying `hover_fill(true)` so hovered tabs stay dimmer than the selected indicator; per-tab interaction tracking and sibling hover clearing eliminate stale hover across repeated tab switches without intermediate mouse moves; `ToggleButton` reads `hovered` instead of `pressed` for resting hover; `anim::hover_fade` (`interaction: None`) and `anim::field_chrome_ramp` repaint on `true -> false` leave transitions while `Pagination`, `Calendar`, and `RangeCalendar` nav buttons keep `hover_fade` mounted with `.suppressed(...)`; `ScrollShadow` falls back to solid `sx` background and composites translucent fade colors; direct GPUI 0.3.0 `Svg` children without an explicit color receive resolved foreground tinting across `Tabs`, `TagGroup`, `Select`, `Accordion`, and `Pagination`; theme-derived washes in `Button`, `Dropdown`, and `Table` scale alpha via `.opacity(...)` instead of overwriting it.
- Windows gallery QA and desktop polish (#64): `Table` enables `focus_visible` when pressing `Down`/`PageDown` from a clicked header into body rows; Color Picker open/placement specimen uses `demo_overlay`; Introduction cards prevent bullet dot collapse and text overflow; Input invalid specimen sets `is_invalid(true)`; `DocsCodeBlock` preserves rounded bottom corners; Drawer Usage copy matches `DrawerPlacement::Right`; Installation docs updated to `0.17.0` and `Inter Variable`; Windows `.shots` scroll drivers route scroll events and `WM_MOUSEWHEEL` coordinates reliably.

## [0.16.3] - 2026-12-14

### Added

- `Button::is_pressed(bool)` forced pressed presentation for owned triggers (the state RAC's PopoverTrigger holds while open), `SearchField::aria_label`, `Modal::header_child`, and `Disclosure::trigger_child` composed-heading seam. All additive; recorded in `extra_audit.py`.

### Fixed

- Sheet occupation picker: search field carries its `aria-label` ("Search occupations") and the empty state paints the upstream magnifier composition.
- Modal scroll-behavior explanation now lives in the header and stays pinned under inside scrolling.
- Accordion trigger hover wash returns immediately after close under a stationary pointer (fade stays mounted while open).
- ColorPicker area is the upstream 224px square in a 248px popover; disabled ColorArea gradient texture raised to 1024px.
- Chip Variants dashed-circle placeholder replaced with the verbatim gravity-ui CircleDashed path; Label & Messages Usage now mirrors upstream's Basic demo.

### Parity work

- Continued the 0.16.3 stabilization matrix (batches 191-228 in `docs/parity/checkpoint-0.16.3/`): pointer/keyboard/loop replays re-verified across Button, Checkbox, Tag Group, Skeleton, Spinner, Progress, Accordion, Popover, Table, Select, ListBox, DateRangePicker, Switch/Toggle, TextField, InputOTP and the single-specimen tail. Remaining differences are the recorded platform rasterizer classes (glyph stem-darkening, shadow blur, fractional glyph positioning) and entry-animation phase in the replay harness; no specimen is counted verified without bound evidence.

## [0.16.2] - 2026-12-12

### Fixed

- Full-width horizontal toggle groups now accept clicks across each icon button’s entire slot.
- Disabled color areas composite their gradient before dimming. Scroll shadows appear as soon as layout detects overflow.
- Web time fields use browser language preferences. The gallery aligns heading spacing, body type and full-width button layouts across desktop and web.
- Hidden macOS previews clear unintended hover and can record frame sequences.

See the [upgrade notes](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.16.md) for behavior changes and remaining visual differences.

## [0.16.1] - 2026-12-12

### Fixed

- Reduced motion keeps buttons at their intrinsic width and dismisses overlays immediately. Tooltips that skip animation respect both delays.
- Vertical tabs preserve the tab list width alongside the panel. Forms repaint when server validation errors arrive.
- Color areas tile on physical pixel boundaries. Opaque color ramps now interpolate consistently across Metal and web.
- The macOS gallery loads the same typefaces as the browser and supports hidden Metal captures. Web previews wait for startup and clear notifications when switching examples.
- Corrected gallery examples, preview links, and reference fixtures.

## [0.16.0] - 2026-12-11

Upgrading from 0.15: see the
[migration guide](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.16.md)
for each breaking or behaviour change, with before/after code.

### Changed

- Migrated workspace GPUI dependencies from `gpui-pre` / `gpui-pre-platform` `=0.3.11` (`zed@f816e1f`) to official `gpui` `=0.3.0` and `gpui_platform` `=0.3.0` (`zed@d68056d`), and bumped the minimum Rust version to 1.100 (matching `rust-toolchain.toml`'s 1.100.0 pin, required by `gpui-macros 0.3.0`). Downstream crates directly invoking GPUI proc-macros (`#[gpui::test]`, `#[derive(IntoElement)]`, etc.) must also list `gpui = "=0.3.0"`, and direct `cx.open_window` callers now use GPUI 0.3.0's async `Task` API. See [`docs/migration-0.16.md`](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.16.md).
- Website: added `/docs/extensions` generated from `llms.txt` with live links to component examples (#54), published `docs/migration-*.md` as generated `/docs/migration` pages, and documented the full public `extend` module on the styling guide.

## [0.15.5] - 2026-11-25

### Fixed

- `Slider`, `ColorSlider`, and `ColorArea` thumbs no longer jump to the pointer when grabbed off-center; drags follow the pointer delta from the grab point, while pressing the track outside a thumb still seeks directly.
- `Dropdown` and `Menu` panels no longer snap when a transition is interrupted: closing during entry or reopening during exit continues smoothly from the visible frame.

## [0.15.4] - 2026-11-23

### Fixed

- Shrunk in-window `Tooltip` viewport edge insets proportionally when a tooltip fits inside a compact window without room for 8px margins on both sides, preventing vertical or horizontal clipping inside compact bar windows.

## [0.15.3] - 2026-11-22

### Fixed

- Expanded `SliderSize::Sm` pointer hit testing across an 18px interactive hit box (both horizontal and vertical) and increased the compact rail and knob from 6px / 12px to 8px / 14px so clicks and drags anywhere on the overhanging handle register reliably without altering `SliderSize::Md`.
- Kept in-window `Tooltip` popups inside the window viewport by measuring triggers, flipping across the primary axis and clamping with an 8px edge margin, aligning arrows and entry/exit slide offsets with the resolved placement, capping width and wrapping oversized tokens on narrow viewports, and raising deferred tooltip priority above popovers and menus.
- Updated `url` from `2.5.8` to `2.5.9` to resolve `RUSTSEC-2026-0592`.

## [0.15.2] - 2026-11-15

### Added

- Reusable tooltip presentation boundary (`TooltipPresenter`, `TooltipPresenterMode`, `TooltipPresentationRequest`, `SeparateWindowTooltipPresenter`, `position_tooltip_popup`, and `Tooltip::{presenter_mode, presenter, exclude_from_capture}`) so compact owner windows can display tooltips in non-activating popup or native OS surfaces while retaining HeroGPUI hover, focus, delay, warmup, cooldown, Escape, and unmount lifecycles.
- `Select::fit_panel_width` and `Select::intrinsic_panel_width` for intrinsic menu-width sizing across icons, labels, and selection indicators without manual app-side measurement.
- `TooltipStyle`, `PopoverStyle`, `TextAreaStyle`, and `TabsStyle` in `ComponentThemes`, `.recipe(..)` on `Tooltip`, `Popover`, `TextArea`, and `Tabs`, opt-in unknown-recipe diagnostics via `set_unknown_recipe_diagnostic_handler` / `with_unknown_recipe_diagnostic_handler`, a serializable-recipes design proposal (`docs/serializable-recipes-proposal.md`), and Windows `gpui_windows` upstream patch drafts (`docs/upstream/prs/06`–`08`).

### Fixed

- Scrollable `Dropdown`/`Menu` and virtualized `Select` focus-ring clipping at viewport edges, including zero panel padding, narrow panels, first/selected/last rows, and fractional DPI alignment, without altering row geometry.
- AccessKit `Expand` and `Collapse` actions on `Select` and `SetValue`, `Increment`, and `Decrement` actions on `Slider`, honoring disabled controls, controlled callbacks, range thumbs, and invalid bounds.
- Keyboard `Enter` and `Space` press ownership across focus changes so shared pressable triggers clear pressed visuals when focus moves before key-up.

## [0.15.1] - 2026-11-10

### Added

- Select `item_content` replaces visible option content while preserving
  collection labels, typeahead, selection and the owned indicator. Panel gap
  and minimum width can be set directly or through SelectStyle recipes.
- ColorSwatchPicker group `sx` supports constrained palettes; keyboard columns
  follow the rendered allocation and swatches fit resized cells.
- Popover panel width and accessible-name builders, Modal width and padding
  builders, and Switch `control_scale` support compact composed panels while
  preserving their interaction and motion ownership.

### Fixed

- Button, standalone ToggleButton and CloseButton apply painted styles to
  their skins and placement/opacity to the resting slot. Explicit metrics
  override theme values, semantic foregrounds reach the painted content, and
  custom backgrounds scale with held controls.
- Content-fit measurements are scoped to each window and instance and update
  when labels change. Relative-width controls keep the requested footprint.
- Pressable controls and collection rows keep accessibility metadata on the
  actionable owner. Button and open-Popover keyboard contexts allow consumers
  to isolate native activation from application shortcuts.
- Gallery regression checks follow the complete custom popover surface,
  including panel sizing and full-width content.

### Changed

- The consumer skill targets HeroUI 3.2.7 and HeroGPUI 0.15.1, documents the
  newly published APIs, and distinguishes natural ListBox rows from virtual
  viewports.
- `docs/migration-0.15.md` now also covers the behaviour and visual changes
  an application could rely on — validation timing, list/overlay keyboard and
  pointer behaviour, the Drawer handle, the Calendar year picker, the
  DateField hint, popover and InputGroup layout, and accessible names — and
  `llms.txt` lists Sheet under Overlays. README, `llms.txt` and the website
  docs no longer hard-code component or page totals.

## [0.15.0] - 2026-11-09

Upgrading from 0.14: see the
[migration guide](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.15.md)
for each breaking or behaviour change, with before/after code.

### Breaking

- `is_command_palette_shortcut` takes `&App` as a second argument: GPUI's
  `Modifiers::secondary()` now resolves Cmd-vs-Ctrl from the runtime
  platform. `extend::shift_wheel_scroll_x` takes `&ScrollEvent` (GPUI
  renamed `ScrollWheelEvent`) and the handler's `&mut Window`, which it
  refreshes after moving the offset. See
  [`docs/migration-0.15.md`](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.15.md).
- The minimum Rust version is 1.99 (was 1.98), matching
  `rust-toolchain.toml`'s 1.99.1 pin.

### Added

- HeroUI 3.2.7 `Sheet`: four placements, controlled and uncontrolled state,
  partial pixel/fraction snap positions, detached panels, nested sheets,
  mouse handle gestures, modal focus, close controls and lifecycle callbacks.
  The reference records native limits for DOM touch gestures, arbitrary CSS
  lengths, retained inert content and perspective scaling. Closing removes
  caller content immediately while the measured panel chrome exits, keeping
  closed controls out of the interaction tree.
- Slider step dots and marks through `show_steps`, `marks` and `SliderMark`,
  with bounded decimal dot generation, custom labels and RTL input/geometry.
- `CloseButton::aria_label` overrides the localized accessible name.
- `KbdKey`, `KbdAbbr` and `KbdContent` port `Kbd.Abbr` and `Kbd.Content`:
  HeroUI 3.2.7's 22 named keys, with `KbdKey::symbol()` and
  `KbdKey::label()` taken from v3's `kbdKeysMap` and `kbdKeysLabelMap`.
- `DrawerHandle` is the drawer's drag handle as an opt-in part, composed
  where v3's examples compose `Drawer.Handle`.
- `Calendar::year_picker` and `RangeCalendar::year_picker` compose the
  year-picker trigger. `is_year_picker_open`, `default_year_picker_open` and
  `on_year_picker_open_change` imply it, and `DatePicker` and
  `DateRangePicker` turn it on, as their v3 popovers do.
- `Alert::description_content` takes element content after the description
  text (v3's `Alert.Description` accepts a ReactNode). `TextArea::height`
  sets a pixel floor in place of the `rows`-derived one.
- The gallery's interaction sweep (`cargo test -p herogpui-gallery`)
  hovers and presses every component example headlessly. It fails when a
  frame does not return to rest, a fade moves away from rest as the
  pointer leaves, a hover or press fill paints over text, or redraws never
  settle.
- The web gallery smoke (`pnpm run gallery:smoke`, and the `wasm-smoke` CI
  job on every pull request) boots the wasm gallery in headless Chrome and
  renders every example in the light theme and each page's first example
  in dark. It also types into the text fields through the browser's IME
  path, including select-all, and checks vertical, horizontal and
  shift+wheel scrolling. Any page error or wasm panic fails it.
- `aria_label(..)` on Button, ToggleButton, Checkbox, Switch, Select,
  Slider, ColorSlider, ColorField, InputOTP, Input, TextField and TextArea:
  the accessible name for a control whose label is an icon or a composed
  element, as React Aria's `aria-label`. It wins over a derived label.
- `.shots/ax_tree.py` reads the native gallery's macOS accessibility tree,
  the attributes VoiceOver reads. For each component page it checks that
  every control has a name, that checkbox and range values are well formed,
  and that interactive pages expose a control. It is the automated stand-in
  for screen-reader testing (macOS only; needs the Accessibility
  permission). `docs/parity/runs/native-a11y.json` records its run.
- Scripted runs are kept as checked files in `docs/parity/runs/`: the
  interaction sweep (`.shots/record_sweep.py`) and the web smoke, each
  keyed by gallery section. The parity inventory indexes them with their
  hash and whether the sources they ran on are still current. The
  coverage report lists them with the number of sections that have a
  current passing run. A run never marks a specimen verified.

### Changed

- GPUI updated from `gpui-pre` 0.3.5 to 0.3.11 (`zed@f816e1f`) and Rust
  from 1.98 to 1.99.1; ICU to 2.4.0, `syn` to 3.0.9. The wasm32 gallery
  now builds on the pinned stable toolchain — since `gpui-pre` 0.3.10
  `gpui_platform` forwards `gpui_web`'s `multithreaded` default, and this
  workspace turns `gpui_platform`'s defaults off, so the nightly-only
  `wasm_thread` stays out of the graph; the multi-threaded web platform is
  the `herogpui` facade's opt-in `multithreaded` feature. GPUI animations
  now run on the background executor's clock, so the component motion
  tests advance the test clock deterministically instead of sleeping, and
  `Sheet`'s transition interpolates on that same clock so its painted
  position and `on_animation_end` timer cannot disagree. On macOS the
  `block` 0.1.6 future-incompatibility warning is gone (0.3.11's graph
  has no `metal`, `cocoa` or `block`). Select, ListBox, TagGroup and
  Table read Cmd-vs-Ctrl from the runtime platform (`platform_info()`)
  instead of `cfg!(target_os)`, so the web build on a Mac uses Cmd, as
  React Aria does.
- Website: Next.js 16.4.5 (security release), React 19.3.1, TypeScript 7,
  shiki 4.5, lucide-react 1.65, oxlint 1.90, oxfmt 0.75, pnpm 10.34.9;
  FontTools 4.68 for the web font subsets.
- Pin HeroUI documentation, styles, demos and website dependencies to 3.2.7;
  inherited behavior uses React Aria 3.53.1 / Components 1.22.1 and Stately 3.51.0.
- Picker popovers use the nested row radius; Dropdown keeps its minimum on
  narrow windows and stays within the viewport. Toast actions move below text
  on narrow windows, and calendar weekday labels cannot widen their columns.
- Overlay motion audits read HeroUI's named CSS animations. Drawer recovers
  when a pointer drag loses its button state.
- Drawer draws no handle unless `DrawerHandle` is composed. A plain
  `Calendar` or `RangeCalendar` heading is a label unless the year picker is
  composed. `DateField` no longer adds a default "MM/DD/YYYY" description.
- Input, TextArea, SearchField, InputGroup, ComboBox, NumberField, Checkbox,
  Switch, TimeField, DateField, DatePicker, DateRangePicker and ColorField
  show validation the way React Stately's `useFormValidationState` does.
  Under `ValidationBehavior::Native`, `validate` and constraint errors appear
  from a snapshot taken when the user commits the field, or submits the form,
  while controlled and server errors stay live. Each field commits where
  React Aria's does: text fields, TimeField and DateField when the user
  changes the value and leaves the field; NumberField also on Enter and on
  every step (stepper buttons, arrows, Home/End, wheel); ColorField on Enter,
  every step, and on blur when the text changed or parses; Checkbox and
  Switch on every toggle; DatePicker on a calendar pick; DateRangePicker once
  a range is complete. `Allow` shows everything live, and a form reset clears
  what is shown. See [`docs/migration-0.15.md`](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.15.md).
- Focused empty fields keep their placeholder, with the caret at its start,
  as HTML inputs do.
- Hovering a Select or ComboBox option moves the keyboard cursor, unless the
  cursor was placed from the keyboard, as React Aria's `shouldFocusOnHover`
  does. A press outside an open ComboBox closes it and also reaches the
  control underneath (React Aria's non-modal popover).
- Popover panels float above later page content instead of reserving layout
  height. The Toast stack expands only while the pointer is over it.
- In the dark theme, Toast, Toolbar, Sheet, Modal, Drawer and the date-picker
  popover draw HeroUI's inset `shadow-overlay` hairline.
- InputGroup slots own the 12px inset, so an icon prefix is padded like a
  text addon.
- Skeleton follows v3's shimmer: a soft full-width band crossing from -100%
  to +200% over 2s, clipped to the rounded shape. The pulse follows
  `animate-pulse`'s timing curve.
- Gallery Usage examples port v3's basic Usage demos exactly, and custom
  styling moves to a trailing "Styling Overrides" example on each page. Page
  sections follow v3's order.

### Fixed

- Screen readers could not name many controls: GPUI derives no accessible
  name from text children. A string `label("…")` now names Checkbox and
  Switch. Pagination's page and Previous/Next buttons, the ComboBox button
  ("Show suggestions"), Table selection checkboxes ("Select", "Select
  All"), ToggleButtonGroup items and InputOTP slots now carry names.
  ColorSlider sliders report their channel name, range and value, and
  ColorArea exposes its two channels as sliders. Every gallery example is
  named, and the audit finds no unnamed control on any page.
- The web gallery no longer crashes on the first scroll over a
  ScrollShadow (and the Tabs strips built on it): its scrollbar read
  `std::time::Instant`, which panics on `wasm32-unknown-unknown`. A
  component test now fails on any `std::time::Instant` or `SystemTime` in
  shipped sources (`web_time` is the portable spelling).
- ColorSwatchPicker no longer asks GPUI to rasterize a zero-size checkmark
  for every unselected swatch on every frame, which logged
  `can't render at a zero size` each time.
- Shift+wheel scrolls horizontal ScrollShadows and Tables in the browser.
  The helper moved the offset without repainting, and the Table's own
  horizontal scroller never called it.
- The embedded web gallery follows a host theme change at once. The
  `set_theme` bridge activated the theme without notifying the window, so
  the preview kept the old theme until the next pointer event.
- A DatePicker or DateRangePicker calendar pick now replaces the field's
  text when the user had typed a date the picker rejected (out of range or
  unavailable). The stale text used to stay in the field, as React Aria's
  shared field/calendar value does not allow.
- Select, ComboBox and Dropdown open with the selected item highlighted, as
  React Aria's list autofocus does. Without a selection, Select and
  Dropdown open onto the first item from Enter, Space or ArrowDown and onto
  the last from ArrowUp.
- The Dropdown trigger opens on ArrowDown and ArrowUp, and on the Alt+Arrow
  chords; a long-press trigger opens from the keyboard only through its Alt
  chords.
- Removing the highlighted item from an open Select, ComboBox or
  Autocomplete moves the highlight to the next enabled item, or the previous
  one, instead of clearing it.
- The gallery's All Components page no longer panics: `Page::Sheet` had no
  overview preview tile. A gallery test now builds every component page's
  preview headlessly, so a page missing a tile fails in CI.
- Focus rings on pill controls clamp their SVG corners to the fitted circular
  radius, keeping the glow and gap even around the control instead of stretching
  the corner arcs into ellipses.
- The hover fade no longer paints its colour on both the element and its
  fill. Translucent fills (Danger Soft, Outline, Ghost, Accordion, soft
  Tabs) had stayed darker after one hover. Leaving mid-fade now reverses from
  the colour on screen instead of snapping to the full hover colour. Button
  and ToggleButton press colour is part of the same fill, so pointer and
  keyboard presses both show it. Fills no longer cover labels in Pagination,
  Tabs, Calendar, RangeCalendar and ColorField.
- Arrow keys after a click show the focus ring: keyboard modality is
  recorded before a component handles the key. Input OTP shows its ring after
  a mouse click too.
- Number Field keeps its value and steppers visible while focused. Pressed
  steppers keep the rounded outer corners, and pressing one keeps the
  field's focus.
- Date and time fields highlight a segment only while the field is focused.
- Color Swatch Picker draws a round selection ring with the field shadow, and
  its arrow keys move focus after a click. Slider and swatch focus rings are
  crisp outlines that follow the round thumb.
- Progress Circle instances without an id no longer share one animation
  slot. A determinate ring had painted a quarter arc next to an
  indeterminate one.
- Avatar images fill their box instead of shrinking into a pill.
- Opening a gallery Modal, Drawer or Alert Dialog no longer pushes the page
  down under the backdrop. Select and ComboBox demos start closed, so the
  first click opens them.
- The Link Render Function example keeps one width in every state. Its
  shorter hovered label had resized the link under the pointer, so
  hovering its end flickered between states every frame.
- Autocomplete now seats its list cursor when the pointer rests on an
  enabled row, so the next arrow key continues from the hovered item
  instead of jumping back to the top.
- Select and Dropdown typeahead scrolls the matched row into view, the
  way React Aria keeps the focused key visible, instead of moving the
  cursor to a row still below the fold.
- List typeahead ignores Ctrl, Alt and platform chords, so a shortcut
  like Ctrl+B can no longer be mistaken for typing the letter B.
- Dropdown's list cursor follows its item by key: it stays on the same
  row when the items reorder and clears when that row becomes disabled,
  instead of tracking a stale index or repairing onto a neighbour.

## [0.14.0] - 2026-09-29

### Added

- `ContextMenu::recipe(name)` forwards `Theme.components.menu` recipes to
  the panel, as `Dropdown::recipe` does, so a context menu takes the same
  row hover fill, `panel_min_width`, padding and radius as the app's other
  menus. `ContextMenu::item_content` forwards the row label render closure.
- `item_start_content(|key, InteractiveState| -> Option<AnyElement>)` on
  `Menu`, `Dropdown` and `ContextMenu` (HeroGPUI extension) draws a caller
  element as each row's leading content in place of `MenuItem::icon`'s asset
  path. `None` keeps the item's icon, and submenus inherit the closure.

### Fixed

- `extend::app_focus_root` no longer steals the focus from a handle focused
  before its first paint, such as a view focusing itself while its window
  opens. The root now claims the focus only when the window has none or the
  focused element has left the tree; the first Tab with nothing focused
  still reaches the first tab stop.

## [0.13.0] - 2026-09-29

### Changed

- The component integration tests run as nine feature-area suite binaries
  instead of one binary per source file. Module filters retain focused runs,
  and a suite integrity test catches unregistered sources.
- Keyboard ContextMenu opening uses the focused HeroGPUI control's last
  painted bounds as its anchor when available; unrecorded content keeps the
  area-corner fallback. Dismissal still restores the previous focus.
- Website: the search palette follows the ARIA combobox pattern (a
  `combobox` input with `aria-activedescendant` over a `listbox` of
  `option`s, and a polite result count), and it indexes each component's
  Rust builders and types from the generated reference data, so
  `selection_mode` or `ListBoxItem` finds the component and opens its
  builder table.
- Website: every page has its own canonical URL, Open Graph and Twitter
  title and description; the site serves `sitemap.xml` and `robots.txt`;
  component pages link their primary type on docs.rs and their source file
  on GitHub at the release tag.
- Website: a `Content-Security-Policy` with `frame-ancestors` on every route
  (the WebAssembly gallery gets `'wasm-unsafe-eval'` and hashes of its inline
  scripts), and the security headers now also reach the bare `/herogpui`
  root. The landing specimen starts fetching the artifact on pointer, focus
  or touch intent instead of on the click. The 82 full-page captures no page
  showed are no longer published under `web/public/shots/` (the catalog
  tiles stay; `.shots/` keeps the goldens), and the unused `NativeShot` and
  `ShotWindow` components are removed. `web/DEPLOYMENT.md` records that pull
  requests already get Vercel preview deployments.

### Added

- Components with an `sx` root slot implement GPUI's `Styled` trait, so
  callers can use `.bg`, `.w`, `.rounded` and other style methods directly.
  Direct methods and `sx` compose in builder order on the same root slot;
  independent child parts retain their own styling.
- `TableColumn::frozen(true)` fixes leading columns and the selection column
  while the other columns scroll horizontally. Frozen columns are displayed
  first; column moves stay within their region, and cell keyboard navigation
  reveals scrolling cells. The header and plain or virtual rows share the
  horizontal offset.
- CI checks the four library crates' public API with `cargo semver-checks`
  against their latest crates.io release on every pull request (a deliberate
  break carries the `semver:breaking` label), and the release workflow runs
  the same check before the GitHub Release and any publish.
- CI builds each library crate with `--no-default-features`.
- `.shots/lint.sh`: the lint gate (workspace-lint inheritance, clippy with
  warnings denied, cargo-deny) in bash, so it runs on macOS and Linux without
  PowerShell; CI calls it with `--require-deny`, and `--self-test` proves the
  inheritance check. `.shots/lint.ps1` now only forwards to it.
- `.shots/stale_docs_audit.py`, part of the parity audit set: fails when a
  retired fact (a test-binary count, "Git GPUI", a stable wasm32 build, the
  PowerShell-only lint gate) reappears in CI or agent guidance.
- `.shots/package_audit.py` fails when `rust-toolchain.toml`'s pin stops
  being a release of `rust-version` or clippy's `msrv` differs, the reason CI
  needs no separate MSRV job.
- `docs/upstream/prs/`: ready-to-submit upstream Zed patches and PR
  descriptions against `zed@d89e9c2` (`gpui-pre` 0.3.5) for the retired
  deviations (`aria_current`, spread-shadow corner radii, rounded content
  masks, web shift+wheel) and the web IME-mirror resync after paste, with
  submission steps; and the HeroGPUI-side design for anchoring a
  keyboard-opened ContextMenu at the focused element.
- `docs/upstream/gpui-web-multithreaded.md`: why the multi-threaded web
  platform (COOP/COEP) was evaluated and not adopted.
- `docs/upstream/gpui-block-future-incompat.md`: where the `block` 0.1.6
  future-incompatibility warning on macOS builds comes from (the GPUI macOS
  stack, and HeroGPUI's own `locale_config` dependency) and the upstream fix
  to request.

### Changed

- The `Cargo.toml`-profile (-O1/-O3) test job also runs on pull requests
  labelled `ci:opt-levels` or touching build configuration (`Cargo.toml`,
  `Cargo.lock`, `rust-toolchain.toml`, `.cargo/config.toml`, the CI Rust
  environment or the test wrapper); it stays push-only otherwise.
- The lint inheritance check now also covers `examples/*` and only accepts
  `workspace = true` inside `[lints]` (or top-level `lints.workspace`), not
  under any other table.
- The WebAssembly gallery artifact is no longer committed (the ~19 MB
  `web/public/gallery/herogpui_web_bg.wasm` and its glue are removed from the
  tree; history keeps them). CI's `wasm` job builds it with
  `.shots/build-wasm.sh` and a new master-push-only `wasm-publish` job uploads it to the
  `gallery-<key16>` prerelease per hash of the wasm build inputs (assets
  attached while it is a draft, so it works with immutable releases on);
  `pnpm run build` in `web/` downloads the artifact for its checkout and
  verifies its SHA-256 first (`web/scripts/gallery-artifact.mjs`). Vercel
  pull request previews use master's artifact with an "earlier build" banner,
  production waits for CI and never ships a mismatched gallery, and a local
  `.shots/build-wasm.sh` build takes precedence. `wasm-parity.json` now
  records the artifact key and example bodies only (`pnpm run wasm:manifest`
  after a Rust change; no rebuild).
- The wasm build runs binaryen `wasm-opt -O1` (version_133, pinned by version
  and archive digest in CI): -3.6% raw, -0.5% brotli. `-Oz` was measured and
  rejected: 10.7% smaller raw but 3.8% larger compressed.
- `.shots/lint.sh` (CI's lint gate) runs clippy a second time with
  `--all-features`, so `missing_docs` and clippy reach the feature-gated code
  (`herogpui-theme`'s `serde` and `watch`, `gallery-source`).
- `herogpui-components` reads the system date/time locale itself
  (`system_locale.rs`) instead of through `locale_config`, which removes
  HeroGPUI's own path to the `block` 0.1.6 future-incompatibility warning on
  macOS. The sources and precedence are unchanged: the POSIX environment
  first on every platform (`LC_ALL`, `LC_TIME`, `LANG`, then `LANGUAGE`), then
  the macOS Region (`NSLocale.currentLocale`) or the Windows regional format,
  with the preferred languages as fallbacks.

### Removed

- Four dead `cargo-deny` advisory ignores and the `allow-git` list from
  `deny.toml`; the workspace has no git dependencies, so any git source is
  now denied.

### Fixed

- `Table`: a focused row's inset ring and a selected cell's ring no longer
  widen their column. Both are cell-wide overlays, and the intrinsic
  measurement that floors each column's track read them as content, so the
  floor grew by the cell padding on every frame they were shown.
- `Autocomplete::radius` now overrides only the detached panel, as documented;
  the closed trigger keeps the field chrome's `--field-radius` instead of
  also painting the override.
- Stale CI, release and agent guidance: test-binary counts, "Git GPUI is not
  registry-publishable", "stable wasm32 build", "unpublished" crates,
  "does not publish to crates.io", and advisory reasons naming `gpui 0.2`.
- Website: a component page's live preview no longer takes keyboard focus
  when it boots, so Cmd/Ctrl+K search and page keys keep working; the frame
  takes focus on the first click or Tab into it, and forwards Cmd/Ctrl+K to
  the page while the reader works inside it.

### Added

- `VirtualList` uniform mode: `VirtualListHandle::uniform(count)` lays every
  row out at the first row's measured height (GPUI's `uniform_list`), and
  without `.height(..)` the list sizes to its rows. `VirtualListScroll::Center`
  centres a row that is not fully visible, clamped at both ends (in measured
  mode, a row laid out in the last frame; any other falls back to `Top`).
  New handle readings for both modes: `viewport_bounds()`,
  `remaining_below()`, `is_scrolled_to_top()`, `is_scrolled_to_end()` and
  `is_uniform()`.
- `TreeView`: Shift range selection in `SelectionMode::Multiple` —
  Shift+Up/Down and a Shift press select the visible, enabled rows between
  the anchor (the last row a press or Space selected) and the target, as
  React Stately's `extendSelection` does and as `ListBox` already did;
  Shift+Home/End only move the cursor. Rows render through a uniform
  `VirtualList`, so under the new `max_h(px)` (or in a height-bounding
  parent) only the rows in view are built and the keyboard cursor scrolls
  into view; an uncapped tree keeps its geometry. Each row reports
  `aria-posinset`/`aria-setsize` among its siblings, as React Aria's
  `useGridListItem` does for tree rows. A "Large Tree View" gallery section
  on the List Box page shows two thousand open rows.
- `ResizablePanel`: pixel limits `min_size_px` / `max_size_px`, combined
  with the percentage limits (the stricter wins) against the group's
  measured length for the initial layout, drags, keys and window resizes;
  `collapsible` and `collapsed_size` (default 0), so a panel can sit below
  its minimum at its collapsed size — a drag past halfway collapses or
  expands it, an arrow key crosses the gap, Home/End reach it, and Enter on
  a handle collapses the panel before it (or after it, when only that one
  is collapsible) and restores its pre-collapse size, per the WAI-ARIA
  window splitter pattern. `ResizablePanelGroup::on_resize_end` fires once
  per gesture: on the release of a drag that changed the sizes, and after
  each key that did. A "Collapsible Panels" gallery section on the
  Separator page shows them.
- Icons: `IconSize` steps (`Xs` 12, `Sm` 14, `Md` 16, `Lg` 20, `Xl` 24px),
  which `Icon::size` takes beside a pixel length and through
  `Sizable<Size = IconSize>`; `Icon::stroke_width` (Lucide's `strokeWidth`,
  in the 24-unit viewBox; `DEFAULT_STROKE_WIDTH` is 2) and
  `Icon::absolute_stroke_width` (Lucide's `absoluteStrokeWidth`). Because
  gpui paints an SVG as one single-colour mask, a stroke width selects
  `IconName::path_with_stroke_width(w)` (`<path>?stroke-width=<w>`), which
  `HeroGpuiAssets` serves as the same Lucide file with its root
  `stroke-width` rewritten; gpui caches it per path and size. Lucide icons
  only.
- `.shots/lucide-icons.txt` lists the embedded Lucide icons and pins the
  `lucide-static` tarball (version and integrity);
  `python3 .shots/sync-lucide.py` downloads and verifies it, copies the
  listed icons and the license, and regenerates `IconName` and
  `LUCIDE_VERSION`. `--check` (offline, run in CI's parity job) fails when
  the list, the files, the enum and the NOTICE disagree.
- Gallery: an Icons page under Getting Started with the size steps, stroke
  widths and a searchable grid of every `IconName`.

### Changed

- **Breaking:** `VirtualListScroll` is `#[non_exhaustive]` (it gained
  `Center`); a `match` on it needs a wildcard arm. See
  [`docs/migration-0.13.md`](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.13.md).
- The fixed `row_height` bodies of `ListBox` and `Table` and ComboBox's
  popover list render through `VirtualList`'s uniform mode instead of calling
  `uniform_list` themselves. Behaviour is unchanged: the keyboard cursor is
  still centred, PageUp/PageDown still step by the declared row height over
  the laid-out viewport, and `Table`'s load-more still arms from the row
  count times the measured row.

Upgrading from 0.12: see the
[migration guide](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.13.md)
for each breaking change with before/after code.

### Breaking

- `i18n::LOCALES` and `i18n::UiString::ALL` grow (13 locales, 31 keys), so
  code that named their array lengths no longer compiles; use
  `UiString::COUNT` or iterate. `NoResults`, `Loading` and `Search` now have
  translations in every built-in locale instead of falling back to en-US, so
  a de-DE app shows "Wird geladen" rather than "Loading" (override with
  `set_ui_string` to keep English).

- `ThemeBuilder::role`, `ThemeBuilder::role_hover` and `ThemeColors::role`
  take the typed `Color` role instead of a `&str`. An unknown string used to
  fall back to `accent`, so a typo silently recoloured the accent and the
  focus ring; it is now a compile error.
- `ThemeProvider::init` / `init_with` no longer read `HEROGPUI_REDUCE_MOTION`
  and no longer write GPUI's reduced-motion flag: the library reads no
  environment variable. Set the preference with `set_reduce_motion` from the
  application's own settings. The gallery maps `HEROGPUI_REDUCE_MOTION=1` onto
  it, so the gallery's behaviour is unchanged.

### Added

- `#[must_use]` on every component (each `IntoElement` builder) and on the
  builder data types (`ThemeBuilder`, `ComponentTheme(s)`, the `*Style`
  recipes, `Toast`, `TabItem`, `ListBoxItem`, `TableColumn`, `TableRow`,
  `TreeItem`, `ResizablePanel`, …): a builder chain whose result is dropped
  now warns (`unused_must_use`) instead of silently rendering nothing.

- Every public item in `herogpui`, `herogpui-core`, `herogpui-theme` and
  `herogpui-components` is documented, and those crates now
  `#![warn(missing_docs)]`, so CI's `clippy -D warnings` keeps it that way.

- `Color::from_token` and `impl FromStr for Color` (`UnknownColorError`):
  parse a role name from configuration, failing on an unknown name.
- i18n: four more built-in locales, ja-JP, zh-CN, ko-KR and ru-RU, and 21
  more `UiString` keys, so the remaining hard-coded chrome strings resolve
  in the active locale: the NumberField and TimeField stepper names
  (`Increase` / `Decrease`, templates in the locale's word order), the
  DateField / TimeField segment names (`Year` … `DayPeriod`), the
  DatePicker trigger (`Calendar`), a selected calendar day
  (`DateSelected`), the ColorSlider channel names (`Hue` … `Alpha`,
  `ColorChannel::localized_label`), Autocomplete's clear button
  (`ClearSelection`) and Pagination's name (`Pagination`). The translations
  come from the pinned React Aria / React Stately dictionaries.
  `i18n::ui_string_with` and `i18n::fill` fill a template's placeholder.
  The web gallery bundles a Noto Sans KR subset for Hangul and a wider
  Noto Sans SC pre-reduction for the Japanese kanji.
- Theme hot reload (HeroGPUI extension; new opt-in `watch` feature on
  `herogpui-theme` and `herogpui`, implies `serde`): `watch_themes_dir(dir,
  on_reload, cx)` polls a theme directory every `THEME_WATCH_INTERVAL`
  (500ms) and re-registers changed and new `*.json` files, so an edit to the
  active theme applies live; `ThemeReload` reports the reloaded ids and parse
  errors, and dropping the returned `ThemeWatcher` stops it. Polling on
  GPUI's executors keeps it dependency-free. The native gallery enables it
  for `HEROGPUI_THEME_DIR=<dir>`.

### Added

- Table column reordering and cell selection (HeroGPUI extension, after
  gpui-kit's data table). `allows_column_reorder` lets a header be dragged
  onto another column's place (with a drop indicator) or moved with
  Alt+Left / Alt+Right while focused; `on_column_move` reports a
  `ColumnMove` and the order is controlled (`column_order`) or uncontrolled
  (`default_column_order`). Cells, resized and measured widths and the tree
  column follow their column. `cell_selectable` selects single cells: a
  press, Left/Right/Home/End within a row, and the row keys to the same
  column of another row; `on_cell_select` reports a `TableCell` by row key
  and given column index, and the cell is controlled (`selected_cell`) or
  uncontrolled (`default_selected_cell`). Tables that use neither are
  unchanged. Two gallery sections on the Table page show them.
- `Toolbar::size`, `Toolbar::sized_child` and `Toolbar::sized_children`
  (HeroGPUI extension, after gpui-kit's toolbar): the toolbar's size reaches
  every control added with `sized_child` when the toolbar renders, whatever
  the order of the builder calls; `child` elements keep their own size.
  `Toolbar::label` names the toolbar, or the group a nested toolbar becomes
  (`aria-label` on RAC's `Toolbar`). `Toolbar` implements `Sizable`. A
  gallery section on the Toolbar page shows them.
- `TitleBar`, `WindowBorder`, `TitleBarControls` and `WindowAction`
  (HeroGPUI extension): custom window chrome for frameless windows, on the
  pinned `gpui-pre` 0.3.5 window APIs. `TitleBar::window_options()` hides the
  system title bar, places the macOS traffic lights and marks the title bar
  app-owned. The bar's empty area drags the window (`start_window_move` on
  macOS and Linux, the `Drag` caption area on Windows), a double-click zooms
  it (the macOS user setting via `titlebar_double_click`, `zoom_window` on
  Linux, the OS caption on Windows), and presses on the bar's children stay
  theirs. `TitleBarControls::Auto` follows the platform (native traffic
  lights on macOS; OS-performed `Min`/`Max`/`Close` control areas on Windows;
  drawn buttons on client-decorated Linux; none on the web), `Custom` draws
  minimize, maximize/restore and close everywhere, `Hidden` none;
  `on_window_action` replaces the default `WindowAction::perform`.
  `WindowBorder` draws the shadow, border and resize edges of a Linux
  client-decorated window and passes its children through everywhere else.
  The browser has no window to move or zoom. A gallery section on the
  Toolbar page shows it.
- `Sidebar`, `SidebarGroup` and `SidebarItem` (HeroGPUI extension): a
  collapsible application sidebar with a header, groups of menu items (icon,
  label, badge) under optional labels, and a footer. One item is active
  (`active_key` or `default_active_key`, reported by `on_select`). A
  collapsible group's heading is a disclosure trigger with `Disclosure`'s
  measured-height motion and rotating chevron (`expanded_keys` or each
  group's `default_expanded`). The menu is one tab stop: Up/Down/Home/End
  move over items and collapsible headings (skipping disabled items and
  closed groups), Right/Left expand and collapse a group, Enter/Space
  activate, typeahead finds a label. The footer toggle (or `is_collapsed` /
  `default_collapsed`) narrows it to `collapsed_width` and shows each item
  as its icon named by a right-hand `Tooltip`, which opens on hover and on
  keyboard focus because the focus handle moves with the cursor row. Roles:
  `Navigation`, `Group`, `Button` + expanded on collapsible headings, `Link`
  on items. A gallery section on the Tabs page shows it.
- `CommandPalette` and `CommandItem` (HeroGPUI extension): a modal command
  search on the `Modal` overlay stack. It takes the focus into its search
  field as it opens, keeps Tab inside, closes on Escape or an outside press
  and returns the focus. Every word of the query must occur in a command's
  label, `keywords` or group (case- and accent-insensitive), through the
  shared matches cache; commands keep their order under their group
  headings. Up/Down move the highlight (wrapping, skipping disabled
  commands), a new query highlights the first match, Enter or a press runs a
  command (`on_select`) and closes it unless `close_on_select(false)`; each
  command may show an icon, a description and `Kbd` shortcut keys; no match
  shows `empty_text`. Open state is controlled or uncontrolled.
  `is_command_palette_shortcut` recognises Cmd-K (Ctrl-K off macOS) for a
  root key handler. The gallery shell opens one from any page with that
  shortcut, and a section on the Modal page documents it.
- `HoverCard` (HeroGPUI extension): a card that previews rich content while
  its trigger is hovered or focused, after Radix's `HoverCard`. Hovering the
  trigger opens it after `open_delay` (700ms by default) and keyboard focus
  inside the trigger opens it at once; leaving starts `close_delay` (300ms),
  which the pointer reaching the card cancels, so the card's content can be
  read and pressed. Escape (from anywhere while it is the topmost overlay), a
  press outside and the focus leaving the trigger close it. The timers use the
  Tooltip's generation scheme, so a quick pass over a row of triggers opens
  nothing. Open state is controlled (`is_open`) or uncontrolled
  (`default_open`) and reported through `on_open_change`. The card reports
  `Role::Group` named by `label`, not a tooltip. A gallery section on the
  Tooltip page shows it.

- Tests: the remaining source-text assertions in
  `crates/herogpui-components/tests/` became behaviour and painted-scene
  tests. The shared harness now reads the painted quads (fill, corners,
  borders, content mask), the offset focus ring's gap band, and the text
  style inherited at a caller-owned slot, and observes motion on the real
  clock. Overlay panels (tooltip, modal, toast, popover, dropdown, alert
  dialog, the picker panels) are opened through their builders or real
  input; field-family chrome, radius, padding, font and hover-timing seams
  are read off the scene. `include_str!` of component sources went from 115
  to 0, and the source-reading tests in the 21 affected files from 63 to 19;
  each one kept (svg paths and rotations, shadows, the cursor, AccessKit
  output, text with no probe slot) is listed with its reason in
  `tests/README.md`. The conversion found that `Autocomplete::radius`
  reaches the trigger box despite documenting a panel-only override; that
  case is an ignored test naming the defect.

### Added

- Field-trigger hover colours, the rest of the roadmap's phase 2 inventory:
  `Select::trigger_hover_bg`, `Autocomplete::trigger_hover_bg` and
  `Autocomplete::clear_hover_bg`, `NumberField::group_hover_bg` and
  `InputGroup::group_hover_bg`. Each replaces only the hover endpoint of its
  part's existing fade; focus, invalid, disabled and bare chrome keep
  precedence. HeroGPUI extensions (v3 tints these parts with a class),
  shown in "Hover Colours" gallery sections.
- `ColorField::sx`, the one field without the slot: it refines the root
  column on the editable path (through the composed `Input`) and on the
  static display alike.
- `ComboBox::min_width` and `Tabs::vertical_tab_min_width`, the roadmap's
  phase 6 floors: the first replaces the 180px root minimum (still applied
  only while not full-width), the second the 80px floor on a vertical list's
  tabs. Gallery "Minimum Width" and "Vertical Tab Width" sections.
- `text_size` on `Checkbox`, `RadioGroup`, `Tabs` and `Switch` (phase 5
  typography): the label's font size, with v3's 16/20/24 leading for a
  12/14/16px size and 20px otherwise. Control boxes, marks, tracks, gaps and
  descriptions keep their size step. Gallery "Label Size" sections.
- `font_family` on `SearchField`, `NumberField`, `ColorField`, `Select`,
  `ComboBox` and `Autocomplete`, completing phase 5's field font seam: the
  composed fields forward it to their `Input` (so caret measurement agrees),
  the pickers set it on the trigger; detached rows keep `row_font_family`.

- `UiString::LoadingMore`: `Table`'s pending load-more row ("Loading…") is
  the last hard-coded chrome string and now resolves through the i18n
  catalogue in all 13 locales (`UiString::ALL` is 31 keys).

### Fixed

- `Accordion` (Surface): a solid `sx` background recolours the whole card.
  Each closed trigger's hover fade rested on the stock surface colour, so
  the headers painted that surface over the override; the resting endpoint
  is now the resolved card fill, and hover still fades to `hover_bg` or
  `bg-default`.

### Changed

- `tests/sx_ownership.rs` has no pending entries: every inventoried part is
  either wired to its `sx` extractor or ruled independent with its reason
  (the root `sx` refines a wrapper the part does not paint over), and an
  independent part whose function starts reading the extractor now fails
  the test until the entry is flipped deliberately.

## [0.12.0] - 2026-09-28

### Added

- `MenuBar` and `MenuBarMenu` (HeroGPUI extension): a horizontal bar of
  Dropdown menus. One trigger is a tab stop and Left/Right rove between the
  top-level items (wrapping, skipping disabled ones), Home/End jump; a press,
  Enter, Space or Down opens a menu, the keyboard paths with the first item
  focused. While a menu is open, Left/Right or hovering another trigger
  switches menus; Escape, a pick, an outside press or pressing the open
  trigger closes it and returns the focus to its trigger. It reports
  `Role::MenuBar`, and `Role::MenuItem` with `expanded` on each trigger. A
  gallery section on the Dropdown page shows it.
- `ResizablePanelGroup` and `ResizablePanel` (HeroGPUI extension): split
  panels, horizontal or vertical, sized in percent of the space they share,
  with a drag handle between each pair. A drag captures the pointer and
  keeps resizing outside the handle; a focused handle moves with the arrow
  keys along the group's axis (Shift for four times `keyboard_step`) and
  Home/End jump to the limits. Only the two adjacent panels change, clamped
  to their `min_size`/`max_size`; `on_resize` reports every change, and
  `sizes(..)` makes the group controlled. Each handle is a tab stop that
  reports `Role::Splitter` with its orientation and a value range. A
  gallery section on the Separator page shows it.
- `TreeView` and `TreeItem` (HeroGPUI extension): a tree of expandable rows
  with one tab stop. Up/Down/Home/End move over the visible rows (skipping
  disabled ones), Right expands a parent and then enters its first child,
  Left collapses it and then moves to the parent, and typeahead finds a row;
  the chevron toggles a parent under the pointer. Selection follows
  `ListBox` (`None`, `Single`, `Multiple`; Escape clears), and expanded and
  selected keys are each controlled or uncontrolled. It reports
  `Role::Tree`, and `Role::TreeItem` with level, expanded and selected. A
  gallery section on the List Box page shows it.
- `Icon` and `IconName` (HeroGPUI extension): a public icon set of 245
  curated Lucide icons, copied verbatim from `lucide-static` 1.31.0 and
  embedded in `herogpui-components`, so `HeroGpuiAssets` serves them with no
  setup under `herogpui/icons/lucide/<name>.svg`. `IconName` is
  `#[non_exhaustive]` with `ALL`, `name`, `path`, `svg`, `from_name` and
  `from_path`, and converts into `SharedString`, so every builder that takes
  an icon path takes a name. `Icon::new(name).size(px).color(hsla)` draws
  one (16px in the theme foreground by default); `Icon::from_path` draws any
  other served SVG. The `icons` chrome constants are unchanged. Lucide's
  ISC license (with the Feather MIT notice) ships beside the SVGs and is
  attributed in `NOTICE`; `herogpui-components` therefore declares
  `license = "Apache-2.0 AND ISC AND MIT"`, the GitHub Release attaches the
  text as `LICENSE-lucide`, and the website serves it as
  `/LICENSE-lucide.txt`.
- Gallery: a theme picker in the navbar switches live between the light and
  dark bases and every built-in preset (`ocean`, `forest`, `midnight`,
  `rose`), natively and in the web build. A control request's `theme=` now
  selects that base theme by id, so a capture never keeps a preset.
- `ContextMenu` opens from the keyboard: Shift+F10 or the ContextMenu key
  (`menu`; `contextmenu` on the web) while the focus is inside the area opens
  the menu at the area's top-left corner with its first item focused, and
  closing it returns the focus to the element that held it. The area owns a
  focus handle outside the tab order, so a primary press on non-focusable
  content makes it reachable. The area element is now `position: relative`
  (it measures itself with an absolutely placed probe), so absolutely placed
  content inside it positions against the area.

### Fixed

- `HeroGpuiAssets` now embeds every `icons` chrome path. It was missing eight
  (`calendar`, `info_circle`, `check_circle`, `circle_exclamation`,
  `warning_triangle`, `loader_2`, `trash`, `gear`), so an app that registered
  it alone drew no DatePicker calendar glyph and no Alert, AlertDialog or
  Toast status icon; only the gallery's own asset source had them.

### Changed

- `ListBox` and `Table` render their `estimated_row_height` bodies through
  `VirtualList`, on the same `ListState` as before, so measurement, paging,
  load-more and scroll-into-view are unchanged. Their fixed `row_height`
  path and ComboBox's popover list stay on `uniform_list`: it centres the
  keyboard cursor, ListBox and Table page by the declared row height, and
  Table arms load-more from the uniform list's viewport and content size; see
  `docs/customisation-roadmap.md`.
- 34 `radius` source-text assertions in `tests/radius_builders.rs` (the
  builder-stores and render-resolves checks of 17 components) are replaced
  by a painted-scene test (`tests/radius_painted.rs`) that checks, for each
  of those components, that the default paints its owning helper's radius
  and that `.radius(..)` replaces it on the rendered quads.

## [0.11.0] - 2026-09-22

The parity target moves from HeroUI v3.2.5 to **HeroUI v3.2.6** (tag
`v3.2.6`, commit `e385ac20`). Inherited behavior now follows React Aria
3.52.1, React Aria Components 1.21.1 and React Stately 3.50.0. HeroUI 3.2.6
changed no theme tokens, so `herogpui-theme` is unchanged.

Upgrading from 0.10: see the
[migration guide](https://github.com/Porabuild/HeroGPUI/blob/master/docs/migration-0.11.md)
for each breaking change with before/after code.

### Breaking

- `Separator` no longer implements `ParentElement`: the content mode
  (`Separator::new().child("OR")`, a line, the content, a line) is removed.
  v3's `separator.tsx` renders a childless React Aria separator at both 3.2.5
  and 3.2.6, and 3.2.6 deleted the never-applied `.separator__container`,
  `__line` and `__content` rules the mode was modelled on. Place separators
  between blocks instead, as v3's "With Content" example does.
- Public API hardening:
  - `herogpui_components::util` is private. The helpers supported for custom
    widgets move to the new `extend` module (`herogpui::extend`): the radius
    scale (`control_radius`, `soft_radius`, `small_radius`, `mark_radius`,
    `key_radius`, `hairline_radius`, `micro_radius`, `field_radius`,
    `container_radius`), `FIELD_HEIGHT`/`FIELD_TEXT`/`FIELD_ICON`,
    `cursor_interactive`/`interactive_cursor`, `focus_visible`/
    `set_focus_visible`, `inner_fill_radius`, `shift_wheel_scroll_x` and
    `app_focus_root`. The render-prop payloads `FieldFocus`, `SelectionValue`
    and `InteractiveState` are re-exported at the crate root. Every other
    former `util` item (field chrome, overlay stack, focus-ring plumbing,
    `sx` extraction) is no longer public; the unused `prominence_bg`,
    `placed_panel`, `placed_field_panel` and `focusable` are deleted.
  - `pub use anim::*` is gone: motion tokens and wrappers are reached as
    `herogpui::anim::…` (`herogpui_components::anim::…`) instead of at the
    crate root.
  - `#[non_exhaustive]` on `Theme`, `ThemeColors`, `FieldColors`,
    `LayoutTheme`, `ComponentThemes`, `ComponentTheme`, `ButtonStyle`,
    `SliderStyle`, `SwitchStyle`, `SelectStyle`, `MenuStyle`,
    `TextFieldStyle`, `TabItem`, and every render-prop payload
    (`InteractiveState`, `FieldFocus`, `SelectionValue`,
    `AccordionItemState`, `CalendarCellState`, `RangeCalendarCellState`,
    `CheckboxState`, `SwitchState`, `RadioOptionState`,
    `ColorAreaThumbState`, `ColorSliderThumbState`,
    `ColorSwatchPickerItemState`, `ColorFieldRenderState`,
    `DateFieldRenderState`, `DatePickerRenderState`,
    `DateRangePickerRenderState`, `DisclosureRenderState`,
    `TextFieldRenderState`, `SearchFieldRenderState`,
    `NumberFieldRenderState`, `TimeFieldRenderState`). Outside the crates
    they can no longer be built with a struct literal (not even with
    `..Default::default()`); use their constructors, builders or `Default`
    and assign fields.
  - `use_theme` and `ThemeProvider::set_active` return
    `Result<(), UnknownThemeError>`. An unregistered id (ids are
    case-sensitive) is refused and leaves the active theme and every window
    untouched; it previously installed the id and panicked on the next frame.
  - `Modal::on_close` and `Drawer::on_close` receive `&DismissReason`
    (`CloseButton`, `Escape`, `Backdrop`, `Drag`) instead of a `&ClickEvent`,
    which Escape and backdrop dismissal used to fabricate with
    `ClickEvent::default()`. `modal::OnClose` changes accordingly.
- `herogpui::gpui` is now documented (it was `#[doc(hidden)]`) as the stable
  path to GPUI items, including the eight the HeroUI vocabulary shadows at
  the root. The root `use herogpui::*;` still carries all of GPUI.

### Added

- `AvatarGroup` and `AvatarGroupCount`, the v3.2.6 compound: `size`, `color`
  and `variant` flow to direct `Avatar` children that omit them, `max`
  truncates and appends an automatic `+N` count, an explicit count is never
  truncated and suppresses the automatic one, `is_grid` wraps with a 12px gap,
  and `overlap(AvatarGroupOverlap::{Clip,Ring})` selects the stacked seam.
  Upstream's `clip` crescent is a CSS alpha mask that pinned GPUI cannot draw;
  the port paints the seam in the surface colour instead (documented platform
  limitation).
- An AvatarGroup gallery page and reference metadata; the Avatar page's
  hand-built "Avatar Group" section moves there.
- HeroGPUI extensions (not HeroUI v3 APIs), adopted from gpui-kit patterns:
  - Shared builder traits `Disableable` (`is_disabled`), `Sizable`
    (`size`, with the component's own scale as `Sizable::Size`) and
    `Selectable` (`is_selected`), implemented by delegating to the existing
    inherent builders, which stay the documented API.
  - `herogpui_components::i18n`: a component chrome string catalogue with
    `set_locale`, `locale`, `ui_string`, `set_ui_string` and `lookup`. The
    Select/Autocomplete placeholder, Autocomplete's empty state, and the
    CloseButton, Spinner, calendar Previous/Next, Tag remove and Breadcrumbs
    names resolve through it. Built-in translations for de-DE, es-ES, fr-FR,
    it-IT, nl-NL, pl-PL, pt-BR and sv-SE come from the pinned React Aria
    dictionaries; en-US output is unchanged when no locale is set.
  - Theme files (`serde` feature): `register_theme_json`, `load_themes_dir`,
    `ThemeLoadError`, a checked-in JSON Schema (`THEME_SCHEMA`,
    `crates/herogpui-theme/theme.schema.json`) and four preset themes
    (`presets::PRESETS`, `presets::register_presets`: ocean, forest,
    midnight, rose). `ThemeProvider::insert` registers without activating;
    `ThemeProvider::theme_ids` lists the registry.
  - `herogpui::test` (`test-support` feature): `open_window` and the
    `TestWindowExt` helpers (`find`, `expect`, `click`, `click_at`, `hover`,
    `press`, `type_text`, `scroll`, `settle`) for downstream UI tests.
  - `VirtualList` / `VirtualListHandle` / `VirtualListScroll`: a
    variable-row-height virtual list with `scroll_to_item`, `splice` and
    `set_item_count`, with a "Virtual List" section on the ListBox page.
  - `ContextMenu`: the Dropdown `Menu` opened by a secondary press at the
    pointer, with a "Context Menu" section on the Dropdown page.
- `examples/` workspace crates (`hello-button`, `form`, `theme-switch`),
  `CONTRIBUTING.md` with a required `## Public API` pull request section, and
  `.github/pull_request_template.md`.

### Changed

- Internal: `Calendar` and `RangeCalendar` share one keyboard controller
  (`calendar_keys`) for grid navigation, visible-window paging and the year
  picker; `Table::render` is split into named part renderers (header cells,
  resize handle, virtual projection, body rows, row keyboard, load-more).
  Behavior is unchanged.
- Avatar: small fallback text is 12px/16px (`.avatar--sm .avatar__fallback`
  is `text-xs` in 3.2.6).
- Breadcrumbs: the root gaps items by 6px (`gap-1.5`), an item gaps its link
  and separator by 4px (`gap-1`), and neither the item nor the link carries
  padding any more.
- Autocomplete gallery "Custom Value" example follows v3.2.6's currency
  specimen: symbol, code and muted name in the trigger.
- The pinned docs bundle, CSS and demo archives, reference metadata source
  links, audits, inventory and guides move to v3.2.6. The web site pins
  `@heroui/react` 3.2.6, `react-aria` 3.52.1 and `react-aria-components`
  1.21.1, adds `@internationalized/date` (now a HeroUI peer) and drops the
  unused `@react-aria/i18n`.

### Fixed

- Theme documents (`serde` feature) reject a non-finite `oklch()` component
  (`NaN`, `inf`) with `ThemeDocumentError::Color`; `f32` parsing accepted
  them, so a theme file could register colours that are not numbers.
- Text editing (`Input`, `TextField`, `SearchField`, `TextArea`):
  Backspace, Delete and Left/Right (with or without Shift) step by extended
  grapheme cluster, so an emoji with a modifier, a ZWJ sequence, a flag or a
  letter with combining marks is one caret stop and one deletion instead of
  being split. Adds the `unicode-segmentation` dependency (MIT OR Apache-2.0,
  already in the graph through GPUI).
- Switch: the built-in label uses the shared `.label` style, 14px/20px medium.
  It previously painted 16px/24px from a `.switch__label` rule that v3 never
  applied (3.2.6 deleted it); this corrects a latent error, not a 3.2.6
  behavior change.

## [0.10.2] - 2026-09-22

### Security

- `Input` with `InputType::Password` no longer writes its value to the
  clipboard on Cmd/Ctrl+C or Cmd/Ctrl+X, and cut no longer deletes the
  selection, matching browser behavior for `type="password"`.

### Changed

- `gpui-pre` and `gpui-pre-platform` are pinned exactly at `=0.3.5`;
  `.shots/package_audit.py` rejects any non-exact requirement.
- The release workflow runs the full CI workflow on the tagged commit and
  builds, releases and publishes nothing unless it passes.

### Fixed

- Documentation: `herogpui` is on crates.io (`herogpui = "0.10"`); the
  retired setup script, `.vendor/`, git-hook and patch instructions are gone
  from the README; `gpui-pre` is correctly attributed to crates.io user
  huacnlee (Jason Lee, the gpui-kit maintainer), not zed-industries.

## [0.10.1] - 2026-09-18

### Added

- Tabs: per-segment `width`, `height` and `padding_x` overrides for
  icon-only toolbars, a tray-inset override, and `hover_fill(false)` to use a
  text-colour hover instead of the fill wash.

## [0.10.0] - 2026-09-17

### Breaking

- `MenuItem::Item` gained the `is_interactive` field and `MenuItem` is now
  `#[non_exhaustive]`; `MenuItem::new` and its builders are unchanged.

### Changed

- Menu separators default to HeroUI v3.2.5's proportional rule (3% inset per
  edge, 94% width); `MenuStyle::separator_inset`/`separator_thickness` pin
  pixels explicitly.

### Added

- Menu: `is_interactive` rows; Select trigger and option rows stop click
  propagation so hosted controls compose.
- Select: `SelectStyle::padding_y`, `Select::item_leading`.
- Tooltip: element bodies via `Tooltip::body`.
- Theme: `RoleColor::with_hover`, `ThemeBuilder::role_hover`/`accent_hover`,
  `roles.<role>.hover` in `ThemeDocument`.
- Facade: GPUI's `FluentBuilder` re-exported at the crate root.
- Button: `width`, `min_width`, `height`, `padding_x`, `text_size`,
  `font_weight`, `grow`.
- Spinner: `size_px` and a replaceable glyph.
- Tabs: icon-only `TabItem::trigger`, `radius`, `list_bg`, `indicator_bg`,
  `indicator_shadow`.
- Scrollbar: `track`, `inset`, `radius`, `thumb_color`, `thumb_hover_color`,
  `auto_hide(false)`, `sx`.
- ColorField: `on_blur` and built-in revert-on-blur of invalid text.

## [0.9.0] - 2026-09-16

### Added

- First crates.io release of `herogpui`, `herogpui-core`, `herogpui-theme`,
  `herogpui-components` and the `herogpui-gallery` CLI, built on the
  published `gpui-pre` 0.3.5 crates with no GPUI fork.

[Unreleased]: https://github.com/Porabuild/HeroGPUI/compare/v0.17.1...HEAD
[0.17.1]: https://github.com/Porabuild/HeroGPUI/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/Porabuild/HeroGPUI/compare/v0.16.3...v0.17.0
[0.16.3]: https://github.com/Porabuild/HeroGPUI/compare/v0.16.2...v0.16.3
[0.16.2]: https://github.com/Porabuild/HeroGPUI/compare/v0.16.1...v0.16.2
[0.16.1]: https://github.com/Porabuild/HeroGPUI/compare/v0.16.0...v0.16.1
[0.16.0]: https://github.com/Porabuild/HeroGPUI/compare/v0.15.5...v0.16.0
[0.15.5]: https://github.com/Porabuild/HeroGPUI/compare/v0.15.4...v0.15.5
[0.15.4]: https://github.com/Porabuild/HeroGPUI/compare/v0.15.3...v0.15.4
[0.15.3]: https://github.com/Porabuild/HeroGPUI/compare/v0.15.2...v0.15.3
[0.15.2]: https://github.com/Porabuild/HeroGPUI/compare/v0.15.1...v0.15.2
[0.15.1]: https://github.com/Porabuild/HeroGPUI/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/Porabuild/HeroGPUI/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/Porabuild/HeroGPUI/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/Porabuild/HeroGPUI/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/Porabuild/HeroGPUI/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/Porabuild/HeroGPUI/compare/v0.10.2...v0.11.0
[0.10.2]: https://github.com/Porabuild/HeroGPUI/compare/v0.10.1...v0.10.2
[0.10.1]: https://github.com/Porabuild/HeroGPUI/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/Porabuild/HeroGPUI/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/Porabuild/HeroGPUI/releases/tag/v0.9.0
