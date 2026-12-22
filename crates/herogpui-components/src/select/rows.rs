use super::render::*;
use super::*;

/// Everything an option row reads, owned: `uniform_list`'s callback is
/// `'static` and is called again on every scroll, so it cannot borrow the
/// Select -- and one row builder for both paths is what keeps a virtual list
/// drawing the same row as a short one.
pub(super) struct SelectRows {
    /// The theme tokens the row draws with, copied out: `cx.colors()` hands
    /// back a borrow of the app, which a `'static` closure cannot hold.
    pub(super) colors: herogpui_theme::ThemeColors,
    pub(super) row_hover_bg: Option<gpui::Hsla>,
    pub(super) row_foreground: Option<gpui::Hsla>,
    pub(super) row_hover_foreground: Option<gpui::Hsla>,
    pub(super) multiple: bool,
    pub(super) selected: Option<SharedString>,
    pub(super) selected_keys: Vec<SharedString>,
    pub(super) cursor_at: Option<usize>,
    pub(super) panel_interactive: bool,
    pub(super) options_len: usize,
    pub(super) row_virtualized: bool,
    pub(super) row_disabled_opacity: f32,
    pub(super) items: Vec<PickerItem>,
    pub(super) sections: Vec<(SharedString, SharedString)>,
    pub(super) opt_disabled_keys: HashSet<SharedString>,
    pub(super) collection_rows: Vec<SharedString>,
    pub(super) selectable_rows: Vec<SharedString>,
    pub(super) range_rows: gpui::Entity<SelectSelectionRange>,
    pub(super) core: crate::list_core::ListCore,
    pub(super) focus_rows: gpui::FocusHandle,
    pub(super) indicator: Option<Rc<dyn Fn(bool) -> gpui::AnyElement>>,
    pub(super) custom_indicator_width: Option<Pixels>,
    pub(super) item_leading: Option<Rc<dyn Fn(&SharedString, bool) -> Option<gpui::AnyElement>>>,
    pub(super) item_content: Option<
        std::sync::Arc<dyn Fn(&SharedString, bool, &mut Window, &mut App) -> gpui::AnyElement>,
    >,
    pub(super) on_change_all: Option<OnSelectionChangeAll>,
    pub(super) on_change_one: Option<OnSelectionChange>,
    pub(super) indices_own: Option<gpui::Entity<Vec<SharedString>>>,
    pub(super) value_own: Option<gpui::Entity<Option<SharedString>>>,
    pub(super) open_own: Option<gpui::Entity<bool>>,
    pub(super) form_state_rows: Rc<RefCell<crate::form::LiveFormFieldState>>,
    pub(super) on_close: Option<OnOpenChange>,
    pub(super) base_row: String,
    pub(super) base_row_id: gpui::ElementId,
    pub(super) row_text_size: Pixels,
    pub(super) row_padding_x: Pixels,
    pub(super) row_font_family: Option<SharedString>,
    pub(super) row_padding_y: Pixels,
}

impl SelectRows {
    /// One option row, with its section header when one precedes it.
    pub(super) fn row(
        &self,
        i: usize,
        fixed_h: Option<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let Self {
            ref colors,
            multiple,
            ref selected,
            ref selected_keys,
            cursor_at,
            panel_interactive,
            options_len,
            row_virtualized,
            row_disabled_opacity,
            ref items,
            ref sections,
            ref opt_disabled_keys,
            ref focus_rows,
            ref indicator,
            custom_indicator_width,
            ref item_leading,
            ref item_content,
            ref base_row,
            ref base_row_id,
            row_text_size,
            row_padding_x,
            ref row_font_family,
            row_padding_y,
            ..
        } = *self;
        let row_muted = colors.muted;
        let row_fg = self.row_foreground.unwrap_or(colors.foreground);
        let row_hover_bg = self.row_hover_bg.unwrap_or(colors.default.color);
        let row_hover_fg = self.row_hover_foreground;
        let base = &base_row;
        let base_id = &base_row_id;
        let opt = &items[i];
        let row_key = opt.key().clone();
        let focus_click = focus_rows.clone();
        let mut rows = Vec::new();
        // `ListBox.Section`'s `Header`: `text-xs` in the muted colour,
        // above the option it introduces.
        if let Some((_, label)) = sections.iter().find(|(at, _)| at == &row_key) {
            rows.push(
                gpui::div()
                    .px(px(8.))
                    .pt(px(6.))
                    .pb(px(4.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(row_muted)
                    .child(label.to_string())
                    .into_any_element(),
            );
        }
        let is_sel = if multiple {
            selected_keys.contains(&row_key)
        } else {
            selected.as_ref() == Some(&row_key)
        };
        let has_indicator_slot = indicator.is_some() || is_sel;
        let indicator_slot_width = custom_indicator_width
            .filter(|w| *w > px(16.))
            .unwrap_or(px(16.));
        let indicator_pr = custom_indicator_width
            .filter(|w| *w > px(16.))
            .map_or(SELECT_INDICATOR_GUTTER, |w| {
                (w + px(12.)).max(SELECT_INDICATOR_GUTTER)
            });
        let opt_disabled = opt_disabled_keys.contains(&row_key);
        let row_selector = format!("{base}-opt-{i}");
        let mut item = gpui::div()
                        .id(element_id::indexed(base_id, "opt", i))
                        // `useOption.mjs`: `role: 'option'` with
                        // `'aria-selected': selectionMode !== 'none' ?
                        // isSelected : undefined`. A Select's list always
                        // selects, so the flag is unconditional here. Its
                        // `aria-posinset`/`aria-setsize` pair is set only
                        // `if (isVirtualized)`, which is exactly this port's
                        // `row_height` path.
                        .debug_selector(move || row_selector)
                        .flex()
                        .items_center()
                        .justify_between()
                        // Every menu row in v3 is a `.list-box-item`: `min-h-9
                        // rounded-2xl px-2 py-1.5 gap-3` at `text-sm`. A
                        // `row_height` list is virtualized, and its rows are
                        // exactly that tall -- the 36px floor would otherwise
                        // overflow any shorter row it was asked for.
                        .map(|item| match fixed_h {
                            Some(row_h) => item.h(row_h),
                            None => item.min_h(util::FIELD_HEIGHT),
                        })
                        .rounded(util::soft_radius(cx))
                        .px(row_padding_x)
                        .py(row_padding_y)
                        .gap(SELECT_ROW_GAP)
                        .text_size(row_text_size)
                        .line_height(px(20.))
                        // HeroUI's list-box item reserves `pe-7` whenever its
                        // indicator slot is present; the indicator itself is
                        // absolute at the inline end. Keeping it out of flex
                        // flow prevents long labels from pushing the checkmark.
                        .relative()
                        .when(has_indicator_slot, |row| row.pr(indicator_pr));
        if let Some(family) = row_font_family.clone() {
            item = item.font_family(family);
        }

        if opt_disabled {
            item = item.opacity(row_disabled_opacity);
        } else if panel_interactive {
            // `useOption.onHoverStart`: pointer hover seats the virtual
            // cursor for the next arrow key — `shouldFocusOnHover` — while
            // a keyboard-active session (`focus_visible`) keeps it. Real
            // focus stays on the trigger; only the cursor moves, and the
            // row ring stays gated on `shows_focus_ring`.
            item = self.core.seat_on_hover(
                item.cursor(util::interactive_cursor(cx)).hover(move |s| {
                    let s = s.bg(row_hover_bg);
                    match row_hover_fg {
                        Some(fg) => s.text_color(fg),
                        None => s,
                    }
                }),
                row_key.clone(),
            );
        }

        // `.list-box-item[data-selected]` is indicator-only in v3:
        // selection does not recolour or bold the option label.
        item = item.text_color(row_fg);

        // `status-focused` is an overlay shadow in v3. A border
        // changes the row's content geometry when the cursor moves.
        // The ring goes on `item` rather than on anything the press
        // ramp below produces: `anim::pressed_with_background_ramp`
        // refines this same element, and `item` is the one that both
        // carries `soft_radius` and holds the cursor the ring reports.
        item = util::with_focus_ring_overlay(
            item,
            util::shows_focus_ring(cursor_at == Some(i), cx),
            true,
            util::soft_radius(cx),
            Vec::new(),
            cx,
        );

        // HeroUI's ListBox.Item does not add an ellipsis rule. Keep
        // normal text flow in both natural and virtual rows; the
        // caller owns the fixed row geometry when `row_height` is
        // supplied, just as the upstream Virtualizer owns its
        // `rowHeight` layout.
        // `ListBox.Item`'s render function draws whatever precedes the
        // text. It goes in before the label so the row's `gap-3` sets
        // it off, and it is `flex_none` so a long label cannot squeeze
        // a swatch or avatar out of its own size.
        if let Some(render) = item_content {
            item = item.child(render(&row_key, is_sel, window, cx));
        } else {
            if let Some(render) = &item_leading {
                if let Some(content) = render(&row_key, is_sel) {
                    item = item.child(gpui::div().flex_none().flex().items_center().child(content));
                }
            }
            let label = gpui::div()
                .flex_1()
                .min_w_0()
                .whitespace_normal()
                .child(opt.label().to_string());
            #[cfg(test)]
            let label = crate::test_probe::observe_text_style("select-opt-label", label);
            item = item.child(label);
        }

        match &indicator {
            Some(render) => {
                item = item.child(
                    gpui::div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right(px(8.))
                        .w(indicator_slot_width)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(render(is_sel)),
                );
            }
            None if is_sel => {
                item = item.child(
                    gpui::div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right(px(8.))
                        .w(px(16.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            gpui::svg()
                                        .size(px(13.))
                                        .path(icons::CHECK)
                                        // HeroUI's default list-item indicator is
                                        // `text-default-foreground`, independent of
                                        // the accent selection role.
                                        .text_color(row_fg),
                        ),
                );
            }
            None => {}
        }

        // `.list-box-item:active` scales an option to 98% over the
        // pinned 250ms ease-out-quart transition. Wrap before the
        // selection listener is attached so the stable slot owns the
        // row's hit target and the click remains reachable after the
        // visual skin moves inside it.
        if panel_interactive && !opt_disabled {
            item = crate::anim::pressed_with_background_ramp(
                item,
                crate::anim::PressBox {
                    height: fixed_h.unwrap_or(util::FIELD_HEIGHT),
                    padding_x: Some(row_padding_x),
                    width: None,
                    min_width: None,
                    text_size: row_text_size,
                    line_height: px(20.),
                    gap: px(12.),
                    radius: util::soft_radius(cx),
                    shrink_x: false,
                    scale: crate::anim::PRESSED_SCALE_SUBTLE,
                },
                None,
                crate::anim::LIST_ITEM_PRESS,
                None,
                window,
                cx,
            );
        }

        item = item
                        .map(|el| a11y::observe(el, cx, None, |el| el.a11y_named(
                            a11y::Role::ListBoxOption,
                            &a11y::Name::labelled(opt.label().clone()),
                        )
                        .a11y_selected(is_sel)
            .a11y_state(ControlState::disabled(opt_disabled))
                        .when(row_virtualized, |item| {
                            item.a11y_set_position(i, options_len)
                        })))
                        // The trigger keeps the real focus while the list is
                        // open, and a cursor walks the rows -- upstream's
                        // `shouldUseVirtualFocus`. gpui states that relation
                        // on the descendant rather than on the container.
                        .when(cursor_at == Some(i), |item| item.a11y_active_descendant());

        if panel_interactive && !opt_disabled {
            item = self.attach_pick(item, row_key, focus_click);
        }

        rows.push(item.into_any_element());
        gpui::div()
                    .flex()
                    .flex_col()
                    // Keep the row wrapper at the panel's inline extent in
                    // both the natural and virtual paths. The stable press
                    // slot below uses `w_full`; without the same constraint
                    // on natural rows, a long label expands the wrapper to
                    // its min-content width and the option stops wrapping.
                    .w_full()
                    .when_some(fixed_h, |el, h| el.h(h))
                    .children(rows)
                    .into_any_element()
    }

    /// The row's pointer pick: a toggle or Shift extension in multiple mode,
    /// a select-and-close in single mode.
    pub(super) fn attach_pick(
        &self,
        mut item: gpui::Stateful<gpui::Div>,
        row_key: SharedString,
        focus_click: gpui::FocusHandle,
    ) -> gpui::Stateful<gpui::Div> {
        let Self {
            multiple,
            ref selected_keys,
            ref collection_rows,
            ref selectable_rows,
            ref range_rows,
            ref on_change_all,
            ref on_change_one,
            ref indices_own,
            ref value_own,
            ref open_own,
            ref form_state_rows,
            ref on_close,
            ..
        } = *self;
        if multiple {
            if indices_own.is_some() || on_change_all.is_some() {
                let current = selected_keys.clone();
                let own = indices_own.clone();
                let cb = on_change_all.clone();
                let form_state_pick = form_state_rows.clone();
                let range_click = range_rows.clone();
                let collection_click = collection_rows.clone();
                let selectable_click = selectable_rows.clone();
                let click_core = self.core.clone();
                let picked_key = row_key;
                item = item.on_click(move |ev, window, cx| {
                    // A pointer pick must not also activate whatever
                    // encloses the select: gpui bubbles a click to
                    // every ancestor listener, so a select hosted in
                    // a clickable row -- an `is_interactive` menu
                    // row, a pressable card -- fired the enclosing
                    // handler from the same press that picked an
                    // option. Only the pointer is stopped, matching
                    // the trigger: a keyboard activation is
                    // synthesized on the focused element, so there
                    // is no ancestor press to suppress, and stopping
                    // it would take the key away from a parent's own
                    // bindings.
                    if !matches!(ev, gpui::ClickEvent::Keyboard(_)) {
                        cx.stop_propagation();
                    }
                    // Pinned `useSelectableItem` seats the cursor
                    // on pointer press, so a Shift+Arrow, page, or
                    // Enter that follows starts from the clicked
                    // row rather than from a null or stale cursor.
                    click_core.set_cursor(Some(picked_key.clone()), cx);
                    // gpui's own focus-on-press would park focus
                    // on the row and deafen the trigger's key
                    // handler; the trigger is what holds focus so
                    // the open list stays keyboard-walkable.
                    window.focus(&focus_click, cx);
                    let mut next = current.clone();
                    // A Shift click extends from the anchor
                    // through `extendSelection`; an ordinary or
                    // platform-Mod click toggles and re-anchors on
                    // the add, the way pinned `toggleSelection`
                    // does -- a deselect only ends a raw `all`.
                    if ev.modifiers().shift {
                        let range = range_click.read(cx).clone();
                        next = extend_selection_range(
                            &current,
                            &collection_click,
                            &selectable_click,
                            &range,
                            &picked_key,
                        );
                        range_click.update(cx, |range, _| {
                            if range.anchor.is_none() {
                                range.anchor = Some(picked_key.clone());
                            }
                            range.current = Some(picked_key.clone());
                            range.is_all = false;
                        });
                    } else {
                        let added = !next.contains(&picked_key);
                        toggle_key(&mut next, &picked_key);
                        next = in_collection_order(&next, &collection_click);
                        if added {
                            range_click.update(cx, |range, _| {
                                range.anchor = Some(picked_key.clone());
                                range.current = Some(picked_key.clone());
                                range.is_all = false;
                            });
                        } else {
                            range_click.update(cx, |range, _| {
                                if range.is_all {
                                    *range = SelectSelectionRange::default();
                                }
                            });
                        }
                    }
                    if let Some(held) = &own {
                        form_state_pick.borrow_mut().value =
                            crate::form::FormValue::Keys(next.clone());
                        held.update(cx, |selected, cx| {
                            *selected = next.clone();
                            cx.notify();
                        });
                    }
                    if let Some(cb) = &cb {
                        cb(&next, window, cx);
                    }
                });
            }
        } else if on_change_one.is_some() || value_own.is_some() || open_own.is_some() {
            let on_select = on_change_one.clone();
            let on_close = on_close.clone();
            let value_own = value_own.clone();
            let open_own = open_own.clone();
            let form_state_pick = form_state_rows.clone();
            let picked_key = row_key;
            item = item.on_click(move |ev, window, cx| {
                // The same stop as the multi pick above: the pick
                // that closes the list must not fire the clickable
                // ancestor a hosted select sits in. Keyboard stays
                // live for the reason recorded there.
                if !matches!(ev, gpui::ClickEvent::Keyboard(_)) {
                    cx.stop_propagation();
                }
                // Uncontrolled: take the selection and close, or
                // choosing an option would do nothing.
                if let Some(held) = &value_own {
                    form_state_pick.borrow_mut().value =
                        crate::form::FormValue::Keys(vec![picked_key.clone()]);
                    held.update(cx, |v, cx| {
                        *v = Some(picked_key.clone());
                        cx.notify();
                    });
                }
                if let Some(held) = &open_own {
                    held.update(cx, |v, cx| {
                        *v = false;
                        cx.notify();
                    });
                }
                // A single-mode pick closes the popover, and a
                // caller who drives `isOpen` has to hear about it:
                // without this the keyed flag flipped while the
                // callback stayed silent, so a controlled caller
                // still saw the panel open and reopened it on the
                // next render. Reported exactly here by a pointer
                // pick; the Enter path's close is the trigger's
                // own click listener (gpui fires a focused
                // element's click on Enter), so it never reaches
                // this closure.
                if let Some(cb) = &on_close {
                    cb(&false, window, cx);
                }
                if let Some(f) = &on_select {
                    f(&Some(picked_key.clone()), window, cx);
                }
            });
        }
        item
    }
}
