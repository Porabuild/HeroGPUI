use super::extras::*;
use super::keyboard::*;
use super::rows::*;
use super::*;

/// A virtual table's projected keys and visible rows, cached between frames.
///
/// The projection depends only on what [`Table::virtual_rows`] already names —
/// the collection's identity and count — plus the expanded set and whether
/// tree metadata is projected. Any frame where none of those changed reuses
/// the cached projection instead of calling the key and tree closures again;
/// the closures are free to return different values only when the caller
/// replaces the collection, which is what `identity` is for.
#[derive(Default)]
pub(super) struct VirtualProjection {
    pub(super) count: usize,
    pub(super) identity: SharedString,
    pub(super) expanded: std::sync::Arc<std::collections::HashSet<SharedString>>,
    pub(super) tree: bool,
    pub(super) full_keys: std::sync::Arc<Vec<SharedString>>,
    /// Behind an `Arc` because the list builders hold it across the frame.
    pub(super) visible: std::sync::Arc<Vec<(usize, SharedString, VirtualTreeMetadata)>>,
    pub(super) selectable_collection_keys: Option<std::sync::Arc<Vec<SharedString>>>,
    pub(super) selectable_disabled_keys: Option<std::sync::Arc<Vec<SharedString>>>,
}

pub(super) fn filtered_selectable_keys(
    full_keys: &[SharedString],
    disabled_keys: &[SharedString],
) -> std::sync::Arc<Vec<SharedString>> {
    std::sync::Arc::new(
        full_keys
            .iter()
            .filter(|key| !disabled_keys.contains(key))
            .cloned()
            .collect(),
    )
}

pub(super) fn resolved_column_widths(
    columns: &[TableColumn],
    resized: &[Option<Pixels>],
    measured: &[Option<Pixels>],
    proposal: Option<(usize, Pixels)>,
) -> Vec<(SharedString, Pixels)> {
    columns
        .iter()
        .enumerate()
        .filter_map(|(index, column)| {
            let width = proposal
                .filter(|(proposed_index, _)| *proposed_index == index)
                .map(|(_, width)| width)
                .or(column.width)
                .or_else(|| resized.get(index).copied().flatten())
                .or(column.default_width)
                .or_else(|| measured.get(index).copied().flatten())?;
            let width = if column.allows_resizing {
                let min = column.min_width.map_or(DEFAULT_COLUMN_MIN_WIDTH, f32::from);
                let max = column.max_width.map_or(f32::MAX, f32::from);
                px(f32::from(width).floor().min(max).max(min))
            } else {
                width
            };
            Some((column.label.clone(), width))
        })
        .collect()
}

pub(super) fn final_column_widths(
    columns: &[TableColumn],
    resized: &[Option<Pixels>],
    measured: &[Option<Pixels>],
    column: usize,
) -> Vec<(SharedString, Pixels)> {
    let proposal = resized
        .get(column)
        .copied()
        .flatten()
        .map(|width| (column, width));
    resolved_column_widths(columns, resized, measured, proposal)
}

pub(super) fn clear_controlled_resize_proposal(
    columns: &[TableColumn],
    resized: &gpui::Entity<Vec<Option<Pixels>>>,
    column: usize,
    cx: &mut App,
) {
    if columns
        .get(column)
        .is_some_and(|column| column.width.is_some())
    {
        resized.update(cx, |values, cx| {
            if values
                .get_mut(column)
                .is_some_and(|width| width.take().is_some())
            {
                cx.notify();
            }
        });
    }
}

/// The keyed state one render reads: resize and measurement stores, the
/// load-more latch, the body's focus and cursor, the selection anchor and
/// the typeahead buffer. `use_keyed_state` takes `cx` mutably, so all of it
/// is created before the theme tokens are borrowed.
pub(super) struct TableState {
    /// Column widths a resize handle has moved, and the drag in progress.
    pub(super) resized: gpui::Entity<Vec<Option<Pixels>>>,
    pub(super) resized_now: Vec<Option<Pixels>>,
    pub(super) measured_widths: gpui::Entity<Vec<Option<Pixels>>>,
    pub(super) measured_widths_now: Vec<Option<Pixels>>,
    pub(super) dragging: gpui::Entity<Option<(usize, f32, f32)>>,
    pub(super) drag_now: Option<(usize, f32, f32)>,
    pub(super) keyboard_resizing: gpui::Entity<Option<usize>>,
    pub(super) keyboard_resize_now: Option<usize>,
    pub(super) load_more_state: gpui::Entity<(bool, Option<LoadMoreCollection>)>,
    /// The body is one tab stop with a cursor inside it, the way a list is.
    pub(super) table_focus: gpui::FocusHandle,
    pub(super) row_cursor: gpui::Entity<Option<SharedString>>,
    pub(super) selection_range: gpui::Entity<TableSelectionRange>,
    pub(super) typeahead: gpui::Entity<TableTypeahead>,
    pub(super) selection_own: Option<gpui::Entity<Vec<SharedString>>>,
}

/// The virtual body for one render: the cached projection and the scroll
/// state of whichever virtual path is active.
pub(super) struct VirtualBody {
    pub(super) projection: Option<std::sync::Arc<VirtualProjection>>,
    pub(super) visible_count: usize,
    pub(super) visible_keys: Option<Vec<SharedString>>,
    pub(super) row_heights: Option<gpui::Entity<(Vec<SharedString>, Vec<Option<Pixels>>)>>,
    pub(super) scroll_now: crate::VirtualListHandle,
    pub(super) list_state: Option<gpui::ListState>,
}

/// The header's focus handles and whether each one wears the ring.
pub(super) struct HeaderFocus {
    pub(super) header_focus: Vec<gpui::FocusHandle>,
    pub(super) header_focused: Vec<bool>,
    pub(super) resize_focus: Vec<Option<gpui::FocusHandle>>,
    pub(super) resize_focused: Vec<bool>,
}

/// The one column-track computation the header and every row read.
pub(super) struct ColumnTracks {
    pub(super) resize_limits: Vec<(f32, f32)>,
    pub(super) effective_widths: Vec<Option<Pixels>>,
    pub(super) layout_width_bounds: Vec<(Option<Pixels>, Option<Pixels>)>,
    pub(super) resize_columns: std::sync::Arc<Vec<TableColumn>>,
    pub(super) resize_measurements: std::sync::Arc<Vec<Option<Pixels>>>,
}

impl ColumnTracks {
    /// React Stately TableUtils.buildColumnWidths freezes tracks at their
    /// bounds, then rounds cumulative edges in CSS pixels. Rounding each
    /// width independently can gain or lose a pixel on every third column.
    pub(super) fn distribute_virtual_widths(&mut self, columns: &[TableColumn], available: Pixels) {
        let available = f32::from(available).max(0.);
        let mut remaining = f64::from(available.floor());
        let mut flexible = Vec::new();
        for (i, width) in self.effective_widths.iter_mut().enumerate() {
            let (min, max) = self.layout_width_bounds[i];
            let min = f32::from(min.unwrap_or_default()).max(32.).ceil();
            let max = max.map_or(f32::MAX, f32::from).floor().max(min);
            if let Some(width) = width {
                *width = px(f32::from(*width).clamp(min, max));
                remaining -= f64::from(f32::from(*width));
            } else {
                flexible.push((
                    i,
                    f64::from(columns[i].flex_weight),
                    f64::from(min),
                    f64::from(max),
                ));
            }
        }
        while !flexible.is_empty() {
            let unit = remaining
                / flexible
                    .iter()
                    .map(|&(_, weight, _, _)| weight)
                    .sum::<f64>();
            let violation = flexible
                .iter()
                .map(|&(_, weight, min, max)| {
                    let share = unit * weight;
                    share.clamp(min, max) - share
                })
                .sum::<f64>();
            flexible.retain(|&(i, weight, min, max)| {
                let share = unit * weight;
                let width = share.clamp(min, max);
                // A positive total locks the min constraints, a negative
                // total locks the max constraints. Each pass removes at
                // least one track before redistributing free space.
                if violation == 0.
                    || (violation > 0. && share < min)
                    || (violation < 0. && share > max)
                {
                    self.effective_widths[i] = Some(px(width as f32));
                    remaining -= width;
                    false
                } else {
                    true
                }
            });
        }
        let mut edge = 0.;
        for width in self.effective_widths.iter_mut().flatten() {
            let next = edge + f32::from(*width);
            *width = px(next.round() - edge.round());
            edge = next;
        }
        if let Some(Some(last)) = self.effective_widths.last_mut() {
            *last += px(available.fract());
        }
    }
}

/// The body rows after flattening, and what the keyboard reads off them.
pub(super) struct RowCollection {
    pub(super) flat: Vec<FlatRow>,
    pub(super) tree_rows: Vec<(bool, Option<SharedString>)>,
    pub(super) visible_collection_keys: Vec<SharedString>,
    pub(super) typeahead_labels: Vec<String>,
    pub(super) virtual_typeahead_indices: Option<Vec<usize>>,
    /// The row the keyboard cursor rings, when the body owns focus.
    pub(super) cursor_at: Option<usize>,
}

/// The per-render row facts [`Table::row_ctx`] folds into a [`RowCtx`].
pub(super) struct RowCtxRows {
    pub(super) sibling_positions: Option<Vec<(usize, usize)>>,
    pub(super) row_keys: Vec<SharedString>,
    pub(super) cursor: Option<usize>,
    pub(super) expanded: std::rc::Rc<Vec<SharedString>>,
    pub(super) is_tree: bool,
    pub(super) virtualized: bool,
    pub(super) clipped_top_seam_row: Option<usize>,
    pub(super) round_top: Option<Pixels>,
    pub(super) round_bottom: Option<Pixels>,
    pub(super) cell: Option<CellCtx>,
    pub(super) frozen: Option<FrozenColumns>,
    pub(super) cell_padding_x: Option<Pixels>,
    pub(super) cell_padding_y: Option<Pixels>,
    pub(super) cell_text_size: Option<Pixels>,
    pub(super) row_foreground: Option<gpui::Hsla>,
    pub(super) row_hover_foreground: Option<gpui::Hsla>,
    pub(super) selected_row_bg: Option<gpui::Hsla>,
    pub(super) selected_row_foreground: Option<gpui::Hsla>,
    pub(super) separator_color: Option<gpui::Hsla>,
}

impl RenderOnce for Table {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The caller's id, as the root every part of this table hangs off.
        let base_id: gpui::ElementId = self.id.clone().into();
        // HeroGPUI extension: put the columns and cells in display order
        // first, so everything below works in display positions.
        let column_order = self.apply_column_order(&base_id, window, cx);
        // Flexbox can leave space unused for weights below one. Stately's
        // fractional tracks always divide all the room left by fixed tracks.
        let unit = self
            .columns
            .iter()
            .map(|c| c.flex_weight)
            .chain(
                self.selection_weight
                    .filter(|_| self.selection_mode != SelectionMode::None),
            )
            .reduce(f32::min)
            .unwrap_or(1.);
        for column in &mut self.columns {
            column.flex_weight /= unit;
        }
        if let Some(weight) = &mut self.selection_weight {
            *weight /= unit;
        }
        let frozen = self.frozen_columns(&base_id, window, cx);
        let (selected_keys, selection_own) = crate::util::controlled(
            window,
            cx,
            element_id::scoped(&base_id, "selected"),
            self.is_selection_controlled
                .then(|| self.selected_keys.clone()),
            self.default_selected_keys.clone(),
        );
        self.selected_keys = selected_keys;
        let table_theme = cx
            .theme()
            .components
            .table
            .resolve_named("table", &self.recipes);
        self.radius = self.radius.or(table_theme.radius);
        self.heading_height = self.heading_height.or(table_theme.header_height);
        self.row_height = self.row_height.or(table_theme.row_height);
        let state = self.table_state(&base_id, selection_own, window, cx);
        let mut virtual_body = self.virtual_body(&base_id, window, cx);
        let load_more_virtual_scroll = (self.row_height.is_some() && self.virtual_rows.is_some())
            .then(|| virtual_body.scroll_now.clone());
        let load_more_variable_scroll = virtual_body
            .list_state
            .clone()
            .zip(self.estimated_row_height)
            .map(|(list, estimate)| (list, virtual_body.visible_count, estimate));
        let focus = self.header_focus_state(&base_id, &state, window, cx);

        let resizable = self.columns.iter().any(|c| c.allows_resizing);
        let mut tracks = self.column_tracks(&state, frozen.as_ref());
        let colors = cx.colors().clone();
        if self.row_hover_bg.is_none() {
            self.row_hover_bg = table_theme.row_hover_bg.map(|c| c.resolve(&colors));
        }
        let header_bg = table_theme.header_bg.map(|c| c.resolve(&colors));
        let row_foreground = table_theme.row_foreground.map(|c| c.resolve(&colors));
        let row_hover_foreground = table_theme.row_hover_foreground.map(|c| c.resolve(&colors));
        let selected_row_bg = table_theme.selected_row_bg.map(|c| c.resolve(&colors));
        let selected_row_foreground = table_theme
            .selected_row_foreground
            .map(|c| c.resolve(&colors));
        let separator_color = table_theme.separator_color.map(|c| c.resolve(&colors));
        let header_text_size = table_theme.header_text_size;
        let cell_text_size = table_theme.cell_text_size;
        let cell_padding_x = table_theme.cell_padding_x;
        let cell_padding_y = table_theme.cell_padding_y;
        // Copies of the tokens the tail needs: the row builder borrows `cx`
        // mutably, which ends the borrow `cx.colors()` holds.
        let muted = colors.muted;
        let secondary = self.variant == TableVariant::Secondary;
        let selectable = self.selection_mode != SelectionMode::None;
        let (selectable_collection_keys, load_more_collection) =
            self.selection_collections(&virtual_body);

        let mut wrapper = self.wrapper_tray(&colors, secondary, cx);
        // A virtual grid with explicit track floors can compute the same
        // widths before and after a row enters the window. Intrinsically
        // sized, split and interactively resized grids still use flex layout.
        if virtual_body.projection.is_some()
            && frozen.is_none()
            && !resizable
            && (!selectable || self.selection_weight.is_none())
            && self
                .columns
                .iter()
                .all(|column| column.min_width.is_some() && column.flex_weight.is_finite())
            && tracks.effective_widths.iter().any(Option::is_none)
        {
            let viewport =
                element_id::keyed_state(window, cx, &base_id, "virtual-viewport-width", |_, _| {
                    None::<Pixels>
                });
            if let Some(width) = *viewport.read(cx) {
                let selection = if selectable { px(40.) } else { px(0.) };
                let available = width - selection - self.padding.unwrap_or_default() * 2.;
                tracks.distribute_virtual_widths(&self.columns, available);
            }
            // Read the scroll viewport, never the overflowing grid. This
            // lets a previously wide table shrink again without feedback.
            wrapper = wrapper.on_children_prepainted(move |bounds, window, cx| {
                if let Some(scroll) = bounds.first() {
                    let width = Some(scroll.size.width);
                    if *viewport.read(cx) != width {
                        viewport.update(cx, |stored, _| *stored = width);
                        // Prepaint runs during a draw. Explicitly schedule
                        // the follow-up layout, including on an idle web tab.
                        window.request_animation_frame();
                    }
                }
            });
        }

        // `useTable`'s `state.treeColumn != null` means the collection was
        // built as a tree, not merely that a column index was named:
        // `Table::tree_column` only picks which column carries the chevron,
        // and it defaults to `0` on every flat table. A tree here is a
        // collection with nested rows, virtual or not.
        let is_tree = self.virtual_tree_metadata.is_some()
            || self.rows.iter().any(|row| !row.children.is_empty());
        let mut table = self
            .grid_element(&base_id, selectable, is_tree, &virtual_body, cx)
            // An anonymous wrapper has no AccessKit node. Give the actual grid
            // the roving focus handle so it can identify its active row.
            .track_focus(&state.table_focus)
            .when(frozen.is_some(), |grid| grid.w_full());

        // ---- header ------------------------------------------------------
        let header_parts = HeaderParts {
            base_id: &base_id,
            colors: &colors,
            secondary,
            selectable,
            virtualized: virtual_body.projection.is_some(),
            is_tree,
            effective_widths: &tracks.effective_widths,
            layout_width_bounds: &tracks.layout_width_bounds,
            measured_widths: &state.measured_widths,
            measured_widths_now: &state.measured_widths_now,
            header_focus: &focus.header_focus,
            header_focused: &focus.header_focused,
            resize_focus: &focus.resize_focus,
            resize_focused: &focus.resize_focused,
            resized: &state.resized,
            dragging: &state.dragging,
            drag_now: state.drag_now,
            keyboard_resizing: &state.keyboard_resizing,
            keyboard_resize_now: state.keyboard_resize_now,
            resize_limits: &tracks.resize_limits,
            resize_columns: &tracks.resize_columns,
            resize_measurements: &tracks.resize_measurements,
            frozen: frozen.as_ref(),
            header_text_size,
            header_bg,
            separator_color,
        };
        let header = self.header_row(
            &header_parts,
            &column_order,
            &selectable_collection_keys,
            &state,
            window,
            cx,
        );
        table = table.child(header);

        // `.table__body` rounds to `min(32px, --radius-2xl)` and its cells are
        // `bg-surface`: the white block inside the tray.
        // `useTableRowGroup.mjs` (through `.../grid/useGridRowGroup.mjs`) is a
        // single `role: 'rowgroup'` — the `<tbody>` around the data rows.
        let mut body = gpui::div()
            .id(element_id::scoped(&base_id, "body"))
            .map(|el| a11y::observe(el, cx, None, |el| el.a11y(a11y::Role::RowGroup)))
            .flex()
            .flex_col()
            .w_full();
        if !secondary {
            body = body
                .rounded(cx.layout().radius_2xl().min(px(32.)))
                .overflow_hidden();
        }

        if resizable {
            table = self.column_resize_drag(
                table,
                state.dragging.clone(),
                state.resized.clone(),
                tracks.resize_columns.clone(),
                tracks.resize_measurements.clone(),
            );
        }
        // ---- rows --------------------------------------------------------
        let rows = self.row_collection(&mut virtual_body, &state, window, cx);
        // Natural-height rows share a single vertical viewport with the
        // load-more sentinel. Keep the header and footer outside it. Both
        // virtual list engines already own a vertical viewport.
        let capped = self.max_h.filter(|_| self.virtual_rows.is_none());
        if let Some(height) = capped {
            let viewport = element_id::keyed_state(window, cx, &base_id, "body-scroll", |_, _| {
                (gpui::ScrollHandle::new(), None::<usize>)
            });
            let (scroll, previous) = viewport.read(cx).clone();
            // The active descendant drives scrolling even when focus
            // rings are hidden. Only reveal a change, so a later wheel
            // gesture can move away from the active row.
            let active = state.row_cursor.read(cx).as_ref().and_then(|key| {
                rows.visible_collection_keys
                    .iter()
                    .position(|row| row == key)
            });
            if previous != active {
                if let Some(index) = active {
                    scroll.scroll_to_item(index);
                }
                viewport.update(cx, |state, _| state.1 = active);
            }
            // The radius belongs to the first and last rows. A clip in
            // the middle of a row has a straight edge, even at rest.
            let offset = -scroll.offset().y;
            let can_scroll_down = offset + px(0.5) < scroll.max_offset().y;
            if offset > px(0.5) {
                body = body.rounded_tl(px(0.)).rounded_tr(px(0.));
            }
            if can_scroll_down || self.on_load_more.is_some() || self.is_pending {
                body = body.rounded_bl(px(0.)).rounded_br(px(0.));
            }
            body = body
                .min_h_0()
                .max_h(height)
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .restrict_scroll_to_axis();
        }
        let expanded_keys = std::rc::Rc::new(std::mem::take(&mut self.expanded_keys));

        // Everything a row needs, held once. The virtual path builds its rows
        // inside a `'static` closure, so it cannot borrow `self` -- and having
        // one row builder for both paths is what keeps a virtual table drawing
        // the same row as a short one.
        let table_id = self.id.clone();
        let cell_selection = self.cell_selection_state(
            &base_id,
            &column_order,
            &state.row_cursor,
            &state.table_focus,
            window,
            cx,
        );
        wrapper = self.cell_selection_keys(
            wrapper,
            &cell_selection,
            &rows.visible_collection_keys,
            frozen.clone(),
        );
        let (round_top, mut round_bottom) = self.row_edge_rounding(
            secondary,
            &virtual_body.scroll_now,
            virtual_body.list_state.as_ref(),
            cx,
        );
        if (capped.is_some() && (self.on_load_more.is_some() || self.is_pending))
            || (virtual_body.list_state.is_some() && self.is_pending)
        {
            round_bottom = None;
        }
        let RowCollection {
            flat,
            tree_rows,
            visible_collection_keys,
            typeahead_labels,
            virtual_typeahead_indices,
            cursor_at,
        } = rows;
        let sibling_positions = is_tree.then(|| tree_positions(&tree_rows));
        let clipped_top_seam_row = if let Some(state) = &virtual_body.list_state {
            crate::VirtualListHandle::from_list_state(state.clone()).clipped_top_seam_row(None)
        } else if virtual_body.projection.is_some() {
            virtual_body
                .scroll_now
                .clipped_top_seam_row(self.row_height)
        } else {
            None
        };
        let ctx = std::rc::Rc::new(self.row_ctx(
            &base_id,
            &state,
            &tracks,
            RowCtxRows {
                row_keys: visible_collection_keys,
                sibling_positions,
                cursor: cursor_at,
                expanded: expanded_keys.clone(),
                is_tree,
                virtualized: virtual_body.projection.is_some(),
                clipped_top_seam_row,
                round_top,
                round_bottom,
                cell: cell_selection,
                frozen,
                cell_padding_x,
                cell_padding_y,
                cell_text_size,
                row_foreground,
                row_hover_foreground,
                selected_row_bg,
                selected_row_foreground,
                separator_color,
            },
        ));

        wrapper = self.row_keyboard(
            wrapper,
            RowKeyboard {
                ctx: &ctx,
                expanded_keys,
                header_focus: focus.header_focus,
                row_cursor: state.row_cursor,
                selectable_collection_keys,
                selection_own: state.selection_own,
                selection_range: state.selection_range,
                table_focus: state.table_focus,
                tree_rows,
                typeahead_labels,
                typeahead: state.typeahead,
                virtual_list_state: &virtual_body.list_state,
                virtual_row_heights: &virtual_body.row_heights,
                virtual_scroll_now: &virtual_body.scroll_now,
                virtual_text_value: self.virtual_text_value.clone(),
                virtual_typeahead_indices,
            },
        );

        let row_count = if self.virtual_rows.is_some()
            && (self.row_height.is_some() || self.estimated_row_height.is_some())
        {
            virtual_body.visible_count
        } else {
            flat.len()
        };
        let virtual_projection = virtual_body
            .projection
            .map_or_default(|projection| std::sync::Arc::clone(&projection.visible));

        // Keep the row group transparent. The cell's hover and selected
        // surface alphas must composite directly over the primary tray.
        body = self.body_rows(
            body,
            BodyRows {
                base_id: &base_id,
                table_id: &table_id,
                ctx: &ctx,
                flat,
                row_count,
                virtual_projection,
                virtual_list_state: virtual_body.list_state,
                virtual_row_heights: virtual_body.row_heights,
                virtual_scroll_now: &virtual_body.scroll_now,
            },
            window,
            cx,
        );

        // ---- empty state -------------------------------------------------
        if row_count == 0 {
            if let Some(content) = self.empty_state.take() {
                body = body.child(Self::empty_state_row(content, muted));
            }
        }

        // ---- load-more sentinel ------------------------------------------
        let sentinel = (self.is_pending || self.on_load_more.is_some()).then(|| LoadMore {
            base_id: &base_id,
            state: state.load_more_state,
            collection: load_more_collection,
            virtual_scroll: load_more_virtual_scroll,
            variable_scroll: load_more_variable_scroll,
            muted,
            loading_text: crate::i18n::ui_string(crate::i18n::UiString::LoadingMore, cx),
        });
        if capped.is_some() {
            if let Some(load_more) = sentinel {
                body = self.load_more(body, load_more);
            }
            table = table.child(body);
        } else {
            table = table.child(body);
            if let Some(load_more) = sentinel {
                table = self.load_more(table, load_more);
            }
        }

        let scroll_x = element_id::keyed_state(window, cx, &base_id, "scroll-x-handle", |_, _| {
            gpui::ScrollHandle::new()
        })
        .read(cx)
        .clone();
        // Table.Footer is a sibling of Table.ScrollContainer. Its controls
        // stay within the tray even when the data columns overflow.
        let el = wrapper
            .child(Self::scroll_container(&base_id, &table_id, table, scroll_x))
            .when_some(self.footer.take(), |tray, footer| {
                tray.child(Self::footer_row(footer))
            });
        crate::util::apply_sx(el, self.sx.as_deref())
    }
}

// ---- Table::render setup and chrome ----
impl Table {
    /// Intrinsic widths grow as cells are measured. Drop that high-water
    /// mark when the content changes, even when a pager reuses row keys.
    /// Virtual collections supply an identity so this never invokes a
    /// virtual row or key factory.
    pub(super) fn measurement_identity(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        fn rows(data: &[TableRow], state: &mut DefaultHasher) {
            data.len().hash(state);
            for row in data {
                row.key.hash(state);
                row.text_value.hash(state);
                row.cells.len().hash(state);
                for cell in &row.cells {
                    cell.label.hash(state);
                }
                rows(&row.children, state);
            }
        }
        let mut state = DefaultHasher::new();
        for column in &self.columns {
            column.label.hash(&mut state);
            column.allows_resizing.hash(&mut state);
            column.min_width.is_some().hash(&mut state);
        }
        if let Some((count, identity, _, _)) = &self.virtual_rows {
            (count, identity).hash(&mut state);
        } else {
            rows(&self.rows, &mut state);
        }
        state.finish()
    }

    /// Creates (or reads back) the keyed state one render needs.
    pub(super) fn table_state(
        &self,
        base_id: &gpui::ElementId,
        selection_own: Option<gpui::Entity<Vec<SharedString>>>,
        window: &mut Window,
        cx: &mut App,
    ) -> TableState {
        // Column widths a resize handle has moved, and the drag in progress.
        // `use_keyed_state` takes `cx` mutably, so both precede the tokens.
        let resized = element_id::keyed_state(window, cx, base_id, "resized", |_, _| {
            Vec::<Option<Pixels>>::new()
        });
        let resized_now = resized.read(cx).clone();
        let measured_widths =
            element_id::keyed_state(window, cx, base_id, "measured-widths", |_, _| {
                Vec::<Option<Pixels>>::new()
            });
        let identity = self.measurement_identity();
        let previous =
            element_id::keyed_state(window, cx, base_id, "measurement-identity", |_, _| identity);
        if *previous.read(cx) != identity {
            previous.update(cx, |old, _| *old = identity);
            measured_widths.update(cx, |values, _| {
                for (index, value) in values.iter_mut().enumerate() {
                    // The resizer uses its probe as a drag origin. User
                    // widths live independently in the resized state.
                    if !self
                        .columns
                        .get(index)
                        .is_some_and(|column| column.allows_resizing)
                    {
                        *value = None;
                    }
                }
            });
        }
        let measured_widths_now = measured_widths.read(cx).clone();
        let dragging = element_id::keyed_state(window, cx, base_id, "resizing", |_, _| {
            None::<(usize, f32, f32)>
        });
        let drag_now = *dragging.read(cx);
        let keyboard_resizing = Self::keyboard_resize_state(base_id, window, cx);
        let keyboard_resize_now = *keyboard_resizing.read(cx);
        let load_more_state =
            element_id::keyed_state(window, cx, base_id, "load-more-state", |_, _| {
                (false, None::<LoadMoreCollection>)
            });
        // The body is one tab stop with a cursor inside it, the way a list is.
        let table_focus =
            crate::util::tab_stop_handle(element_id::scoped(base_id, "focus"), window, cx);
        let row_cursor =
            element_id::keyed_state(window, cx, base_id, "cursor", |_, _| None::<SharedString>);
        let selection_range =
            element_id::keyed_state(window, cx, base_id, "selection-range", |_, _| {
                TableSelectionRange::default()
            });
        let typeahead = element_id::keyed_state(window, cx, base_id, "typeahead", |_, _| {
            TableTypeahead::default()
        });
        TableState {
            resized,
            resized_now,
            measured_widths,
            measured_widths_now,
            dragging,
            drag_now,
            keyboard_resizing,
            keyboard_resize_now,
            load_more_state,
            table_focus,
            row_cursor,
            selection_range,
            typeahead,
            selection_own,
        }
    }

    /// The frozen leading columns, once the columns are in display order:
    /// `None` when none (or every one) is frozen.
    pub(super) fn frozen_columns(
        &self,
        base_id: &gpui::ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<FrozenColumns> {
        let count = self.columns.iter().take_while(|c| c.frozen).count();
        if count == 0 || count >= self.columns.len() {
            return None;
        }
        let scroll = element_id::keyed_state(window, cx, base_id, "frozen-scroll", |_, _| {
            gpui::ScrollHandle::new()
        })
        .read(cx)
        .clone();
        Some(FrozenColumns {
            count,
            scroll,
            view: window.current_view(),
        })
    }

    /// The virtual projection and the scroll state of both virtual paths.
    pub(super) fn virtual_body(
        &self,
        base_id: &gpui::ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> VirtualBody {
        let projection = self.virtual_projection(base_id, window, cx);
        let visible_count = projection
            .as_ref()
            .map_or(0, |projection| projection.visible.len());
        let visible_keys = projection.as_ref().map(|projection| {
            projection
                .visible
                .iter()
                .map(|(_, key, _)| key.clone())
                .collect::<Vec<_>>()
        });
        let row_heights = self.virtual_row_heights(base_id, visible_keys.as_ref(), window, cx);
        let virtual_scroll =
            element_id::keyed_state(window, cx, base_id, "virtual-scroll", |_, _| {
                crate::VirtualListHandle::uniform(0)
            });
        let scroll_now = virtual_scroll.read(cx).clone();
        let list_state = self.virtual_list_state(base_id, visible_count, window, cx);
        VirtualBody {
            projection,
            visible_count,
            visible_keys,
            row_heights,
            scroll_now,
            list_state,
        }
    }

    /// The header's focus handles, and whether each wears the ring. Drops a
    /// keyboard resize whose column no longer has a handle.
    pub(super) fn header_focus_state(
        &self,
        base_id: &gpui::ElementId,
        state: &TableState,
        window: &mut Window,
        cx: &mut App,
    ) -> HeaderFocus {
        // A sortable header had a click listener and no focus, so sorting was
        // mouse-only. v3's grid roves one tab stop across its cells; this port
        // gives each sortable header its own stop, which is the part that
        // matters. Created before the theme: `use_keyed_state` takes `cx`
        // mutably and `cx.colors()` holds a borrow.
        let sortable = self.on_sort_change.is_some();
        // Every column header is focusable, not just the sortable ones: v3's
        // PageUp leaves the body for the first column header whatever it is.
        // Only a sortable header is a *tab stop*, though -- it has to be, so
        // Enter and Space can sort it -- which keeps every table's Tab order
        // exactly as it was while giving the keyboard somewhere to land.
        let header_focus: Vec<gpui::FocusHandle> =
            self.header_focus_handles(base_id, sortable, window, cx);
        let ring_visible = crate::util::focus_visible(cx);
        let header_focused: Vec<bool> = header_focus
            .iter()
            .map(|h| h.is_focused(window) && ring_visible)
            .collect();
        let resize_focus: Vec<Option<gpui::FocusHandle>> =
            self.resize_focus_handles(base_id, window, cx);
        let resize_focused: Vec<bool> = resize_focus
            .iter()
            .map(|h| h.as_ref().is_some_and(|h| h.is_focused(window)) && ring_visible)
            .collect();
        if state.keyboard_resize_now.is_some_and(|column_index| {
            resize_focus
                .get(column_index)
                .and_then(Option::as_ref)
                .is_none()
        }) {
            state.keyboard_resizing.update(cx, |active, cx| {
                *active = None;
                cx.notify();
            });
        }
        HeaderFocus {
            header_focus,
            header_focused,
            resize_focus,
            resize_focused,
        }
    }

    /// The column tracks: resize bounds, the width each column renders at,
    /// and the shared `(min, max)` layout floor.
    pub(super) fn column_tracks(
        &self,
        state: &TableState,
        frozen: Option<&FrozenColumns>,
    ) -> ColumnTracks {
        let resize_limits = column_resize_limits(&self.columns);
        let mut effective_widths =
            effective_column_widths(&self.columns, &state.resized_now, &resize_limits);
        // The one column-track computation. Upstream draws a `border-separate`
        // table, so the header's `<th>` cells resolve tracks every row shares;
        // this port stands in for that with one `(width, min, max)` triple per
        // column — the explicit width when one wins, otherwise proportional
        // flex floored by the widest cell measured across the header
        // and every body row. The header cells below and every `RowCtx` row
        // must read this same triple, and the sortable and resizable header
        // wrappers must carry it too: a wrapper that only grows equally would
        // resolve its own track and stagger the header off the body. A table
        // narrower than the tracks then overflows `scroll-x` as one grid
        // instead of squeezing each row separately.
        let layout_width_bounds = layout_width_bounds(
            &self.columns,
            &state.measured_widths_now,
            &effective_widths,
            &resize_limits,
        );
        // A frozen column does not share out the free space: its part is
        // sized to its cells, so the header's and every row's frozen parts
        // only agree when each frozen column has one width. Once the column
        // is measured that is its shared floor. A frozen resizable
        // column keeps the allocated width from its first probe.
        if let Some(frozen) = frozen {
            for (c, column) in self.columns.iter().enumerate().take(frozen.count) {
                let measured = state.measured_widths_now.get(c).copied().flatten();
                if effective_widths[c].is_none() {
                    effective_widths[c] = if column.allows_resizing {
                        measured.map(|width| width.max(px(resize_limits[c].0)))
                    } else {
                        layout_width_bounds[c].0
                    };
                }
            }
        }
        ColumnTracks {
            resize_limits,
            effective_widths,
            layout_width_bounds,
            resize_columns: std::sync::Arc::new(self.columns.clone()),
            resize_measurements: std::sync::Arc::new(state.measured_widths_now.clone()),
        }
    }

    /// The enabled-key set multiple selection consumes, and the identity the
    /// load-more latch compares.
    pub(super) fn selection_collections(
        &self,
        virtual_body: &VirtualBody,
    ) -> (
        Option<std::sync::Arc<Vec<SharedString>>>,
        LoadMoreCollection,
    ) {
        let needs_selectable_keys = self.selection_mode == SelectionMode::Multiple;
        // Only multiple selection consumes the full enabled-key set. The
        // virtual projection shares it between frames; None and Single do not
        // materialize a collection that no consumer reads.
        let non_virtual_keys = virtual_body.projection.is_none().then(|| self.row_keys());
        let selectable_collection_keys: Option<std::sync::Arc<Vec<SharedString>>> =
            needs_selectable_keys.then(|| match virtual_body.projection.as_ref() {
                Some(projection) => projection
                    .selectable_collection_keys
                    .as_ref()
                    .expect("multiple virtual Tables cache selectable keys")
                    .clone(),
                None => filtered_selectable_keys(
                    non_virtual_keys
                        .as_ref()
                        .expect("multiple non-virtual Tables have row keys")
                        .as_slice(),
                    &self.disabled_keys,
                ),
            });
        let load_more_collection = match &self.virtual_rows {
            Some((count, identity, _, _)) => LoadMoreCollection::Virtual {
                count: *count,
                identity: identity.clone(),
            },
            None => LoadMoreCollection::Rows(non_virtual_keys.unwrap_or_default()),
        };
        (selectable_collection_keys, load_more_collection)
    }

    /// The table's root, including the primary variant's tray.
    pub(super) fn wrapper_tray(
        &self,
        colors: &herogpui_theme::ThemeColors,
        secondary: bool,
        cx: &App,
    ) -> gpui::Div {
        let mut wrapper = gpui::div()
            .w_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(
                self.radius
                    .unwrap_or_else(|| crate::util::container_radius(cx)),
            )
            .text_color(colors.foreground);
        // A column, so the scroll container below is a vertical flex item: it
        // shrinks with a bounded parent (its `overflow_hidden` zeroes the
        // minimum), handing the virtual body its real viewport. A block would
        // size it to content and only clip the overflow.

        // `.table-root--primary` is a `bg-surface-secondary px-1 pb-1` tray with
        // `border-radius: min(32px, --radius * 2.5)`, and the rows sit in a
        // `bg-surface` block inside it; `secondary` is flat. This used to draw
        // one white card with a border, which is the block without its tray.
        if !secondary {
            let radius = cx.layout().radius_lg() * 2.5;
            wrapper = wrapper
                .bg(colors.surface_secondary)
                .rounded(self.radius.unwrap_or_else(|| radius.min(px(32.))))
                .px(px(4.))
                .pb(px(4.));
        }
        wrapper
    }

    /// `.table__content`: the grid itself, the column the header, body,
    /// and load-more row stack in.
    pub(super) fn grid_element(
        &self,
        base_id: &gpui::ElementId,
        selectable: bool,
        is_tree: bool,
        virtual_body: &VirtualBody,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        // The wrapper is a column, so this content column may shrink
        // vertically with a bounded parent -- that is what lets a virtual
        // body take the laid-out viewport rather than the `max_h` cap.
        // Horizontally it must never shrink: the scroll container at the
        // bottom of the render is a column with `items_start`, whose cross
        // axis leaves this child at its max-content width, so a table wider
        // than its box still slides on it. (A row-flex scroller would need
        // `flex_shrink_0` here for the same guarantee, which would also
        // forbid the vertical shrink.)
        //
        // The content column, whose width is what the scroller at the bottom
        // of the render measures against. A `w_full` child commits to the
        // scroller's width, which is exactly the scroller's own -- the scroll
        // maxima are then zero and a wide table clips at the tray edge instead
        // of sliding. `min_w_full` keeps the column at the viewport when no
        // column pins a width. `min_h_0` lets the column shrink vertically
        // with a bounded parent: without it the content-based minimum keeps
        // the max-content height and a virtual body never sees its real
        // viewport.
        // `aria-colcount` counts the collection's columns, and the selection
        // column is one of them upstream. `aria-rowcount` is only knowable
        // when the port virtualizes, which is exactly when upstream sets it.
        let grid_column_count = self.columns.len() + usize::from(selectable);
        let virtual_row_total = virtual_body
            .projection
            .as_ref()
            .map(|_| virtual_body.visible_count);
        let mut table = gpui::div()
            .flex()
            .flex_col()
            .min_w_full()
            .min_h_0()
            .text_size(px(14.))
            .line_height(px(20.))
            .when_some(self.gap, |el, g| el.gap(g))
            .when_some(self.padding, |el, p| el.p(p))
            // The accessibility contract goes on the *end* of this chain:
            // `.shots/design_audit.py` reads `.table__content`'s text size
            // through a 240-character window opening at `let mut table =
            // gpui::div(`, and it reports the rule unreadable when anything
            // is spliced in ahead of `.text_size(..)`.
            //
            // `react-aria/dist/private/table/useTable.mjs` starts from
            // `.../grid/useGrid.mjs`'s `role: 'grid'` and overrides it to
            // `'treegrid'` only `if (state.treeColumn != null)`. RAC's
            // `Table.mjs` adds no role of its own.
            //
            // `aria-rowcount` / `aria-colcount` are set only
            // `if (isVirtualized)` — the DOM then holds a window onto a
            // longer collection and the counts cannot be read off the tree —
            // and `useTable` then makes the row count
            // `state.collection.size + state.collection.headerRows.length`,
            // which is why the one header row is added to it.
            .id(element_id::scoped(base_id, "grid"));
        table = a11y::observe(table, cx, None, |el| {
            el.a11y_named(
                if is_tree {
                    a11y::Role::TreeGrid
                } else {
                    a11y::Role::Grid
                },
                &a11y::Name::maybe(self.aria_label.clone()),
            )
            .a11y_multiselectable(self.selection_mode == SelectionMode::Multiple)
            .when_some(virtual_row_total, |table, rows| {
                table.a11y_grid_size(rows + 1, grid_column_count)
            })
        });
        table
    }

    /// `.table__header`, whose cells are `.table__column`s and whose
    /// sortable ones wrap in `.table__sortable-column-header`.
    pub(super) fn header_row(
        &self,
        hx: &HeaderParts<'_>,
        column_order: &std::rc::Rc<Vec<usize>>,
        selectable_collection_keys: &Option<std::sync::Arc<Vec<SharedString>>>,
        state: &TableState,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let base_id = hx.base_id;
        let frozen = hx.frozen;
        let colors = hx.colors;
        let secondary = hx.secondary;
        // A frozen header measures its two parts instead (see
        // `frozen_header_parts`).
        let measured = if frozen.is_some() {
            gpui::div()
        } else {
            self.column_reorder_measure(gpui::div(), base_id, window, cx)
        };
        let mut header = measured
            .id(element_id::scoped(base_id, "header"))
            // useTableHeaderRow and useTableRow count this header first.
            // Both omit row indices in a tree grid.
            .map(|el| {
                a11y::observe(el, cx, None, |el| {
                    el.a11y(a11y::Role::Row)
                        .when(hx.virtualized && !hx.is_tree, |row| row.a11y_row_index(0))
                })
            })
            .flex()
            // TableLayout.buildColumn reserves the heading height, while
            // the tagged header cells retain their own padding and line box.
            .when(hx.virtualized, |h| {
                h.when_some(self.heading_height.or(self.row_height), |h, height| {
                    h.h(height).flex_shrink_0().items_start()
                })
            })
            .when(!hx.virtualized, |h| {
                h.when_some(self.heading_height, |h, height| h.h(height))
            })
            .when(!secondary, |h| h.when_some(hx.header_bg, |h, bg| h.bg(bg)))
            // In border-separate HTML tables the thead border occupies no
            // space. Only virtual div headers paint it. The tray already
            // supplies the primary fill, including its curved top corners.
            .when(!secondary && hx.virtualized, |h| {
                h.border_b_1().border_color(
                    hx.separator_color
                        .unwrap_or_else(|| colors.separator.alpha(0.5)),
                )
            });

        let mut cells: Vec<AnyElement> = Vec::new();
        if hx.selectable {
            cells.push(
                self.select_all_header_cell(hx, selectable_collection_keys, state, cx)
                    .into_any_element(),
            );
        }

        for (column_index, column) in self.columns.iter().enumerate() {
            cells.push(self.column_header_cell(hx, column_index, column, window, cx));
        }
        header = match frozen {
            Some(frozen) => {
                let (lead, rest) = self.frozen_header_parts(base_id, frozen, cells, window, cx);
                header.child(lead).child(rest)
            }
            None => header.children(cells),
        };
        self.column_reorder_header(header, hx, column_order, window, cx)
    }

    /// Flattens the plain rows (or reads the virtual projection) into what
    /// the row builder and the keyboard read, and resolves the cursor.
    pub(super) fn row_collection(
        &mut self,
        virtual_body: &mut VirtualBody,
        state: &TableState,
        window: &mut Window,
        cx: &mut App,
    ) -> RowCollection {
        let virtual_projection = &virtual_body.projection;
        let mut flat: Vec<FlatRow> = Vec::new();
        flatten_rows(
            std::mem::take(&mut self.rows),
            0,
            "",
            None,
            &self.expanded_keys,
            &mut flat,
        );
        let tree_rows: Vec<(bool, Option<SharedString>)> = virtual_projection.as_ref().map_or_else(
            || {
                flat.iter()
                    .map(|(_, _, has_children, _, parent)| (*has_children, parent.clone()))
                    .collect()
            },
            |projection| {
                projection
                    .visible
                    .iter()
                    .map(|(_, _, metadata)| (metadata.has_children, metadata.parent_key.clone()))
                    .collect()
            },
        );
        let visible_collection_keys: Vec<SharedString> = virtual_body
            .visible_keys
            .take()
            .unwrap_or_else(|| flat.iter().map(|(_, _, _, key, _)| key.clone()).collect());
        let typeahead_labels: Vec<String> = virtual_projection.as_ref().map_or_else(
            || {
                flat.iter()
                    .map(|(row, _, _, _, _)| {
                        row.text_value.as_ref().map_or_default(ToString::to_string)
                    })
                    .collect()
            },
            |_| Vec::new(),
        );
        let virtual_typeahead_indices = virtual_projection.as_ref().map(|projection| {
            projection
                .visible
                .iter()
                .map(|(source_index, _, _)| *source_index)
                .collect::<Vec<_>>()
        });
        let row_cursor = &state.row_cursor;
        let table_focus = &state.table_focus;
        let cursor_key = row_cursor.read(cx).clone();
        let cursor_valid = cursor_key.as_ref().is_none_or(|key| {
            visible_collection_keys.contains(key) && !self.disabled_keys.contains(key)
        });
        if !cursor_valid {
            row_cursor.update(cx, |key, cx| {
                *key = None;
                cx.notify();
            });
        }
        let cursor_at = if window.is_window_active() && table_focus.is_focused(window) {
            cursor_key
                .as_ref()
                .and_then(|key| visible_collection_keys.iter().position(|row| row == key))
                .filter(|index| {
                    !self
                        .disabled_keys
                        .contains(&visible_collection_keys[*index])
                })
                .filter(|_| crate::util::focus_visible(cx))
        } else {
            None
        };
        RowCollection {
            flat,
            tree_rows,
            visible_collection_keys,
            typeahead_labels,
            virtual_typeahead_indices,
            cursor_at,
        }
    }

    /// Everything one body row reads, held once for both the plain and the
    /// virtual paths.
    pub(super) fn row_ctx(
        &self,
        base_id: &gpui::ElementId,
        state: &TableState,
        tracks: &ColumnTracks,
        rows: RowCtxRows,
    ) -> RowCtx {
        RowCtx {
            id: base_id.clone(),
            measured_widths: state.measured_widths.clone(),
            measure_intrinsic: self
                .columns
                .iter()
                // A virtual window is not a representative sample of the
                // collection. Keep configured floors stable as longer values
                // enter the viewport. Unspecified tracks still fit content.
                .map(|column| {
                    !column.allows_resizing && (!rows.virtualized || column.min_width.is_none())
                })
                .collect(),
            widths: self
                .columns
                .iter()
                .enumerate()
                .map(|(c, _)| {
                    let (layout_min, layout_max) = tracks.layout_width_bounds[c];
                    (
                        tracks.effective_widths.get(c).copied().flatten(),
                        layout_min,
                        layout_max,
                        self.columns[c].flex_weight,
                    )
                })
                .collect(),
            row_header_columns: self.columns.iter().map(|c| c.is_row_header).collect(),
            tree_column: self.tree_column,
            selectable: self.selection_mode != SelectionMode::None,
            selection_mode: self.selection_mode,
            selection_weight: self.selection_weight,
            selection_behavior: self.selection_behavior,
            selected_keys: self.selected_keys.clone(),
            row_keys: rows.row_keys,
            sibling_positions: rows.sibling_positions,
            disabled_keys: self.disabled_keys.clone(),
            disallow_empty_selection: self.disallow_empty_selection,
            expanded: rows.expanded,
            on_expanded_change: self.on_expanded_change.clone(),
            on_selection_change: self.on_selection_change.clone(),
            selection_own: state.selection_own.clone(),
            selection_range: state.selection_range.clone(),
            on_row_click: self.on_row_click.clone(),
            focus: state.table_focus.clone(),
            cursor_own: state.row_cursor.clone(),
            cursor: rows.cursor,
            secondary: self.variant == TableVariant::Secondary,
            row_hover_bg: self.row_hover_bg,
            hover_group_prefix: self.id.clone(),
            virtualized: rows.virtualized,
            clipped_top_seam_row: rows.clipped_top_seam_row,
            capped: self.max_h.is_some() && self.virtual_rows.is_none(),
            round_top: rows.round_top,
            round_bottom: rows.round_bottom,
            is_tree: rows.is_tree,
            cell: rows.cell,
            frozen: rows.frozen,
            cell_padding_x: rows.cell_padding_x,
            cell_padding_y: rows.cell_padding_y,
            cell_text_size: rows.cell_text_size,
            row_foreground: rows.row_foreground,
            row_hover_foreground: rows.row_hover_foreground,
            selected_row_bg: rows.selected_row_bg,
            selected_row_foreground: rows.selected_row_foreground,
            separator_color: rows.separator_color,
        }
    }

    /// The caller's empty state, centred in the body when there are no rows.
    pub(super) fn empty_state_row(content: AnyElement, muted: gpui::Hsla) -> gpui::Div {
        gpui::div()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .py(px(28.))
            .text_color(muted)
            .child(content)
    }

    /// `.table__footer` is `flex items-center px-4 py-2.5`.
    pub(super) fn footer_row(footer: AnyElement) -> gpui::Div {
        gpui::div()
            .flex()
            .items_center()
            .w_full()
            .px(px(16.))
            .py(px(10.))
            .child(footer)
    }

    /// `.table__scroll-container` is `overflow-x-auto` around the content.
    pub(super) fn scroll_container(
        base_id: &gpui::ElementId,
        table_id: &SharedString,
        table: gpui::Stateful<gpui::Div>,
        scroll: gpui::ScrollHandle,
    ) -> gpui::Stateful<gpui::Div> {
        // `.table__scroll-container` is `overflow-x-auto` around the content: a
        // column whose cross axis leaves the content column at its
        // max-content width, so a table wider than its box is free to exceed
        // the scroller and scroll *on* it, while `min_w_full` still fills a
        // narrow box. A row flex here would shrink that child to the viewport
        // unless it carried `flex_shrink_0`, which would also forbid the
        // column's vertical shrink inside a bounded parent; the column
        // direction shrinks the content vertically while never touching its
        // width. `min_h_0` is what permits that shrink: the scroller only
        // scrolls horizontally, so its visible y-overflow would otherwise keep
        // the content-based minimum and never yield.
        // The headless probe name for the scroll viewport's bounds, so a test
        // can read the grid's overflow against it.
        let scroll_selector = format!("{table_id}-scroll-x");
        gpui::div()
            .id(element_id::scoped(base_id, "scroll-x"))
            .debug_selector(move || scroll_selector)
            .flex()
            .flex_col()
            .items_start()
            .w_full()
            .min_h_0()
            .overflow_x_scroll()
            .track_scroll(&scroll)
            .restrict_scroll_to_axis()
            .on_scroll(move |event, window, _cx| {
                crate::util::shift_wheel_scroll_x(&scroll, event, window);
            })
            .child(table)
    }
}
