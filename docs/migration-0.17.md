# Migrating from 0.16 to 0.17

This guide covers the changes in 0.17 that can break a 0.16 build, plus the
key additions across theming, accessibility, and testing. The full list is in
[`CHANGELOG.md`](../CHANGELOG.md).

Update the dependency first:

```toml
herogpui = "0.17"
```

## Upgrade checklist

- **API break:** [`anim::hover_fade` takes `HoverFadeSpec`](#animhover_fade-takes-hoverfadespec).
- **Additive highlights:** serializable [`ThemeDocument::components`](#serializable-component-recipes)
  recipes across all 19 component style structs,
  [newly supported props and accessibility](#newly-supported-props-and-accessibility),
  updated [`herogpui::test` semantic test helpers](#semantic-test-kit-helpers),
  and [desktop OS menu bridge and focus anchor helpers](#desktop-os-menu-bridge-and-focus-anchor-helper),
  plus `TabItem::trigger_fn` (`TabTriggerState`), optional foreground tokens on
  `TabsStyle`/`SelectStyle`/`TableStyle`, and `herogpui_core::composite_over`.

## `anim::hover_fade` takes `HoverFadeSpec`

`herogpui_components::anim::hover_fade` now takes 6 parameters instead of 8,
grouping the color pair and optional hover border into `HoverFadeSpec`:

```rust
// 0.16
anim::hover_fade(el, id, (idle, hovered), hover_border, round_corners, window, cx)

// 0.17
anim::hover_fade(
    el,
    id,
    HoverFadeSpec::new((idle, hovered)).hover_border(hover_border),
    round_corners,
    window,
    cx,
)
```

Most applications consume `Button`, `Tabs`, and fields directly and do not call
`anim::hover_fade` themselves. Custom widgets using `herogpui::anim` only need
to wrap `(idle, hovered)` and `hover_border` in `HoverFadeSpec::new(..)`.

## Serializable component recipes

With the `serde` feature enabled, `ThemeDocument` adds an optional
`components: Option<ComponentThemesDocument>` field covering all 19
`ComponentThemes` style documents (`slider`, `switch`, `select`, `menu`,
`button`, `text_field`, `tooltip`, `popover`, `textarea`, `tabs`,
`toggle_button`, `badge`, `chip`, `checkbox`, `radio`, `modal`, `sheet`,
`toast`, and `table`), including semantic color tokens, alpha modifiers, and
layout/typography metrics.

`ThemeDocument::from_theme` exports a runtime `Theme` back to a
`ThemeDocument` (returning `ThemeSerializeError` if any component theme uses a
non-serializable closure recipe). In Rust builders,
`ThemeBuilder::refine_components` merges into existing `ComponentThemes`
overrides without replacing inherited entries.

`TabsStyle` also gains optional `tab_foreground`, `tab_hover_foreground`, and
`selected_foreground`; `SelectStyle` gains `row_foreground` and
`row_hover_foreground` (wired across `Select`, `ComboBox`, and `Autocomplete`);
and `TableStyle` gains `row_foreground`, `row_hover_foreground`, and
`selected_row_foreground`.

## Newly supported props and accessibility

- `Modal::role`, `Drawer::role`, and `AlertDialog::role` accept `DialogRole`,
  and `InputGroup::role` accepts `InputGroupRole`.
- `Calendar::format` and `RangeCalendar::format` accept `DateFormatOptions` for
  formatting calendar trigger headings through `icu_datetime`.
- Native AccessKit semantics now emit `SortDirection` on sorted table column
  headers (`aria-sort`) and `HasPopup` on owned popup-opening controls
  (`Select`, `Autocomplete`, `ComboBox`, `DatePicker`, `DateRangePicker`,
  `ColorPicker`, `Sheet`, `MenuBar`, and `Menu` submenus).

## Semantic test kit helpers

With `test-support` and `components` enabled, `herogpui::test` exports
`SemanticNode` and `TestWindowExt` semantic query methods
(`semantic_nodes`, `by_role`, `get_by_role`, and `click_by_role`), alongside
re-exported AccessKit query types (`Role`, `HasPopup`, `SortDirection`,
`Toggled`), so tests can assert and click accessible controls directly
without wrapping every widget in `div().debug_selector(..)`.

## Desktop OS menu bridge and focus anchor helper

- `MenuBarMenu::{key, label, to_os_menu}` and `MenuBar::{menus, to_os_menus}`
  bridge an in-window `MenuBar` to GPUI's native `gpui::OsMenu` list
  (`cx.set_menus(bar.to_os_menus())`), demonstrated end-to-end in
  [`examples/desktop-workbench`](../examples/desktop-workbench).
- `herogpui::extend::record_focus_bounds` lets composite widgets with internal
  roving focus publish active-subitem bounds for keyboard `ContextMenu`
  (`Shift-F10` / `ContextMenu`) anchoring, now wired into `Calendar` and
  `RangeCalendar` active day cells.
