#[cfg(test)]
mod suite {
    use super::super::rows::*;
    use super::super::*;

    #[test]
    fn intrinsic_children_width_is_the_union_of_wide_children() {
        let bound = |x: f32, w: f32| gpui::Bounds {
            origin: gpui::point(px(x), px(0.)),
            size: gpui::size(px(w), px(10.)),
        };
        assert_eq!(intrinsic_children_width(&[]), 0.0);
        // One-pixel separator overlays and empty cells do not count.
        assert_eq!(
            intrinsic_children_width(&[bound(0., 1.), bound(40., 0.)]),
            0.0
        );
        assert_eq!(
            intrinsic_children_width(&[bound(10., 30.), bound(50., 20.), bound(0., 1.)]),
            60.0
        );
    }

    #[test]
    fn tree_column_padding_uses_one_rem_per_one_based_level() {
        assert_eq!(tree_column_padding(0), None);
        assert_eq!(tree_column_padding(1), Some(px(32.)));
        assert_eq!(tree_column_padding(2), Some(px(48.)));
        assert_eq!(tree_column_padding(3), Some(px(64.)));
    }

    #[test]
    fn a_new_column_starts_ascending() {
        let next = SortDescriptor::next(None, "name");
        assert_eq!(next, SortDescriptor::new("name", SortDirection::Ascending));
    }

    #[test]
    fn clicking_the_sorted_column_flips_it() {
        let current = SortDescriptor::new("name", SortDirection::Ascending);
        let next = SortDescriptor::next(Some(&current), "name");
        assert_eq!(next.direction, SortDirection::Descending);
        let back = SortDescriptor::next(Some(&next), "name");
        assert_eq!(back.direction, SortDirection::Ascending);
    }

    #[test]
    fn disabled_only_controlled_selection_is_indeterminate() {
        let selectable = vec![SharedString::from("alpha")];
        let selected = vec![SharedString::from("beta")];
        assert_eq!(select_all_flags(&selectable, &selected), (false, true));
    }

    #[test]
    fn switching_column_resets_to_ascending() {
        let current = SortDescriptor::new("name", SortDirection::Descending);
        let next = SortDescriptor::next(Some(&current), "size");
        assert_eq!(next, SortDescriptor::new("size", SortDirection::Ascending));
    }

    #[test]
    fn row_keys_fall_back_to_the_index() {
        let table = Table::new(vec!["A".into()])
            .row(vec![])
            .keyed_row("second", vec![])
            .row(vec![]);
        assert_eq!(
            table.row_keys(),
            vec![
                SharedString::from("0"),
                SharedString::from("second"),
                SharedString::from("2"),
            ]
        );
    }

    /// The Home/End gate takes the platform as an explicit bool, so this
    /// truth table is free of `cfg!` and mechanically proves both maps from
    /// any host: no macOS chord ever extends -- Shift and Alt+Shift move the
    /// focus alone -- while Windows and Linux extend exactly from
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
                "plain Shift+{key} must only move the focus"
            );
        }
    }

    /// The grid delegate's arrows never consult the Home/End gate: their
    /// forbidden extra chords are rejected earlier, by
    /// `exact_shift_navigation`.
    #[test]
    fn shift_navigation_keys_do_not_consult_the_home_end_gate() {
        for key in ["left", "right", "up", "down"] {
            assert!(shift_home_end_extends(key, false, true));
            assert!(shift_home_end_extends(key, true, false));
        }
    }

    /// The registration gate takes `Modifiers`, so the pinned chord map can
    /// be spelled out: macOS registers none, Shift, Alt, and Alt+Shift and
    /// every Control- or Meta-bearing chord is entirely inert, while
    /// Windows and Linux register none, Shift, Control, and Control+Shift
    /// and reject every Alt- or Meta-bearing chord. The upstream matcher
    /// sees only the browser's Alt/Control/Meta/Shift flags, so GPUI's
    /// `function` flag is ignored: `fn` stays registered on both maps, and
    /// it never rescues a chord the platform itself rejects.
    #[test]
    fn home_end_registration_matches_the_pinned_chord_map() {
        let none = gpui::Modifiers::none();
        let shift = gpui::Modifiers {
            shift: true,
            ..none
        };
        let alt = gpui::Modifiers { alt: true, ..none };
        let alt_shift = gpui::Modifiers { shift: true, ..alt };
        let function = gpui::Modifiers {
            function: true,
            ..none
        };
        let function_alt = gpui::Modifiers {
            alt: true,
            ..function
        };
        for modifiers in [none, shift, alt, alt_shift, function, function_alt] {
            assert!(
                home_end_registered(modifiers, true),
                "macOS must register {modifiers:?}"
            );
        }
        let control = gpui::Modifiers {
            control: true,
            ..none
        };
        let control_shift = gpui::Modifiers {
            shift: true,
            ..control
        };
        let platform = gpui::Modifiers {
            platform: true,
            ..none
        };
        let platform_shift = gpui::Modifiers {
            shift: true,
            ..platform
        };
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

    /// The keystroke spellings real events hand the gate: `ctrl` parses to
    /// the Control field the Windows/Linux registration admits and macOS
    /// vetoes, `cmd` to the platform field macOS vetoes, `alt-shift` to
    /// the chord that stays registered (focus-only) on macOS alone, and
    /// `fn` to the flag the browser matcher never sees, so it registers
    /// exactly like the bare key on both maps.
    #[test]
    fn keystroke_spellings_reach_the_registration_gate() {
        let ctrl_shift_home = gpui::Keystroke::parse("ctrl-shift-home").unwrap();
        assert!(home_end_registered(ctrl_shift_home.modifiers, false));
        assert!(!home_end_registered(ctrl_shift_home.modifiers, true));
        let cmd_shift_home = gpui::Keystroke::parse("cmd-shift-home").unwrap();
        assert!(!home_end_registered(cmd_shift_home.modifiers, true));
        let alt_shift_end = gpui::Keystroke::parse("alt-shift-end").unwrap();
        assert!(home_end_registered(alt_shift_end.modifiers, true));
        assert!(!home_end_registered(alt_shift_end.modifiers, false));
        let fn_home = gpui::Keystroke::parse("fn-home").unwrap();
        assert!(fn_home.modifiers.function);
        assert!(home_end_registered(fn_home.modifiers, true));
        assert!(home_end_registered(fn_home.modifiers, false));
    }

    #[gpui::test]
    fn table_header_preserves_caller_label_case_and_mounts_header_box(
        cx: &mut gpui::TestAppContext,
    ) {
        let (_, vcx) = crate::test_probe::render_in(cx, |_, _| {
            Table::new(vec!["Full Name".into()])
                .id("hdr-case")
                .into_any_element()
        });
        assert!(
            vcx.debug_bounds("table-header-track-0").is_some(),
            "header column must lay out"
        );
        vcx.simulate_accessibility_activation();
        let tree = vcx
            .update(|window, cx| {
                window.draw(cx).clear(cx);
                window.debug_a11y_tree_json()
            })
            .expect("a11y tree json");
        assert!(
            tree.contains("Full Name") && !tree.contains("FULL NAME"),
            "table column header must preserve caller casing in a11y tree: {tree}"
        );
    }

    /// The primary variant's rows sit in the rounded `.table__body`, whose
    /// top and bottom curves both bound the row run.
    #[test]
    fn primary_row_fills_round_to_the_body_on_the_edges_they_touch() {
        let body = px(16.);
        let wrapper = px(24.);
        assert_eq!(
            edge_corner_rounding(false, false, true, true, body, wrapper),
            (Some(body), Some(body))
        );
        // A footer sits below the body, so it never takes the body's curve.
        assert_eq!(
            edge_corner_rounding(false, true, true, true, body, wrapper),
            (Some(body), Some(body))
        );
        // A virtual body scrolled off either edge is cut straight there.
        assert_eq!(
            edge_corner_rounding(false, false, false, true, body, wrapper),
            (None, Some(body))
        );
        assert_eq!(
            edge_corner_rounding(false, false, true, false, body, wrapper),
            (Some(body), None)
        );
        assert_eq!(
            edge_corner_rounding(false, false, false, false, body, wrapper),
            (None, None)
        );
    }

    /// The secondary variant is flat, so the wrapper's corners are the only
    /// curve -- and the header always stands between them and the first row.
    #[test]
    fn secondary_row_fills_round_only_to_the_wrapper_bottom() {
        let body = px(16.);
        let wrapper = px(24.);
        assert_eq!(
            edge_corner_rounding(true, false, true, true, body, wrapper),
            (None, Some(wrapper))
        );
        // A footer takes the wrapper's bottom edge instead.
        assert_eq!(
            edge_corner_rounding(true, true, true, true, body, wrapper),
            (None, None)
        );
        assert_eq!(
            edge_corner_rounding(true, false, true, false, body, wrapper),
            (None, None)
        );
    }

    /// The header's sort chevron turns on the shared 100ms transition, open
    /// when the column sorts descending.
    #[gpui::test]
    fn the_sort_indicator_turns_over_100ms(cx: &mut gpui::TestAppContext) {
        for (direction, turned) in [
            (SortDirection::Ascending, false),
            (SortDirection::Descending, true),
        ] {
            let rendered = crate::test_probe::render(cx, move |_, _| {
                Table::new(vec![])
                    .id("sorted")
                    .column(TableColumn::new("Name").allows_sorting(true))
                    .sort_descriptor(SortDescriptor::new("Name", direction))
                    .on_sort_change(|_, _, _| {})
                    .into_any_element()
            });
            let turn = rendered.indicator("sort-indicator");
            assert_eq!(turn.duration_ms, 100);
            assert_eq!(turn.angle, std::f32::consts::PI);
            assert!(!turn.ease_out);
            assert_eq!(turn.expanded, turned, "{direction:?}");
        }
    }

    #[gpui::test]
    fn virtual_selectable_keys_are_not_materialized_on_every_render(cx: &mut gpui::TestAppContext) {
        use std::sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        };

        let key_calls = Arc::new(AtomicUsize::new(0));
        let row_calls = Arc::new(AtomicUsize::new(0));
        let keys_view = Arc::clone(&key_calls);
        let rows_view = Arc::clone(&row_calls);
        let (_, vcx) = crate::test_probe::render_in(cx, move |_, _| {
            let keys = Arc::clone(&keys_view);
            let rows = Arc::clone(&rows_view);
            Table::new(vec!["Name".into()])
                .id("vtbl-lazy")
                .selection_mode(SelectionMode::Multiple)
                .max_h(px(160.))
                .row_height(px(40.))
                .virtual_rows(
                    10_000,
                    "10k",
                    move |i| {
                        keys.fetch_add(1, Ordering::Relaxed);
                        format!("row-{i}").into()
                    },
                    move |i| {
                        rows.fetch_add(1, Ordering::Relaxed);
                        TableRow::new(vec![gpui::div()
                            .child(format!("Row {i}"))
                            .into_any_element()])
                    },
                )
                .into_any_element()
        });
        assert!(
            row_calls.load(Ordering::Relaxed) < 64,
            "virtual Table must only build visible rows, got {} calls",
            row_calls.load(Ordering::Relaxed)
        );

        let before_repaints = key_calls.load(Ordering::Relaxed);
        for _ in 0..3 {
            vcx.update(|w, _| w.refresh());
            vcx.run_until_parked();
        }
        assert_eq!(
            key_calls.load(Ordering::Relaxed),
            before_repaints,
            "re-rendering an unchanged virtual Table must reuse its cached projection instead of re-materializing selectable keys"
        );
    }
}
