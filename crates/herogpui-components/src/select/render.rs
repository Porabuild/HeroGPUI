use super::rows::*;
use super::trigger::*;
use super::*;

/// A cursor move the list core already applied: the core's `Moved` fields plus
/// the key that caused it and that key's modifiers.
pub(super) struct CursorStep<'a> {
    pub(super) to: usize,
    pub(super) from: Option<usize>,
    pub(super) typed: bool,
    pub(super) key: &'a str,
    pub(super) modifiers: gpui::Modifiers,
}

/// The controlled halves `render` resolves first: the open flag, the overlay
/// registration and the selection in whichever mode is active. `controlled`
/// takes `cx` mutably, so these precede every other read.
pub(super) struct SelectControlled {
    pub(super) is_open: bool,
    pub(super) open_own: Option<gpui::Entity<bool>>,
    pub(super) overlay_phase: util::OverlayPhase,
    pub(super) dismissal_token: util::OverlayToken,
    pub(super) multiple: bool,
    pub(super) selected: Option<SharedString>,
    pub(super) value_own: Option<gpui::Entity<Option<SharedString>>>,
    pub(super) selected_keys: Vec<SharedString>,
    pub(super) indices_own: Option<gpui::Entity<Vec<SharedString>>>,
}

/// Everything one Select frame shares between its painted parts: the
/// controlled state, the keyed handles (focus, cursor, Shift-range anchor,
/// scroll, typeahead) and the clear affordance's derived flags. `render`
/// resolves it once in [`Select::frame`]; the trigger, its key handler, the
/// clear buttons and the popover list all read this one copy.
pub(super) struct SelectFrame {
    pub(super) is_open: bool,
    pub(super) open_own: Option<gpui::Entity<bool>>,
    pub(super) overlay_phase: util::OverlayPhase,
    pub(super) dismissal_token: util::OverlayToken,
    pub(super) resolved_placement: Rc<Cell<Option<Placement>>>,
    pub(super) entry_placement: Placement,
    pub(super) multiple: bool,
    pub(super) selected: Option<SharedString>,
    pub(super) value_own: Option<gpui::Entity<Option<SharedString>>>,
    pub(super) selected_keys: Vec<SharedString>,
    pub(super) indices_own: Option<gpui::Entity<Vec<SharedString>>>,
    pub(super) keys: Vec<SharedString>,
    pub(super) focus_handle: gpui::FocusHandle,
    pub(super) cursor_at: Option<usize>,
    pub(super) keyboard_press_open: gpui::Entity<Option<bool>>,
    pub(super) open_focus: gpui::Entity<Option<crate::list_core::OpenFocus>>,
    pub(super) selection_range: gpui::Entity<SelectSelectionRange>,
    pub(super) list_scroll_now: gpui::UniformListScrollHandle,
    pub(super) panel_scroll_now: gpui::ScrollHandle,
    pub(super) typeahead: gpui::Entity<crate::list_nav::Typeahead>,
    pub(super) list_core: crate::list_core::ListCore,
    pub(super) blur_scope: gpui::FocusHandle,
    pub(super) clear_empty: bool,
    pub(super) clear_enabled: bool,
    pub(super) clear_slots: Vec<util::Interaction>,
    pub(super) clear_hovered: bool,
    pub(super) clear_selection: SelectAction,
    pub(super) anchor_bounds: Rc<Cell<Option<gpui::Bounds<Pixels>>>>,
    pub(super) trigger_pressed: Rc<Cell<bool>>,
}

pub(super) type SelectAction = std::sync::Arc<dyn Fn(&mut Window, &mut App)>;
pub(super) type OnOpenChange = std::sync::Arc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
pub(super) type OnSelectionChangeAll =
    std::sync::Arc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>;

impl RenderOnce for Select {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.placeholder_is_set {
            self.placeholder = crate::i18n::ui_string(crate::i18n::UiString::SelectPlaceholder, cx);
        }
        // `controlled` takes `cx` mutably, so it precedes the theme tokens.
        let (is_open, open_own) = util::controlled(
            window,
            cx,
            element_id::scoped(&self.id, "open"),
            self.is_open,
            self.default_open,
        );
        let (overlay_phase, dismissal_token) = util::overlay_scope(
            window,
            cx,
            element_id::scoped(&self.id, "overlay"),
            is_open,
            true,
        );
        let overlay_active = overlay_phase != util::OverlayPhase::Closed;
        let multiple = self.selection_mode == SelectionMode::Multiple;
        let (selected, value_own) = if multiple {
            (None, None)
        } else {
            util::controlled(
                window,
                cx,
                element_id::scoped(&self.id, "value"),
                self.is_controlled.then_some(self.selected.clone()),
                self.default_value.clone(),
            )
        };
        let (selected_keys, indices_own) = if multiple {
            util::controlled(
                window,
                cx,
                element_id::scoped(&self.id, "values"),
                self.is_multiple_controlled.then(|| {
                    crate::selection::normalize_selection(self.selected_keys.clone(), true)
                }),
                crate::selection::normalize_selection(self.default_selected_keys.clone(), true),
            )
        } else {
            (Vec::new(), None)
        };
        let frame = self.frame(
            SelectControlled {
                is_open,
                open_own,
                overlay_phase,
                dismissal_token,
                multiple,
                selected,
                value_own,
                selected_keys,
                indices_own,
            },
            window,
            cx,
        );
        let colors = cx.colors().clone();
        let layout = cx.layout().clone();
        let select_theme = cx
            .theme()
            .components
            .select
            .resolve_named("select", &self.recipes);
        self.apply_theme(&select_theme, &colors);
        let mut field = self.trigger_field(&frame, &colors, &layout, window, cx);

        // Down or Enter on a closed Select opens it, and the arrows then walk
        // the options -- the same keys React Aria binds.
        if !self.is_disabled {
            field = self.trigger_keys(field, &frame);
        }

        let (value_text, value_slot) = self.trigger_value(&frame, window, &colors);
        // `react-aria/dist/private/select/useSelect.mjs` derives the trigger
        // from `useMenuTrigger({type: 'listbox'})`, so
        // `.../overlays/useOverlayTrigger.mjs` gives it
        // `'aria-haspopup': 'listbox'`, `'aria-expanded': isOpen` and
        // `'aria-controls': isOpen ? overlayId : undefined`; HeroUI renders it
        // as an RAC `Button` (`select/select.js`), i.e. a native `<button>`.
        // The trigger exposes its listbox popup and expanded state.
        // The ID relation for `aria-controls` remains unavailable.
        // `useSelect` names the trigger `aria-labelledby: [valueId, label]`,
        // which resolves to the field's label followed by the drawn value.
        field = field.map(|el| {
            a11y::observe(el, cx, Some(&frame.focus_handle), |el| {
                el.a11y_named(
                    a11y::Role::Button,
                    &a11y::Name::maybe(self.aria_label.clone().or(self.label.clone()))
                        .described(Some(value_text)),
                )
                .a11y_expanded(frame.is_open)
                .a11y_state(ControlState {
                    disabled: self.is_disabled,
                    popup: Some(gpui::accesskit::HasPopup::Listbox),
                    ..ControlState::default()
                })
            })
        });
        field = field.child(value_slot);
        field = self.clear_buttons(field, &frame, &colors, window, cx);
        field = self.trigger_indicator_slot(field, &frame, &colors, window, cx);
        field = self.trigger_toggle(field, &frame);
        if !self.is_disabled {
            field = util::record_focus_bounds(field, &frame.focus_handle, window, cx);
        }

        // The popup anchors to the trigger bounds — not to the
        // label-to-description wrapper root — the way RAC's
        // `useOverlayPosition` positions against the trigger rect.
        // `scrollable_field_popover` below reads these bounds to flip and
        // cap the panel; the measure element itself only records them.
        let field = crate::popover::PopoverTriggerMeasure::new(field, frame.anchor_bounds.clone());

        let mut root = self.field_root(field);
        root = self.root_dismissals(root, &frame);
        let blur_scope = frame.blur_scope.clone();
        if overlay_active && !self.items.is_empty() {
            let mut measured_indicator_width = None;
            if self.fit_panel_width {
                let has_dynamic_factory = self.item_content.is_some()
                    || self.item_leading.is_some()
                    || self.indicator.is_some();
                let fit_w = if has_dynamic_factory {
                    let (w, ind_w) = self.intrinsic_panel_width_with_selection(
                        &select_theme,
                        &frame.selected,
                        &frame.selected_keys,
                        window,
                        cx,
                    );
                    measured_indicator_width = ind_w;
                    w
                } else {
                    let fit_width_cache =
                        element_id::keyed_state(window, cx, &self.id, "fit-width-cache", |_, _| {
                            None::<(SelectFitWidthKey, Pixels)>
                        });
                    let metrics = self.resolved_panel_metrics(&select_theme, cx);
                    if let Some(cached) = fit_width_cache.read(cx).as_ref().and_then(|(k, w)| {
                        self.matches_plain_fit_width_cache(k, metrics, window)
                            .then_some(*w)
                    }) {
                        cached
                    } else {
                        let (measured, _) = self.intrinsic_panel_width_with_selection(
                            &select_theme,
                            &frame.selected,
                            &frame.selected_keys,
                            window,
                            cx,
                        );
                        let key = self.build_plain_fit_width_key(metrics, window);
                        fit_width_cache.update(cx, |slot, _| {
                            *slot = Some((key, measured));
                        });
                        measured
                    }
                };
                self.panel_min_width = Some(self.panel_min_width.map_or(fit_w, |m| m.max(fit_w)));
            }
            if measured_indicator_width.is_none() && self.indicator.is_some() {
                measured_indicator_width =
                    Self::measure_custom_indicator_width(self.indicator.as_deref(), window, cx);
            }
            root = root.child(self.popover(
                frame,
                measured_indicator_width,
                &colors,
                &layout,
                window,
                cx,
            ));
        }

        root = util::apply_sx(root, self.sx.as_deref());
        root.track_focus(&blur_scope)
    }
}

impl Select {
    /// Mirrors the selection into the live form state and installs the
    /// reset that restores the default selection.
    pub(super) fn sync_form(
        &self,
        controlled: &SelectControlled,
        window: &mut Window,
        cx: &mut App,
    ) {
        let SelectControlled {
            multiple,
            ref selected,
            ref selected_keys,
            ref value_own,
            ref indices_own,
            ..
        } = *controlled;
        let form_default_keys = if multiple {
            let reset_keys = if self.is_multiple_controlled {
                self.selected_keys.clone()
            } else {
                self.default_selected_keys.clone()
            };
            let slot =
                element_id::keyed_state(window, cx, &self.id, "form-default", move |_, _| {
                    reset_keys
                });
            slot.read(cx).clone()
        } else {
            Vec::new()
        };
        sync_select_form(
            &self.form_state,
            select_form_value(&self.items, selected, selected_keys),
            self.is_invalid,
            !self.is_disabled,
        );
        let reset_own = value_own.clone();
        let reset_keys_own = indices_own.clone();
        let reset_state = Rc::downgrade(&self.form_state);
        let reset_change = self
            .is_controlled
            .then(|| self.on_selection_change.clone())
            .flatten();
        let reset_change_all = self
            .is_multiple_controlled
            .then(|| self.on_selection_change_all.clone())
            .flatten();
        let reset_key = self.default_value.clone();
        let reset_items = self.items.clone();
        let reset_mode = self.selection_mode;
        self.form_state.borrow_mut().restore = (reset_own.is_some()
            || (multiple && reset_keys_own.is_some())
            || reset_change.is_some()
            || (multiple && reset_change_all.is_some()))
        .then(|| {
            util::shared(move |window: &mut Window, cx: &mut App| {
                if reset_mode == SelectionMode::Multiple {
                    if let Some(state) = reset_state.upgrade() {
                        state.borrow_mut().value =
                            select_form_value(&reset_items, &None, &form_default_keys);
                    }
                    if let Some(held) = &reset_keys_own {
                        held.update(cx, |selected, cx| {
                            *selected = form_default_keys.clone();
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &reset_change_all {
                        on_change(&form_default_keys, window, cx);
                    }
                } else {
                    if let Some(state) = reset_state.upgrade() {
                        state.borrow_mut().value = select_form_value(&reset_items, &reset_key, &[]);
                    }
                    if let Some(held) = &reset_own {
                        held.update(cx, |selected, cx| {
                            *selected = reset_key.clone();
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &reset_change {
                        on_change(&reset_key, window, cx);
                    }
                }
            }) as std::sync::Arc<dyn Fn(&mut Window, &mut App)>
        });
    }

    /// Resolves the frame's keyed handles and derived flags on top of the
    /// controlled state.
    pub(super) fn frame(
        &self,
        controlled: SelectControlled,
        window: &mut Window,
        cx: &mut App,
    ) -> SelectFrame {
        self.sync_form(&controlled, window, cx);
        let SelectControlled {
            is_open,
            open_own,
            overlay_phase,
            dismissal_token,
            multiple,
            selected,
            value_own,
            selected_keys,
            indices_own,
        } = controlled;
        // The field popover resolves flips during prepaint. Keep the
        // requested placement and the physical side in keyed state so the
        // next entry frame uses the side that was actually painted.
        let (resolved_placement, entry_placement) =
            crate::popover::field_placement_feedback(window, cx, &self.id, self.placement);

        // The collection's keys in row order — the channel the selection,
        // the cursor and every report address.
        let keys: Vec<SharedString> = self.items.iter().map(|item| item.key().clone()).collect();

        // The trigger is what holds focus, so the open list can be walked with
        // the arrows the way v3's is.
        let focus_handle = element_id::keyed_state(window, cx, &self.id, "focus", |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus_handle = focus_handle.read(cx).clone();
        self.form_state.borrow_mut().focus = Some(focus_handle.clone());
        // Which row the keyboard is on, held as the item's *key* so the cursor
        // stays on the same item when the caller reorders the collection.
        let cursor = crate::list_core::ListCore::cursor_state(&self.id, window, cx);
        let keyboard_press_open =
            element_id::keyed_state(window, cx, &self.id, "keyboard-press", |_, _| None::<bool>);
        // The open strategy the trigger left for this open -- Enter/Space/
        // ArrowDown `First`, ArrowUp `Last`, a pointer press `None` -- consumed
        // by `seat_on_open` on the first open render, the way Dropdown's
        // `focus_first` is.
        let open_focus = element_id::keyed_state(window, cx, &self.id, "open-focus", |_, _| {
            None::<crate::list_core::OpenFocus>
        });
        // The Shift-range anchor lives beside the cursor, keyed off the same
        // instance id, so two selects never share an anchor and a closed
        // popover leaves its anchor standing for the reopen.
        let selection_range = element_id::keyed_state(window, cx, &self.id, "range", |_, _| {
            SelectSelectionRange::default()
        });
        // v3's list is `overflow-y-auto`, and React Aria keeps the focused
        // option in view. Both need a handle: the virtual list has its own kind,
        // and a plain scrolling div has the other. `use_keyed_state` takes `cx`
        // mutably, so they precede the theme.
        let list_scroll = element_id::keyed_state(window, cx, &self.id, "list-scroll", |_, _| {
            gpui::UniformListScrollHandle::new()
        });
        let panel_scroll = element_id::keyed_state(window, cx, &self.id, "panel-scroll", |_, _| {
            gpui::ScrollHandle::new()
        });
        let list_scroll_now = list_scroll.read(cx).clone();
        let panel_scroll_now = panel_scroll.read(cx).clone();
        // The letters typed so far, which a search resetting every frame could
        // not accumulate.
        let typeahead = crate::list_core::ListCore::typeahead_state(&self.id, window, cx);
        // The previous frame's row keys, which the removed-row repair walks.
        let previous_rows = crate::list_core::ListCore::rows_state(&self.id, window, cx);

        // Pinned `usePopover` closes when focus leaves the trigger-plus-list
        // scope. Blur deliberately leaves focus on its destination.
        let blur_base = element_id::scoped(&self.id, "select");
        let blur_close_own = open_own.clone();
        let blur_open_change = self.on_open_change.clone();
        let blur_scope = util::close_on_blur(window, cx, &blur_base, is_open, move |window, cx| {
            if let Some(held) = &blur_close_own {
                held.update(cx, |v, cx| {
                    *v = false;
                    cx.notify();
                });
            }
            if let Some(cb) = &blur_open_change {
                cb(&false, window, cx);
            }
        });

        // `setSelectedKeys(empty)` clears even a required Select. A controlled
        // owner's value and live form data stay authoritative until it updates.
        let clear_empty = if multiple {
            selected_keys.is_empty()
        } else {
            selected.is_none()
        };
        let has_clear = !self.clear_buttons.is_empty();
        let clear_enabled = has_clear && !self.is_disabled && !clear_empty;
        let clear_slots: Vec<_> = (0..self.clear_buttons.len())
            .map(|index| {
                util::interaction(
                    element_id::scoped(&self.id, format!("clear-{index}")),
                    window,
                    cx,
                )
            })
            .collect();
        let clear_hovered = clear_enabled && clear_slots.iter().any(|slot| slot.read(cx).hovered);
        let clear_own = value_own.clone();
        let clear_keys_own = indices_own.clone();
        let clear_form = self.form_state.clone();
        let clear_single = self.on_selection_change.clone();
        let clear_multiple = self.on_selection_change_all.clone();
        let clear_callback = self.on_clear.clone();
        let clear_range = selection_range.clone();
        let clear_open = open_own.clone();
        let clear_open_callback = self.on_open_change.clone();
        let clear_selection = util::shared(move |window: &mut Window, cx: &mut App| {
            if !clear_enabled {
                return;
            }
            if multiple {
                if let Some(own) = &clear_keys_own {
                    clear_form.borrow_mut().value = crate::form::FormValue::Keys(Vec::new());
                    own.update(cx, |value, cx| {
                        value.clear();
                        cx.notify();
                    });
                }
                if let Some(callback) = &clear_multiple {
                    callback(&[], window, cx);
                }
            } else {
                if let Some(own) = &clear_own {
                    clear_form.borrow_mut().value = crate::form::FormValue::Keys(Vec::new());
                    own.update(cx, |value, cx| {
                        *value = None;
                        cx.notify();
                    });
                }
                if let Some(callback) = &clear_single {
                    callback(&None, window, cx);
                }
                // React Stately's single-selection callback closes an open list.
                if is_open {
                    if let Some(own) = &clear_open {
                        own.update(cx, |value, cx| {
                            *value = false;
                            cx.notify();
                        });
                    }
                    if let Some(callback) = &clear_open_callback {
                        callback(&false, window, cx);
                    }
                }
            }
            clear_range.update(cx, |range, _| *range = SelectSelectionRange::default());
            if let Some(callback) = &clear_callback {
                callback(window, cx);
            }
        });

        let anchor_bounds: Rc<Cell<Option<gpui::Bounds<Pixels>>>> =
            element_id::keyed_state(window, cx, &self.id, "anchor-bounds", |_, _| {
                Rc::new(Cell::new(None))
            })
            .read(cx)
            .clone();
        // Whether the pointer went down on the trigger. The panel's
        // outside-press dismissal treats the trigger as outside its own bounds,
        // so a press on the trigger of an *open* list would dismiss it on the
        // mouse-down *and* toggle it through the trigger's own click on the
        // mouse-up -- one press, two contradictory reports, and the list ended
        // up open. The trigger's capture-phase handler runs before the panel's
        // `on_mouse_down_out` in the same dispatch, so the dismissal can see it
        // and leave the close to the trigger's click.
        let trigger_pressed = Rc::new(Cell::new(false));
        // The open list's shared navigation core: the keyed cursor, the
        // typeahead buffer, the arrow wrap, the end-taking page keys, and the
        // scroller the cursor reveals through. `uniform_list` rows page by
        // ends like the panel ones -- the list is not a measured scroller.
        let list_core = crate::list_core::ListCore::new(
            cursor,
            Some(typeahead.clone()),
            self.should_focus_wrap,
            crate::list_core::PageKeys::Ends,
            if self.row_height.is_some() {
                crate::list_core::ListScroll::Uniform {
                    handle: list_scroll_now.clone(),
                    row_height: self.row_height.unwrap_or_default(),
                }
            } else {
                crate::list_core::ListScroll::Panel(panel_scroll_now.clone())
            },
        );
        // The cursor's row index resolves through the same core the keys use:
        // its key locates the row and only an enabled stop answers.
        let cursor_stops: Vec<usize> = (0..self.items.len())
            .filter(|i| !self.disabled_keys.contains(&keys[*i]))
            .collect();
        let cursor_labels: Vec<String> = self
            .items
            .iter()
            .map(|item| item.label().to_string())
            .collect();
        let cursor_rows_view = crate::list_core::ListRows {
            keys: &keys,
            stops: &cursor_stops,
            labels: &cursor_labels,
        };
        // A highlighted row the caller removed repairs to the nearest enabled
        // neighbour before the cursor resolves -- `keys` is the full set, so a
        // disabled row is not treated as removed.
        list_core.repair_removed(&cursor_rows_view, &keys, &previous_rows, cx);
        // An open the trigger armed seats the cursor through the shared core:
        // a selected stop wins, else the trigger's First/Last/None strategy
        // applies. Consumed once, on the first open render.
        if is_open {
            if let Some(strategy) = *open_focus.read(cx) {
                if multiple {
                    list_core.seat_on_open(&cursor_rows_view, &selected_keys, strategy, cx);
                } else {
                    let seat_selected: Vec<SharedString> = selected.clone().into_iter().collect();
                    list_core.seat_on_open(&cursor_rows_view, &seat_selected, strategy, cx);
                }
                open_focus.update(cx, |value, _| *value = None);
            }
        }
        let cursor_at = list_core.cursor_at(&cursor_rows_view, cx);
        SelectFrame {
            is_open,
            open_own,
            overlay_phase,
            dismissal_token,
            resolved_placement,
            entry_placement,
            multiple,
            selected,
            value_own,
            selected_keys,
            indices_own,
            keys,
            focus_handle,
            cursor_at,
            keyboard_press_open,
            open_focus,
            selection_range,
            list_scroll_now,
            panel_scroll_now,
            typeahead,
            list_core,
            blur_scope,
            clear_empty,
            clear_enabled,
            clear_slots,
            clear_hovered,
            clear_selection,
            anchor_bounds,
            trigger_pressed,
        }
    }

    /// Folds the theme's `select` recipe under the builder values.
    pub(super) fn apply_theme(
        &mut self,
        select_theme: &herogpui_theme::SelectStyle,
        colors: &herogpui_theme::ThemeColors,
    ) {
        apply_select_field_theme(
            select_theme,
            SelectFieldTargets {
                variant: &mut self.variant,
                variant_is_set: self.variant_is_set,
                field: &mut self.field,
                row_height: &mut self.row_height,
                row_padding_x: &mut self.row_padding_x,
                row_padding_y: &mut self.row_padding_y,
                radius: &mut self.radius,
                row_hover_bg: &mut self.row_hover_bg,
                row_foreground: &mut self.row_foreground,
                row_hover_foreground: &mut self.row_hover_foreground,
            },
            colors,
        );
        self.trigger_text_size = self.trigger_text_size.or(select_theme.trigger_text_size);
        self.row_text_size = self.row_text_size.or(select_theme.row_text_size);
        self.panel_padding = self.panel_padding.or(select_theme.panel_padding);
        self.panel_gap = self.panel_gap.or(select_theme.panel_gap);
        self.panel_min_width = self.panel_min_width.or(select_theme.panel_min_width);
    }

    /// The trigger box: geometry, field chrome, focus ring and hover fade.
    pub(super) fn trigger_field(
        &self,
        frame: &SelectFrame,
        colors: &herogpui_theme::ThemeColors,
        layout: &herogpui_theme::LayoutTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let SelectFrame {
            is_open,
            ref focus_handle,
            clear_hovered,
            ..
        } = *frame;
        let sem = *cx.role(Color::Accent);
        // `.select__trigger` is `min-h-9 ... text-sm`.
        let field_box = self.field;
        let (height, size, line_height) = util::field_value_metrics(window);
        let h = field_box.height.unwrap_or(height);
        let text = self.trigger_text_size.unwrap_or(size);

        let trigger_id = element_id::scoped(&self.id, "trigger");
        let trigger_selector = format!("select-trigger-{}", self.id);
        let trigger_radius = util::field_radius(cx);
        let trigger_focused = focus_handle.is_focused(window);
        let mut field = gpui::div()
            .id(trigger_id)
            .debug_selector(move || trigger_selector)
            .flex()
            .items_center()
            .justify_between()
            // The pinned clear button sits directly beside the value.
            // Only the absolute indicator reserves trailing padding.
            .when_some(self.font_family.clone(), |field, family| {
                field.font_family(family)
            })
            .min_h(h)
            .when_some(field_box.height, |el, h| el.h(h))
            .px(field_box.resolved_padding_x())
            .when_some(field_box.picker_padding_y(self.is_invalid, cx), |el, p| {
                el.py(p)
            })
            // HeroUI's trigger reserves `pe-7` for its always-present
            // `.select__indicator`, whether or not a clear button is composed.
            // The indicator is taken out of flex flow below, so the value and
            // clear slots cannot push it or overlap its hit box.
            .relative()
            .pr(px(28.))
            .text_size(text)
            .line_height(line_height)
            .cursor(util::interactive_cursor(cx));

        let _border_color = if is_open { sem.color } else { colors.separator };
        // `.select__trigger:focus-visible` is `status-focused` -- the offset
        // ring, not a field's flush one, which is why the chrome is not told
        // about the focus here.
        if !field_box.is_bare {
            field = util::apply_field_chrome(field, self.variant, self.is_invalid, false, None, cx);
        }
        if !field_box.is_bare && field_box.focus_ring.unwrap_or(true) && !self.is_disabled {
            // The trigger hosts the ring as an overlay child: concentric with
            // its own `trigger_radius`, where a spread shadow would keep the
            // trigger's radius on a band two pixels further out and blur it.
            field = util::ring_overlay_if_focused(
                field,
                focus_handle,
                true,
                trigger_radius,
                Vec::new(),
                window,
                cx,
            );
        }

        if !field_box.is_bare && (self.is_invalid || (trigger_focused && util::focus_visible(cx))) {
            field = field.bg(match self.variant {
                FieldVariant::Primary => colors.field.focus(),
                FieldVariant::Secondary => colors.default.color,
            });
        }

        if self.is_disabled {
            field = field.opacity(layout.disabled_opacity);
            if layout.disabled_opacity < 1. && !field_box.is_bare {
                field = util::exterior_field_shadow(field, trigger_radius);
            }
        } else if !field_box.is_bare && !self.is_invalid && !trigger_focused {
            let idle_bg = match self.variant {
                FieldVariant::Primary => colors.field.background,
                FieldVariant::Secondary => colors.default.color,
            };
            let hover_bg = self.trigger_hover_bg.unwrap_or(match self.variant {
                FieldVariant::Primary => colors.field.hover(),
                // `.select--secondary` hovers `--select-trigger-bg-hover: var(--default-hover)`.
                FieldVariant::Secondary => colors.default.hover(),
            });
            let hover_border = colors.field.border_hover();
            // Keep clear-button ownership and trigger focus stable while the
            // field surface eases over HeroUI's 150ms ease-smooth transition.
            // The nested clear affordance suppresses the trigger endpoint.
            field = crate::anim::hover_fade(
                field,
                element_id::scoped(&self.id, "trigger-hover-fade"),
                crate::anim::HoverFadeSpec::new((idle_bg, hover_bg))
                    .hover_border((!clear_hovered).then_some(hover_border))
                    .suppressed(clear_hovered)
                    .duration_ms(150)
                    .easing(crate::anim::HoverFadeEasing::EaseSmooth),
                |fill| fill.rounded(trigger_radius),
                window,
                cx,
            );
        }

        if self.full_width {
            field = field.w_full();
        }
        field
    }

    /// Focus tracking and the trigger's key handler.
    pub(super) fn trigger_keys(
        &self,
        field: gpui::Stateful<gpui::Div>,
        frame: &SelectFrame,
    ) -> gpui::Stateful<gpui::Div> {
        let SelectFrame {
            is_open,
            ref open_own,
            multiple,
            ref selected,
            ref value_own,
            ref selected_keys,
            ref indices_own,
            ref keys,
            ref focus_handle,
            ref keyboard_press_open,
            ref open_focus,
            ref selection_range,
            ref typeahead,
            ref list_core,
            clear_enabled,
            ref clear_selection,
            ..
        } = *frame;
        let stops: Vec<usize> = (0..self.items.len())
            .filter(|i| !self.disabled_keys.contains(&keys[*i]))
            .collect();
        // The full key list the range is resolved against -- disabled
        // keys keep their positions so range spans stay indexable, while
        // `stops` keeps their insertions out of the range.
        let collection: Vec<SharedString> = keys.clone();
        let selectable: Vec<SharedString> = stops.iter().map(|i| keys[*i].clone()).collect();
        let labels: Vec<String> = self
            .items
            .iter()
            .map(|item| item.label().to_string())
            .collect();
        let typed = typeahead.clone();
        let core = list_core.clone();
        let open_own_keys = open_own.clone();
        let value_own_keys = value_own.clone();
        let indices_own_keys = indices_own.clone();
        let selected_held = selected.clone();
        let selected_keys_held = selected_keys.clone();
        let form_state_keys = self.form_state.clone();
        let on_open_change = self.on_open_change.clone();
        let on_select = self.on_selection_change.clone();
        let on_select_all = self.on_selection_change_all.clone();
        let range_keys = selection_range.clone();
        let was_open = is_open;
        let fh = focus_handle.clone();
        let press_open = keyboard_press_open.clone();
        let open_focus_keys = open_focus.clone();
        let row_keys = keys.clone();
        let clear_keys = clear_selection.clone();
        let key_focus = focus_handle.clone();
        let handler = SelectTriggerKeys {
            stops,
            collection,
            selectable,
            core,
            labels,
            typed,
            open_own_keys,
            value_own_keys,
            indices_own_keys,
            selected_held,
            selected_keys_held,
            form_state_keys,
            on_open_change,
            on_select,
            on_select_all,
            range_keys,
            was_open,
            press_open,
            open_focus: open_focus_keys,
            row_keys,
            clear_keys,
            key_focus,
            clear_enabled,
            multiple,
        };
        field
            .track_focus(focus_handle)
            .key_context("Select")
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                window.focus(&fh, cx);
            })
            .on_key_down(move |event, window, cx| handler.on_key_down(event, window, cx))
    }

    /// The trigger's value text and the slot that draws it.
    pub(super) fn trigger_value(
        &self,
        frame: &SelectFrame,
        window: &Window,
        colors: &herogpui_theme::ThemeColors,
    ) -> (SharedString, gpui::AnyElement) {
        let SelectFrame {
            multiple,
            ref selected,
            ref selected_keys,
            ..
        } = *frame;
        let value_text = if multiple {
            self.value_text_multiple(selected_keys)
        } else {
            self.value_text_single(selected)
        };
        let chosen = resolved_keys(&self.items, selected, selected_keys);
        let has_value = !chosen.is_empty();
        // The chosen rows' labels and positions, walked in collection order so
        // the value slot's `selectedItems` and `selectedIndices` agree.
        let mut chosen_items: Vec<SharedString> = Vec::with_capacity(chosen.len());
        let mut chosen_at: Vec<usize> = Vec::with_capacity(chosen.len());
        for (at, item) in self.items.iter().enumerate() {
            if chosen.contains(item.key()) {
                chosen_items.push(item.label().clone());
                chosen_at.push(at);
            }
        }

        // What the trigger draws when the caller does not: v3's
        // `defaultChildren`, which a `Select.Value` closure can hand straight
        // back for the placeholder case.
        let size = self
            .trigger_text_size
            .unwrap_or_else(|| util::field_value_metrics(window).1);
        let default_children = gpui::div()
            .when(self.font_family.is_none(), |value| {
                value.relative().top(util::field_text_offset(window, size))
            })
            .when_some(
                util::field_value_family(window, size, &self.font_family),
                |value, family| value.font_family(family),
            )
            // HeroUI's `.select__value` uses `wrap-break-word`: a long
            // selected label grows the trigger instead of disappearing into
            // an ellipsis. `min_w_0` keeps the value slot from forcing the
            // chevron/clear affordance out of the trigger.
            .flex_1()
            .min_w_0()
            .whitespace_normal()
            .text_color(if has_value {
                colors.foreground
            } else {
                colors.muted
            })
            .child(value_text.to_string())
            .into_any_element();

        // `Select.Value` — a caller-drawn value replaces the trigger's text.
        let value_slot = match &self.value_content {
            Some(render) => {
                let text = format_selected_names(&chosen_items);
                gpui::div()
                    .flex_1()
                    .min_w_0()
                    .child(render(util::SelectionValue {
                        selected_items: &chosen_items,
                        selected_indices: &chosen_at,
                        selected_keys: Some(&chosen),
                        selected_text: &text,
                        is_placeholder: !has_value,
                        default_children,
                    }))
                    .into_any_element()
            }
            None => default_children,
        };
        (value_text, value_slot)
    }

    /// The composed `Select.ClearButton`s, each a stable pointer target over
    /// an animated visual.
    pub(super) fn clear_buttons(
        &mut self,
        mut field: gpui::Stateful<gpui::Div>,
        frame: &SelectFrame,
        colors: &herogpui_theme::ThemeColors,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let SelectFrame {
            ref focus_handle,
            clear_empty,
            clear_enabled,
            ref clear_slots,
            ref clear_selection,
            ..
        } = *frame;
        for (index, (mut button, slot)) in std::mem::take(&mut self.clear_buttons)
            .into_iter()
            .zip(clear_slots)
            .enumerate()
        {
            let id = element_id::scoped(&self.id, format!("clear-button-{index}"));
            let pressed = clear_enabled && slot.read(cx).pressed;
            let hovered = clear_enabled && slot.read(cx).hovered;
            let scale = if pressed { 0.93 } else { 1. };
            let mut visual = gpui::div()
                .flex()
                .items_center()
                .justify_center()
                .p(px(4. * scale))
                .size(px(20. * scale))
                .rounded(px(f32::from(util::small_radius(cx)) * scale))
                .when(hovered, |el| el.bg(colors.default.hover()));
            visual = if button.children.is_empty() {
                visual.child(
                    gpui::svg()
                        .w(px(12. * scale))
                        .h(px(14. * scale))
                        .flex_shrink_0()
                        .path(icons::CLOSE)
                        .text_color(colors.muted),
                )
            } else {
                for child in &mut button.children {
                    util::tint_unset_svg(child, colors.muted);
                    if let Some(svg) = child.downcast_mut::<gpui::Svg>() {
                        svg.style().flex_shrink = Some(0.);
                    }
                    if pressed {
                        util::fit_press_svg(child, |size| (size * scale).into());
                    }
                }
                visual.text_color(colors.muted).children(button.children)
            };
            let mut opacity = crate::anim::Tween::keyed(
                &id,
                "opacity",
                if clear_empty { 0. } else { 1. },
                window,
                cx,
            );
            // Upstream hides immediately, but fades in when selection returns.
            let reduced = ActiveTheme::reduce_motion(cx);
            opacity.snap_if_reduced(reduced || clear_empty);
            let visual = if opacity.animates(reduced) {
                let from = opacity.from();
                let value = opacity.value();
                visual
                    .with_animation(
                        element_id::scoped(&id, format!("opacity-{}", opacity.generation())),
                        gpui::Animation::new(std::time::Duration::from_millis(150))
                            .with_easing(crate::anim::ease_smooth()),
                        move |el, progress| {
                            let alpha = from + (1. - from) * progress;
                            value.set(alpha);
                            el.opacity(alpha)
                        },
                    )
                    .into_any_element()
            } else {
                opacity.settle();
                visual.opacity(opacity.target()).into_any_element()
            };
            // `.select__clear-button`: keep its 20px layout slot and
            // 24px pointer target independent.
            // Only the target owns listeners; the animated visual never changes
            // their element-id path during a press or an opacity transition.
            // `&:active, &[data-pressed="true"]` applies
            // `transform: scale(0.93)` to the whole control about its center,
            // and CSS transforms rescale hit testing without touching layout,
            // so the absolute target tracks the same centered box — 24px at
            // rest, 22.32px inset by 1.16px while the press lasts.
            let target_size = px(24. * scale);
            let target_inset = px((20. - 24. * scale) / 2.);
            let mut target = gpui::div()
                .id(id.clone())
                .absolute()
                .left(target_inset)
                .top(target_inset)
                .size(target_size)
                .flex()
                .items_center()
                .justify_center()
                .child(visual)
                .debug_selector(move || format!("select-clear-{index}"));
            if clear_enabled {
                let focus = focus_handle.clone();
                let clear = clear_selection.clone();
                target = util::track_interaction_on_mouse_down(target, slot, move |window, cx| {
                    window.focus(&focus, cx);
                    cx.stop_propagation();
                })
                .cursor(util::interactive_cursor(cx))
                .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation())
                .on_mouse_down(gpui::MouseButton::Middle, |_, _, cx| cx.stop_propagation())
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    window.prevent_default();
                    clear(window, cx);
                    if let Some(callback) = &button.on_click {
                        callback(event, window, cx);
                    }
                });
            }
            field = field.child(
                gpui::div()
                    .relative()
                    .size(px(20.))
                    // Each adjacent 24px target overhangs its slot by 2px.
                    .when(index > 0, |el| el.ml(px(4.)))
                    .flex_shrink_0()
                    .child(target),
            );
        }
        field
    }

    /// The absolute `.select__indicator` end slot.
    pub(super) fn trigger_indicator_slot(
        &mut self,
        mut field: gpui::Stateful<gpui::Div>,
        frame: &SelectFrame,
        colors: &herogpui_theme::ThemeColors,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Stateful<gpui::Div> {
        let is_open = frame.is_open;
        // `.select__indicator`: clear compositions reserve its absolute end
        // slot. HeroUI keeps one down-chevron in the tree and rotates it over
        // 150ms; do the same for the built-in SVG. A caller-provided trigger
        // indicator receives the live open state and owns its own pixels.
        let indicator = match self.trigger_indicator.take() {
            Some(render) => render(is_open),
            None => crate::anim::rotating_indicator_with_duration(
                &element_id::scoped(&self.id, "trigger-indicator"),
                is_open,
                gpui::svg()
                    .size(px(16.))
                    .path(icons::CHEVRON_DOWN)
                    .text_color(colors.muted)
                    .flex_shrink_0(),
                150,
                window,
                cx,
            ),
        };
        field = field.child(
            gpui::div()
                .absolute()
                .right(px(8.))
                .top_0()
                .bottom_0()
                .w(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .child(indicator),
        );
        field
    }

    /// The trigger's press: toggles the popover and reports the change.
    pub(super) fn trigger_toggle(
        &self,
        mut field: gpui::Stateful<gpui::Div>,
        frame: &SelectFrame,
    ) -> gpui::Stateful<gpui::Div> {
        let SelectFrame {
            is_open,
            ref open_own,
            multiple,
            ref keyboard_press_open,
            ref open_focus,
            ref trigger_pressed,
            ..
        } = *frame;
        if !self.is_disabled && (self.on_open_change.is_some() || open_own.is_some()) {
            let pending_open = Rc::new(Cell::new(is_open));
            for (action, next_open) in [
                (a11y::Action::Expand, true),
                (a11y::Action::Collapse, false),
            ] {
                let pending_open = pending_open.clone();
                let own = open_own.clone();
                let on_open_change = self.on_open_change.clone();
                let open_focus = open_focus.clone();
                field = field.a11y_action(action, move |_, window, cx| {
                    apply_select_a11y_action(
                        next_open,
                        &pending_open,
                        &own,
                        &on_open_change,
                        &open_focus,
                        window,
                        cx,
                    );
                });
            }
            let on_open_change = self.on_open_change.clone();
            let own = open_own.clone();
            let open = is_open;
            let pressed = trigger_pressed.clone();
            let keyboard_press_open = keyboard_press_open.clone();
            let open_focus = open_focus.clone();
            field = field
                .capture_any_mouse_down(move |_, _, cx| {
                    pressed.set(true);
                    let pressed = pressed.clone();
                    cx.defer(move |_| pressed.set(false));
                })
                .on_click(move |event, window, cx| {
                    // Enter and Space activate the highlighted option before
                    // gpui synthesizes this trigger click. Multiple selection
                    // keeps the popover open for the next pick.
                    let keyboard = matches!(event, gpui::ClickEvent::Keyboard(_));
                    let press_open = keyboard_press_open.update(cx, |value, _| value.take());
                    let started_open = if keyboard {
                        press_open.unwrap_or(open)
                    } else {
                        open
                    };
                    if multiple && started_open && keyboard {
                        return;
                    }
                    // A selection callback can close a controlled popup and
                    // redraw between key-down and key-up. Finish that press's
                    // close rather than toggling the new frame back open.
                    let next_open = !started_open;
                    if next_open == open {
                        return;
                    }
                    // An opening press arms the open strategy the next render's
                    // `seat_on_open` consumes: a keyboard activation (Enter or
                    // Space) opens onto the first row, a pointer press leaves
                    // the seat to a selected row or none.
                    if next_open {
                        open_focus.update(cx, |focus, _| {
                            *focus = Some(if keyboard {
                                crate::list_core::OpenFocus::First
                            } else {
                                crate::list_core::OpenFocus::None
                            });
                        });
                    }
                    // Uncontrolled: flip our own copy, or the trigger would be
                    // inert without a caller handler.
                    if let Some(held) = &own {
                        held.update(cx, |v, cx| {
                            *v = next_open;
                            cx.notify();
                        });
                    }
                    if let Some(cb) = &on_open_change {
                        cb(&next_open, window, cx);
                    }
                    // A pointer press the trigger consumed must not also
                    // activate whatever encloses it: gpui bubbles a click to
                    // every ancestor listener, so a select embedded in a
                    // clickable row -- a menu row hosting an inline select,
                    // a pressable card -- opened its popup and fired the
                    // enclosing handler from one press, which typically
                    // dismissed the surface the popup had just opened over.
                    // Only the pointer is stopped: a keyboard activation is
                    // synthesized on the focused element, so there is no
                    // ancestor press to suppress, and stopping it would take
                    // the key away from a parent's own bindings.
                    if !keyboard {
                        cx.stop_propagation();
                    }
                });
        }
        field
    }

    /// The root: the trigger alone, or wrapped with its label and description.
    pub(super) fn field_root(&self, field: impl IntoElement) -> gpui::Div {
        // listbox panel
        let mut root = gpui::div().relative();
        root = if self.full_width {
            root.w_full()
        } else {
            root.max_w(px(320.))
        };
        if self.label.is_some() || self.description.is_some() {
            let mut wrapper = gpui::div().flex().flex_col().gap(px(4.)).w_full();
            // Reuse the shared field slots so the required/invalid/disabled
            // treatments match every other control.
            if let Some(label) = &self.label {
                wrapper = wrapper.child(
                    crate::field::Label::new(label.clone())
                        .is_required(self.is_required)
                        .is_disabled(self.is_disabled)
                        .is_invalid(self.is_invalid),
                );
            }
            wrapper = wrapper.child(field);
            if !self.is_invalid {
                if let Some(desc) = &self.description {
                    wrapper = wrapper.child(crate::field::Description::new(desc.clone()));
                }
            }
            root = root.child(wrapper);
        } else {
            root = root.child(field);
        }
        root
    }

    /// Escape, and — for an empty list — the outside press.
    pub(super) fn root_dismissals(&self, mut root: gpui::Div, frame: &SelectFrame) -> gpui::Div {
        let SelectFrame {
            ref open_own,
            ref dismissal_token,
            ..
        } = *frame;
        let overlay_active = frame.overlay_phase != util::OverlayPhase::Closed;
        let escape_own = open_own.clone();
        let escape_cb = self.on_open_change.clone();
        root =
            util::dismiss_on_escape_with_token(root, dismissal_token.clone(), move |window, cx| {
                if let Some(held) = &escape_own {
                    held.update(cx, |v, cx| {
                        *v = false;
                        cx.notify();
                    });
                }
                if let Some(cb) = &escape_cb {
                    cb(&false, window, cx);
                }
                util::DismissResult::Handled
            });

        if overlay_active && self.items.is_empty() {
            let dismiss_own = open_own.clone();
            let dismiss_cb = self.on_open_change.clone();
            root = util::dismiss_on_press_outside_with_token(
                root,
                dismissal_token.clone(),
                move |window, cx| {
                    if let Some(held) = &dismiss_own {
                        held.update(cx, |v, cx| {
                            *v = false;
                            cx.notify();
                        });
                    }
                    if let Some(cb) = &dismiss_cb {
                        cb(&false, window, cx);
                    }
                    util::DismissResult::Handled
                },
            );
        }
        root
    }

    /// The popover's scrolling `ListBox` surface: `bg-overlay`, the panel
    /// radius, the dark-mode hairline and the overlay shadow.
    pub(super) fn panel_surface(
        &self,
        base: &str,
        base_id: &gpui::ElementId,
        radius: Pixels,
        colors: &herogpui_theme::ThemeColors,
        layout: &herogpui_theme::LayoutTheme,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        // `useListBox` is named through `useField`, i.e. by the same
        // `<Label>` the trigger points at.
        let list_name = self.aria_label.clone().or(self.label.clone());
        gpui::div()
            .w_full()
            .when_some(self.panel_min_width, |panel, width| panel.min_w(width))
            .flex()
            .flex_col()
            .p(self.panel_padding.unwrap_or(px(6.)))
            .bg(colors.overlay.background)
            .rounded(radius)
            // v3 gives a floating panel no border: `.popover` and friends are
            // `bg-overlay shadow-overlay` and a radius, and dark mode's
            // inset hairline is what separates the panel from the page.
            .when_some(layout.overlay_hairline, |el, hairline| {
                el.border(layout.border_width).border_color(hairline)
            })
            .shadow(layout.overlay_shadow.clone())
            // `.select__popover` is `overflow-y-auto`: a long list scrolls
            // rather than being clipped. gpui needs an id for that.
            .id(element_id::scoped(base_id, "scroll"))
            // RAC's `Select` puts a `ListBox` inside the popover, and
            // `react-aria/dist/private/listbox/useListBox.mjs` is one
            // literal `role: 'listbox'` with `'aria-orientation'`
            // defaulting to vertical. The scroller *is* that list here:
            // the rows are its children.
            .map(|el| {
                a11y::observe(el, cx, None, |el| {
                    el.a11y_named(a11y::Role::ListBox, &a11y::Name::maybe(list_name))
                        .a11y_multiselectable(self.selection_mode == SelectionMode::Multiple)
                        .a11y_orientation(herogpui_core::Orientation::Vertical)
                })
            })
            .debug_selector({
                let base = base.to_owned();
                move || format!("{base}-panel")
            })
            // `overscroll-contain` upstream: a wheel over the popup must
            // not scroll the page behind it (ColorPicker pattern).
            .occlude()
            // RAC caps the popover at the available viewport height
            // (`calculatePosition`'s `getMaxHeight`); the positioner
            // below re-lays the panel out with that cap, so the panel
            // carries a viewport-relative bound rather than a fixed one.
            .max_h_full()
    }

    /// The listbox popover: panel surface, dismissal, rows and motion.
    pub(super) fn popover(
        &mut self,
        frame: SelectFrame,
        custom_indicator_width: Option<Pixels>,
        colors: &herogpui_theme::ThemeColors,
        layout: &herogpui_theme::LayoutTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Deferred {
        let SelectFrame {
            open_own,
            overlay_phase,
            dismissal_token,
            resolved_placement,
            entry_placement,
            multiple,
            selected,
            value_own,
            selected_keys,
            indices_own,
            keys,
            focus_handle,
            cursor_at,
            selection_range,
            list_scroll_now,
            panel_scroll_now,
            list_core,
            anchor_bounds,
            trigger_pressed,
            ..
        } = frame;
        // The `debug_selector` spellings `pickers_deep.rs` queries on --
        // labels, not ids; the ids beside them derive from `self.id`.
        let base = format!("select-list-{}", self.id);
        let base_id = element_id::scoped(&self.id, "list");
        let options_len = self.items.len();
        let panel_interactive = overlay_phase == util::OverlayPhase::Open;
        // The entry zoom interpolates the panel's own radius, so one
        // binding feeds both the painted shape and the animation.
        let radius = self.radius.unwrap_or_else(|| util::picker_radius(cx));
        let panel = self.panel_surface(&base, &base_id, radius, colors, layout, cx);

        // React Aria dismisses the list on a press outside it. Escape is
        // already read by the trigger's key handler, so only the press half
        // is added here. A press that started on the trigger is not an
        // outside press: the trigger's own click owns the close (and the
        // click only fires because the down was not stolen as a dismissal).
        let dismiss_own = open_own.clone();
        let dismiss_cb = self.on_open_change.clone();
        let mut panel =
            util::dismiss_on_press_outside_with_token(panel, dismissal_token, move |window, cx| {
                if trigger_pressed.get() {
                    return util::DismissResult::Declined;
                }
                if let Some(held) = &dismiss_own {
                    held.update(cx, |v, cx| {
                        *v = false;
                        cx.notify();
                    });
                }
                if let Some(cb) = &dismiss_cb {
                    cb(&false, window, cx);
                }
                util::DismissResult::Handled
            });

        // `useOption` adds the set position only under virtualization;
        // `row_height` is what turns this list into a windowed one.
        let row_virtualized = self.row_height.is_some();
        let row_disabled_opacity = layout.disabled_opacity;
        // Everything a row reads, owned: `uniform_list`'s callback is
        // `'static` and is called again on every scroll, so it cannot
        // borrow `self` -- and one row builder for both paths is what keeps
        // a virtual list drawing the same row as a short one.
        let items = self.items.clone();
        let sections = self.sections.clone();
        let opt_disabled_keys = self.disabled_keys.clone();
        // The key list the range is resolved against and the enabled
        // keys that may join it, for the Shift-click extension.
        let collection_rows: Vec<SharedString> = keys.clone();
        let selectable_rows: Vec<SharedString> = (0..options_len)
            .filter(|i| !self.disabled_keys.contains(&keys[*i]))
            .map(|i| keys[i].clone())
            .collect();
        let range_rows = selection_range;
        let focus_rows = focus_handle;
        let indicator: Option<Rc<dyn Fn(bool) -> gpui::AnyElement>> =
            self.indicator.take().map(Rc::from);
        let item_leading: Option<Rc<dyn Fn(&SharedString, bool) -> Option<gpui::AnyElement>>> =
            self.item_leading.take().map(Rc::from);
        let on_change_all = self.on_selection_change_all.clone();
        let on_change_one = self.on_selection_change.clone();
        let value_own = value_own;
        let open_own = open_own;
        let form_state_rows = self.form_state.clone();
        let on_close = self.on_open_change.clone();
        let base_row = base;
        let base_row_id = base_id.clone();
        let row_text_size = self.row_text_size.unwrap_or(util::FIELD_TEXT);
        let row_padding_x = self.row_padding_x.unwrap_or(px(10.));
        let row_font_family = self.row_font_family.clone();
        let row_padding_y = self.row_padding_y.unwrap_or(px(6.));
        let rows = SelectRows {
            colors: colors.clone(),
            row_hover_bg: self.row_hover_bg,
            row_foreground: self.row_foreground,
            row_hover_foreground: self.row_hover_foreground,
            multiple,
            selected,
            selected_keys,
            cursor_at,
            panel_interactive,
            options_len,
            row_virtualized,
            row_disabled_opacity,
            items,
            sections,
            opt_disabled_keys,
            collection_rows,
            selectable_rows,
            range_rows,
            core: list_core,
            focus_rows,
            indicator,
            custom_indicator_width,
            item_leading,
            item_content: self.item_content.clone(),
            on_change_all,
            on_change_one,
            indices_own,
            value_own,
            open_own,
            form_state_rows,
            on_close,
            base_row,
            base_row_id,
            row_text_size,
            row_padding_x,
            row_font_family,
            row_padding_y,
        };

        let gutter = util::focus_ring_gutter(cx);
        // HeroUI 3.2.7 applies mt-1 only between direct ListBox children.
        // In a virtual list the sole child owns the row positions instead.
        let gap = self
            .panel_gap
            .unwrap_or(if row_virtualized { px(0.) } else { px(4.) });
        match self.row_height {
            // Virtual: only the rows in view are built, which is what makes
            // a thousand options affordable. The list itself is the scroll
            // container: `Infer` sizes it from its rows — the full
            // natural height on the positioner's measure pass (so the
            // flip sees the real extent, like upstream's `overlaySize`),
            // capped to the available height on the capped pass — while
            // the ListBox surface stays unclipped so the uniform_list's
            // own gutter (`p(gutter).m(-gutter)`) keeps all four focus-ring
            // edges intact even when `panel_padding` is zero.
            Some(row_height) => {
                panel = panel.child(
                    gpui::uniform_list(
                        element_id::scoped(&base_id, "rows"),
                        options_len,
                        move |range, _window, cx| {
                            range
                                .map(|i| {
                                    let row = rows.row(i, Some(row_height), _window, cx);
                                    if gap <= px(0.) {
                                        return row;
                                    }
                                    gpui::div()
                                        .h(row_height + gap)
                                        .child(row)
                                        .into_any_element()
                                })
                                .collect::<Vec<_>>()
                        },
                    )
                    .track_scroll(&list_scroll_now)
                    .with_sizing_behavior(gpui::ListSizingBehavior::Infer)
                    .when(options_len > 0, |list| {
                        list.p(gutter).m(-gutter).mb(-gutter - gap)
                    }),
                );
            }
            None => {
                panel = panel.child(util::focus_guttered_scroll_viewport(
                    element_id::scoped(&base_id, "viewport"),
                    &panel_scroll_now,
                    gap,
                    gutter,
                    (0..options_len).map(|i| rows.row(i, None, window, cx)),
                ));
            }
        }

        let (slide_x, slide_y) = crate::popover::placement_entry_offset(entry_placement);
        let zoom = crate::anim::ZoomBox::panel(self.panel_padding.unwrap_or(px(6.)), radius);
        let zoom = crate::anim::ZoomBox {
            slide_x: (slide_x != 0.0).then(|| px(slide_x)),
            slide_y: (slide_y != 0.0).then(|| px(slide_y)),
            ..zoom
        };
        let panel = if overlay_phase == util::OverlayPhase::Exiting {
            crate::anim::exiting(
                panel,
                element_id::scoped(&base_id, "panel-out"),
                zoom,
                crate::anim::Motion::LIST_OUT,
                cx,
            )
        } else {
            crate::anim::entering_zoom(
                panel,
                element_id::scoped(&base_id, "panel"),
                zoom,
                crate::anim::Motion::LIST_IN,
                cx,
            )
        };
        // RAC positions the popover against the trigger with an 8px gap,
        // flips it when the other side has more room, and caps it at the
        // available viewport height past a 12px inset — which `Select`
        // inherits unchanged from `useOverlayPosition`/`Popover`.
        util::floating(
            crate::popover::scrollable_field_popover_with_resolved_placement(
                anchor_bounds,
                self.placement,
                Some(resolved_placement),
                panel,
            ),
        )
    }
}

/// Shared field-and-row theme destinations across `Select`, `Autocomplete`, and `ComboBox`.
pub(crate) struct SelectFieldTargets<'a> {
    pub(crate) variant: &'a mut FieldVariant,
    pub(crate) variant_is_set: bool,
    pub(crate) field: &'a mut util::FieldBox,
    pub(crate) row_height: &'a mut Option<Pixels>,
    pub(crate) row_padding_x: &'a mut Option<Pixels>,
    pub(crate) row_padding_y: &'a mut Option<Pixels>,
    pub(crate) radius: &'a mut Option<Pixels>,
    pub(crate) row_hover_bg: &'a mut Option<gpui::Hsla>,
    pub(crate) row_foreground: &'a mut Option<gpui::Hsla>,
    pub(crate) row_hover_foreground: &'a mut Option<gpui::Hsla>,
}

/// Folds the shared trigger-box and option-row fields of `SelectStyle` under explicit overrides.
pub(crate) fn apply_select_field_theme(
    select_theme: &herogpui_theme::SelectStyle,
    targets: SelectFieldTargets<'_>,
    colors: &herogpui_theme::ThemeColors,
) {
    if !targets.variant_is_set {
        if let Some(variant) = select_theme.variant {
            *targets.variant = variant;
        }
    }
    targets.field.height = targets.field.height.or(select_theme.height);
    targets.field.padding_x = targets.field.padding_x.or(select_theme.padding_x);
    targets.field.padding_y = targets.field.padding_y.or(select_theme.padding_y);
    if !targets.field.is_bare_is_set {
        if let Some(is_bare) = select_theme.is_bare {
            targets.field.is_bare = is_bare;
        }
    }
    *targets.row_height = targets.row_height.or(select_theme.row_height);
    *targets.row_padding_x = targets.row_padding_x.or(select_theme.row_padding_x);
    *targets.row_padding_y = targets.row_padding_y.or(select_theme.row_padding_y);
    *targets.radius = targets.radius.or(select_theme.radius);
    if targets.row_hover_bg.is_none() {
        *targets.row_hover_bg = select_theme.row_hover_bg.map(|color| color.resolve(colors));
    }
    if targets.row_foreground.is_none() {
        *targets.row_foreground = select_theme
            .row_foreground
            .map(|color| color.resolve(colors));
    }
    if targets.row_hover_foreground.is_none() {
        *targets.row_hover_foreground = select_theme
            .row_hover_foreground
            .map(|color| color.resolve(colors));
    }
}
