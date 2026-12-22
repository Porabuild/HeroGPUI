//! Select — port of `@heroui/select` with single and multiple selection.
//!
//! Pinned v3.2.4 / React Aria Components 1.20.0 keep a stable `Key` separate
//! from each item's `textValue`: `value` / `defaultValue` / `selectedKeys` /
//! `disabledKeys`, the selection callbacks and the form value address items by
//! key, while typeahead and the visible text use the label. Items are
//! therefore [`crate::PickerItem`]s, exactly as in
//! [`crate::Autocomplete`] and [`crate::ComboBox`]: a label cannot serve as
//! that key — two items may share one, and then they alias each other's
//! selection, disabled state and row identity.
//!
//! The selection and the keyboard cursor are held as keys, so both follow an
//! item across a re-render that reorders the collection. Reports and the form
//! value walk the collection, so a selection reads in row order however it
//! was picked — the walk `Select.Value` has always followed.

use crate::a11y::{ControlA11y as _, ControlState};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
};

use gpui::{
    prelude::*, px, AnimationExt, App, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window,
};
use herogpui_core::{element_id, Color, FieldVariant, Placement, SelectionMode};
use herogpui_theme::ActiveTheme;

use crate::{
    a11y::{self, A11y as _},
    icons,
    picker_item::PickerItem,
    selection::toggle_key,
    util,
};

type OnSelectionChange =
    std::sync::Arc<dyn Fn(&Option<SharedString>, &mut Window, &mut App) + 'static>;

use crate::selection::format_selected_names;

/// A selection re-ordered to collection order: every chosen key that still
/// resolves to an item, in row order. Select reports its selection through
/// this walk — the trigger text, the plural callback, the form value and
/// `Select.Value` all read the collection the way this does.
fn in_collection_order(selected: &[SharedString], keys: &[SharedString]) -> Vec<SharedString> {
    keys.iter()
        .filter(|key| selected.contains(*key))
        .cloned()
        .collect()
}

/// The chosen keys that resolve to collection items, in row order — the
/// single key and the multiple set are disjoint channels, so filtering on
/// both is safe. Keys the collection no longer holds resolve to nothing, the
/// way an out-of-range index always did.
fn resolved_keys(
    items: &[PickerItem],
    single: &Option<SharedString>,
    multiple: &[SharedString],
) -> Vec<SharedString> {
    items
        .iter()
        .map(|item| item.key())
        .filter(|key| single.as_ref() == Some(*key) || multiple.contains(*key))
        .cloned()
        .collect()
}

/// Pinned React Stately 3.49.0 `useMultipleSelectionState`'s anchor record,
/// on the option keys a Select's `stops` walk: where a Shift extension
/// reaches from, how far the last one went, and whether the selection is the
/// raw `all` a `selectAll` produced. It lives beside the cursor in keyed
/// state, so it survives closing and reopening the popover the way the
/// pinned hook survives a listbox remount.
#[derive(Clone, Debug, Default)]
struct SelectSelectionRange {
    anchor: Option<SharedString>,
    current: Option<SharedString>,
    is_all: bool,
}

/// The selection after extending to `target` from `range`'s anchor.
///
/// The old anchor..current range is *replaced* by anchor..target, so extending
/// backwards shrinks again; a raw `all` collapses to the new key; a first
/// extension without an anchor selects from the target itself, which is what
/// the pinned SelectionManager does when nothing anchors it yet. Only
/// `selectable` keys enter the range, so disabled options are skipped, and
/// the result walks the collection so it reports in row order.
fn extend_selection_range(
    current: &[SharedString],
    collection: &[SharedString],
    selectable: &[SharedString],
    range: &SelectSelectionRange,
    target: &SharedString,
) -> Vec<SharedString> {
    if range.is_all {
        return vec![target.clone()];
    }
    let anchor = range.anchor.as_ref().unwrap_or(target);
    let previous = range.current.as_ref().unwrap_or(target);
    let anchor_at = collection.iter().position(|key| key == anchor);
    let previous_at = collection.iter().position(|key| key == previous);
    let target_at = collection.iter().position(|key| key == target);
    let between = |from: Option<usize>, to: Option<usize>| {
        from.zip(to)
            .map(|(from, to)| if from <= to { from..=to } else { to..=from })
    };
    let mut next: Vec<SharedString> = current.to_vec();
    if let Some(previous_range) = between(anchor_at, previous_at) {
        for at in previous_range {
            let stale = &collection[at];
            if let Some(held) = next.iter().position(|key| key == stale) {
                next.remove(held);
            }
        }
    }
    if let Some(target_range) = between(anchor_at, target_at) {
        for at in target_range {
            let key = &collection[at];
            if selectable.contains(key) && !next.contains(key) {
                next.push(key.clone());
            }
        }
    }
    in_collection_order(&next, collection)
}

/// Pinned React Aria 3.51.0 `useSelectableCollection` registers Home and End
/// only for the chords each platform's handler admits: none, Shift, Alt, and
/// Alt+Shift on macOS -- no Meta or Control handler exists -- and none,
/// Shift, Control, and Control+Shift on Windows and Linux. The upstream
/// matcher reads exactly the browser's canonical modifier flags -- Alt,
/// Control, Meta, Shift -- so GPUI's `function` flag is ignored here: a
/// browser exposes no Fn state for it to read, so vetoing on the flag would
/// claim a pinned guard that does not exist, and the framework delivers an
/// Fn-bearing press with every matched modifier flag still false. A chord
/// outside the registration is entirely inert: no cursor move, no selection,
/// no preventDefault. `macos` is simulated explicitly so every platform's
/// unit tests can prove both maps.
fn home_end_registered(modifiers: gpui::Modifiers, macos: bool) -> bool {
    if macos {
        !modifiers.control && !modifiers.platform
    } else {
        !modifiers.alt && !modifiers.platform
    }
}

/// Pinned `useSelectableCollection` (`isCtrlKeyPressed`): a Shift move
/// extends the range on the collection's navigation keys, while Home and
/// End extend only from Control+Shift on Windows and Linux. macOS registers
/// no Home/End extension at all -- its Shift and Alt+Shift chords move the
/// cursor alone -- so the platform is an explicit bool rather than a `cfg!`.
fn shift_home_end_extends(key_name: &str, control: bool, macos: bool) -> bool {
    !matches!(key_name, "home" | "end") || (!macos && control)
}

/// The optional `Select.ClearButton` composition part.
///
/// Passed to [`Select::clear_button`]. It has no separate keyboard focus stop:
/// Backspace and Delete on the closed trigger perform the same clear action.
#[derive(Default)]
pub struct SelectClearButton {
    children: Vec<gpui::AnyElement>,
    on_click: Option<std::sync::Arc<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>>,
}

impl ParentElement for SelectClearButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

impl SelectClearButton {
    /// Creates a clear button.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the default close icon with caller content.
    /// A direct SVG with pixel dimensions scales with the press. Arbitrary
    /// custom subtrees keep their own layout inside the scaled control.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// Called after the selection request and the root's `on_clear` callback.
    pub fn on_click(
        mut self,
        callback: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(std::sync::Arc::new(callback));
        self
    }
}

/// HeroUI Select (controlled).
#[must_use = "a component does nothing until it is rendered: add it as a child or return it from `render`"]
#[derive(IntoElement)]
pub struct Select {
    /// `name` — the name this control submits under; read back by
    /// [`Self::form_field`].
    name: Option<SharedString>,
    id: gpui::ElementId,
    items: Vec<PickerItem>,
    selected: Option<SharedString>,
    /// Whether `value` was supplied. `Option<SharedString>` cannot distinguish
    /// "controlled, nothing selected" from "uncontrolled" on its own.
    is_controlled: bool,
    default_value: Option<SharedString>,
    /// Backs `selectionMode="multiple"`; `selected` backs `single`.
    selected_keys: Vec<SharedString>,
    is_multiple_controlled: bool,
    default_selected_keys: Vec<SharedString>,
    selection_mode: SelectionMode,
    /// `isOpen` — `None` leaves the component holding the flag, seeded from
    /// `defaultOpen`.
    is_open: Option<bool>,
    default_open: bool,
    placement: Placement,
    label: Option<SharedString>,
    /// `aria-label` — the explicit accessible name, which wins over the
    /// label-derived name and renders no visible label of its own.
    aria_label: Option<SharedString>,
    placeholder: SharedString,
    /// Whether `placeholder` came from the caller; otherwise render swaps
    /// in the localized default (`i18n::UiString::SelectPlaceholder`).
    placeholder_is_set: bool,
    description: Option<SharedString>,
    variant: FieldVariant,
    variant_is_set: bool,
    is_disabled: bool,
    is_invalid: bool,
    /// `shouldFocusWrap` — whether the arrow keys wrap at the ends of the list.
    should_focus_wrap: bool,
    /// `ListLayout`'s `rowHeight`, which virtualizes the popover list.
    row_height: Option<Pixels>,
    /// Replaces the list rows' `px-2.5` horizontal padding.
    row_padding_x: Option<Pixels>,
    trigger_text_size: Option<Pixels>,
    row_text_size: Option<Pixels>,
    panel_padding: Option<Pixels>,
    panel_gap: Option<Pixels>,
    panel_min_width: Option<Pixels>,
    fit_panel_width: bool,
    /// Replaces the list rows' `py-1.5` vertical padding.
    row_padding_y: Option<Pixels>,
    /// The fill a hovered option row takes, in place of `--default`.
    row_hover_bg: Option<gpui::Hsla>,
    /// Theme-resolved resting text/icon foreground for option rows.
    row_foreground: Option<gpui::Hsla>,
    /// Theme-resolved hovered text/icon foreground for option rows.
    row_hover_foreground: Option<gpui::Hsla>,
    /// The trigger's hover endpoint, in place of the variant's hover token.
    trigger_hover_bg: Option<gpui::Hsla>,
    /// The family the option rows are drawn with; unset keeps the inherited
    /// family. A detached popover does not inherit the trigger's font.
    row_font_family: Option<SharedString>,
    /// The trigger text's family; unset keeps the inherited family.
    font_family: Option<SharedString>,
    /// The corner radius of the detached panel, in place of the owning
    /// `picker_radius` helper.
    radius: Option<Pixels>,
    /// `ListBox.Section` — the heading that precedes an option, by item key.
    sections: Vec<(SharedString, SharedString)>,
    /// `ListBox.ItemIndicator` — draws the tick. The closure is handed whether
    /// the row is selected.
    indicator: Option<Box<dyn Fn(bool) -> gpui::AnyElement + 'static>>,
    item_leading: Option<Box<dyn Fn(&SharedString, bool) -> Option<gpui::AnyElement> + 'static>>,
    item_content: Option<
        std::sync::Arc<dyn Fn(&SharedString, bool, &mut Window, &mut App) -> gpui::AnyElement>,
    >,
    /// `Select.Indicator` — draws the trigger indicator. The closure is handed
    /// whether the popover is open; arbitrary caller content is kept as-is,
    /// while the built-in SVG follows the pinned 150ms rotation.
    trigger_indicator: Option<Box<dyn Fn(bool) -> gpui::AnyElement + 'static>>,
    /// `Select.Value` — draws the trigger's value. The closure is handed the
    /// selected key, or `None` while the placeholder shows.
    value_content: Option<Box<dyn Fn(util::SelectionValue<'_>) -> gpui::AnyElement + 'static>>,
    is_required: bool,
    disabled_keys: HashSet<SharedString>,
    full_width: bool,
    on_open_change: Option<std::sync::Arc<dyn Fn(&bool, &mut Window, &mut App) + 'static>>,
    on_selection_change: Option<OnSelectionChange>,
    clear_buttons: Vec<SelectClearButton>,
    on_clear: Option<std::sync::Arc<dyn Fn(&mut Window, &mut App)>>,
    on_selection_change_all:
        Option<std::sync::Arc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>>,
    /// Optional trigger geometry/chrome overrides; defaults are the stock box.
    field: util::FieldBox,
    /// Mirrors the current selection, validity, successful state, focus and
    /// reset behavior for a live [`crate::form::FormField`].
    form_state: Rc<RefCell<crate::form::LiveFormFieldState>>,
    /// The `sx` slot, refined over the root style at the end of render.
    sx: Option<Box<gpui::StyleRefinement>>,
    recipes: Vec<SharedString>,
}

impl Select {
    /// Composes a clear control inside the trigger. Repeated calls add parts.
    /// An empty selection hides the control while retaining its layout space.
    pub fn clear_button(mut self, button: SelectClearButton) -> Self {
        self.clear_buttons.push(button);
        self
    }

    /// Reports a nonempty selection's clear request, including controlled mode.
    pub fn on_clear(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(std::sync::Arc::new(callback));
        self
    }

    /// `onChange` — the v3 name for [`Select::on_selection_change`].
    pub fn on_change(
        self,
        handler: impl Fn(&Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change(handler)
    }

    /// `disabledKeys` — keys of the items that cannot be chosen. Disabled
    /// state is per key, so one of two same-label items can be disabled
    /// alone.
    pub fn disabled_keys(mut self, keys: impl IntoIterator<Item = SharedString>) -> Self {
        self.disabled_keys = keys.into_iter().collect();
        self
    }

    /// `shouldFocusWrap` — whether the arrow keys wrap at the ends of the list.
    /// `ListLayout`'s `rowHeight` -- and what virtualizes the popover list.
    ///
    /// v3 wraps the list in `<Virtualizer layout={ListLayout}>` inside
    /// `Select.Popover`; gpui's `uniform_list` builds only the rows in view, and
    /// it can do that because every row is this tall.
    pub fn row_height(mut self, h: impl Into<Pixels>) -> Self {
        self.row_height = Some(h.into());
        self
    }

    /// Sets whether keyboard focus wraps at the ends of the list (v3 `shouldFocusWrap`).
    pub fn should_focus_wrap(mut self, v: bool) -> Self {
        self.should_focus_wrap = v;
        self
    }

    /// `ListBox.Section` — a heading rendered above the item with this key.
    pub fn section_before(
        mut self,
        item: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        self.sections.push((item.into(), label.into()));
        self
    }

    /// `ListBox.ItemIndicator` — draw the selected tick yourself.
    pub fn indicator(mut self, render: impl Fn(bool) -> gpui::AnyElement + 'static) -> Self {
        self.indicator = Some(Box::new(render));
        self
    }

    /// Draws a leading element on each option row, before its label.
    ///
    /// v3's `ListBox.Item` takes its children as a render function, so an
    /// option is free to compose an avatar, an icon or a colour swatch beside
    /// its text. [`crate::picker_item::PickerItem`] carries only a key and a
    /// label — it is shared with the combo box, the autocomplete, the tag
    /// filter and the swatch picker, and holds no element — so the per-row
    /// element is supplied here instead, where the select already owns
    /// [`Select::indicator`].
    ///
    /// The closure receives the row's key and whether it is selected, and
    /// returns `None` for a row that takes no leading element. The element
    /// sits in the row's normal `gap-3` flow, before the label, and the
    /// trailing indicator slot is untouched.
    ///
    /// This draws the *rows*. A swatch on the closed trigger is
    /// [`Select::value_content`], which is a separate slot upstream too.
    pub fn item_leading(
        mut self,
        render: impl Fn(&SharedString, bool) -> Option<gpui::AnyElement> + 'static,
    ) -> Self {
        self.item_leading = Some(Box::new(render));
        self
    }

    #[doc = "Replaces an option’s visible content while keeping its label for accessibility and typeahead. The selected indicator remains owned by Select."]
    pub fn item_content(
        mut self,
        render: impl Fn(&SharedString, bool, &mut Window, &mut App) -> gpui::AnyElement + 'static,
    ) -> Self {
        self.item_content = Some(std::sync::Arc::new(render));
        self
    }

    /// `Select.Indicator` — draw the trigger indicator yourself.
    ///
    /// The closure receives the current open state, which is the GPUI analog
    /// of v3's `data-open` attribute. The default SVG indicator rotates over
    /// the pinned 150ms transition; caller-provided content remains caller
    /// owned and can use this state to render its own visual.
    pub fn trigger_indicator(
        mut self,
        render: impl Fn(bool) -> gpui::AnyElement + 'static,
    ) -> Self {
        self.trigger_indicator = Some(Box::new(render));
        self
    }

    /// `Select.Value` — draw the trigger's value yourself.
    ///
    /// The closure is handed the render props v3 passes into
    /// `<Select.Value>{({defaultChildren, isPlaceholder, selectedItems}) => …}`,
    /// so a `multiple` select can draw all of them and a caller can fall back to
    /// what the trigger would have drawn.
    pub fn value_content(
        mut self,
        render: impl Fn(util::SelectionValue<'_>) -> gpui::AnyElement + 'static,
    ) -> Self {
        self.value_content = Some(Box::new(render));
        self
    }

    /// Sets the invalid state (v3 `isInvalid`).
    pub fn is_invalid(mut self, v: bool) -> Self {
        self.is_invalid = v;
        self
    }

    /// Sets the required state (v3 `isRequired`).
    pub fn is_required(mut self, v: bool) -> Self {
        self.is_required = v;
        self
    }

    /// `fullWidth` — stretch to the container width.
    pub fn full_width(mut self, v: bool) -> Self {
        self.full_width = v;
        self
    }

    /// Fixes the trigger box at `h`. Unset keeps the 36px `min-h-9`; content
    /// taller than an explicit height overflows the box.
    pub fn height(mut self, h: impl Into<Pixels>) -> Self {
        self.field.height = Some(h.into());
        self
    }

    /// Replaces the trigger's `px-3` horizontal padding.
    pub fn padding_x(mut self, p: impl Into<Pixels>) -> Self {
        self.field.padding_x = Some(p.into());
        self
    }

    /// Overrides the trigger's vertical padding. Stock triggers use 8px per
    /// edge, including wrapped values. Bare and fixed-height triggers default to zero.
    pub fn padding_y(mut self, p: impl Into<Pixels>) -> Self {
        self.field.padding_y = Some(p.into());
        self
    }

    /// Renders the trigger with no background, border, field shadow, ring,
    /// focus fill or hover fill, for a caller painting around it. The list
    /// still opens and selects.
    pub fn is_bare(mut self, v: bool) -> Self {
        self.field.is_bare = v;
        self.field.is_bare_is_set = true;
        self
    }

    /// Shows or hides only the trigger's visual focus ring. The trigger stays
    /// keyboard focusable and the list still opens when set to `false`.
    pub fn focus_ring(mut self, v: bool) -> Self {
        self.field.focus_ring = Some(v);
        self
    }

    /// Overrides the trigger text size in pixels; unset preserves the stock metric.
    pub fn trigger_text_size(mut self, value: impl Into<Pixels>) -> Self {
        self.trigger_text_size = Some(value.into());
        self
    }

    /// Overrides the row text size in pixels; unset preserves the stock metric.
    pub fn row_text_size(mut self, value: impl Into<Pixels>) -> Self {
        self.row_text_size = Some(value.into());
        self
    }

    /// Overrides the panel padding in pixels; unset preserves the stock metric.
    pub fn panel_padding(mut self, value: impl Into<Pixels>) -> Self {
        self.panel_padding = Some(value.into());
        self
    }

    /// Sets spacing between option rows. Natural rows default to a 4px gap.
    /// Fixed-height virtual rows have no additional gap unless configured.
    pub fn panel_gap(mut self, value: impl Into<Pixels>) -> Self {
        self.panel_gap = Some(value.into());
        self
    }

    #[doc = "Sets a minimum width for the detached option panel."]
    pub fn panel_min_width(mut self, value: impl Into<Pixels>) -> Self {
        self.panel_min_width = Some(value.into());
        self
    }

    /// Automatically expands [`Select::panel_min_width`] to [`Select::intrinsic_panel_width`]
    /// while the popover is open so option labels, leading icons, and indicators
    /// fit on one line without manual measurement.
    pub fn fit_panel_width(mut self, fit: bool) -> Self {
        self.fit_panel_width = fit;
        self
    }

    /// Computes the detached panel width required to fit the widest option
    /// (including active theme defaults and stacked [`Select::recipe`] overlays,
    /// panel padding, hairline border, row padding, leading content or custom
    /// [`Select::item_content`], shaped label text, custom or default
    /// indicator gutter, and section headers), floored at [`Select::panel_min_width`].
    ///
    /// Must be called during element rendering/layout (`Render::render`,
    /// `RenderOnce::render`, or prepaint) because it shapes text and lays out
    /// custom row content with GPUI's layout context; for automatic sizing
    /// without calling this manually, use [`Select::fit_panel_width`].
    pub fn intrinsic_panel_width(&self, window: &mut Window, cx: &mut App) -> Pixels {
        let select_theme = cx
            .theme()
            .components
            .select
            .resolve_named("select", &self.recipes);
        let multiple = self.selection_mode == SelectionMode::Multiple;
        let (single_sel, multi_sel) = window.with_id(std::any::type_name::<Self>(), |window| {
            if multiple {
                let (keys, _) = util::controlled(
                    window,
                    cx,
                    element_id::scoped(&self.id, "values"),
                    self.is_multiple_controlled.then(|| {
                        crate::selection::normalize_selection(self.selected_keys.clone(), true)
                    }),
                    crate::selection::normalize_selection(self.default_selected_keys.clone(), true),
                );
                (None, keys)
            } else {
                let (sel, _) = util::controlled(
                    window,
                    cx,
                    element_id::scoped(&self.id, "value"),
                    self.is_controlled.then_some(self.selected.clone()),
                    self.default_value.clone(),
                );
                (sel, Vec::new())
            }
        });
        self.intrinsic_panel_width_with_selection(
            &select_theme,
            &single_sel,
            &multi_sel,
            window,
            cx,
        )
        .0
    }

    fn resolved_panel_metrics(
        &self,
        select_theme: &herogpui_theme::SelectStyle,
        cx: &App,
    ) -> SelectPanelMetrics {
        let layout = cx.layout();
        SelectPanelMetrics {
            panel_padding: self
                .panel_padding
                .or(select_theme.panel_padding)
                .unwrap_or(px(6.)),
            row_padding_x: self
                .row_padding_x
                .or(select_theme.row_padding_x)
                .unwrap_or(px(10.)),
            row_text_size: self
                .row_text_size
                .or(select_theme.row_text_size)
                .unwrap_or(util::FIELD_TEXT),
            min_panel_width: self
                .panel_min_width
                .or(select_theme.panel_min_width)
                .unwrap_or(px(0.)),
            hairline: if layout.overlay_hairline.is_some() {
                layout.border_width * 2.
            } else {
                px(0.)
            },
        }
    }

    fn matches_plain_fit_width_cache(
        &self,
        cached: &SelectFitWidthKey,
        metrics: SelectPanelMetrics,
        window: &Window,
    ) -> bool {
        cached.metrics == metrics
            && cached.row_font_family == self.row_font_family
            && cached.base_font == window.text_style().font()
            && cached.scale_factor_bits == window.scale_factor().to_bits()
            && cached.sections == self.sections
            && cached.items.len() == self.items.len()
            && cached
                .items
                .iter()
                .zip(&self.items)
                .all(|((ck, cl), opt)| ck == opt.key() && cl == opt.label())
    }

    fn build_plain_fit_width_key(
        &self,
        metrics: SelectPanelMetrics,
        window: &Window,
    ) -> SelectFitWidthKey {
        SelectFitWidthKey {
            items: self
                .items
                .iter()
                .map(|opt| (opt.key().clone(), opt.label().clone()))
                .collect(),
            sections: self.sections.clone(),
            metrics,
            row_font_family: self.row_font_family.clone(),
            base_font: window.text_style().font(),
            scale_factor_bits: window.scale_factor().to_bits(),
        }
    }

    fn measure_custom_indicator_width(
        indicator: Option<&(impl Fn(bool) -> gpui::AnyElement + ?Sized)>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Pixels> {
        let render = indicator?;
        let mut max_w = px(0.);
        for selected in [false, true] {
            let el = render(selected);
            let w = gpui::div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(el)
                .into_any_element()
                .layout_as_root(
                    gpui::size(
                        gpui::AvailableSpace::MaxContent,
                        gpui::AvailableSpace::MaxContent,
                    ),
                    window,
                    cx,
                )
                .width;
            if w > max_w {
                max_w = w;
            }
        }
        Some(max_w)
    }

    fn intrinsic_panel_width_with_selection(
        &self,
        select_theme: &herogpui_theme::SelectStyle,
        selected: &Option<SharedString>,
        selected_keys: &[SharedString],
        window: &mut Window,
        cx: &mut App,
    ) -> (Pixels, Option<Pixels>) {
        let metrics = self.resolved_panel_metrics(select_theme, cx);
        let custom_indicator_width =
            Self::measure_custom_indicator_width(self.indicator.as_deref(), window, cx);
        let indicator_gutter = match custom_indicator_width {
            Some(ind_w) => (ind_w + px(12.)).max(SELECT_INDICATOR_GUTTER),
            None if !self.items.is_empty() => SELECT_INDICATOR_GUTTER,
            None => px(0.),
        };
        let right_padding = indicator_gutter.max(metrics.row_padding_x);
        let row_chrome_width =
            metrics.panel_padding * 2. + metrics.hairline + metrics.row_padding_x + right_padding;

        let base_font = window.text_style().font();
        let mut row_font = base_font.clone();
        if let Some(family) = &self.row_font_family {
            row_font.family = family.clone();
        }

        let mut measured_max = px(0.);
        for opt in &self.items {
            let key = opt.key();
            let is_sel = if self.selection_mode == SelectionMode::Multiple {
                selected_keys.contains(key)
            } else {
                selected.as_ref() == Some(key)
            };

            let row_content_width = if let Some(render) = &self.item_content {
                let custom = render(key, is_sel, window, cx);
                gpui::div()
                    .flex_shrink_0()
                    .text_size(metrics.row_text_size)
                    .line_height(px(20.))
                    .when_some(self.row_font_family.clone(), |el, family| {
                        el.font_family(family)
                    })
                    .child(custom)
                    .into_any_element()
                    .layout_as_root(
                        gpui::size(
                            gpui::AvailableSpace::MaxContent,
                            gpui::AvailableSpace::MaxContent,
                        ),
                        window,
                        cx,
                    )
                    .width
            } else {
                let leading_width = self
                    .item_leading
                    .as_ref()
                    .and_then(|render| render(key, is_sel))
                    .map_or(px(0.), |leading| {
                        gpui::div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .child(leading)
                            .into_any_element()
                            .layout_as_root(
                                gpui::size(
                                    gpui::AvailableSpace::MaxContent,
                                    gpui::AvailableSpace::MaxContent,
                                ),
                                window,
                                cx,
                            )
                            .width
                    });
                let label_width = util::shape_multiline_max_width(
                    opt.label(),
                    &row_font,
                    metrics.row_text_size,
                    window,
                );
                let gap = if leading_width > px(0.) && label_width > px(0.) {
                    SELECT_ROW_GAP
                } else {
                    px(0.)
                };
                leading_width + gap + label_width
            };

            let total = px(f32::from(row_chrome_width + row_content_width).ceil());
            if total > measured_max {
                measured_max = total;
            }
        }

        if !self.sections.is_empty() {
            let mut section_font = base_font;
            section_font.weight = gpui::FontWeight::MEDIUM;
            let section_chrome = metrics.panel_padding * 2. + metrics.hairline + px(16.);
            for (_, label) in &self.sections {
                if label.is_empty() {
                    continue;
                }
                let label_w =
                    util::shape_multiline_max_width(label, &section_font, px(12.), window);
                let total = px(f32::from(section_chrome + label_w).ceil());
                if total > measured_max {
                    measured_max = total;
                }
            }
        }

        (
            measured_max.max(metrics.min_panel_width),
            custom_indicator_width,
        )
    }

    /// Replaces the list rows' `px-2.5` horizontal padding.
    pub fn row_padding_x(mut self, p: impl Into<Pixels>) -> Self {
        self.row_padding_x = Some(p.into());
        self
    }

    /// Replaces the list rows' `py-1.5` vertical padding.
    pub fn row_padding_y(mut self, p: impl Into<Pixels>) -> Self {
        self.row_padding_y = Some(p.into());
        self
    }

    /// The trigger's fill while hovered, in place of `--field-hover`
    /// (`--default-hover` on the secondary variant). The 150ms ease-smooth
    /// fade, the border hover and the clear button's suppression are
    /// unchanged; a focused, invalid, disabled or bare trigger does not hover,
    /// so the override never reaches those states. Not a v3 prop: v3 tints the
    /// trigger with a class.
    pub fn trigger_hover_bg(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.trigger_hover_bg = Some(color.into());
        self
    }

    /// The fill a hovered option row takes, in place of `--default`. v3 tints
    /// the row with a class; this names the colour.
    pub fn row_hover_bg(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.row_hover_bg = Some(color.into());
        self
    }

    /// The family the trigger's value and placeholder are drawn with; unset
    /// keeps the inherited family. The detached rows take
    /// [`Select::row_font_family`] instead. Not a v3 prop; v3 sets it with a
    /// class.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// The family the option rows are drawn with; unset keeps the inherited
    /// family. A detached popover does not inherit the trigger's font.
    pub fn row_font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.row_font_family = Some(family.into());
        self
    }

    /// The corner radius of the detached panel, in place of the owning
    /// `picker_radius` helper. The panel's entry zoom interpolates the same
    /// value, so both follow the override. Not a v3 prop; the removed v2
    /// `radius` prop is prohibited and this is a per-component repository
    /// extension.
    ///
    /// The trigger is a field box of its own, painted by the shared field
    /// chrome — `--field-radius`, not this value.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// The one slot for caller-owned low-level styling: GPUI's styling methods
    /// (`bg`, `text_color`, `w`, `h`, `p`, `rounded`, `border_color`, …)
    /// applied to the select's root element after every value the variant and
    /// the active theme chose, so they win. The trigger paints its own chrome,
    /// so this reaches the box that chrome sits in, not the chrome.
    pub fn sx(mut self, style: impl FnOnce(gpui::Div) -> gpui::Div) -> Self {
        util::refine_sx(&mut self.sx, style);
        self
    }

    /// Creates a select from an element id and its items.
    pub fn new(id: impl Into<gpui::ElementId>, items: Vec<PickerItem>) -> Self {
        Self {
            name: None,
            id: id.into(),
            items,
            selected: None,
            is_controlled: false,
            default_value: None,
            selected_keys: Vec::new(),
            is_multiple_controlled: false,
            default_selected_keys: Vec::new(),
            selection_mode: SelectionMode::Single,
            is_open: None,
            default_open: false,
            placement: Placement::BottomStart,
            label: None,
            aria_label: None,
            placeholder: "Select an item".into(),
            placeholder_is_set: false,
            description: None,
            variant: FieldVariant::Primary,
            variant_is_set: false,
            is_disabled: false,
            is_invalid: false,
            should_focus_wrap: false,
            row_height: None,
            row_padding_x: None,
            trigger_text_size: None,
            row_text_size: None,
            panel_padding: None,
            panel_gap: None,
            panel_min_width: None,
            fit_panel_width: false,
            row_padding_y: None,
            row_hover_bg: None,
            row_foreground: None,
            row_hover_foreground: None,
            trigger_hover_bg: None,
            row_font_family: None,
            font_family: None,
            item_leading: None,
            item_content: None,
            radius: None,
            field: util::FieldBox::default(),
            sections: Vec::new(),
            indicator: None,
            trigger_indicator: None,
            value_content: None,
            is_required: false,
            disabled_keys: HashSet::new(),
            full_width: false,
            on_open_change: None,
            on_selection_change: None,
            clear_buttons: Vec::new(),
            on_clear: None,
            on_selection_change_all: None,
            form_state: live_form_state(),
            sx: None,
            recipes: Vec::new(),
        }
    }

    /// `name` — the name this control submits under.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The `Form` field this control submits, when it has a `name`.
    ///
    /// v3 discovers a field through the DOM; gpui gives a child no way to reach
    /// its ancestor, so the control hands the pair over instead. Borrows, so the
    /// control is still yours to place:
    ///
    /// ```
    /// # use gpui::{prelude::*, Window};
    /// # use herogpui_components::{Form, PickerItem, Select};
    /// # struct Demo;
    /// # impl Render for Demo {
    /// #     fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
    /// #         let form = Form::new();
    /// #         let control =
    /// #             Select::new("city", vec![PickerItem::new("kyiv", "Kyiv")]).name("city");
    /// let field = control.form_field();
    /// form.field(field.unwrap()).child(control)
    /// #     }
    /// # }
    /// # let mut tcx = gpui::TestAppContext::single();
    /// # tcx.update(herogpui_theme::ThemeProvider::init);
    /// # let _ = tcx.add_window_view(|_, _| Demo);
    /// ```
    pub fn form_field(&self) -> Option<crate::form::FormField> {
        let name = self.name.clone()?;
        let selected = if self.is_controlled {
            self.selected.clone()
        } else {
            self.default_value.clone()
        };
        let selected_keys = if self.is_multiple_controlled {
            self.selected_keys.clone()
        } else {
            self.default_selected_keys.clone()
        };
        sync_select_form(
            &self.form_state,
            select_form_value(&self.items, &selected, &selected_keys),
            self.is_invalid,
            !self.is_disabled,
        );
        Some(
            crate::form::FormField::live(name, self.form_state.clone())
                .is_required(self.is_required),
        )
    }

    /// `selectionMode`
    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// The chosen item keys under `selectionMode="multiple"` — `selectedKeys`,
    /// the `ListBox` spelling of [`Select::value`]'s controlled set.
    pub fn selected_keys(mut self, keys: impl IntoIterator<Item = SharedString>) -> Self {
        self.selected_keys = keys.into_iter().collect();
        self.is_multiple_controlled = true;
        self
    }

    /// `defaultSelectedKeys` under `selectionMode="multiple"` — the
    /// uncontrolled initial selection.
    pub fn default_selected_keys(mut self, keys: impl IntoIterator<Item = SharedString>) -> Self {
        self.default_selected_keys = keys.into_iter().collect();
        self
    }

    /// Reports the whole selection, for `selectionMode="multiple"`.
    pub fn on_selection_change_all(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change_all = Some(std::sync::Arc::new(handler));
        self
    }

    /// `value` — the selected item, by key. Supplying it makes the select
    /// controlled, even with `None`.
    pub fn value(mut self, key: Option<SharedString>) -> Self {
        self.selected = key;
        self.is_controlled = true;
        self
    }

    /// `defaultValue` — the uncontrolled initial selection, by key.
    ///
    /// Only consulted when `value` is not supplied; the select then owns the
    /// selection and choosing an option moves it.
    pub fn default_value(mut self, key: Option<SharedString>) -> Self {
        self.default_value = key;
        self
    }

    /// `placement` on the popover.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the controlled open state (v3 `isOpen`).
    pub fn is_open(mut self, v: bool) -> Self {
        self.is_open = Some(v);
        self
    }
    /// `defaultOpen` — the uncontrolled initial state.
    ///
    /// Only consulted when `is_open` is not supplied; the component then owns
    /// the flag and its trigger toggles it.
    pub fn default_open(mut self, v: bool) -> Self {
        self.default_open = v;
        self
    }

    /// Sets the label.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = Some(l.into());
        self
    }

    /// `aria-label` — the explicit accessible name, which wins over the
    /// label-derived name and renders no visible label of its own.
    pub fn aria_label(mut self, l: impl Into<SharedString>) -> Self {
        self.aria_label = Some(l.into());
        self
    }

    /// Sets the placeholder text.
    pub fn placeholder(mut self, p: impl Into<SharedString>) -> Self {
        self.placeholder = p.into();
        self.placeholder_is_set = true;
        self
    }

    /// Sets the description.
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// Sets the field variant (v3 `variant`).
    pub fn variant(mut self, v: FieldVariant) -> Self {
        self.variant = v;
        self.variant_is_set = true;
        self
    }

    /// Named theme overlay from [`herogpui_theme::ComponentThemes::select`].
    /// Stackable; a missing name adds no override.
    pub fn recipe(mut self, name: impl Into<SharedString>) -> Self {
        self.recipes.push(name.into());
        self
    }

    /// Sets the disabled state (v3 `isDisabled`).
    pub fn is_disabled(mut self, v: bool) -> Self {
        self.is_disabled = v;
        self
    }

    /// Sets the handler called when the open state changes (v3 `onOpenChange`).
    pub fn on_open_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(std::sync::Arc::new(f));
        self
    }

    /// Sets the handler called when the selection changes (v3 `onSelectionChange`).
    pub fn on_selection_change(
        mut self,
        f: impl Fn(&Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(std::sync::Arc::new(f));
        self
    }
}

impl Select {
    fn value_text_single(&self, selected: &Option<SharedString>) -> SharedString {
        selected
            .as_ref()
            .and_then(|key| self.items.iter().find(|item| item.key() == key))
            .map_or_else(|| self.placeholder.clone(), |item| item.label().clone())
    }

    fn value_text_multiple(&self, selected_keys: &[SharedString]) -> SharedString {
        let names: Vec<SharedString> = self
            .items
            .iter()
            .filter(|item| selected_keys.contains(item.key()))
            .map(|item| item.label().clone())
            .collect();
        if names.is_empty() {
            self.placeholder.clone()
        } else {
            SharedString::from(format_selected_names(&names))
        }
    }
}

fn live_form_state() -> Rc<RefCell<crate::form::LiveFormFieldState>> {
    Rc::new(RefCell::new(crate::form::LiveFormFieldState {
        commit_validation: None,
        reset_validation: None,
        value: crate::form::FormValue::Text(SharedString::default()),
        is_invalid: false,
        is_successful: true,
        focus: None,
        restore: None,
    }))
}

/// The form value both modes submit: the selection's keys, each resolved to a
/// collection item, in row order — the channel `@heroui/autocomplete` submits
/// the same way, and what a keyed collection's hidden input carries upstream.
fn select_form_value(
    items: &[PickerItem],
    single: &Option<SharedString>,
    multiple: &[SharedString],
) -> crate::form::FormValue {
    crate::form::FormValue::Keys(resolved_keys(items, single, multiple))
}

fn sync_select_form(
    state: &Rc<RefCell<crate::form::LiveFormFieldState>>,
    value: crate::form::FormValue,
    is_invalid: bool,
    is_successful: bool,
) {
    let mut state = state.borrow_mut();
    state.value = value;
    state.is_invalid = is_invalid;
    state.is_successful = is_successful;
}

crate::util::impl_component_styled!(Select);

pub(crate) use render::{apply_select_field_theme, SelectFieldTargets};

mod render;
mod rows;
mod trigger;

use trigger::*;

mod tests;
