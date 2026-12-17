#[cfg(test)]
mod suite {
    use super::super::render::OnOpenChange;
    use super::super::*;

    /// The Home/End gate takes the platform as an explicit bool, so this
    /// truth table is free of `cfg!` and mechanically proves both maps from
    /// any host: no macOS chord ever extends -- Shift and Alt+Shift move the
    /// cursor alone -- while Windows and Linux extend exactly from
    /// Control+Shift.
    #[test]
    fn shift_home_end_extends_only_from_control_outside_macos() {
        for key in ["home", "end"] {
            assert!(
                !shift_home_end_extends(key, true, true),
                "macOS registers no Home/End extension"
            );
            assert!(!shift_home_end_extends(key, false, true));
            assert!(
                shift_home_end_extends(key, true, false),
                "Control+Shift+{key} must extend on Windows and Linux"
            );
            assert!(
                !shift_home_end_extends(key, false, false),
                "plain Shift+{key} must only move the cursor"
            );
        }
    }

    /// Arrows and page keys never consult the Home/End gate: their forbidden
    /// extra chords are rejected earlier, by `exact_shift_navigation`.
    #[test]
    fn arrows_and_pages_skip_the_home_end_gate() {
        assert!(shift_home_end_extends("down", false, true));
        assert!(shift_home_end_extends("up", true, false));
        assert!(shift_home_end_extends("pagedown", false, false));
        assert!(shift_home_end_extends("pageup", true, true));
    }

    #[test]
    fn home_end_registration_follows_the_platform_maps() {
        let none = gpui::Modifiers::none();
        let mut shift = none;
        shift.shift = true;
        let mut alt = none;
        alt.alt = true;
        let mut alt_shift = alt;
        alt_shift.shift = true;
        let mut control = none;
        control.control = true;
        let mut control_shift = control;
        control_shift.shift = true;
        let mut platform = none;
        platform.platform = true;
        let mut platform_shift = platform;
        platform_shift.shift = true;
        let mut function = none;
        function.function = true;
        let mut function_alt = function;
        function_alt.alt = true;

        for modifiers in [none, shift, alt, alt_shift, function, function_alt] {
            assert!(
                home_end_registered(modifiers, true),
                "macOS must register {modifiers:?}"
            );
        }
        for modifiers in [control, control_shift, platform, platform_shift] {
            assert!(
                !home_end_registered(modifiers, true),
                "macOS must not register {modifiers:?}"
            );
        }
        for modifiers in [none, shift, control, control_shift, function] {
            assert!(
                home_end_registered(modifiers, false),
                "Windows and Linux must register {modifiers:?}"
            );
        }
        for modifiers in [alt, alt_shift, function_alt, platform, platform_shift] {
            assert!(
                !home_end_registered(modifiers, false),
                "Windows and Linux must not register {modifiers:?}"
            );
        }
    }

    #[test]
    fn default_value_text_matches_pinned_select_value() {
        let select = Select::new(
            "select-default-text",
            vec![
                PickerItem::new("alpha", "Alpha"),
                PickerItem::new("beta", "Beta"),
                PickerItem::new("gamma", "Gamma"),
            ],
        )
        .selection_mode(SelectionMode::Multiple)
        .selected_keys(["alpha", "beta", "gamma"].map(SharedString::from));

        assert_eq!(
            select.value_text_multiple(&select.selected_keys),
            "Alpha, Beta, and Gamma"
        );
        assert_eq!(
            format_selected_names(&["Alpha".into(), "Beta".into()]),
            "Alpha and Beta"
        );
        assert_eq!(
            Select::new("select-default-placeholder", Vec::new()).placeholder,
            "Select an item"
        );
    }

    /// The keyed selection channel: keys, not labels, address items, so two
    /// items may share a label without aliasing each other, the reads walk
    /// the collection however the keys were picked or listed, and keys the
    /// collection does not hold resolve to nothing.
    #[test]
    fn keys_address_items_and_reads_walk_the_collection() {
        let keys = |names: &[&str]| -> Vec<SharedString> {
            names.iter().copied().map(SharedString::from).collect()
        };
        let items = vec![
            PickerItem::new("a", "Paris"),
            PickerItem::new("b", "London"),
            PickerItem::new("c", "Paris"),
        ];
        // Same label, distinct keys: each key resolves to its own item.
        let select = Select::new("select-keyed", items).value(Some(SharedString::from("c")));
        assert_eq!(
            select.value_text_single(&select.selected),
            "Paris",
            "the key must resolve to its own item, never a same-label sibling"
        );
        // A multiple selection reports in collection order however it was
        // listed, and an unknown key resolves to nothing.
        assert_eq!(
            in_collection_order(&keys(&["c", "a", "zz"]), &keys(&["a", "b", "c"])),
            keys(&["a", "c"]),
            "reads must walk the collection and drop unresolvable keys"
        );
        assert_eq!(
            resolved_keys(&select.items, &None, &keys(&["c", "b"])),
            keys(&["b", "c"]),
            "the resolved set follows the collection's row order"
        );
        assert_eq!(
            resolved_keys(&select.items, &Some(SharedString::from("gone")), &[]),
            Vec::<SharedString>::new(),
            "a key with no item resolves to no selection"
        );
    }

    // The pinned `.select--secondary` hover fill is
    // `--select-trigger-bg-hover: var(--default-hover)`. The accessors differ
    // by one word and the wrong one still looks plausible on screen, so the
    // rendered trigger's hover fade is observed. (Popup rows hover the full
    // `bg-default`: the `tests/hover_overrides.rs` inventory entry for
    // `select.rs` `row_hover_bg`.) The trigger eases over the pinned 150ms
    // smooth transition; an invalid trigger keeps ownership of its chrome.
    #[gpui::test]
    fn trigger_hover_uses_the_pinned_tokens_and_smooth_transition(cx: &mut gpui::TestAppContext) {
        use herogpui_theme::ActiveTheme as _;
        for variant in [FieldVariant::Primary, FieldVariant::Secondary] {
            let rendered = crate::test_probe::render(cx, move |_, _| {
                Select::new("hover-select", vec![PickerItem::new("a", "A")])
                    .variant(variant)
                    .into_any_element()
            });
            let colors = cx.update(|cx| cx.colors().clone());
            let fade = rendered.fade("hover-fade");
            let (idle, hovered) = match variant {
                FieldVariant::Primary => (colors.field.background, colors.field.hover()),
                FieldVariant::Secondary => (colors.default.color, colors.default.hover()),
            };
            assert_eq!((fade.idle, fade.hovered), (idle, hovered), "{variant:?}");
            assert_ne!(fade.hovered, colors.default.soft_hover());
            assert_eq!(fade.duration_ms, Some(150));
            assert_eq!(fade.easing, crate::anim::HoverFadeEasing::EaseSmooth);
        }
        let invalid = crate::test_probe::render(cx, |_, _| {
            Select::new("invalid-select", vec![PickerItem::new("a", "A")])
                .is_invalid(true)
                .into_any_element()
        });
        assert!(!invalid.has_fade("hover-fade"));
    }

    #[gpui::test]
    fn option_rows_use_the_pinned_subtle_press_transition(cx: &mut gpui::TestAppContext) {
        let rendered = crate::test_probe::render(cx, |_, _| {
            Select::new("press-select", vec![PickerItem::new("a", "A")])
                .is_open(true)
                .into_any_element()
        });
        let ramp = rendered
            .presses
            .iter()
            .rfind(|p| p.ramp)
            .expect("an open Select presses its option rows through the shared ramp");
        assert_eq!(ramp.scale, crate::anim::PRESSED_SCALE_SUBTLE);
        assert_eq!(ramp.scale, 0.98, "the shared 98% press");
        assert!(ramp.radius > px(0.), "rows keep their own radius");
    }

    #[gpui::test]
    fn a11y_expand_and_collapse_update_open_focus_and_callbacks(cx: &mut gpui::TestAppContext) {
        use gpui::AppContext;
        use std::sync::{Arc, Mutex};

        let (_, vcx) = cx.add_window_view(|_, _| gpui::Empty);
        let events: Arc<Mutex<Vec<bool>>> = Arc::new(Mutex::new(Vec::new()));
        let recorded = events.clone();
        let cb: OnOpenChange = Arc::new(move |open, _, _| {
            recorded.lock().expect("test mutex").push(*open);
        });

        vcx.update(|window, cx| {
            let own = cx.new(|_| false);
            let open_focus = cx.new(|_| None);
            let cb_opt = Some(cb.clone());
            let pending = Rc::new(Cell::new(false));

            // Expand from closed -> opens, arms OpenFocus::First, fires callback
            apply_select_a11y_action(
                true,
                &pending,
                &Some(own.clone()),
                &cb_opt,
                &open_focus,
                window,
                cx,
            );
            assert!(*own.read(cx));
            assert_eq!(
                *open_focus.read(cx),
                Some(crate::list_core::OpenFocus::First)
            );
            assert_eq!(events.lock().expect("test mutex").as_slice(), [true]);

            // Redundant Expand while already open is a no-op
            apply_select_a11y_action(
                true,
                &pending,
                &Some(own.clone()),
                &cb_opt,
                &open_focus,
                window,
                cx,
            );
            assert_eq!(events.lock().expect("test mutex").as_slice(), [true]);

            // Collapse -> closes and fires callback
            apply_select_a11y_action(
                false,
                &pending,
                &Some(own.clone()),
                &cb_opt,
                &open_focus,
                window,
                cx,
            );
            assert!(!*own.read(cx));
            assert_eq!(events.lock().expect("test mutex").as_slice(), [true, false]);

            // Redundant Collapse while already closed is a no-op
            apply_select_a11y_action(
                false,
                &pending,
                &Some(own),
                &cb_opt,
                &open_focus,
                window,
                cx,
            );
            assert_eq!(events.lock().expect("test mutex").as_slice(), [true, false]);

            // Controlled mode (own = None): Expand then Collapse before repaint fires [true, false]
            events.lock().expect("test mutex").clear();
            let controlled_pending = Rc::new(Cell::new(false));
            apply_select_a11y_action(
                true,
                &controlled_pending,
                &None,
                &cb_opt,
                &open_focus,
                window,
                cx,
            );
            apply_select_a11y_action(
                false,
                &controlled_pending,
                &None,
                &cb_opt,
                &open_focus,
                window,
                cx,
            );
            assert_eq!(events.lock().expect("test mutex").as_slice(), [true, false]);
        });
    }

    #[gpui::test]
    fn fit_panel_width_caches_factories_and_handles_multiline_and_1000_virtual_rows(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::sync::atomic::Ordering;
        use std::sync::{Arc, Mutex};

        struct TestView(Box<dyn Fn(&mut Window, &mut Context<'_, Self>) -> gpui::AnyElement>);
        impl Render for TestView {
            fn render(
                &mut self,
                window: &mut Window,
                cx: &mut Context<'_, Self>,
            ) -> impl IntoElement {
                (self.0)(window, cx)
            }
        }

        cx.update(herogpui_theme::ThemeProvider::init);

        // 1. Multiline item & section labels with LF and CRLF must not panic in `shape_line`.
        let multi_width = Arc::new(Mutex::new(None::<Pixels>));
        let multi_out = multi_width.clone();
        let (_, vcx1) = cx.add_window_view(move |_, _| {
            TestView(Box::new(move |_, _| {
                let out = multi_out.clone();
                gpui::canvas(
                    move |_, window, cx| {
                        let s = Select::new(
                            "multi-line-sel",
                            vec![
                                PickerItem::new(
                                    "a",
                                    "Short line\nSecond Much Longer Wrapped Option",
                                ),
                                PickerItem::new("b", "Windows CRLF line\r\nNext"),
                            ],
                        )
                        .section_before("a", "Header line\nSubheading");
                        *out.lock().unwrap() = Some(s.intrinsic_panel_width(window, cx));
                    },
                    |_, _, _, _| {},
                )
                .size_full()
                .into_any_element()
            }))
        });
        vcx1.update(|window, _| window.refresh());
        let measured_multi = multi_width
            .lock()
            .unwrap()
            .expect("multiline intrinsic measurement");
        assert!(measured_multi > px(180.));

        // 2. Dynamic `item_content` and `item_leading` factories remeasure when captured state widens
        // while the panel remains open, and oversized custom `indicator` widths expand the panel and row slot.
        let wide_state = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let wide_render = wide_state.clone();
        let label_probe = Arc::new(Mutex::new(None::<gpui::Bounds<Pixels>>));
        let label_probe_render = label_probe.clone();
        let ind_probe = Arc::new(Mutex::new(None::<gpui::Bounds<Pixels>>));
        let ind_probe_render = ind_probe.clone();
        let (_, vcx2) = cx.add_window_view(move |_, _| {
            let wide_render = wide_render;
            let label_probe = label_probe_render;
            let ind_probe = ind_probe_render;
            TestView(Box::new(move |window, cx| {
                let is_wide = wide_render.load(Ordering::Relaxed);
                let label_probe = label_probe.clone();
                let ind_probe = ind_probe.clone();
                util::app_focus_root(
                    gpui::div().p(px(12.)).child(
                        gpui::div().w(px(70.)).child(
                            Select::new(
                                "dynamic-fit",
                                vec![PickerItem::new("a", "Short"), PickerItem::new("b", "Pick")],
                            )
                            .default_open(true)
                            .default_value(Some("a".into()))
                            .full_width(true)
                            .fit_panel_width(true)
                            .item_content(move |key, _sel, _, _| {
                                let label = if is_wide && key.as_ref() == "a" {
                                    "Much Wider Dynamic Option Content That Should Fit"
                                } else {
                                    "Ok"
                                };
                                let lp = label_probe.clone();
                                gpui::div()
                                    .flex_1()
                                    .flex()
                                    .child(label)
                                    .when(key.as_ref() == "a", |el| {
                                        el.child(
                                            gpui::canvas(
                                                move |bounds, _, _| {
                                                    *lp.lock().unwrap() = Some(bounds);
                                                },
                                                |_, _, _, _| {},
                                            )
                                            .size_0(),
                                        )
                                    })
                                    .into_any_element()
                            })
                            .indicator(move |sel| {
                                let ip = ind_probe.clone();
                                gpui::div()
                                    .w(if sel { px(80.) } else { px(12.) })
                                    .h(px(12.))
                                    .when(sel, |el| {
                                        el.child(
                                            gpui::canvas(
                                                move |bounds, _, _| {
                                                    *ip.lock().unwrap() = Some(bounds);
                                                },
                                                |_, _, _, _| {},
                                            )
                                            .size_0(),
                                        )
                                    })
                                    .into_any_element()
                            })
                            .on_selection_change(|_, _, _| {}),
                        ),
                    ),
                    window,
                    cx,
                )
                .into_any_element()
            }))
        });
        vcx2.update(|window, _| window.refresh());
        let narrow_panel = vcx2
            .debug_bounds("select-list-dynamic-fit-panel")
            .expect("narrow panel bounds");
        let label_b = label_probe.lock().unwrap().expect("label bounds");
        let ind_b = ind_probe.lock().unwrap().expect("indicator bounds");
        assert!(
            narrow_panel.size.width >= px(120.),
            "oversized 80px custom indicator must widen fitted panel beyond 70px trigger, got {:?}",
            narrow_panel.size.width
        );
        assert!(
            ind_b.origin.x >= label_b.origin.x + label_b.size.width || ind_b.size.width >= px(80.),
            "indicator must fit cleanly inside widened panel (ind={ind_b:?}, label={label_b:?})"
        );
        wide_state.store(true, Ordering::Relaxed);
        vcx2.update(|window, _| window.refresh());
        let widened_panel = vcx2
            .debug_bounds("select-list-dynamic-fit-panel")
            .expect("widened panel bounds");
        assert!(
            widened_panel.size.width > narrow_panel.size.width + px(80.),
            "dynamic item_content widening must expand cached panel width: before={:?}, after={:?}",
            narrow_panel.size.width,
            widened_panel.size.width
        );

        // 3. Direct `intrinsic_panel_width` reads live uncontrolled selection from keyed state.
        let live_sel_widths = Arc::new(Mutex::new(Vec::<Pixels>::new()));
        let live_sel_out = live_sel_widths.clone();
        let (_, vcx_sel) = cx.add_window_view(move |_, _| {
            TestView(Box::new(move |window, cx| {
                let sel = Select::new(
                    "live-sel-measure",
                    vec![PickerItem::new("a", "A"), PickerItem::new("b", "B")],
                )
                .default_open(true)
                .default_value(Some("a".into()))
                .item_content(|key, is_sel, _, _| {
                    let w = if key.as_ref() == "b" && is_sel {
                        px(260.)
                    } else {
                        px(20.)
                    };
                    gpui::div().w(w).h(px(24.)).into_any_element()
                });
                let measured = sel.intrinsic_panel_width(window, cx);
                live_sel_out.lock().unwrap().push(measured);
                util::app_focus_root(gpui::div().p(px(12.)).child(sel), window, cx)
                    .into_any_element()
            }))
        });
        vcx_sel.update(|window, _| window.refresh());
        vcx_sel.run_until_parked();
        let row_b = vcx_sel
            .debug_bounds("select-list-live-sel-measure-opt-1")
            .expect("row b bounds");
        vcx_sel.simulate_mouse_move(row_b.center(), None, gpui::Modifiers::none());
        vcx_sel.simulate_mouse_down(
            row_b.center(),
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        vcx_sel.simulate_mouse_up(
            row_b.center(),
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        vcx_sel.run_until_parked();
        vcx_sel.update(|window, _| window.refresh());
        let recorded_widths = live_sel_widths.lock().unwrap();
        assert!(
            recorded_widths.first().copied().unwrap() < px(200.)
                && recorded_widths.last().copied().unwrap() >= px(260.),
            "direct intrinsic_panel_width must observe live keyed selection changes: {recorded_widths:?}"
        );

        // 4. 1,000-row virtualized plain-label Select with `fit_panel_width(true)` caches & scrolls smoothly.
        let thousand: Vec<PickerItem> = (0..1000)
            .map(|i| PickerItem::new(format!("row-{i}"), format!("Virtualized Option Entry #{i}")))
            .collect();
        let (_, vcx3) = cx.add_window_view(move |_, _| {
            TestView(Box::new(move |window, cx| {
                util::app_focus_root(
                    gpui::div().p(px(12.)).child(
                        Select::new("virt-fit-1000", thousand.clone())
                            .default_open(true)
                            .row_height(px(32.))
                            .fit_panel_width(true),
                    ),
                    window,
                    cx,
                )
                .into_any_element()
            }))
        });
        vcx3.update(|window, _| window.refresh());
        vcx3.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(40.), px(90.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-320.))),
            ..Default::default()
        });
        vcx3.update(|window, _| window.refresh());
    }

    #[gpui::test]
    fn controlled_declined_expand_recovers_after_refresh_for_retry(cx: &mut gpui::TestAppContext) {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};

        struct ControlledSelectHost {
            accept: Arc<AtomicBool>,
            events: Arc<Mutex<Vec<bool>>>,
        }
        impl Render for ControlledSelectHost {
            fn render(
                &mut self,
                window: &mut Window,
                cx: &mut Context<'_, Self>,
            ) -> impl IntoElement {
                let accept = self.accept.clone();
                let events = self.events.clone();
                let is_open = accept.load(Ordering::Relaxed);
                util::app_focus_root(
                    gpui::div().child(
                        Select::new("ctrl-retry", vec![PickerItem::new("a", "Alpha")])
                            .is_open(is_open)
                            .on_open_change(move |open, _, _| {
                                events.lock().unwrap().push(*open);
                            }),
                    ),
                    window,
                    cx,
                )
            }
        }

        cx.update(herogpui_theme::ThemeProvider::init);
        let accept = Arc::new(AtomicBool::new(false));
        let events = Arc::new(Mutex::new(Vec::new()));
        let (_, vcx) = cx.add_window_view({
            let events = events.clone();
            move |_, _| ControlledSelectHost { accept, events }
        });
        vcx.update(|window, _| window.refresh());
        // Simulate a declined Expand followed by refresh, then a second Expand retry.
        vcx.update(|window, cx| {
            let pending = Rc::new(Cell::new(false));
            let open_focus = cx.new(|_| None);
            let ev = events.clone();
            let cb: Option<OnOpenChange> = Some(Arc::new(move |open, _, _| {
                ev.lock().unwrap().push(*open);
            }));
            apply_select_a11y_action(true, &pending, &None, &cb, &open_focus, window, cx);
        });
        vcx.update(|window, _| window.refresh());
        vcx.update(|window, cx| {
            let pending = Rc::new(Cell::new(false));
            let open_focus = cx.new(|_| None);
            let ev = events.clone();
            let cb: Option<OnOpenChange> = Some(Arc::new(move |open, _, _| {
                ev.lock().unwrap().push(*open);
            }));
            apply_select_a11y_action(true, &pending, &None, &cb, &open_focus, window, cx);
        });
        assert_eq!(events.lock().unwrap().as_slice(), [true, true]);
    }

    #[gpui::test]
    fn virtual_picker_row_labels_keep_normal_white_space_without_ellipsis(
        cx: &mut gpui::TestAppContext,
    ) {
        const LONG: &str = "A label long enough to exceed typical virtualized item width cleanly";
        let select_rendered = crate::test_probe::render(cx, |_, _| {
            Select::new("virt-sel-style", vec![PickerItem::new("long", LONG)])
                .row_height(px(36.))
                .default_open(true)
                .into_any_element()
        });
        let select_style = select_rendered.text_style("select-opt-label");
        assert_eq!(select_style.white_space, gpui::WhiteSpace::Normal);
        assert!(select_style.text_overflow.is_none());
        assert!(select_style.line_clamp.is_none());

        let auto_state = cx.new(|cx| crate::input::InputState::new(cx));
        let auto_rendered = crate::test_probe::render(cx, move |_, _| {
            crate::autocomplete::Autocomplete::new(
                auto_state.clone(),
                vec![PickerItem::new("long", LONG)],
            )
            .row_height(px(36.))
            .default_open(true)
            .into_any_element()
        });
        let auto_style = auto_rendered.text_style("autocomplete-opt-label");
        assert_eq!(auto_style.white_space, gpui::WhiteSpace::Normal);
        assert!(auto_style.text_overflow.is_none());
        assert!(auto_style.line_clamp.is_none());

        let cb_state = cx.new(|cx| crate::input::InputState::new(cx));
        let cb_rendered = crate::test_probe::render(cx, move |_, _| {
            crate::combo_box::ComboBox::new(cb_state.clone(), vec![PickerItem::new("long", LONG)])
                .row_height(px(36.))
                .default_open(true)
                .into_any_element()
        });
        let cb_style = cb_rendered.text_style("combobox-opt-label");
        assert_eq!(cb_style.white_space, gpui::WhiteSpace::Normal);
        assert!(cb_style.text_overflow.is_none());
        assert!(cb_style.line_clamp.is_none());
    }
}
