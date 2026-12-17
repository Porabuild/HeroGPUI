use super::keyboard::*;
use super::*;

/// A column move, as [`Table::on_column_move`] reports it (HeroGPUI
/// extension). Positions are display positions *before* the move; `order` is
/// the new display order as indices into the columns the table was given.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ColumnMove {
    /// The display position the column left.
    pub from: usize,
    /// The display position it moved to.
    pub to: usize,
    /// The whole new order, as indices into the given columns.
    pub order: Vec<usize>,
}

/// One table cell (HeroGPUI extension): the row's selection key and the
/// column's index in the columns the table was given, so it stays the same
/// cell when the columns are reordered.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TableCell {
    /// The row's selection key (see [`TableRow::key`]).
    pub row: SharedString,
    /// The column's index in the columns as given.
    pub column: usize,
}

impl TableCell {
    /// The cell of row `row` in column `column` (an index into the columns
    /// as given).
    pub fn new(row: impl Into<SharedString>, column: usize) -> Self {
        Self {
            row: row.into(),
            column,
        }
    }
}

/// The column-reordering configuration.
#[derive(Default)]
pub(super) struct ColumnReorder {
    pub(super) allowed: bool,
    pub(super) order: Option<Vec<usize>>,
    pub(super) default_order: Option<Vec<usize>>,
    pub(super) on_move: Option<OnColumnMove>,
}

/// The cell-selection configuration.
#[derive(Default)]
pub(super) struct CellSelection {
    pub(super) enabled: bool,
    /// `Some` when controlled; the inner `None` is "no cell".
    pub(super) selected: Option<Option<TableCell>>,
    pub(super) default: Option<TableCell>,
    pub(super) on_select: Option<OnCellSelect>,
}

/// `order` made a permutation of `0..n`: out-of-range and repeated indices
/// dropped, missing ones appended in order.
pub(super) fn sanitize_order(order: &[usize], n: usize) -> Vec<usize> {
    let mut seen = vec![false; n];
    let mut out = Vec::with_capacity(n);
    for &ix in order {
        if ix < n && !seen[ix] {
            seen[ix] = true;
            out.push(ix);
        }
    }
    out.extend((0..n).filter(|ix| !seen[*ix]));
    out
}

/// The order after moving the column at display position `from` to `to`.
pub(super) fn moved_order(order: &[usize], from: usize, to: usize) -> Vec<usize> {
    let mut next = order.to_vec();
    if from < next.len() && to < next.len() && from != to {
        let column = next.remove(from);
        next.insert(to, column);
    }
    next
}

/// Reorders a row's cells (and its children's) into display order. A row
/// with fewer cells than columns keeps the ones it has, in display order.
pub(super) fn permute_row(row: &mut TableRow, order: &[usize]) {
    let mut cells: Vec<Option<CellContent>> = std::mem::take(&mut row.cells)
        .into_iter()
        .map(Some)
        .collect();
    row.cells = order
        .iter()
        .filter_map(|&ix| cells.get_mut(ix).and_then(Option::take))
        .collect();
    for child in &mut row.children {
        permute_row(child, order);
    }
}

/// Moves per-position values (resized and measured widths) from the order
/// they were stored in to the new one.
pub(super) fn permute_positions<T: Clone>(
    values: &[Option<T>],
    from: &[usize],
    to: &[usize],
) -> Vec<Option<T>> {
    to.iter()
        .map(|column| {
            from.iter()
                .position(|c| c == column)
                .and_then(|at| values.get(at).cloned().flatten())
        })
        .collect()
}

/// The header row's left edge and each column header's bounds.
pub(super) type HeaderBounds = std::rc::Rc<std::cell::RefCell<(Pixels, Vec<gpui::Bounds<Pixels>>)>>;

/// The drag of a column header in progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ColumnDrag {
    pub(super) from: usize,
    pub(super) start_x: f32,
    pub(super) active: bool,
    pub(super) target: usize,
}

/// The display position whose header contains `x`, or the nearest end.
pub(super) fn header_at(bounds: &[gpui::Bounds<Pixels>], x: Pixels) -> Option<usize> {
    let first = bounds.first()?;
    if x < first.left() {
        return Some(0);
    }
    bounds
        .iter()
        .position(|b| x >= b.left() && x < b.right())
        .or(Some(bounds.len() - 1))
}

impl Table {
    /// Lets the user reorder the columns (HeroGPUI extension): drag a header
    /// to another column's place, or focus a header and press Alt+Left /
    /// Alt+Right. Every move is reported through [`Table::on_column_move`].
    pub fn allows_column_reorder(mut self, allowed: bool) -> Self {
        self.column_reorder.allowed = allowed;
        self
    }

    /// The controlled display order, as indices into the columns given
    /// (HeroGPUI extension). Out-of-range and repeated indices are dropped and
    /// missing columns appended.
    pub fn column_order(mut self, order: impl IntoIterator<Item = usize>) -> Self {
        self.column_reorder.order = Some(order.into_iter().collect());
        self
    }

    /// The initial display order of an uncontrolled table (HeroGPUI
    /// extension).
    pub fn default_column_order(mut self, order: impl IntoIterator<Item = usize>) -> Self {
        self.column_reorder.default_order = Some(order.into_iter().collect());
        self
    }

    /// Reports each column move (HeroGPUI extension).
    pub fn on_column_move(
        mut self,
        f: impl Fn(&ColumnMove, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.column_reorder.on_move = Some(std::sync::Arc::new(f));
        self
    }

    /// Makes single cells selectable (HeroGPUI extension): a press selects the
    /// cell under the pointer, Left / Right move between the cells of the
    /// row, Home / End to its first and last cell, and the row keys (Up, Down,
    /// PageUp, PageDown, Ctrl+Home, Ctrl+End) move to the same column of
    /// another row. Row selection keeps working alongside; in a tree table the
    /// chevron, not Left/Right, expands a row.
    pub fn cell_selectable(mut self, selectable: bool) -> Self {
        self.cell_selection.enabled = selectable;
        self
    }

    /// The controlled selected cell (HeroGPUI extension); `None` for none.
    pub fn selected_cell(mut self, cell: Option<TableCell>) -> Self {
        self.cell_selection.selected = Some(cell);
        self
    }

    /// The initially selected cell of an uncontrolled table (HeroGPUI
    /// extension).
    pub fn default_selected_cell(mut self, cell: TableCell) -> Self {
        self.cell_selection.default = Some(cell);
        self
    }

    /// Reports each cell a press or a key selected (HeroGPUI extension).
    pub fn on_cell_select(
        mut self,
        f: impl Fn(&TableCell, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.cell_selection.on_select = Some(std::sync::Arc::new(f));
        self
    }

    /// Resolves the display column order and puts the columns, every row's
    /// cells and the tree column into it, so the rest of the render works in
    /// display positions. Returns the order (indices into the given columns).
    pub(super) fn apply_column_order(
        &mut self,
        base_id: &gpui::ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> std::rc::Rc<Vec<usize>> {
        let n = self.columns.len();
        let reorder = &self.column_reorder;
        let configured =
            reorder.allowed || reorder.order.is_some() || reorder.default_order.is_some();
        if !configured && !self.columns.iter().any(|c| c.frozen) {
            return std::rc::Rc::new((0..n).collect());
        }
        let order = if configured {
            let seed = sanitize_order(reorder.default_order.as_deref().unwrap_or(&[]), n);
            let (order, _) = crate::util::controlled(
                window,
                cx,
                element_id::scoped(base_id, "column-order"),
                reorder.order.as_ref().map(|order| sanitize_order(order, n)),
                seed,
            );
            sanitize_order(&order, n)
        } else {
            (0..n).collect()
        };
        // Frozen columns (HeroGPUI extension) are always displayed first.
        let order = frozen_first(&order, &self.columns);
        // The resized and measured widths are stored per display position;
        // when the order changes they move with their columns.
        let rendered =
            element_id::keyed_state(window, cx, base_id, "rendered-column-order", |_, _| {
                (0..n).collect::<Vec<usize>>()
            });
        let previous = rendered.read(cx).clone();
        if previous != order {
            for part in ["resized", "measured-widths"] {
                let widths = element_id::keyed_state(window, cx, base_id, part, |_, _| {
                    Vec::<Option<Pixels>>::new()
                });
                widths.update(cx, |values, _| {
                    *values = permute_positions(values, &previous, &order);
                });
            }
            rendered.update(cx, |value, _| value.clone_from(&order));
        }
        if order.iter().enumerate().all(|(at, ix)| at == *ix) {
            return std::rc::Rc::new(order);
        }
        let mut given: Vec<Option<TableColumn>> = std::mem::take(&mut self.columns)
            .into_iter()
            .map(Some)
            .collect();
        self.columns = order
            .iter()
            .filter_map(|&ix| given.get_mut(ix).and_then(Option::take))
            .collect();
        for row in &mut self.rows {
            permute_row(row, &order);
        }
        if let Some((_, _, _, row)) = &mut self.virtual_rows {
            let inner = row.clone();
            let order = order.clone();
            *row = crate::util::shared(move |ix| {
                let mut built = inner(ix);
                permute_row(&mut built, &order);
                built
            });
        }
        if let Some(at) = order.iter().position(|ix| *ix == self.tree_column) {
            self.tree_column = at;
        }
        std::rc::Rc::new(order)
    }

    /// The header row's left edge and each column header's bounds, stored by
    /// the header row's prepaint for the column drag.
    pub(super) fn header_bounds(
        base_id: &gpui::ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> HeaderBounds {
        element_id::keyed_state(window, cx, base_id, "header-bounds", |_, _| {
            std::rc::Rc::new(std::cell::RefCell::new((
                px(0.),
                Vec::<gpui::Bounds<Pixels>>::new(),
            )))
        })
        .read(cx)
        .clone()
    }

    /// Records the header cells' bounds (before the header row takes its id,
    /// which `on_children_prepainted` needs) when reordering is allowed.
    pub(super) fn column_reorder_measure(
        &self,
        header: gpui::Div,
        base_id: &gpui::ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Div {
        if !self.column_reorder.allowed || self.columns.len() < 2 {
            return header;
        }
        let bounds = Self::header_bounds(base_id, window, cx);
        let skip = usize::from(self.selection_mode != SelectionMode::None);
        let columns = self.columns.len();
        header.on_children_prepainted(move |children, _, _| {
            let origin = children.first().map_or(px(0.), |b| b.left());
            let headers = children.iter().skip(skip).take(columns).copied().collect();
            *bounds.borrow_mut() = (origin, headers);
        })
    }

    /// A frozen header's two parts: the selection cell and the frozen
    /// column headers, then the scrolling ones. When reordering is allowed
    /// each part records its headers' bounds into the one list the column
    /// drag reads, the frozen part first (it prepaints first).
    pub(super) fn frozen_header_parts(
        &self,
        base_id: &gpui::ElementId,
        frozen: &FrozenColumns,
        mut cells: Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::Div, gpui::Stateful<gpui::Div>) {
        let skip = usize::from(self.selection_mode != SelectionMode::None);
        let rest = cells.split_off((skip + frozen.count).min(cells.len()));
        let mut lead = frozen.frozen_part();
        let mut part = gpui::div();
        if self.column_reorder.allowed && self.columns.len() >= 2 {
            let bounds = Self::header_bounds(base_id, window, cx);
            let scrolled = bounds.clone();
            let count = frozen.count;
            lead = lead.on_children_prepainted(move |children, _, _| {
                let origin = children.first().map_or(px(0.), |b| b.left());
                let mut measured = bounds.borrow_mut();
                measured.0 = origin;
                measured.1.clear();
                measured.1.extend(children.iter().skip(skip).copied());
            });
            part = part.on_children_prepainted(move |children, _, _| {
                let mut measured = scrolled.borrow_mut();
                measured.1.truncate(count);
                measured.1.extend(children.iter().copied());
            });
        }
        (
            lead.children(cells),
            frozen
                .scrolling_part(part, element_id::scoped(base_id, "header-scroll"))
                .children(rest),
        )
    }

    /// The header row's column drag (pointer) and Alt+Left / Alt+Right
    /// (keyboard) moves, when reordering is allowed.
    pub(super) fn column_reorder_header(
        &self,
        header: gpui::Stateful<gpui::Div>,
        hx: &HeaderParts<'_>,
        order: &std::rc::Rc<Vec<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let base_id = hx.base_id;
        let header_focus = hx.header_focus;
        let resizing = hx.dragging;
        if !self.column_reorder.allowed || self.columns.len() < 2 {
            return header;
        }
        let bounds = Self::header_bounds(base_id, window, cx);
        let drag =
            element_id::keyed_state(
                window,
                cx,
                base_id,
                "column-drag",
                |_, _| None::<ColumnDrag>,
            );
        let own_order = if self.column_reorder.order.is_none() {
            Some(element_id::keyed_state(
                window,
                cx,
                base_id,
                "column-order",
                |_, _| order.as_ref().clone(),
            ))
        } else {
            None
        };
        let on_move = self.column_reorder.on_move.clone();
        // A move stays in its region: frozen columns among the frozen ones,
        // the rest among the rest (see `TableColumn::frozen`).
        let frozen = self.columns.iter().take_while(|c| c.frozen).count();
        let frozen = if frozen < self.columns.len() {
            frozen
        } else {
            0
        };
        let commit = crate::util::shared({
            let order = order.clone();
            move |from: usize, to: usize, window: &mut Window, cx: &mut App| {
                let to = clamp_to_region(from, to, frozen);
                if from == to || to >= order.len() {
                    return;
                }
                let next = moved_order(&order, from, to);
                if let Some(own) = &own_order {
                    own.update(cx, |value, cx| {
                        value.clone_from(&next);
                        cx.notify();
                    });
                }
                if let Some(cb) = &on_move {
                    cb(
                        &ColumnMove {
                            from,
                            to,
                            order: next,
                        },
                        window,
                        cx,
                    );
                }
            }
        });

        let accent = cx.colors().accent.color;
        let drag_now = *drag.read(cx);
        let mut header = header.relative();
        if let Some(active) = drag_now.filter(|d| d.active) {
            let measured = bounds.borrow();
            if let Some(target) = measured.1.get(active.target) {
                // The insertion edge: after the target when moving right,
                // before it when moving left.
                let x = if active.target > active.from {
                    target.right()
                } else {
                    target.left()
                };
                header = header.cursor(gpui::CursorStyle::ClosedHand).child(
                    gpui::div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(x - measured.0 - px(1.))
                        .w(px(2.))
                        .bg(accent)
                        .debug_selector(|| "table-column-drop-indicator".into()),
                );
            }
        }
        let down_bounds = bounds.clone();
        let move_bounds = bounds;
        let down_drag = drag.clone();
        let move_drag = drag.clone();
        let up_drag = drag.clone();
        let out_drag = drag;
        let up_commit = commit.clone();
        let out_commit = commit.clone();
        let key_commit = commit;
        let resizing = resizing.clone();
        let focus = header_focus.to_vec();
        header
            .on_mouse_down(gpui::MouseButton::Left, move |event, _, cx| {
                // A resize handle's press started a resize, not a move.
                if resizing.read(cx).is_some() {
                    return;
                }
                let Some(from) = header_at(&down_bounds.borrow().1, event.position.x) else {
                    return;
                };
                down_drag.update(cx, |d, _| {
                    *d = Some(ColumnDrag {
                        from,
                        start_x: f32::from(event.position.x),
                        active: false,
                        target: from,
                    });
                });
            })
            .on_mouse_move(move |event, _, cx| {
                let Some(mut current) = *move_drag.read(cx) else {
                    return;
                };
                if event.pressed_button != Some(gpui::MouseButton::Left) {
                    move_drag.update(cx, |d, cx| {
                        *d = None;
                        cx.notify();
                    });
                    return;
                }
                let x = f32::from(event.position.x);
                if !current.active && (x - current.start_x).abs() < 6. {
                    return;
                }
                current.active = true;
                if let Some(target) = header_at(&move_bounds.borrow().1, event.position.x) {
                    current.target = clamp_to_region(current.from, target, frozen);
                }
                move_drag.update(cx, |d, cx| {
                    if *d != Some(current) {
                        *d = Some(current);
                        cx.notify();
                    }
                });
            })
            .on_mouse_up(gpui::MouseButton::Left, move |_, window, cx| {
                let done = up_drag.update(cx, |d, cx| {
                    cx.notify();
                    d.take()
                });
                if let Some(d) = done.filter(|d| d.active) {
                    up_commit(d.from, d.target, window, cx);
                }
            })
            .on_mouse_up_out(gpui::MouseButton::Left, move |_, window, cx| {
                let done = out_drag.update(cx, |d, cx| {
                    cx.notify();
                    d.take()
                });
                if let Some(d) = done.filter(|d| d.active) {
                    out_commit(d.from, d.target, window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                let m = &event.keystroke.modifiers;
                if !m.alt || m.control || m.platform || m.shift || m.function {
                    return;
                }
                let forward = match event.keystroke.key.as_str() {
                    "right" => true,
                    "left" => false,
                    _ => return,
                };
                let Some(from) = focus.iter().position(|h| h.is_focused(window)) else {
                    return;
                };
                let to = if forward {
                    (from + 1).min(focus.len() - 1)
                } else {
                    from.saturating_sub(1)
                };
                let to = clamp_to_region(from, to, frozen);
                cx.stop_propagation();
                crate::util::set_focus_visible(true, cx);
                if to != from {
                    key_commit(from, to, window, cx);
                    // The focus follows the column it moved.
                    window.focus(&focus[to], cx);
                }
            })
    }
}

/// What the rows need to draw and press the selected cell.
#[derive(Clone)]
pub(super) struct CellCtx {
    /// The selected cell, as its row key and display position.
    pub(super) selected: Option<(SharedString, usize)>,
    /// The selected cell's display position.
    pub(super) column: gpui::Entity<Option<usize>>,
    /// The table's row cursor, which is the selected cell's row.
    pub(super) cursor: gpui::Entity<Option<SharedString>>,
    pub(super) focus: gpui::FocusHandle,
}

impl CellCtx {
    /// Marks and rings the selected cell, and makes a press select a cell.
    pub(super) fn decorate(
        &self,
        el: gpui::Stateful<gpui::Div>,
        row: &SharedString,
        column: usize,
        disabled: bool,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        let is_selected = self
            .selected
            .as_ref()
            .is_some_and(|(r, c)| r == row && *c == column);
        let mut el = el.a11y_selected(is_selected);
        if is_selected {
            el = el.child(
                crate::util::inset_focus_ring(cx).debug_selector(|| "table-selected-cell".into()),
            );
        }
        if disabled {
            return el;
        }
        let (cursor, column_state, focus, row) = (
            self.cursor.clone(),
            self.column.clone(),
            self.focus.clone(),
            row.clone(),
        );
        el.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
            window.focus(&focus, cx);
            crate::util::set_focus_visible(false, cx);
            column_state.update(cx, |c, cx| {
                *c = Some(column);
                cx.notify();
            });
            cursor.update(cx, |c, cx| {
                *c = Some(row.clone());
                cx.notify();
            });
        })
    }
}

impl Table {
    /// Resolves the selected cell: its row is the row cursor, its column is
    /// kept beside it. Reports a change the user made, and snaps a controlled
    /// table back to its prop.
    pub(super) fn cell_selection_state(
        &self,
        base_id: &gpui::ElementId,
        order: &[usize],
        row_cursor: &gpui::Entity<Option<SharedString>>,
        focus: &gpui::FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<CellCtx> {
        if !self.cell_selection.enabled || order.is_empty() {
            return None;
        }
        let last = order.len() - 1;
        let position = |column: usize| order.iter().position(|c| *c == column);
        let column =
            element_id::keyed_state(window, cx, base_id, "cell-column", |_, _| None::<usize>);
        let reported =
            element_id::keyed_state(
                window,
                cx,
                base_id,
                "cell-reported",
                |_, _| None::<TableCell>,
            );
        let seed = match &self.cell_selection.selected {
            Some(prop) => prop.clone(),
            None => self.cell_selection.default.clone(),
        };
        crate::util::seed_once(window, cx, element_id::scoped(base_id, "cell-seed"), |cx| {
            if let Some(seed) = seed {
                row_cursor.update(cx, |c, _| *c = Some(seed.row.clone()));
                column.update(cx, |c, _| *c = position(seed.column));
                reported.update(cx, |r, _| *r = Some(seed));
            }
        });
        let at = column.read(cx).unwrap_or(0).min(last);
        let requested = row_cursor.read(cx).clone().map(|row| TableCell {
            row,
            column: order[at],
        });
        if requested.is_some() && requested != *reported.read(cx) {
            reported.update(cx, |r, _| r.clone_from(&requested));
            if let (Some(cb), Some(cell)) =
                (self.cell_selection.on_select.clone(), requested.clone())
            {
                window.defer(cx, move |window, cx| cb(&cell, window, cx));
            }
        }
        let shown = match &self.cell_selection.selected {
            Some(prop) => {
                if *prop != requested {
                    let prop = prop.clone();
                    row_cursor.update(cx, |c, _| *c = prop.as_ref().map(|p| p.row.clone()));
                    column.update(cx, |c, _| {
                        *c = prop.as_ref().and_then(|p| position(p.column));
                    });
                    reported.update(cx, |r, _| r.clone_from(&prop));
                }
                prop.clone()
            }
            None => requested,
        };
        Some(CellCtx {
            selected: shown.and_then(|cell| Some((cell.row, position(cell.column)?))),
            column,
            cursor: row_cursor.clone(),
            focus: focus.clone(),
        })
    }

    /// Left / Right / Home / End between the cells of a row, ahead of the
    /// row keyboard, while the body holds the focus.
    pub(super) fn cell_selection_keys(
        &self,
        wrapper: gpui::Div,
        cell: &Option<CellCtx>,
        rows: &[SharedString],
        frozen: Option<FrozenColumns>,
    ) -> gpui::Div {
        let Some(cell) = cell.clone() else {
            return wrapper;
        };
        let last = self.columns.len().saturating_sub(1);
        let first_row = rows
            .iter()
            .find(|key| !self.disabled_keys.contains(key))
            .cloned();
        wrapper.capture_key_down(move |event, window, cx| {
            if !cell.focus.is_focused(window) {
                return;
            }
            let m = &event.keystroke.modifiers;
            if m.control || m.alt || m.platform || m.shift || m.function {
                return;
            }
            let at = cell.column.read(cx).unwrap_or(0).min(last);
            let to = match event.keystroke.key.as_str() {
                "left" => at.saturating_sub(1),
                "right" => (at + 1).min(last),
                "home" => 0,
                "end" => last,
                _ => return,
            };
            cx.stop_propagation();
            crate::util::set_focus_visible(true, cx);
            if cell.cursor.read(cx).is_none() {
                let first = first_row.clone();
                cell.cursor.update(cx, |c, cx| {
                    *c = first;
                    cx.notify();
                });
            }
            cell.column.update(cx, |c, cx| {
                *c = Some(to);
                cx.notify();
            });
            if let Some(frozen) = &frozen {
                frozen.reveal(to);
            }
        })
    }
}
