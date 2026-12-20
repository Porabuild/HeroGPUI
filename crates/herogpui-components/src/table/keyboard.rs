use super::render::*;
use super::rows::*;
use super::*;

/// Each column's `(min, max)` resize bounds, in pixels.
pub(super) fn column_resize_limits(columns: &[TableColumn]) -> Vec<(f32, f32)> {
    columns
        .iter()
        .map(|column| {
            (
                column.min_width.map_or(DEFAULT_COLUMN_MIN_WIDTH, f32::from),
                column.max_width.map_or(f32::MAX, f32::from),
            )
        })
        .collect()
}

/// The width each column renders at: a controlled width, else the width a
/// resize left it at, else its default — clamped to its resize bounds when it
/// resizes. `None` is a flexible track.
pub(super) fn effective_column_widths(
    columns: &[TableColumn],
    resized_now: &[Option<Pixels>],
    resize_limits: &[(f32, f32)],
) -> Vec<Option<Pixels>> {
    columns
        .iter()
        .enumerate()
        .map(|(column_index, column)| {
            let width = column.width.or_else(|| {
                resized_now
                    .get(column_index)
                    .copied()
                    .flatten()
                    .or(column.default_width)
            });
            if column.allows_resizing {
                let (min, max) = resize_limits[column_index];
                width.map(|width| px(f32::from(width).floor().min(max).max(min)))
            } else {
                width
            }
        })
        .collect()
}

/// The `(min, max)` track bounds each column's header and body cells share;
/// see the comment at its call site in `Table::render`.
pub(super) fn layout_width_bounds(
    columns: &[TableColumn],
    measured_widths_now: &[Option<Pixels>],
    effective_widths: &[Option<Pixels>],
    resize_limits: &[(f32, f32)],
) -> Vec<(Option<Pixels>, Option<Pixels>)> {
    columns
        .iter()
        .enumerate()
        .map(|(column_index, column)| {
            let measured = measured_widths_now.get(column_index).copied().flatten();
            if column.allows_resizing {
                if effective_widths[column_index].is_some() {
                    (None, None)
                } else {
                    // resize_width_probe records the allocated width for the
                    // next drag, not an intrinsic minimum. Using that as the
                    // floor prevents shrinkage after a viewport resize.
                    (Some(px(resize_limits[column_index].0)), column.max_width)
                }
            } else {
                let min = match (column.min_width, measured) {
                    (Some(configured), Some(content)) => {
                        Some(px(f32::from(configured).max(f32::from(content))))
                    }
                    (Some(configured), None) => Some(configured),
                    (None, Some(content)) => Some(content),
                    (None, None) => None,
                };
                (min, column.max_width)
            }
        })
        .collect()
}

/// The per-render column state every header cell reads; see
/// [`Table::column_header_cell`].
#[derive(Clone, Copy)]
pub(super) struct HeaderParts<'a> {
    pub(super) base_id: &'a gpui::ElementId,
    pub(super) colors: &'a herogpui_theme::ThemeColors,
    pub(super) secondary: bool,
    pub(super) selectable: bool,
    pub(super) virtualized: bool,
    pub(super) is_tree: bool,
    pub(super) effective_widths: &'a [Option<Pixels>],
    pub(super) layout_width_bounds: &'a [(Option<Pixels>, Option<Pixels>)],
    pub(super) measured_widths: &'a gpui::Entity<Vec<Option<Pixels>>>,
    pub(super) measured_widths_now: &'a [Option<Pixels>],
    pub(super) header_focus: &'a [gpui::FocusHandle],
    pub(super) header_focused: &'a [bool],
    pub(super) resize_focus: &'a [Option<gpui::FocusHandle>],
    pub(super) resize_focused: &'a [bool],
    pub(super) resized: &'a gpui::Entity<Vec<Option<Pixels>>>,
    pub(super) dragging: &'a gpui::Entity<Option<(usize, f32, f32)>>,
    pub(super) drag_now: Option<(usize, f32, f32)>,
    pub(super) keyboard_resizing: &'a gpui::Entity<Option<usize>>,
    pub(super) keyboard_resize_now: Option<usize>,
    pub(super) resize_limits: &'a [(f32, f32)],
    pub(super) resize_columns: &'a std::sync::Arc<Vec<TableColumn>>,
    pub(super) resize_measurements: &'a std::sync::Arc<Vec<Option<Pixels>>>,
    pub(super) frozen: Option<&'a FrozenColumns>,
    pub(super) header_text_size: Option<Pixels>,
    pub(super) header_bg: Option<gpui::Hsla>,
    pub(super) separator_color: Option<gpui::Hsla>,
}

/// One plain body row after flattening: the row, its depth, whether it has
/// children, its key and its parent's key.
pub(super) type FlatRow = (TableRow, usize, bool, SharedString, Option<SharedString>);

/// Depth-first, and only through the parents that are open: a nested row is
/// not rendered at all until its parent is expanded.
pub(super) fn flatten_rows(
    rows: Vec<TableRow>,
    depth: usize,
    path: &str,
    parent: Option<&SharedString>,
    expanded: &[SharedString],
    out: &mut Vec<FlatRow>,
) {
    for (index, mut row) in rows.into_iter().enumerate() {
        let key = match &row.key {
            Some(k) => k.clone(),
            None if path.is_empty() => SharedString::from(index.to_string()),
            None => SharedString::from(format!("{path}-{index}")),
        };
        let children = std::mem::take(&mut row.children);
        let has_children = !children.is_empty();
        let is_open = expanded.contains(&key);
        out.push((row, depth, has_children, key.clone(), parent.cloned()));
        if has_children && is_open {
            flatten_rows(children, depth + 1, key.as_ref(), Some(&key), expanded, out);
        }
    }
}

/// What [`Table::row_keyboard`] reads from the rest of the render.
pub(super) struct RowKeyboard<'a> {
    pub(super) ctx: &'a RowCtx,
    pub(super) expanded_keys: std::rc::Rc<Vec<SharedString>>,
    pub(super) header_focus: Vec<gpui::FocusHandle>,
    pub(super) row_cursor: gpui::Entity<Option<SharedString>>,
    pub(super) selectable_collection_keys: Option<std::sync::Arc<Vec<SharedString>>>,
    pub(super) selection_own: Option<gpui::Entity<Vec<SharedString>>>,
    pub(super) selection_range: gpui::Entity<TableSelectionRange>,
    pub(super) table_focus: gpui::FocusHandle,
    pub(super) tree_rows: Vec<(bool, Option<SharedString>)>,
    pub(super) typeahead_labels: Vec<String>,
    pub(super) typeahead: gpui::Entity<TableTypeahead>,
    pub(super) virtual_list_state: &'a Option<gpui::ListState>,
    pub(super) virtual_row_heights:
        &'a Option<gpui::Entity<(Vec<SharedString>, Vec<Option<Pixels>>)>>,
    pub(super) virtual_scroll_now: &'a crate::VirtualListHandle,
    pub(super) virtual_text_value: Option<VirtualRowText>,
    pub(super) virtual_typeahead_indices: Option<Vec<usize>>,
}

/// What [`Table::body_rows`] reads from the rest of the render.
pub(super) struct BodyRows<'a> {
    pub(super) base_id: &'a gpui::ElementId,
    pub(super) table_id: &'a SharedString,
    pub(super) ctx: &'a std::rc::Rc<RowCtx>,
    pub(super) flat: Vec<FlatRow>,
    pub(super) row_count: usize,
    pub(super) virtual_projection: std::sync::Arc<Vec<(usize, SharedString, VirtualTreeMetadata)>>,
    pub(super) virtual_list_state: Option<gpui::ListState>,
    pub(super) virtual_row_heights: Option<gpui::Entity<(Vec<SharedString>, Vec<Option<Pixels>>)>>,
    pub(super) virtual_scroll_now: &'a crate::VirtualListHandle,
}

/// What [`Table::load_more`] reads from the rest of the render.
pub(super) struct LoadMore<'a> {
    pub(super) base_id: &'a gpui::ElementId,
    pub(super) state: gpui::Entity<(bool, Option<LoadMoreCollection>)>,
    pub(super) collection: LoadMoreCollection,
    pub(super) virtual_scroll: Option<crate::VirtualListHandle>,
    pub(super) variable_scroll: Option<(gpui::ListState, usize, Pixels)>,
    pub(super) muted: gpui::Hsla,
    /// The pending row's text, resolved through the i18n catalogue.
    pub(super) loading_text: SharedString,
}

/// Everything the body's bubbling key handler reads, moved out of the render
/// because the handler outlives the frame. See [`Table::row_keyboard`].
pub(super) struct RowKeyNav {
    /// The enabled rows' positions: the stops the cursor may rest on.
    pub(super) stops: Vec<usize>,
    /// The row cursor.
    pub(super) held: gpui::Entity<Option<SharedString>>,
    pub(super) keys: Vec<SharedString>,
    pub(super) table_focus: gpui::FocusHandle,
    pub(super) typeahead: std::rc::Rc<TableTypeaheadNavigation>,
    pub(super) on_row_click: Option<OnRowClick>,
    pub(super) selection: Option<OnSelectionChange>,
    pub(super) selection_own: Option<gpui::Entity<Vec<SharedString>>>,
    pub(super) selection_range: gpui::Entity<TableSelectionRange>,
    pub(super) selected_now: Vec<SharedString>,
    pub(super) selectable_collection_keys: Option<std::sync::Arc<Vec<SharedString>>>,
    pub(super) mode: SelectionMode,
    pub(super) selection_behavior: SelectionBehavior,
    pub(super) disallow_empty_selection: bool,
    pub(super) select_on_focus: bool,
    pub(super) plain_rows: bool,
    pub(super) fixed_virtual: bool,
    pub(super) fixed_row_height: Option<Pixels>,
    pub(super) fixed_scroll: crate::VirtualListHandle,
    pub(super) variable_scroll: Option<gpui::ListState>,
    pub(super) variable_heights: Option<gpui::Entity<(Vec<SharedString>, Vec<Option<Pixels>>)>>,
    pub(super) variable_estimate: Option<Pixels>,
    pub(super) expanded: std::rc::Rc<Vec<SharedString>>,
    pub(super) on_expanded: Option<OnExpandedChange>,
    pub(super) tree_rows: Vec<(bool, Option<SharedString>)>,
    pub(super) page_up_header: Option<gpui::FocusHandle>,
    pub(super) headers: Vec<gpui::FocusHandle>,
}

impl RowKeyNav {
    /// The body's bubbling key handler.
    pub(super) fn key_down(&self, event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut App) {
        if !self.table_focus.contains_focused(window, cx) {
            return;
        }
        let stops = &self.stops;
        let keys = &self.keys;
        let from = self
            .held
            .read(cx)
            .as_ref()
            .and_then(|key| keys.iter().position(|row| row == key))
            .filter(|index| stops.contains(index));
        // Pinned React Aria `useTableRow`: horizontal keys belong
        // to the focused tree row before the list resolver sees
        // them. Right opens; Left closes or returns to the parent.
        let key_name = event.keystroke.key.as_str();
        let typed = event.keystroke.key_char.as_deref().unwrap_or(key_name);
        let modifiers = &event.keystroke.modifiers;
        let is_mac = cx.platform_info().is_mac();
        let now = web_time::Instant::now();
        let is_space = key_name == "space" || typed == " ";
        let is_character = {
            let mut chars = key_name.chars();
            chars.next().is_some() && chars.next().is_none() && !is_space
        };
        let is_typeahead =
            is_character && !modifiers.control && !modifiers.platform && !modifiers.alt;
        if is_typeahead {
            if self.typeahead.push(typed, now, true, cx) {
                cx.stop_propagation();
            }
            return;
        }
        // Pinned React Aria 3.51 `useSelectableCollection` binds
        // `Mod+A` -- the platform Mod, Control here -- to
        // `selectAll`, and only when the selection mode is
        // multiple. The shortcut matches its modifiers exactly,
        // so any extra modifier lets the event fall through.
        if key_name == "a"
            && event.keystroke.modifiers.secondary(cx)
            && !event.keystroke.modifiers.shift
            && !event.keystroke.modifiers.alt
            && !event.keystroke.modifiers.function
            && if is_mac {
                !event.keystroke.modifiers.control
            } else {
                !event.keystroke.modifiers.platform
            }
            && self.mode == SelectionMode::Multiple
        {
            self.select_all(window, cx);
            cx.stop_propagation();
            return;
        }
        // Other collection keys belong only to the body's roving
        // focus stop. A nested cell action must keep its own Enter
        // and Space handling even though Mod+A bubbles to the root.
        // Pinned TableKeyboardDelegate crosses header<->body in
        // both plain and virtual tables: Down/PageDown from a
        // focused header enters the body.
        if self.headers.iter().any(|header| header.is_focused(window)) {
            self.enter_from_header(key_name, window, cx);
            return;
        }
        if !self.table_focus.is_focused(window) {
            return;
        }
        if key_name == "escape"
            && self.mode != SelectionMode::None
            && !self.disallow_empty_selection
            && !self.selected_now.is_empty()
        {
            self.commit(&[], window, cx);
            self.selection_range.update(cx, |range, _| {
                *range = TableSelectionRange::default();
            });
            cx.stop_propagation();
            return;
        }
        if let Some(index) = from {
            if self.tree_key(index, key_name, window, cx) {
                return;
            }
        }
        let (fixed_page_move, variable_page_move) = self.page_moves(from, key_name, cx);
        let is_variable_page = fixed_page_move.is_none() && variable_page_move.is_some();
        if self.page_up_to_header(
            from,
            key_name,
            fixed_page_move,
            variable_page_move,
            window,
            cx,
        ) {
            return;
        }
        let plain_page_move = from
            .filter(|_| self.plain_rows)
            .and_then(|_| match key_name {
                "pagedown" => stops.last().copied(),
                _ => None,
            });
        let page_move = fixed_page_move
            .or(variable_page_move)
            .or(plain_page_move)
            .filter(|next| Some(*next) != from);
        // The pinned registrations install no Home/End handler
        // for an unregistered chord -- Cmd- or Ctrl-bearing on
        // macOS, Alt- or platform-bearing elsewhere -- so the
        // whole event stays inert: no focus move, no selection,
        // no preventDefault, and no first-press settle either.
        if matches!(key_name, "home" | "end") && !home_end_registered(*modifiers, is_mac) {
            return;
        }
        let initial_home_end_extends = shift_home_end_extends("home", modifiers.control, is_mac);
        let initial_shift_settle = from.is_none()
            && modifiers.shift
            && (key_name == "up"
                || (matches!(key_name, "home" | "end") && !initial_home_end_extends)
                || (key_name == "down" && stops.len() < 2));
        let navigation = if from.is_none() && modifiers.shift && key_name == "down" {
            stops
                .get(1)
                .or_else(|| stops.first())
                .copied()
                .map_or(crate::list_nav::Move::Ignore, crate::list_nav::Move::To)
        } else if initial_shift_settle {
            (if key_name == "end" {
                stops.last()
            } else {
                stops.first()
            })
            .copied()
            .map_or(crate::list_nav::Move::Ignore, crate::list_nav::Move::To)
        } else {
            page_move.map_or_else(
                || crate::list_nav::resolve(stops, from, key_name, false),
                crate::list_nav::Move::To,
            )
        };
        match navigation {
            crate::list_nav::Move::To(next) => {
                self.move_cursor(
                    TableCursorMove {
                        next,
                        from,
                        key_name,
                        modifiers: *modifiers,
                        initial_shift_settle,
                        is_variable_page,
                    },
                    window,
                    cx,
                );
            }
            crate::list_nav::Move::Activate => {
                let Some(index) = from else { return };
                self.activate(index, event, *modifiers, window, cx);
            }
            crate::list_nav::Move::Ignore => {}
        }
    }

    /// Writes a new selection to the uncontrolled store and reports it.
    pub(super) fn commit(&self, next: &[SharedString], window: &mut Window, cx: &mut App) {
        if let Some(held) = &self.selection_own {
            held.update(cx, |value, cx| {
                *value = next.to_vec();
                cx.notify();
            });
        }
        if let Some(cb) = &self.selection {
            cb(next, window, cx);
        }
    }

    pub(super) fn selectable_keys(&self) -> &[SharedString] {
        self.selectable_collection_keys
            .as_ref()
            .expect("multiple Tables have selectable keys")
            .as_slice()
    }

    /// `Mod+A` on a multiple selection.
    pub(super) fn select_all(&self, window: &mut Window, cx: &mut App) {
        let selectable_collection_keys = self
            .selectable_collection_keys
            .as_ref()
            .expect("multiple Tables have selectable keys");
        let selectable_collection_keys = selectable_collection_keys.clone();
        let selectable_collection_keys = selectable_collection_keys.as_slice();
        let (all_selected, _) = select_all_flags(selectable_collection_keys, &self.selected_now);
        let materializes_all = same_selection(selectable_collection_keys, &self.selected_now);
        let already_all =
            all_selected || (self.selection_range.read(cx).is_all && materializes_all);
        // Pinned React Stately's `selectAll` is idempotent once
        // the whole selectable collection is already selected.
        if !already_all {
            let next = selectable_collection_keys.to_vec();
            self.commit(&next, window, cx);
            self.selection_range.update(cx, |range, _| {
                *range = TableSelectionRange {
                    is_all: true,
                    ..TableSelectionRange::default()
                };
            });
        }
    }

    /// Down/PageDown from a focused column header enters the body.
    pub(super) fn enter_from_header(&self, key_name: &str, window: &mut Window, cx: &mut App) {
        let next = match key_name {
            "down" => self.stops.first(),
            "pagedown" => self.stops.last(),
            _ => None,
        };
        if let Some(next) = next {
            self.held.update(cx, |value, cx| {
                *value = Some(self.keys[*next].clone());
                cx.notify();
            });
            window.focus(&self.table_focus, cx);
            crate::util::set_focus_visible(true, cx);
            cx.stop_propagation();
        }
    }

    /// A tree row's Right and Left. Returns whether the key was consumed.
    pub(super) fn tree_key(
        &self,
        index: usize,
        key_name: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let keys = &self.keys;
        let expanded = &self.expanded;
        let focused_key = &keys[index];
        let Some((has_children, parent)) = self.tree_rows.get(index) else {
            return false;
        };
        if key_name == "right" && *has_children && !expanded.contains(focused_key) {
            if let Some(cb) = &self.on_expanded {
                let mut next = expanded.as_ref().clone();
                next.push(focused_key.clone());
                cb(&next, window, cx);
            }
            crate::util::set_focus_visible(true, cx);
            cx.stop_propagation();
            return true;
        } else if key_name == "left" {
            if *has_children && expanded.contains(focused_key) {
                if let Some(cb) = &self.on_expanded {
                    let mut next = expanded.as_ref().clone();
                    next.retain(|key| key != focused_key);
                    cb(&next, window, cx);
                }
                crate::util::set_focus_visible(true, cx);
                cx.stop_propagation();
                return true;
            } else if let Some(parent) = parent {
                if let Some(parent_index) = keys.iter().position(|key| key == parent) {
                    self.held.update(cx, |value, cx| {
                        *value = Some(parent.clone());
                        cx.notify();
                    });
                    if self.fixed_virtual {
                        self.fixed_scroll
                            .scroll_to_item(parent_index, crate::VirtualListScroll::Center);
                    } else if let Some(state) = &self.variable_scroll {
                        state.scroll_to(gpui::ListOffset {
                            item_ix: parent_index,
                            offset_in_item: px(0.),
                        });
                    }
                    crate::util::set_focus_visible(true, cx);
                    cx.stop_propagation();
                    return true;
                }
            }
        }
        false
    }

    /// The virtual bodies' PageUp/PageDown targets, by one viewport: the
    /// uniform body's `(fixed)` and the measured body's `(variable)`.
    pub(super) fn page_moves(
        &self,
        from: Option<usize>,
        key_name: &str,
        cx: &App,
    ) -> (Option<usize>, Option<usize>) {
        let stops = &self.stops;
        let keys = &self.keys;
        let page_by_step = |from: usize, step: usize| match key_name {
            "pagedown" => {
                let boundary = from.saturating_add(step).min(keys.len() - 1);
                stops
                    .iter()
                    .copied()
                    .find(|stop| *stop >= boundary)
                    .or_else(|| stops.last().copied())
            }
            "pageup" => {
                let boundary = from.saturating_sub(step);
                stops
                    .iter()
                    .rev()
                    .copied()
                    .find(|stop| *stop <= boundary)
                    .or_else(|| stops.first().copied())
            }
            _ => None,
        };
        let fixed_page_move = from.and_then(|from| {
            let row_height = self.fixed_row_height?;
            let viewport_height = f32::from(self.fixed_scroll.viewport_bounds().size.height);
            if viewport_height <= 0. {
                return None;
            }
            let step =
                ((viewport_height / f32::from(row_height)).ceil() as usize).saturating_sub(1);
            page_by_step(from, step)
        });
        let variable_page_move = from.and_then(|from| {
            let viewport_height = self.variable_scroll.as_ref()?.viewport_bounds().size.height;
            let heights = self.variable_heights.as_ref()?.read(cx);
            let estimate = self.variable_estimate?;
            let height_at =
                |index: usize| heights.1.get(index).copied().flatten().unwrap_or(estimate);
            let mut distance = height_at(from);
            let mut target = from;
            match key_name {
                "pagedown" => {
                    if distance >= viewport_height {
                        return Some(target);
                    }
                    for next in stops.iter().copied().filter(|next| *next > from) {
                        for index in target + 1..=next {
                            distance += height_at(index);
                        }
                        target = next;
                        if distance >= viewport_height {
                            break;
                        }
                    }
                    Some(target)
                }
                "pageup" => {
                    if distance >= viewport_height {
                        return Some(target);
                    }
                    for previous in stops
                        .iter()
                        .rev()
                        .copied()
                        .filter(|previous| *previous < from)
                    {
                        for index in previous..target {
                            distance += height_at(index);
                        }
                        target = previous;
                        if distance >= viewport_height {
                            break;
                        }
                    }
                    Some(target)
                }
                _ => None,
            }
        });
        (fixed_page_move, variable_page_move)
    }

    /// PageUp out of the body into the first column header. Returns whether
    /// the focus left.
    pub(super) fn page_up_to_header(
        &self,
        from: Option<usize>,
        key_name: &str,
        fixed_page_move: Option<usize>,
        variable_page_move: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        // Pinned TableKeyboardDelegate sends PageDown to the last
        // enabled row, and PageUp out of the body entirely, into
        // the first column header. The header is focusable whether
        // or not it sorts, so this leaves the body rather than
        // stopping at its first row. Virtual tables page by
        // viewport first; only when the upward page move has
        // nowhere to go (the cursor is already the first enabled
        // stop, or the computed page target equals it) does
        // PageUp enter the header. The cursor stays seated so
        // Down from the header returns to the first enabled row.
        let plain_rows = self.plain_rows;
        if plain_rows && key_name == "pageup" {
            if let Some(header) = &self.page_up_header {
                window.focus(header, cx);
                cx.stop_propagation();
                return true;
            }
        } else if !plain_rows && key_name == "pageup" {
            let at_top = match from {
                Some(position) => {
                    self.stops.first().is_some_and(|first| *first == position)
                        || fixed_page_move.is_some_and(|target| Some(target) == from)
                        || variable_page_move.is_some_and(|target| Some(target) == from)
                }
                None => false,
            };
            if at_top {
                if let Some(header) = &self.page_up_header {
                    window.focus(header, cx);
                    cx.stop_propagation();
                    return true;
                }
            }
        }
        false
    }

    /// Moves the cursor to `next`, extending or replacing the selection the
    /// way the chord asks, and scrolls a virtual body to it.
    pub(super) fn move_cursor(&self, step: TableCursorMove<'_>, window: &mut Window, cx: &mut App) {
        let TableCursorMove {
            next,
            from,
            key_name,
            modifiers,
            initial_shift_settle,
            is_variable_page,
        } = step;
        let keys = &self.keys;
        let is_mac = cx.platform_info().is_mac();
        // Pinned `useSelectableCollection`: Shift extends a
        // multiple selection from the anchor with no other
        // chord, so plain Shift navigation is exact.
        let exact_shift_navigation = if is_mac {
            !modifiers.control && !modifiers.platform && !modifiers.function
        } else {
            !modifiers.alt && !modifiers.platform && !modifiers.function
        };
        let extends_selection = modifiers.shift
            && self.mode == SelectionMode::Multiple
            && exact_shift_navigation
            && !initial_shift_settle
            && Some(next) != from
            && shift_home_end_extends(key_name, modifiers.control, is_mac);
        if extends_selection {
            if let Some(target) = keys.get(next) {
                let range = self.selection_range.read(cx).clone();
                let next_selection = extend_selection_range(
                    &self.selected_now,
                    keys,
                    self.selectable_keys(),
                    &range,
                    target,
                );
                self.selection_range.update(cx, |range, _| {
                    if range.anchor.is_none() {
                        range.anchor = Some(target.clone());
                    }
                    range.current = Some(target.clone());
                    range.is_all = false;
                });
                if !same_selection(&next_selection, &self.selected_now) {
                    self.commit(&next_selection, window, cx);
                }
            }
        } else if self.select_on_focus
            && !modifiers.shift
            && !((is_mac && modifiers.alt) || (!is_mac && modifiers.control))
        {
            if let Some(target) = keys.get(next) {
                let next_selection = vec![target.clone()];
                if !same_selection(&next_selection, &self.selected_now) {
                    self.commit(&next_selection, window, cx);
                }
                self.selection_range.update(cx, |range, _| {
                    *range = TableSelectionRange {
                        anchor: Some(target.clone()),
                        current: Some(target.clone()),
                        ..TableSelectionRange::default()
                    };
                });
            }
        }
        self.held.update(cx, |v, cx| {
            *v = keys.get(next).cloned();
            cx.notify();
        });
        if self.fixed_virtual {
            self.fixed_scroll
                .scroll_to_item(next, crate::VirtualListScroll::Center);
        } else if let Some(state) = &self.variable_scroll {
            if is_variable_page {
                state.scroll_to_reveal_item(next);
            } else {
                // Unmeasured rows have no cached height, so
                // `scroll_to_reveal_item` cannot locate a far
                // target. Jump by logical index; the next
                // layout measures that row at the viewport.
                state.scroll_to(gpui::ListOffset {
                    item_ix: next,
                    offset_in_item: px(0.),
                });
            }
        }
    }

    /// Enter and Space on the cursor row: its action, or a selection change.
    pub(super) fn activate(
        &self,
        index: usize,
        event: &gpui::KeyDownEvent,
        modifiers: gpui::Modifiers,
        window: &mut Window,
        cx: &mut App,
    ) {
        let activation = if event.keystroke.key == "enter" {
            RowActivation::Enter
        } else {
            RowActivation::Space
        };
        match row_intent(
            activation,
            self.mode,
            self.selection_behavior,
            self.selected_now.is_empty(),
            self.on_row_click.is_some(),
        ) {
            RowIntent::Action => {
                if let Some(cb) = &self.on_row_click {
                    cb(&index, &ClickEvent::default(), window, cx);
                }
            }
            RowIntent::Selection => {
                if let Some(key) = self.keys.get(index) {
                    self.select_row(key, modifiers, window, cx);
                }
            }
            RowIntent::None => {}
        }
    }

    /// The keyboard's row-selection change, anchored the way a press is.
    pub(super) fn select_row(
        &self,
        key: &SharedString,
        modifiers: gpui::Modifiers,
        window: &mut Window,
        cx: &mut App,
    ) {
        let mode = self.mode;
        let is_mac = cx.platform_info().is_mac();
        let selected_now = &self.selected_now;
        let was_selected = selected_now.contains(key);
        let extends_selection = modifiers.shift && mode == SelectionMode::Multiple;
        let next = if extends_selection {
            let range = self.selection_range.read(cx).clone();
            extend_selection_range(
                selected_now,
                &self.keys,
                self.selectable_keys(),
                &range,
                key,
            )
        } else {
            let non_contiguous = if is_mac {
                modifiers.alt
            } else {
                modifiers.control
            };
            crate::selection::next_selection_with_behavior(
                selected_now,
                key,
                mode,
                if non_contiguous {
                    SelectionBehavior::Toggle
                } else {
                    self.selection_behavior
                },
                self.disallow_empty_selection,
            )
        };
        let changed = !same_selection(&next, selected_now);
        if changed {
            self.commit(&next, window, cx);
        }
        if extends_selection && changed {
            self.selection_range.update(cx, |range, _| {
                if range.anchor.is_none() {
                    range.anchor = Some(key.clone());
                }
                range.current = Some(key.clone());
                range.is_all = false;
            });
        } else if !extends_selection && mode == SelectionMode::Multiple && !was_selected {
            self.selection_range.update(cx, |range, _| {
                range.anchor = Some(key.clone());
                range.current = Some(key.clone());
                range.is_all = false;
            });
        } else if !extends_selection && mode == SelectionMode::Multiple {
            self.selection_range.update(cx, |range, _| {
                if range.is_all {
                    *range = TableSelectionRange::default();
                }
            });
        }
    }
}

/// A zero-paint canvas over a flexible resizable column that records the
/// width the column laid out at, which is where a drag or a keyboard resize
/// starts from.
pub(super) fn resize_width_probe(
    measured: gpui::Entity<Vec<Option<Pixels>>>,
    column_index: usize,
) -> impl IntoElement {
    gpui::canvas(
        move |bounds: gpui::Bounds<Pixels>, _, cx| {
            let width = px(f32::from(bounds.size.width).floor());
            measured.update(cx, |values, cx| {
                if values.len() <= column_index {
                    values.resize(column_index + 1, None);
                }
                if values[column_index] != Some(width) {
                    values[column_index] = Some(width);
                    cx.notify();
                }
            });
            bounds
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// What a press on a column's resize handle reads: the column, the width
/// the drag starts from, the width stores and the resize callbacks.
pub(super) struct ResizePointerStart {
    pub(super) column_index: usize,
    /// The width a resize starts from: the rendered width, else the
    /// measured one, else a 160px default.
    pub(super) start_width: Pixels,
    /// The pointer drag in progress, as `(column, from_x, from_width)`.
    pub(super) held: gpui::Entity<Option<(usize, f32, f32)>>,
    /// The column the keyboard is resizing.
    pub(super) keyboard: gpui::Entity<Option<usize>>,
    pub(super) widths: gpui::Entity<Vec<Option<Pixels>>>,
    pub(super) columns: std::sync::Arc<Vec<TableColumn>>,
    pub(super) measurements: std::sync::Arc<Vec<Option<Pixels>>>,
    pub(super) focus: gpui::FocusHandle,
    pub(super) on_resize_start: Option<OnResize>,
    pub(super) on_resize_end: Option<OnResize>,
}

impl ResizePointerStart {
    /// A press on the handle: ends any keyboard resize, reports the start
    /// and seats the pointer drag.
    pub(super) fn press(&self, ev: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App) {
        let column_index = self.column_index;
        window.focus(&self.focus, cx);
        if let Some(active_column) = *self.keyboard.read(cx) {
            let current = final_column_widths(
                &self.columns,
                self.widths.read(cx),
                &self.measurements,
                active_column,
            );
            self.keyboard.update(cx, |active, _| *active = None);
            clear_controlled_resize_proposal(&self.columns, &self.widths, active_column, cx);
            if let Some(callback) = &self.on_resize_end {
                callback(&current, window, cx);
            }
        }
        clear_controlled_resize_proposal(&self.columns, &self.widths, column_index, cx);
        if let Some(callback) = &self.on_resize_start {
            let current = resolved_column_widths(
                &self.columns,
                self.widths.read(cx),
                &self.measurements,
                None,
            );
            callback(&current, window, cx);
        }
        let x = f32::from(ev.position.x);
        let start_width = self.start_width;
        self.held.update(cx, |v, _| {
            *v = Some((column_index, x, f32::from(start_width)));
        });
    }
}
