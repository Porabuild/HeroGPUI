//! Table — port of `@heroui/table` (v3).
//!
//! `variant` selects between the surface container (`primary`) and the flat,
//! transparent-row layout (`secondary`).
//!
//! Selection and sorting are controlled, as they are in v3: the table reports
//! what the user asked for and the caller owns the data. In particular the
//! table never reorders its own rows — it cannot, since a row is a list of
//! rendered cells, not a record.

use gpui::{
    prelude::*, px, AnyElement, App, ClickEvent, InteractiveElement, IntoElement, ParentElement,
    Pixels, RenderOnce, SharedString, Styled, Window,
};
use herogpui_core::{element_id, SelectionBehavior, SelectionMode};
use herogpui_theme::ActiveTheme;

use crate::{
    a11y::{self, A11y as _, ControlA11y as _},
    checkbox::Checkbox,
    icons,
};

type OnRowClick = std::sync::Arc<dyn Fn(&usize, &ClickEvent, &mut Window, &mut App) + 'static>;
type OnSelectionChange = std::sync::Arc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>;
type OnSortChange = std::sync::Arc<dyn Fn(&SortDescriptor, &mut Window, &mut App) + 'static>;
type OnLoadMore = std::sync::Arc<dyn Fn(&mut Window, &mut App) + 'static>;
type OnResize = std::sync::Arc<dyn Fn(&[(SharedString, Pixels)], &mut Window, &mut App) + 'static>;
type VirtualRowKey = std::sync::Arc<dyn Fn(usize) -> SharedString + 'static>;
type VirtualRow = std::sync::Arc<dyn Fn(usize) -> TableRow + 'static>;
type VirtualRowText = std::sync::Arc<dyn Fn(usize) -> SharedString + 'static>;
type VirtualTree = std::sync::Arc<dyn Fn(usize) -> VirtualTreeMetadata + 'static>;

const DEFAULT_COLUMN_MIN_WIDTH: f32 = 75.;

/// Visual variant of a table (`variant`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableVariant {
    /// A surface container behind the rows.
    #[default]
    Primary,
    /// Flat, with transparent rows and no container.
    Secondary,
}

impl TableVariant {
    /// Every table variant, in display order.
    pub const ALL: [TableVariant; 2] = [TableVariant::Primary, TableVariant::Secondary];

    /// The variant's display name.
    pub fn label(self) -> &'static str {
        match self {
            TableVariant::Primary => "Primary",
            TableVariant::Secondary => "Secondary",
        }
    }
}

/// `sortDirection` on `Table.SortableColumnHeader`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    /// Sort from lowest to highest.
    Ascending,
    /// Sort from highest to lowest.
    Descending,
}

impl SortDirection {
    /// The direction a second click on the same column asks for.
    pub fn flipped(self) -> Self {
        match self {
            SortDirection::Ascending => SortDirection::Descending,
            SortDirection::Descending => SortDirection::Ascending,
        }
    }
}

type Indicator = std::sync::Arc<dyn Fn(SortDirection) -> AnyElement + 'static>;

/// `sortDescriptor` — which column is sorted, and which way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortDescriptor {
    /// Key of the sorted column.
    pub column: SharedString,
    /// Direction of the sort.
    pub direction: SortDirection,
}

impl SortDescriptor {
    /// Creates a descriptor for `column` sorted in `direction`.
    pub fn new(column: impl Into<SharedString>, direction: SortDirection) -> Self {
        Self {
            column: column.into(),
            direction,
        }
    }

    /// The descriptor a click on `column` should produce.
    ///
    /// Clicking the sorted column flips it; clicking any other column starts
    /// ascending, which is what React Aria does.
    pub fn next(current: Option<&SortDescriptor>, column: impl Into<SharedString>) -> Self {
        let column = column.into();
        match current {
            Some(d) if d.column == column => Self {
                column,
                direction: d.direction.flipped(),
            },
            _ => Self {
                column,
                direction: SortDirection::Ascending,
            },
        }
    }
}

/// One column (`Table.Column`).
#[must_use = "builder methods return a new value; pass the column to its table"]
#[derive(Clone, Debug)]
pub struct TableColumn {
    label: SharedString,
    allows_sorting: bool,
    is_row_header: bool,
    hide_separator: bool,
    align_header_end: bool,
    /// `allowsResizing` — whether a handle on this column's trailing edge
    /// resizes it.
    allows_resizing: bool,
    /// `width` — a caller-owned controlled column width.
    width: Option<Pixels>,
    /// `defaultWidth` — the uncontrolled starting width. Without one the
    /// column shares the row evenly, which is what `flex-1` does.
    default_width: Option<Pixels>,
    flex_weight: f32,
    /// `minWidth` — the column's floor.
    min_width: Option<Pixels>,
    /// `maxWidth` — the column's ceiling.
    max_width: Option<Pixels>,
    /// Frozen at the leading edge (HeroGPUI extension).
    frozen: bool,
}

impl TableColumn {
    /// Creates a column with the given header label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            allows_sorting: false,
            is_row_header: false,
            hide_separator: false,
            align_header_end: false,
            allows_resizing: false,
            width: None,
            default_width: None,
            flex_weight: 1.,
            min_width: None,
            max_width: None,
            frozen: false,
        }
    }

    /// Hide the trailing header separator, like `after:hidden` in Custom Cells.
    pub fn hide_separator(mut self, hide: bool) -> Self {
        self.hide_separator = hide;
        self
    }

    /// Align the header label to the trailing edge (`text-end`). A sortable
    /// header retains its label and indicator layout.
    pub fn align_header_end(mut self, align: bool) -> Self {
        self.align_header_end = align;
        self
    }

    /// `allowsResizing` — put a drag handle on this column's trailing edge.
    pub fn allows_resizing(mut self, v: bool) -> Self {
        self.allows_resizing = v;
        self
    }

    /// `defaultWidth` — the column's starting width, which a resize handle then
    /// moves.
    pub fn default_width(mut self, width: impl Into<Pixels>) -> Self {
        self.default_width = Some(width.into());
        self.flex_weight = 1.;
        self
    }

    /// A fractional `defaultWidth`, e.g. `2fr`. Flexible columns default to
    /// one share. A controlled or resized pixel width takes precedence.
    /// Invalid weights fall back to one share.
    pub fn default_width_fr(mut self, shares: f32) -> Self {
        self.default_width = None;
        self.flex_weight = if shares.is_finite() && shares > 0. {
            shares
        } else {
            1.
        };
        self
    }

    /// `width` — the caller-owned controlled width of this column.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// `minWidth` — the width this column will not go below.
    pub fn min_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = Some(width.into());
        self
    }

    /// `maxWidth` — the width this column will not exceed.
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// `allowsSorting` — makes the header a sort control.
    pub fn allows_sorting(mut self, v: bool) -> Self {
        self.allows_sorting = v;
        self
    }

    /// `isRowHeader` — this column names the row.
    ///
    /// The column's cells expose the row header role with ordinary body typography.
    /// Text and labeled cells in these columns also name the accessible row.
    pub fn is_row_header(mut self, v: bool) -> Self {
        self.is_row_header = v;
        self
    }

    /// Freezes this column at the table's leading edge (HeroGPUI extension,
    /// after gpui-kit's `fixed_left` columns; not a HeroUI v3 prop): when the
    /// table is wider than its box, the frozen columns (and the selection
    /// column) stay put while the other columns scroll horizontally beneath
    /// the header, which scrolls with them.
    ///
    /// Frozen columns are always displayed first, in their relative order, so
    /// a `column_order` that interleaves them is shown with the frozen ones
    /// moved to the front, and a column move never crosses from the frozen
    /// region into the scrolling one or back: unfreeze the column to move it
    /// there. A frozen column is sized at its explicit, resized or measured
    /// width rather than sharing out the free space. When every column is
    /// frozen nothing scrolls and the table renders as an ordinary one.
    pub fn frozen(mut self, frozen: bool) -> Self {
        self.frozen = frozen;
        self
    }
}

impl From<SharedString> for TableColumn {
    fn from(label: SharedString) -> Self {
        TableColumn::new(label)
    }
}

impl From<&str> for TableColumn {
    fn from(label: &str) -> Self {
        TableColumn::new(label.to_owned())
    }
}

struct CellContent {
    element: AnyElement,
    label: Option<SharedString>,
}

/// One row (`Table.Row`).
#[must_use = "builder methods return a new value; pass it on to its component"]
pub struct TableRow {
    key: Option<SharedString>,
    text_value: Option<SharedString>,
    cells: Vec<CellContent>,
    /// The rows nested under this one. v3 calls them the row's `children`, and
    /// `expandedKeys` decides which parents show theirs.
    children: Vec<TableRow>,
}

/// Cheap tree structure for one preorder item in a virtual table.
///
/// The row factory still runs only for items the viewport builds. This metadata
/// is projected for the whole collection so expansion can derive the visible
/// indices without eagerly constructing any cells.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VirtualTreeMetadata {
    /// Nesting depth of the item; zero for a root.
    pub depth: usize,
    /// Key of the item's parent, or `None` for a root.
    pub parent_key: Option<SharedString>,
    /// Whether the item has children.
    pub has_children: bool,
}

impl TableRow {
    /// Creates a row from its cells, with no key, text value or children.
    pub fn new(cells: Vec<AnyElement>) -> Self {
        Self::with_cells(
            cells
                .into_iter()
                .map(|element| CellContent {
                    element,
                    label: None,
                })
                .collect(),
        )
    }

    /// Plain text cells. Each string is both the visible content and the
    /// accessible name of its cell, including after column reordering.
    /// Row typeahead still uses [`Self::text_value`].
    pub fn from_text(cells: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self::from_labeled_cells(cells.into_iter().map(|text| {
            let text = text.into();
            let element = gpui::div().child(text.clone()).into_any_element();
            (text, element)
        }))
    }

    /// Composed cells with explicit accessible names, in column order.
    /// Use [`Self::new`] when children already supply their own semantics.
    pub fn from_labeled_cells(
        cells: impl IntoIterator<Item = (impl Into<SharedString>, AnyElement)>,
    ) -> Self {
        Self::with_cells(
            cells
                .into_iter()
                .map(|(label, element)| CellContent {
                    label: Some(label.into()),
                    element,
                })
                .collect(),
        )
    }

    fn with_cells(cells: Vec<CellContent>) -> Self {
        Self {
            key: None,
            text_value: None,
            cells,
            children: Vec::new(),
        }
    }

    /// The rows nested under this one.
    pub fn children(mut self, rows: Vec<TableRow>) -> Self {
        self.children = rows;
        self
    }

    /// The selection key. Defaults to the row's index.
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// The plain-text value used by the table's typeahead.
    ///
    /// Cells are opaque `AnyElement`s, so rows without this value do not
    /// participate in typeahead even when a cell visibly draws text.
    pub fn text_value(mut self, value: impl Into<SharedString>) -> Self {
        self.text_value = Some(value.into());
        self
    }
}

type OnExpandedChange = std::sync::Arc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowActivation {
    Pointer,
    Enter,
    Space,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowIntent {
    Action,
    Selection,
    None,
}

#[derive(Clone, Debug, Default)]
struct TableTypeahead {
    query: String,
    last: Option<web_time::Instant>,
}

#[derive(Clone, Debug, Default)]
struct TableSelectionRange {
    anchor: Option<SharedString>,
    current: Option<SharedString>,
    is_all: bool,
}

impl TableTypeahead {
    fn is_active(&self, now: web_time::Instant) -> bool {
        !self.query.is_empty()
            && self
                .last
                .is_some_and(|last| now.duration_since(last) <= crate::list_nav::TYPEAHEAD_TIMEOUT)
    }

    fn push(&mut self, key: &str, now: web_time::Instant) -> String {
        if self
            .last
            .is_none_or(|last| now.duration_since(last) > crate::list_nav::TYPEAHEAD_TIMEOUT)
        {
            self.query.clear();
        }
        self.last = Some(now);
        self.query.push_str(key);
        self.query.clone()
    }

    fn clear(&mut self) {
        self.query.clear();
        self.last = None;
    }
}

#[derive(Clone)]
struct TableTypeaheadNavigation {
    state: gpui::Entity<TableTypeahead>,
    labels: Vec<String>,
    virtual_indices: Option<Vec<usize>>,
    virtual_text: Option<VirtualRowText>,
    stops: Vec<usize>,
    keys: Vec<SharedString>,
    cursor: gpui::Entity<Option<SharedString>>,
    fixed_virtual: bool,
    fixed_scroll: crate::VirtualListHandle,
    variable_scroll: Option<gpui::ListState>,
}

impl TableTypeaheadNavigation {
    fn push(
        &self,
        character: &str,
        now: web_time::Instant,
        clear_on_failure: bool,
        cx: &mut App,
    ) -> bool {
        let from = self
            .cursor
            .read(cx)
            .as_ref()
            .and_then(|key| self.keys.iter().position(|row| row == key))
            .filter(|index| self.stops.contains(index));
        let mut query = String::new();
        self.state.update(cx, |state, _| {
            query = state.push(character, now);
        });
        let projected_labels = self
            .virtual_text
            .as_ref()
            .zip(self.virtual_indices.as_ref())
            .map(|(text_value, indices)| {
                indices
                    .iter()
                    .map(|index| text_value(*index).to_string())
                    .collect::<Vec<_>>()
            });
        let searchable_labels = projected_labels.as_ref().unwrap_or(&self.labels);
        let Some(next) =
            crate::list_nav::typeahead(searchable_labels, &self.stops, from, &query, false)
        else {
            if clear_on_failure {
                self.state.update(cx, |state, _| state.clear());
            }
            return false;
        };
        self.cursor.update(cx, |value, cx| {
            *value = self.keys.get(next).cloned();
            cx.notify();
        });
        if self.fixed_virtual {
            self.fixed_scroll
                .scroll_to_item(next, crate::VirtualListScroll::Center);
        } else if let Some(state) = &self.variable_scroll {
            state.scroll_to(gpui::ListOffset {
                item_ix: next,
                offset_in_item: px(0.),
            });
        }
        true
    }
}

#[derive(Clone, PartialEq, Eq)]
enum LoadMoreCollection {
    Rows(Vec<SharedString>),
    Virtual {
        count: usize,
        identity: SharedString,
    },
}

fn row_intent(
    activation: RowActivation,
    mode: SelectionMode,
    behavior: SelectionBehavior,
    selection_is_empty: bool,
    has_action: bool,
) -> RowIntent {
    // React Aria's replace behavior reserves a row's plain pointer activation
    // for selection whenever the row is selectable; its action becomes a
    // secondary (double-click/Enter) action. Toggle keeps the existing
    // single-click action while the collection is empty.
    let primary_action = has_action
        && (mode == SelectionMode::None
            || (behavior == SelectionBehavior::Toggle && selection_is_empty));
    match activation {
        RowActivation::Pointer if primary_action => RowIntent::Action,
        RowActivation::Pointer if mode != SelectionMode::None => RowIntent::Selection,
        RowActivation::Enter if primary_action => RowIntent::Action,
        RowActivation::Enter if !has_action && mode != SelectionMode::None => RowIntent::Selection,
        RowActivation::Space if mode != SelectionMode::None => RowIntent::Selection,
        _ => RowIntent::None,
    }
}

fn select_all_flags(selectable: &[SharedString], selected: &[SharedString]) -> (bool, bool) {
    let selected_count = selectable
        .iter()
        .filter(|key| selected.contains(key))
        .count();
    let all_selected = !selectable.is_empty() && selected_count == selectable.len();
    let indeterminate = !selected.is_empty() && !all_selected;
    (all_selected, indeterminate)
}

fn same_selection(left: &[SharedString], right: &[SharedString]) -> bool {
    left.len() == right.len()
        && left.iter().collect::<std::collections::HashSet<_>>()
            == right.iter().collect::<std::collections::HashSet<_>>()
}

fn extend_selection_range(
    current: &[SharedString],
    collection: &[SharedString],
    selectable: &[SharedString],
    range: &TableSelectionRange,
    target: &SharedString,
) -> Vec<SharedString> {
    if range.is_all {
        return vec![target.clone()];
    }
    let anchor = range.anchor.as_ref().unwrap_or(target);
    let previous = range.current.as_ref().unwrap_or(target);
    let mut anchor_at = None;
    let mut previous_at = None;
    let mut target_at = None;
    for (index, key) in collection.iter().enumerate() {
        anchor_at = anchor_at.or_else(|| (key == anchor).then_some(index));
        previous_at = previous_at.or_else(|| (key == previous).then_some(index));
        target_at = target_at.or_else(|| (key == target).then_some(index));
    }
    let between = |from: Option<usize>, to: Option<usize>| {
        from.zip(to)
            .map(|(from, to)| if from <= to { from..=to } else { to..=from })
    };
    let mut next = current.to_vec();
    if let Some(previous_range) = between(anchor_at, previous_at) {
        let removed: std::collections::HashSet<&SharedString> =
            previous_range.map(|index| &collection[index]).collect();
        next.retain(|key| !removed.contains(key));
    }
    if let Some(target_range) = between(anchor_at, target_at) {
        let selectable: std::collections::HashSet<&SharedString> = selectable.iter().collect();
        let mut selected: std::collections::HashSet<SharedString> = next.iter().cloned().collect();
        for index in target_range {
            let key = &collection[index];
            if selectable.contains(key) && selected.insert(key.clone()) {
                next.push(key.clone());
            }
        }
    }
    next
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
/// outside the registration is entirely inert: no focus move, no selection,
/// no preventDefault. `macos` is simulated explicitly so every platform's
/// unit tests can prove both maps.
fn home_end_registered(modifiers: gpui::Modifiers, macos: bool) -> bool {
    if macos {
        !modifiers.control && !modifiers.platform
    } else {
        !modifiers.alt && !modifiers.platform
    }
}

/// A resolved keyboard cursor move: the target row, the row it leaves, the key
/// chord that asked for it, and the settle flags the chord resolution derived.
struct TableCursorMove<'a> {
    next: usize,
    from: Option<usize>,
    key_name: &'a str,
    modifiers: gpui::Modifiers,
    initial_shift_settle: bool,
    is_variable_page: bool,
}

/// Pinned `useSelectableCollection` (`isCtrlKeyPressed`): a Shift move
/// extends the range on the collection's navigation keys, while Home and
/// End extend only from Control+Shift on Windows and Linux. macOS registers
/// no Home/End extension at all -- its Shift and Alt+Shift chords move the
/// focus alone -- so the platform is an explicit bool rather than a `cfg!`.
fn shift_home_end_extends(key_name: &str, control: bool, macos: bool) -> bool {
    !matches!(key_name, "home" | "end") || (!macos && control)
}

/// Taffy clamps a zero flex basis to the cell's horizontal padding.
/// Give the unpadded sort and resize wrappers the same basis as their
/// cells, proportional to the track weight, so the row and header split
/// the available space at exactly the same positions.
fn flex_cell<E: gpui::Styled>(el: E, weight: f32) -> E {
    el.flex_basis(px(32. * weight))
        .flex_grow(weight)
        .flex_shrink(1.)
}

fn header_separator(separator: gpui::Hsla, cx: &App) -> gpui::Div {
    gpui::div()
        .absolute()
        .right_0()
        .top(px(10.))
        .h(px(16.))
        .w(px(1.))
        .rounded(crate::util::hairline_radius(cx))
        .bg(separator)
}

fn selection_track<E: gpui::Styled>(el: E, weight: Option<f32>) -> E {
    match weight {
        Some(shares) => flex_cell(el, shares).min_w(px(32.)),
        None => el.w(px(40.)).flex_shrink_0(),
    }
}

/// Frozen leading columns (HeroGPUI extension, see [`TableColumn::frozen`]):
/// how many display positions are frozen, and the one horizontal scroll
/// state every row's scrolling part and the header's share.
///
/// GPUI has no sticky positioning, so each row (and the header) is split in
/// two: a frozen part that never moves and a clipped part that scrolls. The
/// row element stays the parent of both, so its hover group, press,
/// selection and keyboard cursor span the whole row, and a cell scrolled out
/// of view is clipped by its part's content mask rather than hidden under a
/// frozen cell, so a press on a frozen cell cannot reach it.
#[derive(Clone)]
struct FrozenColumns {
    /// The frozen display positions, `0..count`; always fewer than the
    /// columns, since a table with every column frozen does not split.
    count: usize,
    scroll: gpui::ScrollHandle,
    /// The view to notify when a wheel over a frozen part scrolls.
    view: gpui::EntityId,
}

impl FrozenColumns {
    /// The frozen part of a row or of the header. A horizontal wheel over it
    /// scrolls the rest of the table, the way it does over the scrolling
    /// part.
    fn frozen_part(&self) -> gpui::Div {
        let scroll = self.scroll.clone();
        let view = self.view;
        gpui::div()
            .flex()
            .flex_shrink_0()
            .on_scroll(move |event, window, cx| {
                let at = scroll.offset();
                crate::util::shift_wheel_scroll_x(&scroll, event, window);
                let delta = event.delta.pixel_delta(window.line_height());
                let x_delta = if delta.x != px(0.) {
                    delta.x
                } else {
                    scroll.offset().x - at.x
                };
                if x_delta == px(0.) {
                    return;
                }
                let x = (at.x + x_delta).clamp(-scroll.max_offset().x, px(0.));
                if x != at.x {
                    scroll.set_offset(gpui::point(x, at.y));
                    cx.notify(view);
                }
            })
    }

    /// The scrolling part: its cells are direct children, so the shared
    /// handle's child bounds are the cells' and `scroll_to_item` can reveal
    /// one. `restrict_scroll_to_axis` leaves a vertical wheel to the body.
    fn scrolling_part(&self, part: gpui::Div, id: gpui::ElementId) -> gpui::Stateful<gpui::Div> {
        part.flex()
            .flex_1()
            .min_w_0()
            .id(id)
            .overflow_x_scroll()
            .track_scroll(&self.scroll)
            .restrict_scroll_to_axis()
    }

    /// Reveals the cell at display position `column` when it scrolls.
    fn reveal(&self, column: usize) {
        if column >= self.count {
            self.scroll.scroll_to_item(column - self.count);
        }
    }
}

/// `to` held inside the region `from` is in, so a column move never crosses
/// between the frozen and the scrolling columns.
fn clamp_to_region(from: usize, to: usize, frozen: usize) -> usize {
    if frozen == 0 {
        to
    } else if from < frozen {
        to.min(frozen - 1)
    } else {
        to.max(frozen)
    }
}

/// `order` with the frozen columns first, each region keeping its order.
fn frozen_first(order: &[usize], columns: &[TableColumn]) -> Vec<usize> {
    let frozen = |ix: &usize| columns.get(*ix).is_some_and(|c| c.frozen);
    order
        .iter()
        .copied()
        .filter(frozen)
        .chain(order.iter().copied().filter(|ix| !frozen(ix)))
        .collect()
}

/// The pinned table stylesheet replaces the tree column's start padding with
/// one `1rem` step for every 1-based row level. `flatten_tree` stores the root
/// at depth zero, so a root keeps the regular 16px cell padding and a child at
/// depth `d` resolves to `16px * (d + 1)`. Keeping this in one helper avoids
/// the intrinsic-width probe and the painted cell drifting apart at deeper
/// levels.
fn tree_column_padding(depth: usize) -> Option<Pixels> {
    (depth > 0).then(|| px(16. * (depth as f32 + 1.)))
}

/// Expansion reveals all direct children together. The projection lists
/// them in collection order, interleaved with descendants. Group by the
/// parent key, including the root group, without building virtual cells.
fn tree_positions(rows: &[(bool, Option<SharedString>)]) -> Vec<(usize, usize)> {
    let mut counts = std::collections::HashMap::new();
    let mut positions = Vec::with_capacity(rows.len());
    for (_, parent) in rows {
        let count = counts.entry(parent).or_insert(0);
        positions.push((*count, 0));
        *count += 1;
    }
    for ((_, parent), (_, total)) in rows.iter().zip(&mut positions) {
        *total = counts[parent];
    }
    positions
}

#[derive(IntoElement)]
struct TreeToggle {
    id: gpui::ElementId,
    expanded: bool,
    button: crate::button::Button,
}

impl RenderOnce for TreeToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The button remounts its animated skin on press and release. Keep
        // both the rotation and its clock above that changing element path.
        let reduced = ActiveTheme::reduce_motion(cx);
        let target = if self.expanded { 1.0_f32 } else { 0. };
        let mut rotation = crate::anim::Tween::keyed(&self.id, "tree-rotation", target, window, cx);
        rotation.snap_if_reduced(reduced);
        let progress = if rotation.animates(reduced) {
            let now = cx.background_executor().now();
            let start = element_id::own_state(
                window,
                cx,
                &element_id::indexed(&self.id, "tree-start", rotation.generation()),
                |_, _| now,
            );
            let elapsed = (now - *start.read(cx)).as_secs_f32() / 0.150;
            if elapsed >= 1. {
                rotation.settle();
                target
            } else {
                window.request_animation_frame();
                let amount = crate::anim::tailwind_default_ease()(elapsed);
                let value = rotation.from() + (target - rotation.from()) * amount;
                rotation.value().set(value);
                value
            }
        } else {
            target
        };
        self.button.child(
            gpui::svg()
                .size(px(16.))
                .path(icons::CHEVRON_RIGHT)
                .text_color(cx.colors().muted)
                .with_transformation(gpui::Transformation::rotate(gpui::radians(
                    progress * std::f32::consts::FRAC_PI_2,
                ))),
        )
    }
}

/// The horizontal extent of the direct children that a cell lays out. GPUI
/// reports absolute child bounds, so taking their union keeps a label and a
/// sort indicator together while ignoring an empty cell. One-pixel separator
/// overlays are deliberately excluded; they are decorative and must not turn
/// into a column's intrinsic width.
fn intrinsic_children_width(bounds: &[gpui::Bounds<Pixels>]) -> f32 {
    let mut span: Option<(f32, f32)> = None;
    for bound in bounds.iter().filter(|bound| bound.size.width > px(2.)) {
        let left = f32::from(bound.origin.x);
        let right = f32::from(bound.origin.x + bound.size.width);
        span = Some(span.map_or((left, right), |(l, r)| (l.min(left), r.max(right))));
    }
    span.map_or(0.0, |(left, right)| (right - left).max(0.0))
}

/// Paints the split inset ring HeroUI uses for a focused row cell.
///
/// A single rounded overlay on the row makes the focus geometry look plausible
/// until a cell has its own clipping/background: the outer corners and the
/// shared vertical edges then bleed into neighboring cells. Keeping the four
/// strips on each cell reproduces the stylesheet's first/middle/last cases
/// without changing cell layout or intercepting the row's click handler.
fn table_cell_focus_ring(cx: &App, first: bool, last: bool) -> gpui::Div {
    let color = cx.colors().focus;
    let radius = crate::util::key_radius(cx);
    let mut top = gpui::div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(2.))
        .bg(color);
    let mut bottom = gpui::div()
        .absolute()
        .bottom_0()
        .left_0()
        .right_0()
        .h(px(2.))
        .bg(color);
    if first {
        top = top.rounded_tl(radius);
        bottom = bottom.rounded_bl(radius);
    }
    if last {
        top = top.rounded_tr(radius);
        bottom = bottom.rounded_br(radius);
    }
    let mut ring = gpui::div().absolute().inset_0().child(top).child(bottom);
    if first {
        ring = ring.child(
            gpui::div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .w(px(2.))
                .rounded_tl(radius)
                .rounded_bl(radius)
                .bg(color),
        );
    }
    if last {
        ring = ring.child(
            gpui::div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(px(2.))
                .rounded_tr(radius)
                .rounded_br(radius)
                .bg(color),
        );
    }
    ring
}

/// HeroUI Table.
#[must_use = "a component does nothing until it is rendered: add it as a child or return it from `render`"]
#[derive(IntoElement)]
pub struct Table {
    /// Distinguishes one table's keyed state from another's: the resized column
    /// widths, the drag in progress, the focus handle and the row cursor all
    /// hang off it. v3 needs no such prop -- React keys by position in the tree
    /// -- so the default is a name shared by every table, which only goes wrong
    /// when a page shows two of them.
    id: SharedString,
    aria_label: Option<SharedString>,
    /// `indicator` — v3's render prop for the sort chevron, handed the
    /// `sortDirection` the column is sorted in.
    indicator: Option<Indicator>,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    /// `treeColumn` — which column carries the expand chevron.
    tree_column: usize,
    /// `expandedKeys` — the parent rows showing their children.
    expanded_keys: Vec<SharedString>,
    on_expanded_change: Option<OnExpandedChange>,
    /// `TableLayout`'s `rowHeight`. Together with [`Table::virtual_rows`] it
    /// virtualizes the body: a fixed row height is what lets the scroll geometry
    /// be computed rather than laid out.
    row_height: Option<Pixels>,
    heading_height: Option<Pixels>,
    /// `TableLayout`'s `estimatedRowHeight` — virtualizes rows whose heights
    /// differ, where `rowHeight` needs them all the same.
    estimated_row_height: Option<Pixels>,
    /// `TableLayout`'s `loaderHeight` — the fixed height of the load-more row.
    loader_height: Option<Pixels>,
    /// `scrollOffset` on `Table.LoadMore`, in viewport heights.
    load_more_offset: f32,
    /// How tall the virtual body is. v3 sets it with a `className`.
    max_h: Option<Pixels>,
    /// `TableLayout`'s `gap` and `padding`, both 0 in v3: rows meet, separated
    /// by their border rather than by space.
    gap: Option<Pixels>,
    padding: Option<Pixels>,
    /// The row factory a virtual table needs. Cells are `AnyElement`, which
    /// cannot be built up front and then handed out again on the next scroll,
    /// so a virtual table asks for its rows one at a time.
    virtual_rows: Option<(usize, SharedString, VirtualRowKey, VirtualRow)>,
    virtual_text_value: Option<VirtualRowText>,
    virtual_tree_metadata: Option<VirtualTree>,
    variant: TableVariant,
    selection_mode: SelectionMode,
    selection_weight: Option<f32>,
    selection_behavior: SelectionBehavior,
    selected_keys: Vec<SharedString>,
    default_selected_keys: Vec<SharedString>,
    disabled_keys: Vec<SharedString>,
    disallow_empty_selection: bool,
    is_selection_controlled: bool,
    sort_descriptor: Option<SortDescriptor>,
    show_indicator: bool,
    is_pending: bool,
    load_more_content: Option<AnyElement>,
    empty_state: Option<AnyElement>,
    footer: Option<AnyElement>,
    on_row_click: Option<OnRowClick>,
    on_selection_change: Option<OnSelectionChange>,
    on_sort_change: Option<OnSortChange>,
    on_load_more: Option<OnLoadMore>,
    on_resize_start: Option<OnResize>,
    on_resize: Option<OnResize>,
    on_resize_end: Option<OnResize>,
    /// The fill a hovered *unselected* row takes, in place of the variant's
    /// hover wash. A selected row keeps its selection fill.
    row_hover_bg: Option<gpui::Hsla>,
    /// The wrapper shell's corner radius, in place of the owning
    /// `container_radius` helper. `Primary` paints its own tray radius over
    /// this one, exactly as it covers the helper's value.
    radius: Option<Pixels>,
    /// The `sx` slot, refined over the root style at the end of render.
    sx: Option<Box<gpui::StyleRefinement>>,
    /// Named theme overlays from [`herogpui_theme::ComponentThemes::table`].
    recipes: Vec<SharedString>,
    /// Column reordering (HeroGPUI extension; see [`Table::allows_column_reorder`]).
    column_reorder: ColumnReorder,
    /// Cell selection (HeroGPUI extension; see [`Table::cell_selectable`]).
    cell_selection: CellSelection,
}

impl Table {
    /// Creates a table with the given column labels.
    pub fn new(columns: Vec<SharedString>) -> Self {
        Self {
            id: SharedString::from("table"),
            aria_label: None,
            indicator: None,
            columns: columns.into_iter().map(TableColumn::new).collect(),
            rows: Vec::new(),
            tree_column: 0,
            expanded_keys: Vec::new(),
            on_expanded_change: None,
            row_height: None,
            heading_height: None,
            estimated_row_height: None,
            loader_height: None,
            load_more_offset: 1.0,
            max_h: None,
            gap: None,
            padding: None,
            virtual_rows: None,
            virtual_text_value: None,
            virtual_tree_metadata: None,
            variant: TableVariant::Primary,
            selection_mode: SelectionMode::None,
            selection_weight: None,
            selection_behavior: SelectionBehavior::Toggle,
            selected_keys: Vec::new(),
            default_selected_keys: Vec::new(),
            disabled_keys: Vec::new(),
            disallow_empty_selection: false,
            is_selection_controlled: false,
            sort_descriptor: None,
            show_indicator: true,
            is_pending: false,
            load_more_content: None,
            empty_state: None,
            footer: None,
            on_row_click: None,
            on_selection_change: None,
            on_sort_change: None,
            on_load_more: None,
            on_resize_start: None,
            on_resize: None,
            on_resize_end: None,
            row_hover_bg: None,
            radius: None,
            sx: None,
            recipes: Vec::new(),
            column_reorder: ColumnReorder::default(),
            cell_selection: CellSelection::default(),
        }
    }

    /// The id this table's own state is keyed by.
    ///
    /// Two tables on one page share their resized widths, their row cursor and
    /// their focus without it, because `use_keyed_state` keys by the id it is
    /// given and nothing else.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// `Table.Content`'s accessible name on the grid or tree grid.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// `indicator` — replaces the sort chevron.
    ///
    /// The closure receives `sortDirection`, the value v3 passes into the same
    /// render prop, so a caller can draw an arrow, a caret or a label without
    /// re-deriving which way the column is sorted.
    pub fn indicator(mut self, render: impl Fn(SortDirection) -> AnyElement + 'static) -> Self {
        self.indicator = Some(std::sync::Arc::new(render));
        self
    }

    /// Replaces the columns with fully configured ones.
    pub fn columns(mut self, columns: Vec<TableColumn>) -> Self {
        self.columns = columns;
        self
    }

    /// Adds one configured column.
    pub fn column(mut self, column: impl Into<TableColumn>) -> Self {
        self.columns.push(column.into());
        self
    }

    /// Sets the table's visual variant.
    pub fn variant(mut self, variant: TableVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Named theme overlay from [`herogpui_theme::ComponentThemes::table`].
    /// Stackable; a missing name adds no override.
    pub fn recipe(mut self, name: impl Into<SharedString>) -> Self {
        self.recipes.push(name.into());
        self
    }

    /// `TableLayout`'s `rowHeight` — and, with [`Table::virtual_rows`], what
    /// virtualizes the body.
    ///
    /// v3 wraps the table in `<Virtualizer layout={TableLayout}
    /// layoutOptions={{rowHeight: 40}}>`; the wrapper has no separate identity
    /// here, so the option that defines the layout carries it. a uniform
    /// [`VirtualList`](crate::VirtualList) builds only the rows the viewport shows, and it can do
    /// that because every row is this tall.
    pub fn row_height(mut self, height: impl Into<Pixels>) -> Self {
        self.row_height = Some(height.into());
        self
    }

    /// `TableLayout.headingHeight` reserves the column header band above
    /// the virtual viewport. It defaults to the fixed row height or the
    /// natural header height when the rows are measured individually.
    pub fn heading_height(mut self, height: impl Into<Pixels>) -> Self {
        self.heading_height = Some(height.into());
        self
    }

    /// Cap the scrolling body below the header. Ordinary rows use their
    /// natural height up to the cap. Virtual bodies reserve the viewport.
    pub fn max_h(mut self, height: impl Into<Pixels>) -> Self {
        self.max_h = Some(height.into());
        self
    }

    /// `TableLayout`'s `gap` -- space between rows, which v3 leaves at 0.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = Some(gap.into());
        self
    }

    /// `TableLayout`'s `padding` -- space around the rows, 0 in v3.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    /// The rows of a virtualized table, built on demand.
    ///
    /// v3 writes `<Table items={users}>{(user) => <Table.Row>…}</Table>` and the
    /// Virtualizer calls that function for the rows in view. Cells here are
    /// `AnyElement`, which is built once and consumed once, so a virtual table
    /// cannot be handed its rows up front -- it has to be able to ask again
    /// every time the viewport moves.
    /// `key` projects the collection key without building the row. Keyboard
    /// navigation and select-all need the full collection, but calling `row`
    /// for every item would defeat virtualization.
    /// `identity` stays stable for one collection and changes when the caller
    /// replaces it, so a visible load-more sentinel can re-arm without building
    /// every row just to compare their keys.
    /// `TableLayout`'s `estimatedRowHeight` — virtualize rows that are not all
    /// one height.
    ///
    /// `rowHeight` maps to a uniform `VirtualList`, which measures one row and multiplies;
    /// this maps to gpui's `list`, which measures every row it builds. The
    /// estimate is what it renders beyond the viewport while it learns the real
    /// heights.
    pub fn estimated_row_height(mut self, height: impl Into<Pixels>) -> Self {
        self.estimated_row_height = Some(height.into());
        self
    }

    /// `TableLayout`'s `loaderHeight` — the height of the load-more row.
    pub fn loader_height(mut self, height: impl Into<Pixels>) -> Self {
        self.loader_height = Some(height.into());
        self
    }

    /// Virtual rows for a collection of `count` items.
    ///
    /// `identity` names the collection: it must stay stable for one collection
    /// and change when the caller replaces it. The key and row closures are
    /// treated as stable for that identity — their output is cached between
    /// frames and replayed whenever count, identity, tree mode and the
    /// expanded set are unchanged. If `key` (or [`Table::virtual_tree_metadata`]'s
    /// `metadata`) would return different output for the same indices without
    /// the collection being replaced, the caller must change `identity` so the
    /// cached projection is rebuilt.
    pub fn virtual_rows(
        mut self,
        count: usize,
        identity: impl Into<SharedString>,
        key: impl Fn(usize) -> SharedString + 'static,
        row: impl Fn(usize) -> TableRow + 'static,
    ) -> Self {
        self.virtual_rows = Some((
            count,
            identity.into(),
            std::sync::Arc::new(key),
            std::sync::Arc::new(row),
        ));
        self
    }

    /// Projects each virtual row's `textValue` without building its cells.
    /// Virtual rows do not participate in typeahead unless this is supplied.
    pub fn virtual_text_value(
        mut self,
        text_value: impl Fn(usize) -> SharedString + 'static,
    ) -> Self {
        self.virtual_text_value = Some(std::sync::Arc::new(text_value));
        self
    }

    /// Supplies preorder tree structure for [`Table::virtual_rows`].
    ///
    /// `count` remains the size of the underlying collection. The projection
    /// identifies each item's parent, depth and expandability; controlled
    /// `expanded_keys` then decides which source indices are visible. The
    /// metadata closure is treated as stable for the [`Table::virtual_rows`]
    /// collection identity: if its output changes for the same indices, the
    /// caller must change that identity so the cached projection is rebuilt.
    pub fn virtual_tree_metadata(
        mut self,
        metadata: impl Fn(usize) -> VirtualTreeMetadata + 'static,
    ) -> Self {
        self.virtual_tree_metadata = Some(std::sync::Arc::new(metadata));
        self
    }

    /// Adds one row of cells (`Table.Row` cells).
    /// `treeColumn` — the column whose cells carry the expand chevron.
    pub fn tree_column(mut self, index: usize) -> Self {
        self.tree_column = index;
        self
    }

    /// `expandedKeys` — the parent rows showing their children.
    pub fn expanded_keys(mut self, keys: impl IntoIterator<Item = SharedString>) -> Self {
        self.expanded_keys = keys.into_iter().collect();
        self
    }

    /// Reports the expanded set after a chevron is pressed.
    pub fn on_expanded_change(
        mut self,
        f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(std::sync::Arc::new(f));
        self
    }

    /// Adds a row, with any nested rows it carries.
    pub fn tree_row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Appends a row built from the given cells.
    pub fn row(mut self, cells: Vec<AnyElement>) -> Self {
        self.rows.push(TableRow::new(cells));
        self
    }

    /// Adds one row under an explicit selection key.
    pub fn keyed_row(mut self, key: impl Into<SharedString>, cells: Vec<AnyElement>) -> Self {
        self.rows.push(TableRow::new(cells).key(key));
        self
    }

    /// `selectionMode` — adds a 40px leading track when enabled.
    /// Rows use secondary checkboxes. Multiple selection adds a primary
    /// select-all checkbox in the header.
    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Give the selection column a share of the flexible space alongside
    /// [`TableColumn::default_width_fr`]. The 16px checkbox and its 16px
    /// leading inset always fit. Invalid weights restore the fixed 40px track.
    pub fn selection_column_width_fr(mut self, shares: f32) -> Self {
        self.selection_weight = (shares.is_finite() && shares > 0.).then_some(shares);
        self
    }

    /// `selectionBehavior` — how a multi-selection changes when a row is
    /// activated. `Toggle` preserves the current set; `Replace` makes a plain
    /// activation the sole selected row. Single selection keeps its own
    /// React Stately toggle/replace rule for both values.
    pub fn selection_behavior(mut self, behavior: SelectionBehavior) -> Self {
        self.selection_behavior = behavior;
        self
    }

    /// The fill a hovered *unselected* interactive row takes, in place of the
    /// variant's hover wash (`bg-surface/40` primary, `bg-default/50`
    /// secondary). A selected row keeps its `bg-surface/10` fill; a disabled
    /// or inert row never hovers.
    pub fn row_hover_bg(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.row_hover_bg = Some(color.into());
        self
    }

    /// The wrapper shell's corner radius, in place of the owning
    /// `container_radius` helper. `Primary` paints its own tray radius over
    /// this one, exactly as it covers the helper's value, so the override
    /// shows wherever the helper's value does. Not a v3 prop; the removed v2
    /// `radius` prop is prohibited and this is a per-component repository
    /// extension.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// `selectedKeys` — the controlled selection.
    pub fn selected_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.selected_keys = keys.into_iter().map(Into::into).collect();
        self.is_selection_controlled = true;
        self
    }

    /// `defaultSelectedKeys` — the initial uncontrolled selection. Later
    /// changes are owned by the table until `selected_keys` is supplied.
    pub fn default_selected_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_selected_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// `disallowEmptySelection` — keep the last selected row when a toggle or
    /// Escape would otherwise clear the collection.
    pub fn disallow_empty_selection(mut self, disallow: bool) -> Self {
        self.disallow_empty_selection = disallow;
        self
    }

    /// React Aria's inherited `disabledKeys` — rows excluded from selection,
    /// actions and the roving keyboard stops.
    pub fn disabled_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.disabled_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// `onSelectionChange` — the whole selection after a row is toggled.
    pub fn on_selection_change(
        mut self,
        f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(std::sync::Arc::new(f));
        self
    }

    /// `sortDescriptor` — the current sort, shown in the header.
    pub fn sort_descriptor(mut self, descriptor: SortDescriptor) -> Self {
        self.sort_descriptor = Some(descriptor);
        self
    }

    /// `onSortChange` — a sortable header was clicked.
    ///
    /// The table does not reorder its rows; a row is already-rendered cells, so
    /// the caller sorts its data and rebuilds.
    pub fn on_sort_change(
        mut self,
        f: impl Fn(&SortDescriptor, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort_change = Some(std::sync::Arc::new(f));
        self
    }

    /// `showIndicator` — whether a sorted column draws its direction chevron.
    pub fn show_indicator(mut self, v: bool) -> Self {
        self.show_indicator = v;
        self
    }

    /// `isLoading` on `Table.LoadMore` — shows the loading sentinel row.
    pub fn is_pending(mut self, v: bool) -> Self {
        self.is_pending = v;
        self
    }

    /// Replace the default spinner and label inside `Table.LoadMoreContent`.
    pub fn load_more_content(mut self, content: impl IntoElement) -> Self {
        self.load_more_content = Some(content.into_any_element());
        self
    }

    /// `scrollOffset` on `Table.LoadMore` — how many viewport heights before
    /// the sentinel enters view the load should start. React Aria defaults to
    /// one; v3's async example sets zero for an exact intersection.
    pub fn scroll_offset(mut self, offset: f32) -> Self {
        self.load_more_offset = offset;
        self
    }

    /// `onLoadMore` — the sentinel row entered the scroll viewport.
    pub fn on_load_more(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_load_more = Some(std::sync::Arc::new(f));
        self
    }

    /// `onResizeStart` on `Table.ResizableContainer` — reports the current
    /// pixel widths when pointer or keyboard resizing begins.
    pub fn on_resize_start(
        mut self,
        f: impl Fn(&[(SharedString, Pixels)], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize_start = Some(std::sync::Arc::new(f));
        self
    }

    /// `onResize` on `Table.ResizableContainer` — reports each proposed width
    /// map. Feed the values back through [`TableColumn::width`] for controlled
    /// resizing.
    pub fn on_resize(
        mut self,
        f: impl Fn(&[(SharedString, Pixels)], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize = Some(std::sync::Arc::new(f));
        self
    }

    /// `onResizeEnd` on `Table.ResizableContainer` — reports the final pixel
    /// widths after pointer or keyboard resizing ends.
    pub fn on_resize_end(
        mut self,
        f: impl Fn(&[(SharedString, Pixels)], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize_end = Some(std::sync::Arc::new(f));
        self
    }

    /// `Table.Footer` — a row under the body, which is where v3 puts a table's
    /// pagination. It stays in view when the columns scroll horizontally.
    pub fn footer(mut self, content: impl IntoElement) -> Self {
        self.footer = Some(content.into_any_element());
        self
    }

    /// `renderEmptyState` — shown directly on the tray when there are no rows.
    pub fn empty_state(mut self, content: impl IntoElement) -> Self {
        self.empty_state = Some(content.into_any_element());
        self
    }

    /// Called with the row index and click event when a row is clicked.
    pub fn on_row_click(
        mut self,
        f: impl Fn(&usize, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_click = Some(std::sync::Arc::new(f));
        self
    }

    /// The one slot for caller-owned low-level styling: GPUI's styling methods
    /// (`bg`, `text_color`, `w`, `h`, `p`, `rounded`, `border_color`, …)
    /// applied to the table's root element after every value the variant and
    /// the active theme chose, so they win.
    pub fn sx(mut self, style: impl FnOnce(gpui::Div) -> gpui::Div) -> Self {
        crate::util::refine_sx(&mut self.sx, style);
        self
    }

    /// Every row's selection key, in order.
    fn row_keys(&self) -> Vec<SharedString> {
        fn collect(rows: &[TableRow], path: &str, out: &mut Vec<SharedString>) {
            for (index, row) in rows.iter().enumerate() {
                let key = match &row.key {
                    Some(key) => key.clone(),
                    None if path.is_empty() => SharedString::from(index.to_string()),
                    None => SharedString::from(format!("{path}-{index}")),
                };
                out.push(key.clone());
                collect(&row.children, key.as_ref(), out);
            }
        }

        let mut keys = Vec::new();
        collect(&self.rows, "", &mut keys);
        keys
    }
}

type OnColumnMove = std::sync::Arc<dyn Fn(&ColumnMove, &mut Window, &mut App) + 'static>;
type OnCellSelect = std::sync::Arc<dyn Fn(&TableCell, &mut Window, &mut App) + 'static>;

crate::util::impl_component_styled!(Table);

mod extras;
mod headers;
mod keyboard;
mod render;
mod rows;

use extras::*;

mod tests;

pub use extras::{ColumnMove, TableCell};
