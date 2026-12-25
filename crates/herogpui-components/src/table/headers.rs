use super::keyboard::*;
use super::render::*;
use super::rows::*;
use super::*;

// ---- Table::render part renderers ----
impl Table {
    /// Keyed entity holding the column index currently undergoing keyboard
    /// resize, anchored alongside the header resize handlers that drive it.
    pub(super) fn keyboard_resize_state(
        base_id: &gpui::ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Entity<Option<usize>> {
        element_id::keyed_state(
            window,
            cx,
            base_id,
            "keyboard-resizing",
            |_, _| None::<usize>,
        )
    }

    /// The visible window onto `virtual_rows`: every key, the rows a tree's
    /// open parents expose, and (for multiple selection) the enabled keys.
    /// Cached in the window's keyed store until the collection, the expanded
    /// set or the disabled keys change.
    pub(super) fn virtual_projection(
        &self,
        base_id: &gpui::ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<std::sync::Arc<VirtualProjection>> {
        let needs_selectable_keys = self.selection_mode == SelectionMode::Multiple;
        self.virtual_rows
            .as_ref()
            .map(|(count, identity, key_for_row, _)| {
                let cache =
                    element_id::keyed_state(window, cx, base_id, "virtual-projection", |_, _| {
                        None::<std::sync::Arc<VirtualProjection>>
                    });
                let cached = cache.read(cx).clone();
                let tree = self.virtual_tree_metadata.is_some();
                match cached {
                    Some(cached)
                        if cached.count == *count
                            && cached.identity == *identity
                            && cached.tree == tree
                            && (!tree
                                || (cached.expanded.len() == self.expanded_keys.len()
                                    && self
                                        .expanded_keys
                                        .iter()
                                        .all(|key| cached.expanded.contains(key)))) =>
                    {
                        if !needs_selectable_keys
                            || cached
                                .selectable_disabled_keys
                                .as_ref()
                                .is_some_and(|disabled| {
                                    disabled.as_slice() == self.disabled_keys.as_slice()
                                })
                        {
                            cached
                        } else {
                            let projection = std::sync::Arc::new(VirtualProjection {
                                count: cached.count,
                                identity: cached.identity.clone(),
                                expanded: std::sync::Arc::clone(&cached.expanded),
                                tree: cached.tree,
                                full_keys: std::sync::Arc::clone(&cached.full_keys),
                                visible: std::sync::Arc::clone(&cached.visible),
                                selectable_collection_keys: Some(filtered_selectable_keys(
                                    cached.full_keys.as_slice(),
                                    &self.disabled_keys,
                                )),
                                selectable_disabled_keys: Some(std::sync::Arc::new(
                                    self.disabled_keys.clone(),
                                )),
                            });
                            cache.update(cx, |slot, _| {
                                *slot = Some(std::sync::Arc::clone(&projection));
                            });
                            projection
                        }
                    }
                    _ => {
                        let mut full_keys = Vec::with_capacity(*count);
                        let mut visible = Vec::with_capacity(*count);
                        if let Some(project) = &self.virtual_tree_metadata {
                            let mut visible_by_key =
                                std::collections::HashMap::with_capacity(*count);
                            for source_index in 0..*count {
                                let key = key_for_row(source_index);
                                let metadata = project(source_index);
                                let is_visible =
                                    metadata.parent_key.as_ref().is_none_or(|parent| {
                                        visible_by_key.get(parent).copied().unwrap_or(false)
                                            && self.expanded_keys.contains(parent)
                                    });
                                visible_by_key.insert(key.clone(), is_visible);
                                full_keys.push(key.clone());
                                if is_visible {
                                    visible.push((source_index, key, metadata));
                                }
                            }
                        } else {
                            for source_index in 0..*count {
                                let key = key_for_row(source_index);
                                full_keys.push(key.clone());
                                visible.push((source_index, key, VirtualTreeMetadata::default()));
                            }
                        }
                        let full_keys = std::sync::Arc::new(full_keys);
                        let selectable_collection_keys = needs_selectable_keys.then(|| {
                            filtered_selectable_keys(full_keys.as_slice(), &self.disabled_keys)
                        });
                        let selectable_disabled_keys = needs_selectable_keys
                            .then(|| std::sync::Arc::new(self.disabled_keys.clone()));
                        let projection = std::sync::Arc::new(VirtualProjection {
                            count: *count,
                            identity: identity.clone(),
                            expanded: if tree {
                                std::sync::Arc::new(self.expanded_keys.iter().cloned().collect())
                            } else {
                                std::sync::Arc::default()
                            },
                            tree,
                            full_keys,
                            visible: std::sync::Arc::new(visible),
                            selectable_collection_keys,
                            selectable_disabled_keys,
                        });
                        cache.update(cx, |slot, _| {
                            *slot = Some(std::sync::Arc::clone(&projection));
                        });
                        projection
                    }
                }
            })
    }

    /// The measured heights of an `estimatedRowHeight` virtual body, keyed by
    /// the visible keys so a changed window starts unmeasured.
    pub(super) fn virtual_row_heights(
        &self,
        base_id: &gpui::ElementId,
        virtual_visible_keys: Option<&Vec<SharedString>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::Entity<(Vec<SharedString>, Vec<Option<Pixels>>)>> {
        match (
            &self.virtual_rows,
            self.estimated_row_height,
            virtual_visible_keys,
        ) {
            (Some((_, identity, _, _)), Some(_), Some(keys)) if self.row_height.is_none() => {
                let count = keys.len();
                let state = element_id::keyed_state(
                    window,
                    cx,
                    &element_id::scoped(base_id, "row-heights"),
                    identity.clone(),
                    |_, _| (Vec::<SharedString>::new(), Vec::<Option<Pixels>>::new()),
                );
                if state.read(cx).0.as_slice() != keys.as_slice() {
                    let stored_keys = keys.clone();
                    state.update(cx, |stored, _| {
                        *stored = (stored_keys, vec![None; count]);
                    });
                }
                Some(state)
            }
            _ => None,
        }
    }

    /// The intrusive `gpui::list` state of an `estimatedRowHeight` virtual
    /// body, including its trailing loader when pending.
    pub(super) fn virtual_list_state(
        &self,
        base_id: &gpui::ElementId,
        virtual_visible_count: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::ListState> {
        match (
            self.row_height,
            self.estimated_row_height,
            &self.virtual_rows,
        ) {
            (None, Some(estimate), Some((_, identity, _, _))) => {
                let count = virtual_visible_count + usize::from(self.is_pending);
                let overdraw = self.max_h.unwrap_or(px(400.)).max(estimate * 3.);
                let state = element_id::keyed_state(
                    window,
                    cx,
                    &element_id::scoped(base_id, "list-state"),
                    identity.clone(),
                    move |_, _| crate::VirtualListHandle::with_overdraw(count, overdraw),
                )
                .read(cx)
                .list_state()
                .clone();
                // The loader is the last list item, outside the collection
                // projection. Preserve the scroll anchor when it appears,
                // disappears or is replaced by the next page.
                let old = state.item_count();
                if old != count {
                    state.splice(old.min(count)..old, count.saturating_sub(old));
                    if count > old {
                        return Some(state.with_uniform_item_height(estimate));
                    }
                }
                Some(state)
            }
            _ => None,
        }
    }

    /// One focus handle per column header. Only a sortable header is a tab
    /// stop (Enter and Space sort it); the rest are focusable so PageUp has a
    /// header to land on.
    pub(super) fn header_focus_handles(
        &self,
        base_id: &gpui::ElementId,
        sortable: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<gpui::FocusHandle> {
        self.columns
            .iter()
            .enumerate()
            .map(|(i, column)| {
                let id = element_id::scoped(&element_id::indexed(base_id, "sort", i), "focus");
                if column.allows_sorting && sortable {
                    crate::util::tab_stop_handle(id, window, cx)
                } else {
                    element_id::own_state(window, cx, &id, |_, cx| cx.focus_handle())
                        .read(cx)
                        .clone()
                }
            })
            .collect()
    }

    /// The tab stop on each resizable column's handle; `None` for a column
    /// that does not resize.
    pub(super) fn resize_focus_handles(
        &self,
        base_id: &gpui::ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<Option<gpui::FocusHandle>> {
        self.columns
            .iter()
            .enumerate()
            .map(|(i, column)| {
                column.allows_resizing.then(|| {
                    crate::util::tab_stop_handle(
                        element_id::scoped(&element_id::indexed(base_id, "resize", i), "focus"),
                        window,
                        cx,
                    )
                })
            })
            .collect()
    }

    /// The selection column's header: v3's `columnheader` holding the
    /// select-all checkbox for a multiple selection, an empty aligned cell
    /// otherwise.
    pub(super) fn select_all_header_cell(
        &self,
        hx: &HeaderParts<'_>,
        selectable_collection_keys: &Option<std::sync::Arc<Vec<SharedString>>>,
        state: &TableState,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let base_id = hx.base_id;
        let colors = hx.colors;
        let secondary = hx.secondary;
        let selection_own = &state.selection_own;
        let selection_range = &state.selection_range;
        // The select-all box only makes sense for a multiple selection; a
        // single-selection table keeps the column for alignment.
        let mut cell = gpui::div()
            .id(element_id::scoped(base_id, "select-all-cell"))
            // The selection column is a real column of the collection
            // upstream, so its header is a `role: 'columnheader'` like any
            // other (`useTableColumnHeader.mjs`), holding the select-all
            // checkbox `useTableSelectAllCheckbox` names.
            .map(|el| {
                a11y::observe(el, cx, None, |el| {
                    el.a11y(a11y::Role::ColumnHeader).a11y_column_index(0)
                })
            })
            .flex()
            .items_center()
            .pl(px(16.))
            .relative()
            .map(|el| selection_track(el, self.selection_weight))
            .py(px(10.));
        if secondary {
            let radius = cx.layout().radius_2xl().min(px(32.));
            cell = cell
                .bg(hx.header_bg.unwrap_or(colors.surface_secondary))
                .rounded_tl(radius)
                .rounded_bl(radius);
        } else if let Some(bg) = hx.header_bg {
            cell = cell.bg(bg);
        }
        if self.selection_mode == SelectionMode::Multiple {
            // The `Mod+A` keydown handler reads the same set, so it gets a
            // clone rather than the variable itself.
            let all = selectable_collection_keys
                .as_ref()
                .expect("multiple Tables have selectable keys")
                .clone();
            let (all_selected, indeterminate) =
                select_all_flags(all.as_slice(), &self.selected_keys);
            let mut box_el = Checkbox::new(element_id::scoped(base_id, "select-all"))
                .is_selected(all_selected)
                .is_indeterminate(indeterminate)
                .aria_label(crate::i18n::ui_string(crate::i18n::UiString::SelectAll, cx));
            let cb = self.on_selection_change.clone();
            if cb.is_some() || selection_own.is_some() {
                let selection_own = selection_own.clone();
                let selection_range = selection_range.clone();
                let disallow_empty_selection = self.disallow_empty_selection;
                box_el = box_el.on_change(move |_next, window, cx| {
                    if all_selected && disallow_empty_selection {
                        return;
                    }
                    // Anything short of everything selects everything.
                    let next: Vec<SharedString> = if all_selected {
                        Vec::new()
                    } else {
                        all.as_slice().to_vec()
                    };
                    if let Some(held) = &selection_own {
                        held.update(cx, |value, cx| {
                            *value = next.clone();
                            cx.notify();
                        });
                    }
                    if let Some(cb) = &cb {
                        cb(&next, window, cx);
                    }
                    selection_range.update(cx, |range, _| {
                        *range = if all_selected {
                            TableSelectionRange::default()
                        } else {
                            TableSelectionRange {
                                is_all: true,
                                ..TableSelectionRange::default()
                            }
                        };
                    });
                });
            }
            cell = cell.child(box_el);
        }
        if !self.columns.is_empty() {
            cell = cell.child(header_separator(
                hx.separator_color.unwrap_or(colors.separator),
                cx,
            ));
        }
        cell
    }

    /// One column's header cell: the `.table__column` label with its sort
    /// indicator and separator, wrapped in a sort target when the column
    /// sorts, and in the resize container when it resizes.
    pub(super) fn column_header_cell(
        &self,
        hx: &HeaderParts<'_>,
        column_index: usize,
        column: &TableColumn,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let HeaderParts {
            base_id,
            colors,
            secondary,
            selectable,
            effective_widths,
            layout_width_bounds,
            measured_widths,
            header_focus,
            header_focused,
            ..
        } = *hx;
        let sorted = self
            .sort_descriptor
            .as_ref()
            .filter(|d| d.column == column.label);
        // A resized column keeps the width the drag left it at.
        let effective = effective_widths[column_index];
        let (layout_min, layout_max) = layout_width_bounds[column_index];
        let first_header = column_index == 0 && !selectable;
        let last_header = column_index + 1 == self.columns.len();
        let mut cell = gpui::div()
            .when(effective.is_none(), |el| flex_cell(el, column.flex_weight))
            .when_some(effective, |c, w| c.w(w))
            .when_some(layout_min, |c, w| c.min_w(w))
            .when_some(layout_max, |c, w| c.max_w(w))
            .flex()
            .items_center()
            .gap(px(4.))
            // `.table__column` is `px-4 py-2.5 text-xs`.
            .px(px(16.))
            .py(px(10.))
            .text_size(px(12.))
            .line_height(px(16.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .when(column.allows_sorting, |c| c.w_full().justify_between())
            .when(column.align_header_end && !column.allows_sorting, |c| {
                c.justify_end()
            })
            .text_color(colors.muted)
            .relative()
            .when_some(hx.header_text_size, |c, sz| c.text_size(sz));
        if !column.allows_resizing {
            let measurements = measured_widths.clone();
            // The label and the sort indicator; a focused header's ring is an
            // overlay as wide as the cell (see `RowCtx::data_cell`).
            let content_children = 1 + usize::from(sorted.is_some() && self.show_indicator);
            cell = cell.on_children_prepainted(move |bounds, _, cx| {
                let content =
                    intrinsic_children_width(&bounds[..content_children.min(bounds.len())]);
                if content <= 0. {
                    return;
                }
                let next = px(content + 32.);
                measurements.update(cx, |values, cx| {
                    if values.len() <= column_index {
                        values.resize(column_index + 1, None);
                    }
                    if values[column_index].is_none_or(|current| next > current) {
                        values[column_index] = Some(next);
                        cx.notify();
                    }
                });
            });
        }
        cell = cell.child(column.label.clone());
        let header_selector = format!("table-header-track-{column_index}");
        cell = cell.debug_selector(move || header_selector);

        if secondary {
            let radius = cx.layout().radius_2xl().min(px(32.));
            cell = cell.bg(hx.header_bg.unwrap_or(colors.surface_secondary));
            if first_header {
                cell = cell.rounded_tl(radius).rounded_bl(radius);
            }
            if last_header {
                cell = cell.rounded_tr(radius).rounded_br(radius);
            }
        } else if let Some(bg) = hx.header_bg {
            cell = cell.bg(bg);
        }

        // Share the hover group between the label and the SVG. Sorting
        // alone does not change the column's muted rest colour.
        let sort_group =
            || -> SharedString { format!("{}-sort-hover-{}", self.id, column.label).into() };
        if let Some(descriptor) = sorted {
            if self.show_indicator {
                // `indicator` is v3's render prop on
                // `Table.SortableColumnHeader`: it receives the direction
                // the column is sorted in and replaces the chevron.
                cell = cell.child(match &self.indicator {
                    Some(render) => render(descriptor.direction),
                    None => {
                        let indicator_id = element_id::indexed(
                            &element_id::scoped(base_id, "sort-indicator"),
                            "column",
                            column_index,
                        );
                        crate::anim::rotating_indicator_with_duration(
                            &indicator_id,
                            descriptor.direction == SortDirection::Descending,
                            gpui::svg()
                                .size(px(12.))
                                .path(icons::CHEVRON_UP)
                                // svg() never inherits text colour.
                                .text_color(colors.muted)
                                .group_hover(sort_group(), |s| s.text_color(colors.foreground)),
                            100,
                            window,
                            cx,
                        )
                    }
                });
            }
        }

        if !last_header && !column.allows_resizing && !column.hide_separator {
            cell = cell.child(header_separator(
                hx.separator_color.unwrap_or(colors.separator),
                cx,
            ));
        }

        // A sortable header wraps the cell in a click target, which is a
        // different element type, so both branches unify to AnyElement.
        let cell = match (column.allows_sorting, self.on_sort_change.clone()) {
            (true, Some(cb)) => {
                let next =
                    SortDescriptor::next(self.sort_descriptor.as_ref(), column.label.clone());
                // `.table__column[data-allows-sorting]:hover` recolours the
                // header text to `--foreground`; it paints no background.
                let sort_group = sort_group();
                let header_cell = gpui::div()
                    .id(element_id::scoped(
                        &element_id::scoped(base_id, "sort"),
                        column.label.clone(),
                    ))
                    // `useTableColumnHeader.mjs` is `role: 'columnheader'`
                    // with `'aria-colindex'` from the grid cell props
                    // underneath it and `'aria-sort'` on a sortable column.
                    .map(|el| {
                        let sort_dir = sorted.map(|sort| match sort.direction {
                            SortDirection::Ascending => gpui::accesskit::SortDirection::Ascending,
                            SortDirection::Descending => gpui::accesskit::SortDirection::Descending,
                        });
                        a11y::observe(el, cx, Some(&header_focus[column_index]), |el| {
                            a11y::record_sort_header();
                            el.a11y_named(
                                a11y::Role::ColumnHeader,
                                &a11y::Name::labelled(column.label.clone()),
                            )
                            .a11y_column_index(column_index + usize::from(selectable))
                            .a11y_state(a11y::ControlState {
                                sort_direction: sort_dir,
                                ..a11y::ControlState::default()
                            })
                        })
                    })
                    .group(sort_group.clone())
                    // The wrapper owns the column's track, so it reads the
                    // same triple the body cell read: a fixed width when
                    // one wins, otherwise the shared flex floor. Leaving
                    // the wrapper an unconditional equal-growth track
                    // ignored the width entirely and resolved the header's
                    // tracks separately from the body's.
                    .when(effective.is_none(), |wrapper| {
                        flex_cell(wrapper, column.flex_weight)
                    })
                    .when_some(effective, |wrapper, w| wrapper.w(w))
                    .when_some(layout_min, |wrapper, w| wrapper.min_w(w))
                    .when_some(layout_max, |wrapper, w| wrapper.max_w(w))
                    .flex()
                    .cursor(crate::util::interactive_cursor(cx))
                    // The focus is what makes Enter and Space sort: gpui
                    // fires a *focused* element's click listeners for them.
                    .track_focus(&header_focus[column_index])
                    .on_click(move |_, window, cx| cb(&next.clone(), window, cx))
                    .child(
                        // `.group_hover` only updates `text_style` during
                        // `request_layout` (where `TextElement` captures its
                        // run colour) when the target div carries an `id`.
                        cell.id(element_id::indexed(base_id, "sort-cell", column_index))
                            .group_hover(sort_group, |s| s.text_color(colors.foreground)),
                    );
                // `.table__column` rings *inside* itself: the next column
                // is flush against this one, and a ring drawn outside bled
                // through the transparent cell and filled it.
                let header_cell = header_cell
                    .relative()
                    .when(header_focused[column_index], |c| {
                        c.child(crate::util::inset_focus_ring(cx))
                    });
                crate::util::record_focus_bounds(
                    header_cell,
                    &header_focus[column_index],
                    window,
                    cx,
                )
                .into_any_element()
            }
            // Not sortable, so nothing to press -- but still focusable, so
            // PageUp has a header to land on, and it rings when it does.
            _ => {
                let header_cell = cell
                    .id(element_id::indexed(base_id, "header", column_index))
                    // The same `role: 'columnheader'`; a column that does not
                    // sort simply has no `aria-sort` upstream either
                    // (`ariaSort` stays `undefined` unless `allowsSorting`).
                    .map(|el| {
                        a11y::observe(el, cx, Some(&header_focus[column_index]), |el| {
                            el.a11y_named(
                                a11y::Role::ColumnHeader,
                                &a11y::Name::labelled(column.label.clone()),
                            )
                            .a11y_column_index(column_index + usize::from(selectable))
                        })
                    })
                    .track_focus(&header_focus[column_index])
                    .relative()
                    .when(header_focused[column_index], |c| {
                        c.child(crate::util::inset_focus_ring(cx))
                    });
                crate::util::record_focus_bounds(
                    header_cell,
                    &header_focus[column_index],
                    window,
                    cx,
                )
                .into_any_element()
            }
        };

        // `allowsResizing` puts a handle on the column's trailing edge. The
        // wrapper is what keeps the handle inside the column's box.
        // `.table__resizable-container` is the box that keeps the handle
        // inside the column, which is what this wrapper is.
        if column.allows_resizing {
            self.resizable_column_header(hx, column_index, column, cell, cx)
        } else {
            cell
        }
    }

    /// `.table__resizable-container`: the box that keeps a resizable
    /// column's handle inside the column, with the handle's pointer drag
    /// start, outside-press exit and keyboard resizing.
    pub(super) fn resizable_column_header(
        &self,
        hx: &HeaderParts<'_>,
        column_index: usize,
        column: &TableColumn,
        cell: AnyElement,
        cx: &mut App,
    ) -> AnyElement {
        let HeaderParts {
            base_id,
            colors,
            effective_widths,
            layout_width_bounds,
            measured_widths,
            measured_widths_now,
            resize_focus,
            resize_focused,
            resized,
            dragging,
            drag_now,
            keyboard_resizing,
            keyboard_resize_now,
            resize_limits,
            resize_columns,
            resize_measurements,
            ..
        } = *hx;
        let effective = effective_widths[column_index];
        let (layout_min, layout_max) = layout_width_bounds[column_index];
        let start_width = effective
            .or_else(|| measured_widths_now.get(column_index).copied().flatten())
            .unwrap_or(px(160.));
        let keyboard = keyboard_resizing.clone();
        let keyboard_out = keyboard.clone();
        let widths = resized.clone();
        let widths_for_outside = widths.clone();
        let (min_width, max_width) = resize_limits[column_index];
        let controlled = column.width.is_some();
        // As with the sort hover group: a string, but this table's own.
        let resizer_group: SharedString = format!("{}-resizer-{column_index}", self.id).into();
        let accent_color = colors.accent.color;
        let focus_color = colors.focus;
        let is_resizing = drag_now.is_some_and(|(index, _, _)| index == column_index)
            || keyboard_resize_now == Some(column_index);
        let measured = measured_widths.clone();
        let columns_for_outside = resize_columns.clone();
        let columns_for_keys = resize_columns.clone();
        let measurements_for_outside = resize_measurements.clone();
        let measurements_for_keys = resize_measurements.clone();
        let resize_start_for_keys = self.on_resize_start.clone();
        let resize_for_keys = self.on_resize.clone();
        let resize_end_for_outside = self.on_resize_end.clone();
        let resize_end_for_keys = self.on_resize_end.clone();
        let pointer_start = ResizePointerStart {
            column_index,
            start_width,
            held: dragging.clone(),
            keyboard: keyboard.clone(),
            widths: widths.clone(),
            columns: resize_columns.clone(),
            measurements: resize_measurements.clone(),
            focus: resize_focus[column_index]
                .as_ref()
                .expect("resizable columns have a focus handle")
                .clone(),
            on_resize_start: self.on_resize_start.clone(),
            on_resize_end: self.on_resize_end.clone(),
        };
        gpui::div()
            .relative()
            .when(effective.is_none(), |el| flex_cell(el, column.flex_weight))
            .when_some(effective, |c, w| c.w(w))
            // The wrapper owns the column's track, so it carries the
            // shared bounds instead of leaning on the inner cell's
            // automatic minimum (see `layout_width_bounds`).
            .when_some(layout_min, |wrapper, w| wrapper.min_w(w))
            .when_some(layout_max, |wrapper, w| wrapper.max_w(w))
            .when(effective.is_none(), |wrapper| {
                wrapper.child(resize_width_probe(measured, column_index))
            })
            .child(cell)
            .child(
                gpui::div()
                    .id(element_id::indexed(base_id, "resize", column_index))
                    .track_focus(
                        resize_focus[column_index]
                            .as_ref()
                            .expect("resizable columns have a focus handle"),
                    )
                    .group(resizer_group.clone())
                    .absolute()
                    .top(px(0.))
                    // `px-2` around a `w-px` line, `box-content`: an
                    // 8px grab margin either side of the column edge.
                    .right(px(-8.))
                    .w(px(17.))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        // `h-4 w-px rounded-sm bg-separator`, and
                        // `h-full w-0.5 bg-accent` while hovered.
                        gpui::div()
                            .w(px(1.))
                            .h(px(16.))
                            .rounded(crate::util::hairline_radius(cx))
                            .bg(colors.separator)
                            .group_hover(resizer_group, |s| s.w(px(2.)).h_full().bg(accent_color))
                            .when(is_resizing, |s| s.w(px(2.)).h_full().bg(accent_color))
                            .when(resize_focused[column_index], |s| {
                                s.w(px(2.)).h_full().bg(focus_color)
                            }),
                    )
                    .cursor(gpui::CursorStyle::ResizeLeftRight)
                    .on_mouse_down(gpui::MouseButton::Left, move |ev, window, cx| {
                        pointer_start.press(ev, window, cx);
                    })
                    .on_mouse_down_out(move |_, window, cx| {
                        if *keyboard_out.read(cx) == Some(column_index) {
                            let current = final_column_widths(
                                &columns_for_outside,
                                widths_for_outside.read(cx),
                                &measurements_for_outside,
                                column_index,
                            );
                            keyboard_out.update(cx, |active, cx| {
                                *active = None;
                                cx.notify();
                            });
                            clear_controlled_resize_proposal(
                                &columns_for_outside,
                                &widths_for_outside,
                                column_index,
                                cx,
                            );
                            if let Some(callback) = &resize_end_for_outside {
                                callback(&current, window, cx);
                            }
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        let editing = *keyboard.read(cx) == Some(column_index);
                        match key {
                            "enter" => {
                                if editing {
                                    let current = final_column_widths(
                                        &columns_for_keys,
                                        widths.read(cx),
                                        &measurements_for_keys,
                                        column_index,
                                    );
                                    keyboard.update(cx, |active, cx| {
                                        *active = None;
                                        cx.notify();
                                    });
                                    clear_controlled_resize_proposal(
                                        &columns_for_keys,
                                        &widths,
                                        column_index,
                                        cx,
                                    );
                                    if let Some(callback) = &resize_end_for_keys {
                                        callback(&current, window, cx);
                                    }
                                } else {
                                    clear_controlled_resize_proposal(
                                        &columns_for_keys,
                                        &widths,
                                        column_index,
                                        cx,
                                    );
                                    let current = resolved_column_widths(
                                        &columns_for_keys,
                                        widths.read(cx),
                                        &measurements_for_keys,
                                        None,
                                    );
                                    keyboard.update(cx, |active, cx| {
                                        *active = Some(column_index);
                                        cx.notify();
                                    });
                                    if let Some(callback) = &resize_start_for_keys {
                                        callback(&current, window, cx);
                                    }
                                }
                                cx.stop_propagation();
                            }
                            "escape" | "space" | "tab" if editing => {
                                let current = final_column_widths(
                                    &columns_for_keys,
                                    widths.read(cx),
                                    &measurements_for_keys,
                                    column_index,
                                );
                                keyboard.update(cx, |active, cx| {
                                    *active = None;
                                    cx.notify();
                                });
                                clear_controlled_resize_proposal(
                                    &columns_for_keys,
                                    &widths,
                                    column_index,
                                    cx,
                                );
                                if let Some(callback) = &resize_end_for_keys {
                                    callback(&current, window, cx);
                                }
                                cx.stop_propagation();
                            }
                            "right" | "up" | "left" | "down" if editing => {
                                let delta = if matches!(key, "right" | "up") {
                                    10.
                                } else {
                                    -10.
                                };
                                let mut proposed = start_width;
                                widths.update(cx, |values, cx| {
                                    if values.len() <= column_index {
                                        values.resize(column_index + 1, None);
                                    }
                                    let current = if controlled {
                                        start_width
                                    } else {
                                        values[column_index].unwrap_or(start_width)
                                    };
                                    let next = (f32::from(current) + delta)
                                        .floor()
                                        .min(max_width)
                                        .max(min_width);
                                    proposed = px(next);
                                    values[column_index] = Some(proposed);
                                    cx.notify();
                                });
                                if let Some(callback) = &resize_for_keys {
                                    let current = resolved_column_widths(
                                        &columns_for_keys,
                                        widths.read(cx),
                                        &measurements_for_keys,
                                        Some((column_index, proposed)),
                                    );
                                    callback(&current, window, cx);
                                }
                                cx.stop_propagation();
                            }
                            _ => {}
                        }
                    }),
            )
            .into_any_element()
    }

    /// The drag itself: the pointer can leave the table, so paint-time
    /// window listeners own the move and release until the drag ends.
    pub(super) fn column_resize_drag(
        &self,
        mut table: gpui::Stateful<gpui::Div>,
        dragging: gpui::Entity<Option<(usize, f32, f32)>>,
        resized: gpui::Entity<Vec<Option<Pixels>>>,
        resize_columns: std::sync::Arc<Vec<TableColumn>>,
        resize_measurements: std::sync::Arc<Vec<Option<Pixels>>>,
    ) -> gpui::Stateful<gpui::Div> {
        let held = dragging.clone();
        let held_up = dragging;
        let widths = resized;
        let widths_up = widths.clone();
        let columns_for_move = resize_columns.clone();
        let columns_for_up = resize_columns;
        let measurements_for_move = resize_measurements.clone();
        let measurements_for_up = resize_measurements;
        let resize_callback = self.on_resize.clone();
        let resize_end_callback = self.on_resize_end.clone();
        table = table.relative().child(
            gpui::canvas(
                |bounds, _, _| bounds,
                move |_, _, window, _| {
                    let held = held.clone();
                    let widths = widths.clone();
                    let columns_for_move = columns_for_move.clone();
                    let measurements_for_move = measurements_for_move.clone();
                    let resize_callback = resize_callback.clone();
                    window.on_mouse_event(
                        move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                            if phase != gpui::DispatchPhase::Capture
                                || event.pressed_button != Some(gpui::MouseButton::Left)
                            {
                                return;
                            }
                            let Some((column, from_x, from_w)) = *held.read(cx) else {
                                return;
                            };
                            let raw = (from_w + f32::from(event.position.x) - from_x).floor();
                            let min = columns_for_move[column]
                                .min_width
                                .map_or(DEFAULT_COLUMN_MIN_WIDTH, f32::from);
                            let max = columns_for_move[column]
                                .max_width
                                .map_or(f32::MAX, f32::from);
                            let proposed = px(raw.min(max).max(min));
                            widths.update(cx, |values, cx| {
                                if values.len() <= column {
                                    values.resize(column + 1, None);
                                }
                                values[column] = Some(proposed);
                                cx.notify();
                            });
                            if let Some(callback) = &resize_callback {
                                let current = resolved_column_widths(
                                    &columns_for_move,
                                    widths.read(cx),
                                    &measurements_for_move,
                                    Some((column, proposed)),
                                );
                                callback(&current, window, cx);
                            }
                        },
                    );

                    let held_up = held_up.clone();
                    let widths_up = widths_up.clone();
                    let columns_for_up = columns_for_up.clone();
                    let measurements_for_up = measurements_for_up.clone();
                    let resize_end_callback = resize_end_callback.clone();
                    window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, window, cx| {
                        if phase != gpui::DispatchPhase::Capture
                            || event.button != gpui::MouseButton::Left
                        {
                            return;
                        }
                        let drag = *held_up.read(cx);
                        if let Some((column, _, _)) = drag {
                            let current = final_column_widths(
                                &columns_for_up,
                                widths_up.read(cx),
                                &measurements_for_up,
                                column,
                            );
                            held_up.update(cx, |value, cx| {
                                *value = None;
                                cx.notify();
                            });
                            clear_controlled_resize_proposal(
                                &columns_for_up,
                                &widths_up,
                                column,
                                cx,
                            );
                            if let Some(callback) = &resize_end_callback {
                                callback(&current, window, cx);
                            }
                        }
                    });
                },
            )
            .absolute()
            .inset_0(),
        );
        table
    }

    /// v3 gives a table a roving row focus: the arrows walk it, Home and End
    /// jump, Page Up/Down page (PageUp leaves for the header), Enter
    /// activates the row, Space and `Mod+A` select, a tree row opens and
    /// closes, and typing jumps by typeahead -- the same resolver every list
    /// here uses, over the rows that exist.
    pub(super) fn row_keyboard(&self, mut wrapper: gpui::Div, keys: RowKeyboard<'_>) -> gpui::Div {
        let RowKeyboard {
            ctx,
            expanded_keys,
            header_focus,
            row_cursor,
            selectable_collection_keys,
            selection_own,
            selection_range,
            table_focus,
            tree_rows,
            typeahead_labels,
            typeahead,
            virtual_list_state,
            virtual_row_heights,
            virtual_scroll_now,
            virtual_text_value,
            virtual_typeahead_indices,
        } = keys;
        let stops: Vec<usize> = ctx
            .row_keys
            .iter()
            .enumerate()
            .filter_map(|(index, key)| (!self.disabled_keys.contains(key)).then_some(index))
            .collect();
        let keys = ctx.row_keys.clone();
        if keys.is_empty() {
            return wrapper;
        }
        let mode = self.selection_mode;
        let selection_behavior = self.selection_behavior;
        let fixed_virtual = self.row_height.is_some() && self.virtual_rows.is_some();
        let fixed_scroll = virtual_scroll_now.clone();
        let variable_scroll = virtual_list_state.clone();
        let typeahead_navigation = std::rc::Rc::new(TableTypeaheadNavigation {
            state: typeahead,
            labels: typeahead_labels,
            virtual_indices: virtual_typeahead_indices,
            virtual_text: virtual_text_value,
            stops: stops.clone(),
            keys: keys.clone(),
            cursor: row_cursor.clone(),
            fixed_virtual,
            fixed_scroll: fixed_scroll.clone(),
            variable_scroll: variable_scroll.clone(),
        });
        let capture_typeahead = typeahead_navigation.clone();
        let capture_typeahead_up = typeahead_navigation.clone();
        let capture_focus = table_focus.clone();
        let capture_focus_up = table_focus.clone();
        wrapper = wrapper.capture_key_down(move |event, window, cx| {
            if !capture_focus.contains_focused(window, cx) {
                return;
            }
            let key_name = event.keystroke.key.as_str();
            let typed = event.keystroke.key_char.as_deref().unwrap_or(key_name);
            let modifiers = &event.keystroke.modifiers;
            let now = web_time::Instant::now();
            let is_space = key_name == "space" || typed == " ";
            if is_space
                && capture_typeahead.state.read(cx).is_active(now)
                && !modifiers.control
                && !modifiers.platform
                && !modifiers.alt
            {
                cx.stop_propagation();
                capture_typeahead.push(" ", now, false, cx);
            }
        });
        wrapper = wrapper.capture_key_up(move |event, window, cx| {
            if !capture_focus_up.contains_focused(window, cx) {
                return;
            }
            let key_name = event.keystroke.key.as_str();
            let typed = event.keystroke.key_char.as_deref().unwrap_or(key_name);
            let modifiers = &event.keystroke.modifiers;
            let is_space = key_name == "space" || typed == " ";
            if is_space
                && capture_typeahead_up
                    .state
                    .read(cx)
                    .is_active(web_time::Instant::now())
                && !modifiers.control
                && !modifiers.platform
                && !modifiers.alt
            {
                cx.stop_propagation();
            }
        });
        let nav = RowKeyNav {
            stops,
            held: row_cursor,
            keys,
            table_focus,
            typeahead: typeahead_navigation,
            on_row_click: self.on_row_click.clone(),
            selection: self.on_selection_change.clone(),
            selection_own,
            selection_range,
            selected_now: self.selected_keys.clone(),
            selectable_collection_keys,
            mode,
            selection_behavior,
            disallow_empty_selection: self.disallow_empty_selection,
            // React Aria's collection hook defaults `selectOnFocus` to true
            // for `selectionBehavior="replace"`.
            select_on_focus: selection_behavior == SelectionBehavior::Replace
                && mode != SelectionMode::None,
            plain_rows: self.virtual_rows.is_none(),
            fixed_virtual,
            // Pinned `TableKeyboardDelegate` pages by one visible rectangle, so
            // the step reads the virtual body's own laid-out viewport -- the
            // uniform handle's `viewport_bounds()` -- and not the configured
            // `max_h` cap: a bounded parent (or a resized window) shows fewer
            // rows than the cap allows. A zero viewport answers nothing, which
            // the shared resolver turns into no movement.
            fixed_row_height: self.row_height.filter(|_| fixed_virtual),
            fixed_scroll,
            variable_scroll,
            variable_heights: virtual_row_heights.clone(),
            variable_estimate: self.estimated_row_height,
            expanded: expanded_keys,
            on_expanded: self.on_expanded_change.clone(),
            tree_rows,
            // The header PageUp hands the focus to. Cloned out because the
            // handler outlives this frame's `header_focus`.
            page_up_header: header_focus.first().cloned(),
            headers: header_focus,
        };
        wrapper.on_key_down(move |event, window, cx| nav.key_down(event, window, cx))
    }

    /// Fills `.table__body`: a uniform [`VirtualList`](crate::VirtualList) for fixed-height virtual rows, a
    /// measured [`VirtualList`](crate::VirtualList) for `estimatedRowHeight`, or every flattened
    /// plain row.
    pub(super) fn body_rows(
        &mut self,
        mut body: gpui::Stateful<gpui::Div>,
        rows_in: BodyRows<'_>,
        window: &Window,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let BodyRows {
            base_id,
            table_id,
            ctx,
            flat,
            row_count,
            virtual_projection,
            virtual_list_state,
            virtual_row_heights,
            virtual_scroll_now,
        } = rows_in;
        // `estimatedRowHeight` takes the variable-height path: gpui's `list`
        // measures each row it builds, and its state is intrusive, so it lives in
        // the window's keyed store and resets when the count changes.
        if let (Some(row_height), Some((_, _, _, factory))) =
            (self.row_height, self.virtual_rows.clone())
        {
            // The body scrolls inside a uniform `VirtualList`, which asks for the rows the
            // viewport shows and no others. A fixed height caps the roomy-window
            // body at the configured value, so an unbounded (natural-height)
            // page parent sizes the whole table to header + cap + padding
            // instead of the rows' full natural height; `min_h_0` lets that
            // fixed height shrink as a flex item with a bounded parent, handing
            // the virtual body its real viewport. (`Infer` + `max_h` caps the
            // list's own bounds but reports the full natural height upward, so
            // the outer table stretches white past the shown rows.)
            let height = self.max_h.unwrap_or(px(400.));
            let rows = ctx.clone();
            let projection = virtual_projection;
            // The headless probe name for the virtual viewport's bounds.
            let rows_selector = format!("{table_id}-virtual-rows");
            let handle = virtual_scroll_now;
            if handle.item_count() != row_count {
                handle.splice(0..handle.item_count(), row_count);
            }
            body = body.child(
                crate::VirtualList::new(
                    element_id::scoped(base_id, "virtual-rows"),
                    handle,
                    move |i, _window, cx| {
                        let (source_index, key, metadata) = &projection[i];
                        let row_data = factory(*source_index);
                        rows.row(
                            i,
                            row_data,
                            TreePosition {
                                depth: metadata.depth,
                                has_children: metadata.has_children,
                                key,
                            },
                            Some(row_height),
                            _window,
                            cx,
                        )
                    },
                )
                .height(height)
                .debug_selector(rows_selector)
                // The horizontal scroller owns x even without frozen
                // columns. GPUI otherwise maps a pure x wheel to y as well.
                .restrict_scroll_to_axis(),
            );
        } else if let (Some(state), Some((_, _, _, factory))) =
            (virtual_list_state, self.virtual_rows.clone())
        {
            let height = self.max_h.unwrap_or(px(400.));
            let rows = ctx.clone();
            let projection = virtual_projection;
            let estimate = self
                .estimated_row_height
                .expect("measured list needs an estimate");
            let last_width = state.viewport_bounds().size.width;
            let loader_height = self.loader_height.unwrap_or(estimate);
            let mut loader = self.is_pending.then(|| {
                self.pending_row(
                    base_id,
                    cx.colors().muted,
                    crate::i18n::ui_string(crate::i18n::UiString::LoadingMore, cx),
                )
                .h(loader_height)
                .into_any_element()
            });
            let measured_heights =
                virtual_row_heights.expect("estimated row height creates a measurement store");
            body = body.child(
                crate::VirtualList::new(
                    element_id::scoped(base_id, "variable-rows"),
                    &crate::VirtualListHandle::from_list_state(state.clone()),
                    move |i, _window, cx| {
                        if i == row_count {
                            return loader.take().unwrap_or_else(|| {
                                gpui::div().h(loader_height).into_any_element()
                            });
                        }
                        let (source_index, key, metadata) = &projection[i];
                        let row_data = factory(*source_index);
                        let row = rows.row(
                            i,
                            row_data,
                            TreePosition {
                                depth: metadata.depth,
                                has_children: metadata.has_children,
                                key,
                            },
                            None,
                            _window,
                            cx,
                        );
                        let measured = measured_heights.clone();
                        gpui::div()
                            .relative()
                            .w_full()
                            .child(row)
                            .child(
                                gpui::canvas(
                                    move |bounds: gpui::Bounds<Pixels>, _, cx| {
                                        measured.update(cx, |(_, heights), cx| {
                                            if heights.get(i).copied().flatten()
                                                != Some(bounds.size.height)
                                            {
                                                heights[i] = Some(bounds.size.height);
                                                cx.notify();
                                            }
                                        });
                                        bounds
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            )
                            .into_any_element()
                    },
                )
                .height(height),
            );
            // GPUI 0.3.0 clears all item height hints at first prepaint
            // and on width changes. Seed them afterwards, or the first
            // large wheel gesture can only reach the end of the overdraw.
            body = body.child(
                gpui::canvas(
                    move |_, window, _| {
                        if state.viewport_bounds().size.width != last_width {
                            state.clone().with_uniform_item_height(estimate);
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute(),
            );
        } else {
            for (i, (row_data, depth, has_children, tree_key, _)) in flat.into_iter().enumerate() {
                body = body.child(ctx.row(
                    i,
                    row_data,
                    TreePosition {
                        depth,
                        has_children,
                        key: &tree_key,
                    },
                    None,
                    window,
                    cx,
                ));
            }
        }

        body
    }

    /// The load-more sentinel: a 1px canvas that reports `onLoadMore` when
    /// the end of the collection nears the viewport, and the pending row
    /// (`.table__load-more-content`) while `is_pending`.
    pub(super) fn load_more(
        &mut self,
        mut table: gpui::Stateful<gpui::Div>,
        load_more: LoadMore<'_>,
    ) -> gpui::Stateful<gpui::Div> {
        let LoadMore {
            base_id,
            state,
            collection: load_more_collection,
            virtual_scroll,
            variable_scroll,
            muted,
            loading_text,
        } = load_more;
        let measured = variable_scroll.is_some();
        if let Some(cb) = self.on_load_more.clone() {
            let scroll_offset = self.load_more_offset;
            table = table.child(
                gpui::canvas(
                    move |bounds, window, cx| {
                        // Plain rows place this canvas at the real content
                        // end, so ancestor masks provide its viewport
                        // intersection. Virtual rows keep that end inside
                        // their own scroll state instead.
                        let mask = window.content_mask().bounds;
                        let in_view = bounds.right() >= mask.left()
                            && bounds.left() <= mask.right()
                            && bounds.bottom() >= mask.top()
                            && bounds.top() <= mask.bottom() + mask.size.height * scroll_offset;
                        let virtual_end_is_near = if let Some(handle) = &virtual_scroll {
                            // The uniform body knows its tail exactly: the
                            // row count times the measured row, less the
                            // scroll offset and the viewport.
                            let viewport_height = handle.viewport_bounds().size.height;
                            handle.remaining_below().is_some_and(|remaining| {
                                remaining <= viewport_height * scroll_offset
                            })
                        } else if let Some((state, count, estimate)) = &variable_scroll {
                            let viewport = state.viewport_bounds();
                            let viewport_height = viewport.size.height;
                            let top = state.logical_scroll_top();
                            // Unmeasured ListState rows have zero height,
                            // so project the unseen tail from the caller's
                            // layout estimate instead.
                            let remaining = *estimate * count.saturating_sub(top.item_ix)
                                - top.offset_in_item
                                - viewport_height;
                            let margin = viewport_height * scroll_offset;
                            let measured_end_is_near = *count == 0
                                || state.bounds_for_item(count.saturating_sub(1)).is_some_and(
                                    |bounds| bounds.bottom() <= viewport.bottom() + margin,
                                );
                            measured_end_is_near || (scroll_offset > 0. && remaining <= margin)
                        } else {
                            true
                        };
                        let visible = if virtual_scroll.is_some() || variable_scroll.is_some() {
                            virtual_end_is_near
                        } else {
                            in_view
                        };
                        let previous = state.read(cx).clone();
                        let collection_changed = previous
                            .1
                            .as_ref()
                            .is_none_or(|identity| identity != &load_more_collection);
                        let should_load = visible && (!previous.0 || collection_changed);
                        if previous.0 != visible || should_load {
                            state.update(cx, |value, cx| {
                                value.0 = visible;
                                if should_load {
                                    value.1 = Some(load_more_collection.clone());
                                }
                                cx.notify();
                            });
                        }
                        if should_load {
                            cb(window, cx);
                        }
                    },
                    |_, _, _, _| {},
                )
                .size(px(1.))
                .when(measured, |probe| probe.absolute())
                .flex_shrink_0(),
            );
        }

        if self.is_pending && !measured {
            table = table.child(self.pending_row(base_id, muted, loading_text));
        }
        table
    }

    pub(super) fn pending_row(
        &mut self,
        base_id: &gpui::ElementId,
        muted: gpui::Hsla,
        loading_text: SharedString,
    ) -> gpui::Stateful<gpui::Div> {
        let mut sentinel = gpui::div()
            .id(element_id::scoped(base_id, "load-more"))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .w_full()
            // `.table__load-more-content` is `gap-2 py-2`; `loaderHeight`
            // fixes the row's height instead when the caller sets it.
            .py(px(8.))
            .when_some(self.loader_height, |el, h| el.h(h))
            .text_size(px(13.))
            .text_color(muted);
        if let Some(content) = self.load_more_content.take() {
            sentinel = sentinel.child(content);
        } else {
            sentinel = sentinel
                .child(
                    crate::spinner::Spinner::new(element_id::scoped(base_id, "load-spinner"))
                        .size(herogpui_core::Size::Sm),
                )
                .child(loading_text);
        }
        sentinel
    }

    /// Which of the row run's edges coincide with a curved edge of the box
    /// that clips it. A virtual body only meets its box at an edge it is
    /// actually scrolled to; an unresolved scroll state answers "no", which
    /// keeps a square fill rather than a wrongly rounded one.
    pub(super) fn row_edge_rounding(
        &self,
        secondary: bool,
        virtual_scroll_now: &crate::VirtualListHandle,
        virtual_list_state: Option<&gpui::ListState>,
        cx: &App,
    ) -> (Option<Pixels>, Option<Pixels>) {
        let (touches_top, touches_bottom) =
            if self.row_height.is_some() && self.virtual_rows.is_some() {
                // A list that does not scroll at all answers "at the end":
                // every row is on screen.
                (
                    virtual_scroll_now.is_scrolled_to_top(),
                    virtual_scroll_now.is_scrolled_to_end(),
                )
            } else if let Some(state) = virtual_list_state {
                let handle = crate::VirtualListHandle::from_list_state(state.clone());
                (handle.is_scrolled_to_top(), handle.is_scrolled_to_end())
            } else {
                // Plain rows have no scroller of their own, so the run's
                // edges are the box's edges.
                (true, true)
            };
        edge_corner_rounding(
            secondary,
            self.footer.is_some(),
            touches_top,
            touches_bottom,
            cx.layout().radius_2xl().min(px(32.)),
            self.radius
                .unwrap_or_else(|| crate::util::container_radius(cx)),
        )
    }
}
