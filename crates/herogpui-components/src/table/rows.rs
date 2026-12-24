use super::extras::*;
use super::*;

/// Everything one body row needs, so both the plain and the virtualized path can
/// draw it from the same code.
/// Which corners of a body row's full-bleed fill must be rounded so the fill
/// does not square the curved edge it sits against.
///
/// Vanilla GPUI clips an `overflow_hidden()` child to its parent's rectangle
/// rather than to the parent's rounded corners, so the fill has to carry the
/// curve itself. Which box owns that curve differs by variant: the primary
/// variant's rows sit in the rounded `.table__body` block, while the
/// secondary variant is flat and the wrapper's own corners are the only
/// curve — and there the header sits above the rows, so the top corners are
/// never the rows', and a footer takes the bottom ones when one is present.
pub(super) fn edge_corner_rounding(
    secondary: bool,
    has_footer: bool,
    touches_top: bool,
    touches_bottom: bool,
    body_radius: Pixels,
    wrapper_radius: Pixels,
) -> (Option<Pixels>, Option<Pixels>) {
    if secondary {
        (
            None,
            (touches_bottom && !has_footer).then_some(wrapper_radius),
        )
    } else {
        (
            touches_top.then_some(body_radius),
            touches_bottom.then_some(body_radius),
        )
    }
}

pub(super) struct RowCtx {
    pub(super) sibling_positions: Option<Vec<(usize, usize)>>,
    /// The table's id, so one table's row ids cannot collide with another's.
    /// Every row part is scoped off it.
    pub(super) id: gpui::ElementId,
    /// Intrinsic content widths for non-resizable columns. The table uses
    /// these as shared minimum tracks so a long body cell cannot make its row
    /// disagree with the header or its siblings.
    pub(super) measured_widths: gpui::Entity<Vec<Option<Pixels>>>,
    pub(super) measure_intrinsic: Vec<bool>,
    /// `(effective width, minWidth, maxWidth, fractional weight)` per column.
    pub(super) widths: Vec<(Option<Pixels>, Option<Pixels>, Option<Pixels>, f32)>,
    pub(super) row_header_columns: Vec<bool>,
    pub(super) tree_column: usize,
    pub(super) selectable: bool,
    pub(super) selection_mode: SelectionMode,
    pub(super) selection_weight: Option<f32>,
    pub(super) selection_behavior: SelectionBehavior,
    pub(super) selected_keys: Vec<SharedString>,
    pub(super) row_keys: Vec<SharedString>,
    pub(super) disabled_keys: Vec<SharedString>,
    pub(super) disallow_empty_selection: bool,
    pub(super) expanded: std::rc::Rc<Vec<SharedString>>,
    pub(super) on_expanded_change: Option<OnExpandedChange>,
    pub(super) on_selection_change: Option<OnSelectionChange>,
    pub(super) selection_own: Option<gpui::Entity<Vec<SharedString>>>,
    pub(super) selection_range: gpui::Entity<TableSelectionRange>,
    pub(super) on_row_click: Option<OnRowClick>,
    pub(super) focus: gpui::FocusHandle,
    pub(super) cursor_own: gpui::Entity<Option<SharedString>>,
    /// The row the keyboard is on, which wears `status-focused`.
    pub(super) cursor: Option<usize>,
    /// The `.table-root--secondary` flat layout, whose row hover is a
    /// different token from the primary's.
    pub(super) secondary: bool,
    /// The caller's unselected-row hover fill, when one was named. Selected
    /// rows keep their selection fill regardless.
    pub(super) row_hover_bg: Option<gpui::Hsla>,
    /// Prefix for per-row hover groups. HeroUI paints hover and selected
    /// surfaces on each cell, allowing the cell's radius/clip to own the
    /// resulting geometry instead of leaking a row-level fill through gaps.
    pub(super) hover_group_prefix: SharedString,
    /// Whether the collection is windowed, which is the guard upstream puts
    /// `aria-rowindex` behind (`.../grid/useGridRow.mjs`).
    pub(super) virtualized: bool,
    /// Index of a top-clipped virtual row whose bottom hairline is suppressed
    /// so it does not stack onto the header's separator.
    pub(super) clipped_top_seam_row: Option<usize>,
    /// Natural rows inside an explicit scroll viewport retain their height.
    pub(super) capped: bool,
    /// The radius the first row's outer cells must round their fill to, when
    /// the top of the row run really is the curved edge of its box. `None`
    /// leaves the fill square, which is what a scrolled virtual body needs.
    pub(super) round_top: Option<Pixels>,
    /// The same for the last row's outer cells and the bottom edge.
    pub(super) round_bottom: Option<Pixels>,
    /// Whether the collection is a tree, which is what makes
    /// `useTableRow.mjs` add `aria-level` and `aria-expanded` to a row.
    pub(super) is_tree: bool,
    /// Cell selection (HeroGPUI extension), when enabled.
    pub(super) cell: Option<CellCtx>,
    /// Frozen leading columns (HeroGPUI extension), when any scroll.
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

/// Where a body row sits in the collection's tree: its nesting depth, whether
/// it has children, and its key.
pub(super) struct TreePosition<'a> {
    pub(super) depth: usize,
    pub(super) has_children: bool,
    pub(super) key: &'a SharedString,
}

/// One body row's per-render facts, which every part of the row reads.
pub(super) struct RowPaint {
    pub(super) i: usize,
    pub(super) key: SharedString,
    pub(super) depth: usize,
    pub(super) has_children: bool,
    pub(super) is_selected: bool,
    pub(super) is_disabled: bool,
    pub(super) is_expanded: bool,
    pub(super) selected_bg: Option<gpui::Hsla>,
    pub(super) hover_bg: Option<gpui::Hsla>,
    pub(super) hover_group: SharedString,
    /// The row the keyboard is on.
    pub(super) row_focused: bool,
    pub(super) data_count: usize,
    pub(super) round_top: Option<Pixels>,
    pub(super) round_bottom: Option<Pixels>,
}

impl RowCtx {
    /// One body row.
    ///
    /// `fixed_h` is `Some` only on the virtual path, where every row is one
    /// `rowHeight` tall because that is the number the scroll geometry comes
    /// from.
    /// One `.table__row`: `relative h-full` with a `border-separator/50`
    /// bottom edge except on the final visible row, and `.table__cell`s inside
    /// it.
    pub(super) fn row(
        &self,
        i: usize,
        row_data: TableRow,
        tree: TreePosition<'_>,
        fixed_h: Option<Pixels>,
        window: &Window,
        cx: &mut App,
    ) -> AnyElement {
        let TreePosition {
            depth,
            has_children,
            key: tree_key,
        } = tree;
        let colors = cx.colors();
        let key = tree_key.clone();
        let is_selected = self.selected_keys.contains(&key);
        let is_disabled = self.disabled_keys.contains(&key);
        let selected_bg = is_selected.then(|| {
            self.selected_row_bg
                .unwrap_or_else(|| colors.surface.background.opacity(0.1))
        });
        let hover_bg = (!is_selected && !is_disabled).then(|| {
            self.row_hover_bg.unwrap_or(if self.secondary {
                colors.default.color.opacity(0.5)
            } else {
                colors.surface.background.opacity(0.4)
            })
        });
        let hover_group: SharedString = format!("{}-row-hover-{i}", self.hover_group_prefix).into();
        let row_focused = self.cursor == Some(i);
        let row_anchor = self.cursor_own.read(cx).as_ref() == Some(tree_key);

        // React Aria getRowLabelledBy joins the row-header cells. A column
        // reorder moves the header flags and cell contents together.
        let mut labels = row_data
            .cells
            .iter()
            .zip(&self.row_header_columns)
            .filter_map(|(cell, is_header)| {
                if *is_header {
                    cell.label.as_ref()
                } else {
                    None
                }
            })
            .filter(|label| !label.is_empty());
        let row_name = labels.next().map(|first| {
            labels.fold(first.clone(), |name, label| {
                format!("{name} {label}").into()
            })
        });
        let mut row = gpui::div()
            .id(element_id::indexed(&self.id, "row", i))
            // `useTableRow.mjs` delegates to `.../grid/useGridRow.mjs`:
            // `role: 'row'` with `'aria-selected': selectionMode !== 'none' ?
            // isSelected : undefined`, and `aria-rowindex` only
            // `if (isVirtualized)`. On a tree table it then adds
            // `'aria-expanded': hasChildRows ? ... : undefined` and
            // `'aria-level': treeNode.level + 1`.
            //
            // Tree rows report position among immediate siblings instead
            // of a virtual flat row index (useTableRow.mjs).
            .map(|el| {
                a11y::observe(el, cx, row_anchor.then_some(&self.focus), |row| {
                    row.a11y_named(a11y::Role::Row, &a11y::Name::maybe(row_name))
                        .when(row_anchor, |row| row.a11y_active_descendant())
                        .when(self.selection_mode != SelectionMode::None, |row| {
                            row.a11y_selected(is_selected)
                        })
                        .when(self.virtualized && !self.is_tree, |row| {
                            row.a11y_row_index(i + 1)
                        })
                        .when_some(self.sibling_positions.as_ref(), |row, positions| {
                            let (index, count) = positions[i];
                            row.a11y_set_position(index, count)
                        })
                        .when(self.is_tree, |row| row.a11y_level(depth))
                        .when(self.is_tree && has_children, |row| {
                            row.a11y_expanded(self.expanded.iter().any(|k| k == tree_key))
                        })
                })
            })
            .flex()
            .group(hover_group.clone())
            // A virtual row is laid out on its own, so it takes the width it is
            // *given*: without `w_full` the columns bunch at the left edge. That
            // is true of both virtual paths, so it is not conditional on the
            // fixed height any more -- `gpui::list`'s rows have none.
            .w_full()
            .when(self.capped, |row| row.flex_shrink_0())
            .when_some(fixed_h, |e, h| e.h(h));
        let seam_clipped = self.clipped_top_seam_row == Some(i);
        if self.virtualized && !self.secondary && i + 1 < self.row_keys.len() && !seam_clipped {
            row = row.border_b_1().border_color(
                self.separator_color
                    .unwrap_or_else(|| colors.separator.opacity(0.5)),
            );
        }

        let data_count = row_data.cells.len();
        // The row's fill is painted per cell, so the outer cells of the first
        // and last rows carry the box's curve on the edge they touch.
        let round_top = (i == 0).then_some(self.round_top).flatten();
        let round_bottom = (i + 1 == self.row_keys.len())
            .then_some(self.round_bottom)
            .flatten();
        let paint = RowPaint {
            i,
            key,
            depth,
            has_children,
            is_selected,
            is_disabled,
            is_expanded: self.expanded.iter().any(|k| k == tree_key),
            selected_bg,
            hover_bg,
            hover_group,
            row_focused,
            data_count,
            round_top,
            round_bottom,
        };

        if let Some(frozen) = &self.frozen {
            row = self.frozen_row_parts(row, frozen, &paint, row_data, cx);
        } else {
            if self.selectable {
                row = row.child(self.select_cell(&paint, row_data.text_value.as_ref(), cx));
            }

            // Cells are flex rows so inline children (chips, buttons) size to
            // their content instead of stretching to the column width.
            let cx: &App = cx;
            row = row.children(
                row_data
                    .cells
                    .into_iter()
                    .enumerate()
                    .map(|(c, cell)| self.data_cell(&paint, c, cell, cx)),
            );
        }
        row = self.row_press(row, &paint, cx);

        // v3 rings the focused row *inside* itself: each cell carries its own
        // inset strips so the outline stays clipped to the cell geometry.
        row = row.when(is_disabled, |row| row.opacity(cx.layout().disabled_opacity));
        if row_anchor && self.focus.is_focused(window) {
            row = crate::util::record_focus_bounds(row, &self.focus, window, cx);
        }
        row.into_any_element()
    }

    /// A frozen table's row: the selection cell and the frozen cells in a
    /// part that stays put, the rest in a part that scrolls with the header.
    /// Both stay children of the row, which keeps the row's hover, press and
    /// cursor spanning the two.
    pub(super) fn frozen_row_parts(
        &self,
        row: gpui::Stateful<gpui::Div>,
        frozen: &FrozenColumns,
        paint: &RowPaint,
        row_data: TableRow,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        let data_count = row_data.cells.len();
        let mut lead = frozen.frozen_part();
        if self.selectable {
            lead = lead.child(self.select_cell(paint, row_data.text_value.as_ref(), cx));
        }
        let mut cells = row_data.cells.into_iter().enumerate();
        let lead = lead.children(
            cells
                .by_ref()
                .take(frozen.count)
                .map(|(c, cell)| self.data_cell(paint, c, cell, cx)),
        );
        let lead =
            lead.children((data_count..frozen.count).map(|c| self.empty_frozen_track(paint.i, c)));
        let rest = frozen
            .scrolling_part(
                gpui::div(),
                element_id::indexed(&self.id, "row-scroll", paint.i),
            )
            .children(cells.map(|(c, cell)| self.data_cell(paint, c, cell, cx)))
            .children(
                (data_count.max(frozen.count)..self.widths.len())
                    .map(|c| self.empty_frozen_track(paint.i, c)),
            );
        row.child(lead).child(rest)
    }

    /// Keep every row's shared horizontal scroll extent aligned with the
    /// header, even when a caller supplies fewer cells than columns. The
    /// empty track has no accessibility node or interaction target.
    pub(super) fn empty_frozen_track(
        &self,
        row: usize,
        column: usize,
    ) -> gpui::Stateful<gpui::Div> {
        let (width, min_width, max_width, weight) = self.widths[column];
        gpui::div()
            .when(width.is_none(), |el| flex_cell(el, weight))
            .when_some(width, |cell, width| cell.w(width))
            .when_some(min_width, |cell, width| cell.min_w(width))
            .when_some(max_width, |cell, width| cell.max_w(width))
            .id(element_id::indexed(
                &element_id::indexed(&self.id, "row", row),
                "empty-cell",
                column,
            ))
    }

    /// The selection column's body cell and its checkbox.
    pub(super) fn select_cell(
        &self,
        paint: &RowPaint,
        row_name: Option<&SharedString>,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        let RowPaint {
            i,
            is_selected,
            is_disabled,
            selected_bg,
            hover_bg,
            row_focused,
            data_count,
            round_top,
            round_bottom,
            ..
        } = *paint;
        let hover_group = &paint.hover_group;
        let mut cell = gpui::div()
            .id(element_id::indexed(&self.id, "select-cell", i))
            // The selection column's body cell. `useTableCell.mjs` gives
            // every data cell `.../grid/useGridCell.mjs`'s
            // `role: 'gridcell'` and `'aria-colindex': colIndex + 1`.
            .map(|el| {
                a11y::observe(el, cx, None, |el| {
                    el.a11y(a11y::Role::GridCell).a11y_column_index(0)
                })
            })
            .flex()
            .items_center()
            .pl(px(16.))
            .relative()
            .map(|el| selection_track(el, self.selection_weight))
            .py(px(10.))
            .when_some(self.cell_padding_y, |e, py_val| e.py(py_val))
            .when(!self.virtualized || self.secondary, |e| {
                e.border_b_1().border_color(
                    self.separator_color
                        .unwrap_or_else(|| cx.colors().separator_tertiary().opacity(0.5)),
                )
            })
            .when(!self.secondary, |cell| {
                cell.bg(cx.colors().surface.background)
            })
            .when_some(selected_bg, |cell, bg| cell.bg(bg))
            .when_some(hover_bg, |cell, bg| {
                cell.group_hover(hover_group.clone(), move |s| s.bg(bg))
            })
            .when_some(round_top, |cell, r| cell.rounded_tl(r))
            .when_some(round_bottom, |cell, r| cell.rounded_bl(r))
            .when(data_count == 0, |cell| {
                cell.when_some(round_top, |cell, r| cell.rounded_tr(r))
                    .when_some(round_bottom, |cell, r| cell.rounded_br(r))
            })
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            });
        let select = crate::i18n::ui_string(crate::i18n::UiString::Select, cx);
        let label = match row_name.filter(|name| !name.is_empty()) {
            Some(name) => format!("{select} {name}").into(),
            None => select,
        };
        let mut box_el = Checkbox::new(element_id::indexed(&self.id, "select", i))
            .variant(herogpui_core::FieldVariant::Secondary)
            .is_selected(is_selected)
            .is_disabled(is_disabled)
            .aria_label(label);
        let cb = self.on_selection_change.clone();
        if !is_disabled && (cb.is_some() || self.selection_own.is_some()) {
            let current = self.selected_keys.clone();
            let key2 = paint.key.clone();
            let mode = self.selection_mode;
            let disallow_empty_selection = self.disallow_empty_selection;
            let selection_own = self.selection_own.clone();
            let selection_range = self.selection_range.clone();
            box_el = box_el.on_change(move |_next, window, cx| {
                cx.stop_propagation();
                // A checkbox is the explicit selection affordance. React
                // Aria toggles it even when the surrounding row uses
                // `selectionBehavior="replace"`.
                let next = crate::selection::next_selection(
                    &current,
                    &key2,
                    mode,
                    disallow_empty_selection,
                );
                if let Some(held) = &selection_own {
                    held.update(cx, |value, cx| {
                        *value = next.clone();
                        cx.notify();
                    });
                }
                if let Some(cb) = &cb {
                    cb(&next, window, cx);
                }
                if mode == SelectionMode::Multiple && !is_selected {
                    selection_range.update(cx, |range, _| {
                        range.anchor = Some(key2.clone());
                        range.current = Some(key2.clone());
                        range.is_all = false;
                    });
                } else if mode == SelectionMode::Multiple {
                    selection_range.update(cx, |range, _| {
                        if range.is_all {
                            *range = TableSelectionRange::default();
                        }
                    });
                }
            });
        }
        cell = cell.child(box_el);
        if row_focused {
            cell = cell.child(table_cell_focus_ring(cx, true, data_count == 0));
        }
        cell
    }

    /// One `.table__cell`: the column's shared track, the row's fills, the
    /// tree column's indent and chevron, and the cell-selection decoration.
    pub(super) fn data_cell(
        &self,
        paint: &RowPaint,
        c: usize,
        cell: CellContent,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        let colors = cx.colors();
        let RowPaint {
            i,
            depth,
            has_children,
            is_selected,
            is_disabled,
            selected_bg,
            hover_bg,
            row_focused,
            data_count,
            round_top,
            round_bottom,
            ..
        } = *paint;
        let hover_group = &paint.hover_group;
        let key = &paint.key;
        let tree_column = self.tree_column;
        let row_header_columns = &self.row_header_columns;
        let (width, min_width, max_width, weight) = self
            .widths
            .get(c)
            .copied()
            .unwrap_or((None, None, None, 1.));
        let cell_el = gpui::div()
            .when(width.is_none(), |el| flex_cell(el, weight))
            .when_some(width, |e, w| e.w(w))
            .when_some(min_width, |e, w| e.min_w(w))
            .when_some(max_width, |e, w| e.max_w(w))
            .flex()
            // Virtual cells are blocks. Centering content in the space
            // left after padding shifts it up when a fixed row is short.
            .when(self.virtualized, |cell| cell.items_start())
            .when(!self.virtualized, |cell| cell.items_center())
            .gap(px(6.))
            .relative()
            // `.table__cell` is `px-4 py-3`.
            .px(px(16.))
            .py(px(12.))
            .when_some(self.cell_padding_x, |e, px_val| e.px(px_val))
            .when_some(self.cell_padding_y, |e, py_val| e.py(py_val))
            .when_some(self.cell_text_size, |e, sz| e.text_size(sz));
        let cell_fg = if is_selected {
            self.selected_row_foreground.or(self.row_foreground)
        } else {
            self.row_foreground
        };
        let hover_fg = (!is_selected && !is_disabled)
            .then_some(self.row_hover_foreground)
            .flatten();
        // With border-separate the td edge paints even on the last
        // ordinary row. Virtual primary rows own their edge instead.
        let mut cell_el = cell_el
            .when(!self.virtualized || self.secondary, |e| {
                e.border_b_1().border_color(
                    self.separator_color
                        .unwrap_or_else(|| colors.separator_tertiary().opacity(0.5)),
                )
            })
            .when(!self.secondary, |cell| {
                cell.bg(cx.colors().surface.background)
            })
            .when_some(selected_bg, |cell, bg| cell.bg(bg))
            .when_some(cell_fg, |cell, fg| cell.text_color(fg))
            .when(hover_bg.is_some() || hover_fg.is_some(), |cell| {
                cell.group_hover(hover_group.clone(), move |s| {
                    let s = match hover_bg {
                        Some(bg) => s.bg(bg),
                        None => s,
                    };
                    match hover_fg {
                        Some(fg) => s.text_color(fg),
                        None => s,
                    }
                })
            })
            .when(!self.selectable && c == 0, |cell| {
                cell.when_some(round_top, |cell, r| cell.rounded_tl(r))
                    .when_some(round_bottom, |cell, r| cell.rounded_bl(r))
            })
            .when(c + 1 == data_count, |cell| {
                cell.when_some(round_top, |cell, r| cell.rounded_tr(r))
                    .when_some(round_bottom, |cell, r| cell.rounded_br(r))
            });
        if self.measure_intrinsic.get(c).copied().unwrap_or(false) {
            let measurements = self.measured_widths.clone();
            let tree_indent = if c == tree_column {
                tree_column_padding(depth).map_or(0., f32::from)
            } else {
                0.
            };
            // Only the cell's own content: the optional chevron and
            // the caller's element. The rings a focused row or a
            // selected cell add after them are `inset_0` overlays as wide as
            // the cell, and measuring them grew the floor every frame.
            let content_children = 1 + usize::from(c == tree_column && has_children);
            cell_el = cell_el.on_children_prepainted(move |bounds, _, cx| {
                let content =
                    intrinsic_children_width(&bounds[..content_children.min(bounds.len())]);
                if content <= 0. {
                    return;
                }
                let next = px(content + 32. + tree_indent);
                measurements.update(cx, |values, cx| {
                    if values.len() <= c {
                        values.resize(c + 1, None);
                    }
                    if values[c].is_none_or(|current| next > current) {
                        values[c] = Some(next);
                        cx.notify();
                    }
                });
            });
        }
        // React Aria useTableCell swaps gridcell for rowheader on identifying
        // columns. Keep text and its name together through permute_row.
        // Composed elements supply their own semantics.
        let name = a11y::Name::maybe(cell.label);
        let cell = cell.element;
        let mut cell_el = cell_el
            .debug_selector(move || format!("table-row-track-{i}-{c}"))
            .id(element_id::indexed(
                &element_id::indexed(&self.id, "row", i),
                "cell",
                c,
            ));
        // The tagged tree gives leaves only their level indentation.
        if c == tree_column {
            if let Some(padding) = tree_column_padding(depth) {
                cell_el = cell_el.pl(padding);
            }
            if has_children {
                cell_el = cell_el.gap(px(4.)).child(self.tree_chevron(paint));
            }
        }
        // The observer appends a full-width marker. Insert it after every
        // intrinsic child so the next frame never counts it as content.
        cell_el = cell_el.child(cell).map(|el| {
            a11y::observe(el, cx, None, |el| {
                el.a11y_named(
                    if row_header_columns.get(c).copied().unwrap_or(false) {
                        a11y::Role::RowHeader
                    } else {
                        a11y::Role::GridCell
                    },
                    &name,
                )
                .a11y_column_index(c + usize::from(self.selectable))
            })
        });
        if let Some(cell_ctx) = &self.cell {
            cell_el = cell_ctx.decorate(cell_el, key, c, is_disabled, cx);
        }
        if row_focused && self.cell.is_none() {
            let cell_index = c + usize::from(self.selectable);
            let total_cells = data_count + usize::from(self.selectable);
            cell_el = cell_el.child(table_cell_focus_ring(
                cx,
                cell_index == 0,
                cell_index + 1 == total_cells,
            ));
        }
        cell_el
    }

    /// The tree column's expand/collapse chevron on a row with children.
    pub(super) fn tree_chevron(&self, paint: &RowPaint) -> gpui::Stateful<gpui::Div> {
        let key = paint.key.clone();
        let id = element_id::scoped(&element_id::scoped(&self.id, "expand"), key.clone());
        let mut button = crate::button::Button::new(id.clone())
            .row_trigger()
            .aria_label("Toggle row")
            .variant(herogpui_core::Variant::Ghost)
            .size(herogpui_core::Size::Sm)
            .is_icon_only(true)
            .is_disabled(paint.is_disabled || self.on_expanded_change.is_none());
        if let Some(cb) = self.on_expanded_change.clone() {
            let before = self.expanded.clone();
            let focus = self.focus.clone();
            let cursor = self.cursor_own.clone();
            button = button.on_press(move |_, window, cx| {
                cx.stop_propagation();
                let mut next = before.as_ref().clone();
                if let Some(at) = next.iter().position(|k| *k == key) {
                    next.remove(at);
                } else {
                    next.push(key.clone());
                }
                cb(&next, window, cx);
                window.focus(&focus, cx);
                cursor.update(cx, |value, cx| {
                    *value = Some(key.clone());
                    cx.notify();
                });
            });
        }
        gpui::div()
            .id(element_id::scoped(&id, "slot"))
            .flex()
            .flex_shrink_0()
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(TreeToggle {
                id,
                button,
                expanded: paint.is_expanded,
            })
    }

    /// The row's press: focus and cursor on mouse down, then the row's
    /// action or a selection change on click.
    pub(super) fn row_press(
        &self,
        row: gpui::Stateful<gpui::Div>,
        paint: &RowPaint,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        let i = paint.i;
        let key = paint.key.clone();
        let row_action = self.on_row_click.clone();
        let row_selection = self.on_selection_change.clone();
        let selection_own = self.selection_own.clone();
        let selection_behavior = self.selection_behavior;
        let disallow_empty_selection = self.disallow_empty_selection;
        if paint.is_disabled
            || !(row_action.is_some()
                || (self.selectable && (row_selection.is_some() || selection_own.is_some())))
        {
            return row;
        }
        let current = self.selected_keys.clone();
        let mode = self.selection_mode;
        let selection_range = self.selection_range.clone();
        let range_collection = self.row_keys.clone();
        let range_selectable: Vec<SharedString> = self
            .row_keys
            .iter()
            .filter(|key| !self.disabled_keys.contains(key))
            .cloned()
            .collect();
        let moved = self.cursor_own.clone();
        let focus = self.focus.clone();
        let focus_for_click = self.focus.clone();
        let key_for_cursor = key.clone();
        row.cursor(crate::util::interactive_cursor(cx))
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                if window.default_prevented() {
                    return;
                }
                window.focus(&focus, cx);
                moved.update(cx, |value, cx| {
                    *value = Some(key_for_cursor.clone());
                    cx.notify();
                });
            })
            .on_click(move |ev, w, cx| {
                if !focus_for_click.is_focused(w) {
                    return;
                }
                match row_intent(
                    RowActivation::Pointer,
                    mode,
                    selection_behavior,
                    current.is_empty(),
                    row_action.is_some(),
                ) {
                    RowIntent::Action => {
                        if let Some(cb) = &row_action {
                            cb(&i, ev, w, cx);
                        }
                    }
                    RowIntent::Selection => {
                        let was_selected = current.contains(&key);
                        let extends_selection =
                            ev.modifiers().shift && mode == SelectionMode::Multiple;
                        let next = if extends_selection {
                            let range = selection_range.read(cx).clone();
                            extend_selection_range(
                                &current,
                                &range_collection,
                                &range_selectable,
                                &range,
                                &key,
                            )
                        } else {
                            let modifiers = ev.modifiers();
                            let non_contiguous = if cx.platform_info().is_mac() {
                                modifiers.alt
                            } else {
                                modifiers.control
                            };
                            crate::selection::next_selection_with_behavior(
                                &current,
                                &key,
                                mode,
                                if non_contiguous {
                                    SelectionBehavior::Toggle
                                } else {
                                    selection_behavior
                                },
                                disallow_empty_selection,
                            )
                        };
                        let changed = !same_selection(&next, &current);
                        if changed {
                            if let Some(held) = &selection_own {
                                held.update(cx, |value, cx| {
                                    *value = next.clone();
                                    cx.notify();
                                });
                            }
                            if let Some(cb) = &row_selection {
                                cb(&next, w, cx);
                            }
                        }
                        if extends_selection && changed {
                            selection_range.update(cx, |range, _| {
                                if range.anchor.is_none() {
                                    range.anchor = Some(key.clone());
                                }
                                range.current = Some(key.clone());
                                range.is_all = false;
                            });
                        } else if !extends_selection
                            && mode == SelectionMode::Multiple
                            && !was_selected
                        {
                            selection_range.update(cx, |range, _| {
                                range.anchor = Some(key.clone());
                                range.current = Some(key.clone());
                                range.is_all = false;
                            });
                        } else if !extends_selection && mode == SelectionMode::Multiple {
                            selection_range.update(cx, |range, _| {
                                if range.is_all {
                                    *range = TableSelectionRange::default();
                                }
                            });
                        }
                    }
                    RowIntent::None => {}
                }
            })
    }
}
