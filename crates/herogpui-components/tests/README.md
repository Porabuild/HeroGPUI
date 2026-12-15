# Integration test index

This indexes the integration test modules under this directory by feature
area. Cargo links them into nine `suite_*` binaries declared in
`crates/herogpui-components/Cargo.toml`; each suite file lists its modules.
The `suite_foundations` integrity test fails if a new `.rs` source is left
out. Unit tests for internals (`#[cfg(test)]` modules) live alongside the
implementation under `src/` instead, and are not listed here.

| Suite | Area |
|---|---|
| `suite_collections` | Collections, navigation and virtual lists |
| `suite_controls` | Buttons, checks and choice controls |
| `suite_feedback` | Feedback, media and chrome |
| `suite_fields` | Fields, forms and text selection |
| `suite_foundations` | Accessibility, focus, locale and theme behavior |
| `suite_overlays` | Menus, dialogs, placement and overlay stack |
| `suite_pickers` | Dates, colors and sliders |
| `suite_styling` | Styling, geometry, rendering and customisation |
| `suite_tables_layout` | Tables, layout, scrolling and desktop extensions |

## Buttons, toggles & choice controls

| Module | Covers |
|---|---|
| `button_geometry` | Button size ladder, box overrides, `grow`, and `font_weight` (style probe). |
| `buttons` | Button, ButtonGroup, ToggleButton, CloseButton, Link, Chip-close, Alert-close press behavior and focus-transfer keyboard press ownership. |
| `close_button_deep` | CloseButton geometry, press and hover endpoints against the pinned HeroUI metrics. |
| `choice_controls_deep` | Deeper keyboard/read-only behaviour for Switch, RadioGroup and ToggleButtonGroup. |
| `checkbox_form_deep` | Checkbox keyboard, form, validation and focus contracts. |
| `checkbox_motion` | Checkbox selection motion (fill/scale/fade) contracts. |

## Text fields & forms

| Module | Covers |
|---|---|
| `text_fields` | TextField, TextArea, SearchField and related text component behaviour. |
| `fields` | FIELD/FORM group components: checkbox/radio/switch groups, number field, form submit/validation. |
| `field_keyboard_contracts` | Keyboard/pointer contracts inherited by HeroUI v3's field family (search, date, time, number fields). |
| `field_slots_deep` | Focused slot tests for `field.rs` composition parts (label, error, fieldset). |
| `forms_deep` | Form, InputOTP and Fieldset edge cases: validation, server errors, submit/reset, autofocus. |
| `form_state_lifecycle` | Form reset callbacks must not retain the fields that store them (no leak). |
| `slider_form_deep` | Slider form integration: live values, disabled controls, reset. |
| `slider_number_deep` | Deep Slider/NumberField contracts inherited from pinned React Aria/Stately. |
| `text_size_knobs` | Phase 5 `text_size` knobs: the label draws the size and its paired leading (style probe and line boxes). |
| `font_seams` | Phase 5 font seams: mono default and `font_family` overrides, read through an inherited-style probe. |

## Pickers (select/combo/autocomplete/dropdown/list box)

| Module | Covers |
|---|---|
| `pickers` | Behaviour for Autocomplete, ComboBox, Select search-and-select components. |
| `pickers_deep` | Pickers' remaining props and Drawer-adjacent picker behaviour. |
| `combo_box_open` | What opens a ComboBox's suggestion list (typing, focus, chevron, arrow, escape). |
| `combo_box_selection` | Single-selection callback parity with React Stately 3.50.0. |
| `autocomplete_hover_deep` | Pinned trigger-hover suppression contract around the clear button. |
| `select_clear_deep` | Select.ClearButton: real pointer and keyboard dispatch. |
| `dropdown_anatomy_deep` | Dropdown composition metrics, explicit identity, nested overlay behavior, row leading content. |
| `dropdown_close` | Dropdown's close-on-activate contract, including submenus. |
| `dropdown_motion` | Dropdown menu panel reversible entry/exit motion, interruption continuity, instant entry and reduced motion. |
| `dropdown_seed_deep` | Dropdown.Menu's controlled/uncontrolled selection seeding. |
| `dropdown_viewport_deep` | Dropdown menu viewport correction (flip/shift/clamp near edges). |
| `focus_ring_gutters_deep` | Focus-ring viewport gutters on Select (natural & virtual, zero padding) and Dropdown/Menu (top/bottom edges, narrow panels, fractional DPI). |
| `collections` | ListBox, Tabs, Accordion, Pagination, Breadcrumbs and TagGroup collection behaviour. |
| `collections_deep` | Deeper collection behaviour: ListBox `onAction`, TagGroup edge cases, row padding. |
| `collection_contracts` | Collection contracts inherited from pinned React Aria: ListBox/TagGroup/Table selection and keyboard. |
| `allocation_axes` | Keyed selection axis allocation probe (positive control for allocation tests). |

## Date & time

| Module | Covers |
|---|---|
| `calendars_and_more` | Calendar/RangeCalendar family plus other un-driven behaviour (Select, ColorPicker, Toolbar, Disclosure). |
| `calendars_deep` | Edge dates and constraints on the calendar family: bounds, year picker, unavailable dates. |
| `date_field_form_deep` | Date/time field form submission, reset and disabled/read-only successful-control rules. |
| `date_field_picker_deep` | Deep inherited contracts for the v3 date field and picker family (segments, validation, value builders). |
| `date_picker_close` | Date pickers' close-on-select rule. |
| `date_picker_placement` | Placement contracts for the DatePicker family. |
| `overlay_stack_date_deep` | Explicit overlay-stack contracts for DatePicker and DateRangePicker. |

## Colour

| Module | Covers |
|---|---|
| `color_geometry_deep` | Deep pointer-geometry tests for ColorArea and ColorSlider (drag, keyboard, form, fields). |
| `overlay_stack_color_deep` | ColorPicker overlay-stack behavior against the pinned React Aria contract. |
| `theme_tokens` | Customisation tokens reach their consumers. |

## Overlays (modal/drawer/popover/toast/tooltip)

| Module | Covers |
|---|---|
| `overlays` | Modal, Drawer, AlertDialog and related overlay component behaviour. |
| `overlay_padding` | Overlay panel padding on the resting panel and through the entry/exit zoom (executor clock). |
| `panel_padding` | Phase 3 overlay panel padding: stock and overridden insets read off the painted panel. |
| `overlay_stack_dialogs_deep` | Explicit overlay-stack behavior for Modal, Drawer, AlertDialog. |
| `overlay_stack_menus_deep` | Nested Dropdown and Tooltip overlay-stack contracts. |
| `overlay_stack_pickers_deep` | Explicit overlay-stack coverage for the three picker surfaces (Select/DatePicker/ColorPicker family). |
| `popover_stack_deep` | Deep focus-scope and nested-dismissal contracts for Popover. |
| `sheet_deep` | Sheet state, dismissal, nesting, snap geometry, disabled parts and stable child state through motion, resize, exit safety and snap normalization. |
| `drawer_deep` | Drawer anatomy: drag-to-dismiss, handle/header/footer, focus trap. |
| `feedback` | Toast, Alert, Avatar, Badge, Progress, Meter, Spinner, Skeleton behaviour. |
| `feedback_compose` | Three feedback/composition parity gaps (avatar load, alert composed button, badge default color). |
| `toast_observed` | Toast card chrome, close hover/reveal, placement edge entry/exit motion and stacked exit observed on the painted scene. |
| `toast_promise_deep` | `toast.promise`: loading toast updates in place. |
| `toast_stack_deep` | Toast stack: `isExpanded`, hover/focus expand, timer pause. |
| `toast_update_deep` | `toast.update`: in-place content replacement. |
| `placement` | Positional behaviour: surface placement, arrow, collision handling. |
| `placement_extra` | Tooltip delays and the slider's other axis. |
| `tooltip_presenter_deep` | `TooltipPresenter` boundary (`SeparateWindow` & custom presenters): hover/focus lifecycle, stale timers, Escape, unmount & presenter-swap dismissal, dynamic body/wrapped-text sizing, arrow overhang, trigger repositioning, multi-window isolation, monitor edge clamping, fractional DPI and `exclude_from_capture`. |

## Navigation (tabs/breadcrumbs/pagination/link)

| Module | Covers |
|---|---|
| `nav_deep` | Navigation family keyboard and edge cases (tabs, breadcrumbs, pagination, links). |
| `tabs_deep` | Deeper Tabs keyboard behaviour (vertical axis, ends) and the paint/toolbar overrides on the painted scene. |
| `parts_pagination` | Per-part disabling added to Pagination. |
| `link_deep` | Deep behaviour tests for `Link` against the pinned HeroUI Link contract. |
| `focus_ring_overlay` | Offset focus rings (Switch, ToggleButton, Checkbox) read through their painted gap band; field rings as scoped source checks. |
| `focus_root` | `app_focus_root` claims the focus only when nothing holds it: a handle focused before its first paint keeps it, and a released or unmounted focus returns to the root. |
| `focus_visible_deep` | Focus rings follow keyboard-control modality, not HeroUI's Escape restore. |

## Data display (table/avatar/badge/chip/skeleton/progress)

| Module | Covers |
|---|---|
| `table_and_drag` | Table and drag-driven controls (Slider, etc.) behaviour. |
| `table_deep` | Deeper Table behaviour not covered by sorting/selection/resize suites. |
| `table_observed` | Table chrome, row hover/selection washes, header hover text colour, rounded edge cells and split focus ring observed on the painted scene. |
| `table_tabs_accordion` | Three surfaces (Table, Tabs, Accordion) left half-driven by earlier suites. |
| `progress_observed` | Progress bar/circle fill, track and indeterminate animation observed on the painted scene. |
| `avatar_deep` | Avatar runtime behavior against the pinned HeroUI contract (load/error/fallback lifecycle). |
| `badge_parts` | Badge part-composition: `BadgeAnchor`, `Badge`, `BadgeLabel`. |
| `chip_deep` | Headless coverage for the measurable half of `Chip`. |
| `alert_deep` | Alert anatomy and geometry against pinned `alert.css`/`alert.tsx`. |
| `card_deep` | Card anatomy and geometry against pinned `card.css`. |
| `kbd_deep` | Kbd anatomy and geometry against pinned `kbd.css`. |
| `tag_geometry_deep` | Tag line boxes match the pinned HeroUI metrics outside the gallery's default text root. |
| `parts_thumbs` | `Slider.Thumb` and `ColorSwatchPicker.Item` per-part state. |
| `slider_indicators` | Slider dots, mark layout, decimal bounds, RTL locale/input, decimal endpoint colors and painted corners. |
| `slider_geometry_deep` | Slider paint geometry: the 12px start/end border inset. |

## Layout & surfaces

| Module | Covers |
|---|---|
| `surface_deep` | Headless coverage for the measurable half of `Surface`. |
| `scroll_shadow_deep` | ScrollShadow paths not exercised by the vertical-scroll suite. |
| `toolbar_divider_deep` | Headless coverage for the divider a `Toolbar` draws between its groups. |
| `full_width` | Phase 6 `full_width` seams: containers expand their root across the row (measured). |
| `size_enums_deep` | Additive size enums step the pinned geometry they own. |
| `radius_painted` | The 17 box-painting components' `radius` builders on the painted scene. |
| `radius_builders` | Per-component `radius` builders on the painted scene: overlays, fields and composite inner parts. |
| `typography_deep` | Typography and Prose against pinned `typography.css`. |

## Accessibility

| Module | Covers |
|---|---|
| `a11y_deep` | Baseline accessibility contract: AccessKit tree roles/names via `Window::debug_a11y_tree_json()` and keyed-instance separation. |
| `a11y_overlays_deep` | Wave 2: accordion/disclosure/popover/dropdown/toast accessibility behaviour. |
| `a11y_collections_deep` | Wave 3: list box/tabs/toolbar/breadcrumbs/pagination/tag group/table/autocomplete accessibility behaviour. |
| `a11y_pickers_deep` | Wave 5: calendar/date field/time field/date picker/color picker accessibility behaviour. |
| `a11y_actions_deep` | Operational AccessKit action handlers (`Select` Expand/Collapse & `Slider` SetValue/Increment/Decrement, disabled/controlled/range/invalid bounds). |

## Theming & tokens

| Module | Covers |
|---|---|
| `component_themes` | Live `Theme.components` resolution: stock, defaults, recipes (including Tooltip, Popover, TextArea, Tabs), unknown-recipe diagnostics, intrinsic Select panel sizing and instance overrides. |
| `theme_platform` | Platform integration of the theme provider: OS appearance and GPUI window theme. |
| `theme_repaint` | Theme provider repaint: global theme mutations must redraw every open window. |
| `cursor_token` | The interactive cursor is a theme token, not a hard-coded call (source-shape check). |
| `hover_overrides` | Phase 2 hover overrides: every owner resolves the named fill and its source shape. |
| `hover_repaint` | A pointer crossing must repaint the view for every control whose hover state affects it. |
| `sx_ownership` | The part-scoped `sx` ownership inventory (source-shape check). |
| `sx_radius_parts` | Per-corner `sx` reconciliation for painted parts, matched quad by quad. |
| `sx_slot` | The `sx` slot: the one caller-owned styling slot every component exposes. |
| `icon` | Lucide `IconName`/`Icon`: names, paths and files agree, every icon loads through `HeroGpuiAssets` and rasterizes, and `Icon` lays out at its size. |
| `hover_card` | HoverCard extension: open and close delays, the card keeping itself open under the pointer, Escape and outside-press dismissal, keyboard focus, controlled open. |
| `command_palette` | CommandPalette extension: search focus, filtering and re-highlight, wrapping arrows, Enter and press, empty state, Escape/outside dismissal with focus return. |
| `sidebar` | Sidebar extension: item press and keyboard activation, roving cursor over items and collapsible headings, group expansion, typeahead, collapse to icons. |
| `title_bar` | TitleBar/WindowBorder extension: drawn controls report actions, press-and-move is one window move, double-click, child presses, platform `Auto` controls, border pass-through. |
| `toolbar_extras` | Toolbar `size` / `sized_child` extension: builder-order-independent size propagation, plain children keep their own size. |
| `table_extras` | Table extension: column reordering by header drag and Alt+arrows (controlled, uncontrolled, virtual rows), cell selection by press and keys, reported by given column index. |

## Animation & motion

| Module | Covers |
|---|---|
| `interaction` | Interaction tests driving controls (not just observing them). |

## Source-shape / parity contracts

| Module | Covers |
|---|---|
| `migration_extensions` | Native application composition: seek gestures, compact pickers, standalone menus. |

## Render-prop / value-prop contracts

| Module | Covers |
|---|---|
| `render_props` | Collection render-prop closures — the inverted per-row rendering API. |
| `value_props` | Inverted value/output render props: the closures a caller supplies for value text. |
| `virtual_and_feedback` | Paths a screenshot cannot see: virtualized lists/tables and related feedback. |

## Test harness / support

| Module | Covers |
|---|---|
| `source_scan/mod.rs` | Shared helper module (not a standalone test binary): finds a named consumer's enclosing function and asserts a reader/call appears inside it, for source-shape wiring tests. |

## How to run

Run one suite:

```
cargo test -p herogpui-components --test suite_collections
```

Run one former test module within its suite:

```
cargo test -p herogpui-components --test suite_collections collections::
```

Run the full suite:

```
cargo test -p herogpui-components
```

Local workaround: on this machine, an Xcode license/toolchain issue sometimes
requires pointing `DEVELOPER_DIR` at the command-line tools before running
tests. This is a local workaround, not a repository requirement:

```
DEVELOPER_DIR=/Library/Developer/CommandLineTools cargo test -p herogpui-components
```

## Conventions

- **Painted-scene and style readback.** `harness` reads what the headless
  platform can observe beyond layout: `harness::painted` returns the last
  frame's quads (`Window::painted_quads`: solid fill, border colour and widths,
  corner radii, content mask) in logical pixels, with helpers for exact and
  pill-clamped radii, fills, and the offset focus ring's `ring-offset` band
  (`Painted::ring_gaps`, `band_is_clipped`). `harness::style_probe` is a 1px
  canvas that records the `TextStyle` inherited where it is placed, so a probe
  in a caller-owned slot (children, `prefix`, `start_content`, an indicator or
  trigger closure) reads the family, weight, size, line height and colour the
  component's text there draws with. Shadows, paths and sprites (svg icons,
  the focus ring's rasterised band, glyphs) and the cursor are *not*
  exposed, and the `NoopTextSystem` resolves every font to one id.
- **Motion on the executor clock.** Since gpui-pre 0.3.11 gpui's
  `Animation` measures background-executor time, so a motion path is
  observed with `harness::wait_ms` (advance the test clock, then settle) and
  the component's own timing is separated from the theme's by stretching the
  theme's `hover_fade_ms` to a minute (a component with a stylesheet-specific
  duration still settles within it; a Button is the positive control).
- **Source-shape / contract tests.** A few modules (`cursor_token`,
  `hover_overrides`, `sx_ownership`, `theme_tokens`, `i18n`) are inventories
  or bans by design and read implementation source to check that a call site
  is wired the way the contract requires. Every
  other remaining source-text check is listed, with its reason, under
  *Remaining source-text checks* below; no test includes a component source
  with `include_str!`.
- **`source_scan` helper.** `tests/source_scan/mod.rs` is a shared module
  (`#![allow(dead_code, reason = "...")]`, no tests of its own) that reads a file from
  `src/` and asserts a given call appears inside the enclosing top-level
  function of a named consumer, so a sibling function's call cannot
  satisfy the check. `tests/sx_ownership.rs` documents the fixtures it
  relies on.
- **`#[gpui::test]` render/behavior tests.** Most modules use
  `#[gpui::test]` with a `TestAppContext`/`VisualTestContext` to mount a
  component, drive it with simulated pointer/keyboard input (including
  focus and typeahead), then assert on reported state, painted
  `debug_bounds` geometry, the painted scene above, or `Window::debug_a11y_tree_json()`
  (which exposes AccessKit roles, names and basic properties headlessly, though GPUI
  0.3.0 omits `aria_current` and `disabled`; see `a11y_deep.rs`).
- **`test-support` feature.** `gpui`'s own `test-support` feature is
  enabled only under `[dev-dependencies]` in
  `crates/herogpui-components/Cargo.toml`; it is what supplies the
  headless platform, `VisualTestContext`, and simulated input.
  `herogpui-components` itself defines no `test-support` feature — its
  only feature is `gallery-source`, unrelated to testing.

## Remaining source-text checks

Each check below reads implementation source because the behaviour it guards
leaves no trace the headless platform can read back. They go through
`source_scan::component_src`; none uses `include_str!`.

| Test | What it pins | Why it cannot be observed headlessly |
|---|---|
| `alert_deep::pinned_source::the_unstyled_status_is_default` | `Alert::new` seeds `Color::Default` | Default and Accent differ only in the glyph/title colour: no quad, and no slot inside the title for a style probe. |
| `alert_deep::pinned_source::every_status_draws_its_pinned_glyph` | Each status's icon path | `svg()` draws nothing on the test platform (no asset source), and sprites are not exposed. |
| `alert_deep::pinned_source::the_paint_only_tokens_stay_pinned` | Title `font-medium`, muted description, `shadow-surface` | Text colour/weight have no slot to probe; shadows are not exposed. |
| `buttons::toggle_button_press_rides_the_pinned_ramp` (one assertion) | A grouped member's instant `.active` swap to its hover fill | The pressing pointer also hovers it, and the hover-fade layer paints over the skin, so the active endpoint is not separable on the scene. |
| `calendars_deep::calendar_unavailable_cells_ask_for_the_not_allowed_cursor` | `CursorStyle::OperationNotAllowed` on unavailable cells | The test platform keeps the requested cursor private. |
| `close_button_deep::default_svg_uses_the_pinned_margins` | The glyph's `-mx-0.5 my-0.5` | Symmetric margins on a centred 16px child cancel, and the svg is not drawn. |
| `component_themes::bare_textarea_and_input_group_suppress_theme_background_and_popover_arrow_matches_panel_bg` (two assertions) | `PopoverArrow` inherits `panel_bg` onto its `.text_color(color)` | Default arrow is an `svg()` sprite: no asset source and no sprite tint readback on headless GPUI (panel fill and mounted arrow bounds are observed). |
| `focus_ring_overlay::{number_field_group_hands_its_ring_to_a_carrier, date_field_group_hands_its_ring_to_a_carrier, input_rings_both_spellings_as_an_overlay}` | Ringless field chrome plus a non-clipping ring carrier | Field rings have no offset, so they are the rasterised SVG band alone, which paints no quad. |
| `font_seams::color_picker_readout_keeps_mono_and_accepts_a_family` | The hex readout's mono default and `font_family` | The readout is a bare text child with no caller slot, and the text system resolves every family to one font. |
| `nav_deep::current_breadcrumb_publishes_accesskit_current_page_state` | `aria-current="page"` and disabled state on the last crumb | GPUI 0.3.0's `Window::debug_a11y_tree_json()` omits `aria_current` and `disabled`. |
| `parts_pagination::active_page_publishes_accesskit_current_page_state` | `aria-current="page"` and disabled state on the active page | GPUI 0.3.0's `Window::debug_a11y_tree_json()` omits `aria_current` and `disabled`. |
| `pickers_deep::picker_option_labels_never_add_a_virtual_row_ellipsis` | Fixed-height rows keep normal wrapping, no ellipsis | The label box has no selector or slot and glyph runs are not exposed (natural-height wrap is measured by `select_long_values_wrap_the_trigger_and_natural_option_row`). |
| `pickers_deep::picker_trigger_chevrons_use_one_rotating_down_svg` | One down-chevron svg rotated by the shared helper | Svg not drawn; transforms not exposed (the indicator slot is measured by `picker_indicators_sit_in_the_pinned_absolute_end_slot`). |
| `table_tabs_accordion::accordion_and_disclosure_indicators_use_the_down_chevron` | The down-chevron glyph path (`icons::CHEVRON_DOWN`) | Svg not drawn (the 250ms rotation is observed via `test_probe` in `accordion::tests` and `disclosure::tests`; panel motion is measured by `accordion_and_disclosure_panels_ease_open_and_closed`). |
| `table_tabs_accordion::tabs_use_a_constrained_normal_whitespace_label_slot` | Tab labels wrap in a released-min-width slot | A constrained tab keeps its box whether the label wraps or overflows (verified: the box tests pass with `nowrap`), and the label slot has no selector. |
| `tabs_deep::tabs_shadow_and_control_radius_are_wired_at_their_parts` | Indicator `shadow-surface`; the indicator's default radius call | Shadows are not exposed. The `.rounded(crate::util::control_radius(cx))` line is the `design_audit.py` fixture anchor and stays by design (audit-reader integrity). Tab accessible names are observed via `Window::debug_a11y_tree_json()` in `tabs_publish_their_labels_as_accesskit_tab_names`, and the pre-measurement fallback in `tabs_pre_measurement_fallback_paints_indicator_bg_and_defaults`. |
| `text_fields::input_group_gates_chrome_and_forwards_the_seam` (one assertion) | InputGroup forwards `height` to the held field | The held field's box has no selector and its content centres in the group either way (the `padding_x` forward is measured). |

The inventories and bans by design: `sx_ownership` (the part-scoped `sx`
inventory, see `docs/agents/components.md`), `hover_overrides` and
`theme_tokens` (token consumers scoped to their owning function, each with a
negative fixture proving the scanner can fail), `cursor_token` (a crate-wide
ban on calling GPUI's `cursor_pointer` directly),
`color_field_blur::the_focus_out_listener_disarms_on_fire_so_every_frame_re_arms_fresh`
(the active-window leg cannot be driven headlessly, where gpui blanks window
focus events) and `i18n` (every `UiString` key resolved in its owning file).

`radius_builders::autocomplete_panel_override_does_not_reach_the_trigger_box`
guards a defect the conversion found and 0.13 fixed: `Autocomplete::radius`
documents a panel-only override, but the trigger painted it too.
