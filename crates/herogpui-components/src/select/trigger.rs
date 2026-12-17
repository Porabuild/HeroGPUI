use super::render::*;
use super::*;

pub(super) const SELECT_INDICATOR_GUTTER: Pixels = px(28.);
pub(super) const SELECT_ROW_GAP: Pixels = px(12.);

#[derive(Clone, Copy, PartialEq)]
pub(super) struct SelectPanelMetrics {
    pub(super) panel_padding: Pixels,
    pub(super) row_padding_x: Pixels,
    pub(super) row_text_size: Pixels,
    pub(super) min_panel_width: Pixels,
    pub(super) hairline: Pixels,
}

#[derive(Clone, PartialEq)]
pub(super) struct SelectFitWidthKey {
    pub(super) items: Vec<(SharedString, SharedString)>,
    pub(super) sections: Vec<(SharedString, SharedString)>,
    pub(super) metrics: SelectPanelMetrics,
    pub(super) row_font_family: Option<SharedString>,
    pub(super) base_font: gpui::Font,
    pub(super) scale_factor_bits: u32,
}

pub(super) fn apply_select_a11y_action(
    next_open: bool,
    pending_open: &Rc<Cell<bool>>,
    own: &Option<gpui::Entity<bool>>,
    on_open_change: &Option<OnOpenChange>,
    open_focus: &gpui::Entity<Option<crate::list_core::OpenFocus>>,
    window: &mut Window,
    cx: &mut App,
) {
    let currently_open = own
        .as_ref()
        .map_or_else(|| pending_open.get(), |held| *held.read(cx));
    if next_open == currently_open {
        return;
    }
    pending_open.set(next_open);
    if next_open {
        open_focus.update(cx, |focus, _| {
            *focus = Some(crate::list_core::OpenFocus::First);
        });
    }
    if let Some(held) = own {
        held.update(cx, |value, cx| {
            *value = next_open;
            cx.notify();
        });
    }
    if let Some(callback) = on_open_change {
        callback(&next_open, window, cx);
    }
    if own.is_none() {
        window.refresh();
    }
}

/// The trigger's key handler, holding everything it reads. The handler is
/// `'static`, so it owns copies of the frame's state rather than borrowing
/// the Select; each branch of the pinned keyboard contract is one method.
pub(super) struct SelectTriggerKeys {
    pub(super) stops: Vec<usize>,
    pub(super) collection: Vec<SharedString>,
    pub(super) selectable: Vec<SharedString>,
    pub(super) core: crate::list_core::ListCore,
    pub(super) labels: Vec<String>,
    pub(super) typed: gpui::Entity<crate::list_nav::Typeahead>,
    pub(super) open_own_keys: Option<gpui::Entity<bool>>,
    pub(super) value_own_keys: Option<gpui::Entity<Option<SharedString>>>,
    pub(super) indices_own_keys: Option<gpui::Entity<Vec<SharedString>>>,
    pub(super) selected_held: Option<SharedString>,
    pub(super) selected_keys_held: Vec<SharedString>,
    pub(super) form_state_keys: Rc<RefCell<crate::form::LiveFormFieldState>>,
    pub(super) on_open_change: Option<OnOpenChange>,
    pub(super) on_select: Option<OnSelectionChange>,
    pub(super) on_select_all: Option<OnSelectionChangeAll>,
    pub(super) range_keys: gpui::Entity<SelectSelectionRange>,
    pub(super) was_open: bool,
    pub(super) press_open: gpui::Entity<Option<bool>>,
    pub(super) open_focus: gpui::Entity<Option<crate::list_core::OpenFocus>>,
    pub(super) row_keys: Vec<SharedString>,
    pub(super) clear_keys: SelectAction,
    pub(super) key_focus: gpui::FocusHandle,
    pub(super) clear_enabled: bool,
    pub(super) multiple: bool,
}

impl SelectTriggerKeys {
    pub(super) fn on_key_down(
        &self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Self {
            ref stops,
            ref core,
            ref labels,
            ref indices_own_keys,
            ref selected_keys_held,
            ref form_state_keys,
            ref range_keys,
            was_open,
            ref press_open,
            ref row_keys,
            ref clear_keys,
            ref key_focus,
            clear_enabled,
            multiple,
            ..
        } = *self;
        if !key_focus.is_focused(window) {
            return;
        }
        let key = event.keystroke.key.as_str();
        if !was_open && clear_enabled && matches!(key, "backspace" | "delete") {
            cx.stop_propagation();
            window.prevent_default();
            // This key is consumed before the app root sees it.
            util::set_focus_visible(true, cx);
            clear_keys(window, cx);
            return;
        }
        if matches!(key, "enter" | "space") {
            // The browser's default newline can synthesize another
            // Enter through beforeinput, including while held.
            cx.stop_propagation();
            if event.is_held {
                return;
            }
            press_open.update(cx, |value, _| *value = Some(was_open));
        }
        if !was_open {
            self.on_closed_key(key, window, cx);
            return;
        }
        let modifiers = event.keystroke.modifiers;
        let is_mac = cx.platform_info().is_mac();
        // Pinned React Aria 3.51.0 `useSelectableCollection`
        // answers `Mod+A` with `selectAll` -- multiple mode only,
        // and only while the list is open. Pinned SelectState
        // drops the symbolic `all`: the uncontrolled set becomes
        // every enabled key while `on_selection_change_all` stays
        // silent, a repeat over a complete selection is not a
        // toggle, and a controlled owner's state is not this
        // keystroke's to mutate.
        if key == "a"
            && modifiers.secondary(cx)
            && !modifiers.shift
            && !modifiers.alt
            && if is_mac {
                !modifiers.control
            } else {
                !modifiers.platform
            }
            && multiple
        {
            let all: Vec<SharedString> = stops.iter().map(|i| row_keys[*i].clone()).collect();
            let complete = all.iter().all(|key| selected_keys_held.contains(key));
            if !complete {
                if let Some(held) = &indices_own_keys {
                    form_state_keys.borrow_mut().value = crate::form::FormValue::Keys(all.clone());
                    held.update(cx, |selected, cx| {
                        *selected = all.clone();
                        cx.notify();
                    });
                    range_keys.update(cx, |range, _| {
                        *range = SelectSelectionRange {
                            is_all: true,
                            ..SelectSelectionRange::default()
                        };
                    });
                }
            }
            cx.stop_propagation();
            return;
        }
        // The open list's navigation -- page keys, arrows, Home/End, and
        // typeahead -- is the shared list core's. It moves the cursor and
        // reveals the row; what a move *means* (the Shift range extension)
        // and what activation does stay here.
        let rows = crate::list_core::ListRows {
            keys: row_keys,
            stops,
            labels,
        };
        let from = core.cursor_at(&rows, cx);
        // The pinned registrations install no Home/End handler for an
        // unregistered chord -- Cmd- or Ctrl-bearing on macOS, Alt- or
        // platform-bearing elsewhere -- so in either mode the whole event
        // stays inert: no cursor move, no selection, no preventDefault. A
        // Shift extension also reaches from the cursor, and a null cursor
        // is nothing to reach from, so Shift+Home/End is inert too. Both
        // gates run before the core, which would otherwise seat the move.
        if matches!(key, "home" | "end") {
            if !home_end_registered(modifiers, is_mac) {
                return;
            }
            if modifiers.shift && from.is_none() {
                return;
            }
        }
        match core.key_down(&rows, key, &modifiers, cx) {
            crate::list_core::ListKey::Moved { from, to, typed } => {
                let step = CursorStep {
                    to,
                    from,
                    typed,
                    key,
                    modifiers,
                };
                self.moved(step, window, cx);
            }
            crate::list_core::ListKey::Activate(at) => {
                self.activate(at, window, cx);
            }
            crate::list_core::ListKey::Unhandled => {}
        }
    }

    /// A closed trigger: Down and Up open the list; a single select answers
    /// letters where it stands.
    pub(super) fn on_closed_key(&self, key: &str, window: &mut Window, cx: &mut App) {
        let Self {
            ref labels,
            ref stops,
            ref typed,
            ref open_own_keys,
            ref value_own_keys,
            ref selected_held,
            ref form_state_keys,
            ref on_open_change,
            ref on_select,
            ref open_focus,
            ref row_keys,
            multiple,
            ..
        } = *self;
        // Closed: Down and Up open the list. Enter and Space are
        // *not* handled here -- the trigger has a click listener
        // and gpui fires those on Enter and Space for a focused
        // element, so handling them again would open and close
        // the list in one keystroke.
        if matches!(key, "down" | "up") {
            // React Aria's `useMenuTrigger`: ArrowDown opens onto the first
            // row, ArrowUp onto the last.
            open_focus.update(cx, |focus, _| {
                *focus = Some(if key == "down" {
                    crate::list_core::OpenFocus::First
                } else {
                    crate::list_core::OpenFocus::Last
                });
            });
            if let Some(held) = &open_own_keys {
                held.update(cx, |v, cx| {
                    *v = true;
                    cx.notify();
                });
            }
            if let Some(cb) = &on_open_change {
                cb(&true, window, cx);
            }
            return;
        }
        // A closed select still answers letters in single
        // mode: React Aria picks the matching option where it
        // stands rather than opening the list. A multiple
        // select answers no typeahead on the closed trigger --
        // the closed pick reports through the single-key
        // callback, which a set-valued selection has no use
        // for. Open, the RAC ListBox keeps its type-select and
        // moves the cursor without selecting, exactly as in
        // single mode.
        if multiple {
            return;
        }
        if !crate::list_nav::is_typeahead_key(key) {
            return;
        }
        let now = web_time::Instant::now();
        let (query, repeat) = typed.update(cx, |t, _| {
            let query = t.push(key, now);
            (query, t.is_repeat())
        });
        let selected_at = selected_held
            .as_ref()
            .and_then(|k| row_keys.iter().position(|key| key == k));
        let Some(found) = crate::list_nav::typeahead(labels, stops, selected_at, &query, repeat)
        else {
            return;
        };
        let found = row_keys[found].clone();
        if let Some(held) = &value_own_keys {
            form_state_keys.borrow_mut().value = crate::form::FormValue::Keys(vec![found.clone()]);
            held.update(cx, |v, cx| {
                *v = Some(found.clone());
                cx.notify();
            });
        }
        if let Some(cb) = &on_select {
            cb(&Some(found), window, cx);
        }
    }

    /// A cursor move the core already applied -- an arrow, Home/End, a page
    /// key, or a typeahead match. In multiple mode a registered Shift chord
    /// extends the selection over the range from the anchor to the row the
    /// cursor landed on; the move itself selected nothing.
    pub(super) fn moved(&self, step: CursorStep<'_>, window: &mut Window, cx: &mut App) {
        let CursorStep {
            to,
            from,
            typed,
            key,
            modifiers,
        } = step;
        let Self {
            ref collection,
            ref selectable,
            ref indices_own_keys,
            ref selected_keys_held,
            ref form_state_keys,
            ref on_select_all,
            ref range_keys,
            ref row_keys,
            multiple,
            ..
        } = *self;
        let is_mac = cx.platform_info().is_mac();
        let next = row_keys[to].clone();
        // Pinned `useSelectableCollection`: Shift extends a
        // multiple selection over exactly the chords the
        // platform's registration admits, so the extension
        // gate reuses the Home/End registration map -- the
        // pinned matcher reads the browser's canonical
        // modifier flags only, and GPUI's `function` flag
        // never reaches it. The pinned arrow delegates
        // return null at an enabled boundary, so a
        // Shift+Arrow that held ran no extension at all
        // and must not report; Home and End resolve their
        // end key again, so their repeated registered
        // extension does report; and the page keys only
        // reach here off the unchanged filter above.
        let exact_shift_navigation = home_end_registered(modifiers, is_mac);
        // A typeahead match is `useTypeSelect`'s `setFocusedKey`: it moves the
        // cursor but never extends the selection, however Shift is held.
        let extends_selection = !typed
            && multiple
            && modifiers.shift
            && exact_shift_navigation
            && shift_home_end_extends(key, modifiers.control, is_mac)
            && (matches!(key, "home" | "end") || Some(to) != from);
        if extends_selection {
            let range = range_keys.read(cx).clone();
            let next_selection =
                extend_selection_range(selected_keys_held, collection, selectable, &range, &next);
            range_keys.update(cx, |range, _| {
                if range.anchor.is_none() {
                    range.anchor = Some(next.clone());
                }
                range.current = Some(next);
                range.is_all = false;
            });
            // The uncontrolled set and the form only move
            // when the extension actually changed something,
            // but pinned `useMultipleSelectionState` with
            // Select's `allowDuplicateSelectionEvents`
            // reports every extension it is handed -- so a
            // repeated registered Shift+Home/End that
            // resolved the end already held still reports.
            if next_selection != *selected_keys_held {
                if let Some(held) = &indices_own_keys {
                    form_state_keys.borrow_mut().value =
                        crate::form::FormValue::Keys(next_selection.clone());
                    held.update(cx, |selected, cx| {
                        *selected = next_selection.clone();
                        cx.notify();
                    });
                }
            }
            if let Some(cb) = &on_select_all {
                cb(&next_selection, window, cx);
            }
        }
    }

    /// Enter or Space on the cursor row: single mode selects the key and
    /// reports it; multiple mode toggles it in the set and reports the set.
    /// The trigger click owns closing on key-up.
    pub(super) fn activate(&self, at: Option<usize>, window: &mut Window, cx: &mut App) {
        let Self {
            ref value_own_keys,
            ref indices_own_keys,
            ref selected_keys_held,
            ref form_state_keys,
            ref on_select,
            ref on_select_all,
            ref range_keys,
            ref row_keys,
            multiple,
            ..
        } = *self;
        let Some(at) = at else { return };
        let key = &row_keys[at];
        if multiple {
            let added = !selected_keys_held.contains(key);
            let mut next = selected_keys_held.clone();
            toggle_key(&mut next, key);
            let next = in_collection_order(&next, row_keys);
            // Pinned `toggleSelection` re-anchors on the
            // add, and a deselect only ends a raw `all`
            // so the next Shift move extends instead of
            // collapsing to its target.
            if added {
                range_keys.update(cx, |range, _| {
                    range.anchor = Some(key.clone());
                    range.current = Some(key.clone());
                    range.is_all = false;
                });
            } else {
                range_keys.update(cx, |range, _| {
                    if range.is_all {
                        *range = SelectSelectionRange::default();
                    }
                });
            }
            if let Some(held) = &indices_own_keys {
                form_state_keys.borrow_mut().value = crate::form::FormValue::Keys(next.clone());
                held.update(cx, |selected, cx| {
                    *selected = next.clone();
                    cx.notify();
                });
            }
            if let Some(cb) = &on_select_all {
                cb(&next, window, cx);
            }
            return;
        }
        if let Some(held) = &value_own_keys {
            form_state_keys.borrow_mut().value = crate::form::FormValue::Keys(vec![key.clone()]);
            held.update(cx, |v, cx| {
                *v = Some(key.clone());
                cx.notify();
            });
        }
        if let Some(cb) = &on_select {
            cb(&Some(key.clone()), window, cx);
        }
    }
}
