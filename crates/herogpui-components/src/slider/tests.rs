#[cfg(test)]
mod suite {
    use super::super::motion::*;
    use super::super::stepping::*;
    use super::super::*;

    #[test]
    fn slider_decimals_keep_fractional_values_without_widening_noise() {
        for (value, expected) in [
            (0.4_f32, 0.4_f64),
            (0.8, 0.8),
            (-0.1, -0.1),
            (1e-9, 1e-9),
            (12., 12.),
        ] {
            assert_eq!(slider_decimal(value), expected);
        }
        let format = herogpui_core::NumberFormat::decimal().maximum_fraction_digits(12);
        assert_eq!(
            format_value_labels(&[0.4, 0.8], Some(&format)),
            ["0.4", "0.8"]
        );
    }

    #[test]
    fn range_output_formats_every_thumb_and_joins_the_labels() {
        let format = herogpui_core::NumberFormat::currency("USD");
        let labels = format_value_labels(&[20., 80.], Some(&format));
        assert_eq!(default_output(&labels), "$20.00 \u{2013} $80.00");
    }

    // The `data-fill-start` / `data-fill-end` rules of v3.2.4's SliderTrack:
    // a single thumb's fill grows from the low end (`fillWidth > 0`), and
    // either form ends when its fill reaches 100%.
    #[test]
    fn fill_start_follows_single_and_range_track_rules() {
        assert!(!fill_reaches_start(1, 0.0, 0.0));
        assert!(fill_reaches_start(1, 0.0, 0.25));
        assert!(!fill_reaches_start(2, 0.25, 0.75));
        assert!(fill_reaches_start(2, 0.0, 0.75));
    }

    #[test]
    fn fill_end_requires_the_full_range() {
        assert!(!fill_reaches_end(0.99));
        assert!(fill_reaches_end(1.0));
    }

    #[gpui::test]
    fn default_thumb_drag_scale_uses_a_keyed_reduced_motion_transition(
        cx: &mut gpui::TestAppContext,
    ) {
        use crate::test_probe::{painted_quads, render_in};
        use gpui::{
            point, px, IntoElement as _, Modifiers, MouseButton, ParentElement as _, Styled as _,
        };
        use herogpui_theme::ActiveTheme as _;
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
            time::Duration,
        };

        let thumb_rects =
            |quads: &[gpui::Quad], scale: f32, fill: gpui::Hsla| -> Vec<(f32, f32, f32, f32)> {
                let mut seen: Vec<Bounds<gpui::ScaledPixels>> = Vec::new();
                let mut out = Vec::new();
                for q in quads {
                    if q.background.as_solid() == Some(fill) && !seen.contains(&q.bounds) {
                        seen.push(q.bounds);
                        out.push((
                            q.bounds.origin.x.0 / scale,
                            q.bounds.origin.y.0 / scale,
                            q.bounds.size.width.0 / scale,
                            q.bounds.size.height.0 / scale,
                        ));
                    }
                }
                out.sort_by(|a, b| a.0.total_cmp(&b.0));
                out
            };

        // 1. Rendered range slider: dragging thumb 0 animates only thumb 0
        // over 250ms ease-out while thumb 1 stays untouched.
        let (_, vcx) = render_in(cx, |_, _| {
            gpui::div()
                .w(px(300.))
                .p(px(24.))
                .child(Slider::new("drag-scale", 20.0).default_values([20.0, 80.0]))
                .into_any_element()
        });
        let fill = vcx.update(|_, cx| cx.colors().accent.foreground);
        let scale = vcx.update(|window, _| window.scale_factor());
        let rest = thumb_rects(&painted_quads(vcx), scale, fill);
        assert_eq!(rest.len(), 2, "two inner thumbs at rest: {rest:?}");
        assert!(
            (rest[0].2 - 24.).abs() < 0.2 && (rest[0].3 - 16.).abs() < 0.2,
            "thumb 0 rests at 24x16, got {:?}",
            rest[0]
        );
        assert!(
            (rest[1].2 - 24.).abs() < 0.2 && (rest[1].3 - 16.).abs() < 0.2,
            "thumb 1 rests at 24x16, got {:?}",
            rest[1]
        );

        let thumb0_center = point(
            px(rest[0].0 + rest[0].2 / 2.),
            px(rest[0].1 + rest[0].3 / 2.),
        );
        vcx.simulate_mouse_down(thumb0_center, MouseButton::Left, Modifiers::none());
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        assert!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)) > 0,
            "starting a drag must launch the thumb scale animation"
        );
        let start = thumb_rects(&vcx.update(|w, _| w.painted_quads()), scale, fill);
        assert!(
            (start[0].2 - 24.).abs() < 0.2,
            "thumb 0 must ease from 24px rather than snapping on frame 0: {:?}",
            start[0]
        );

        // At 240ms (< 250ms), the animation is still running; at 260ms it has
        // settled to 0.9x (~21.6x14.4, within device-pixel rounding) while
        // thumb 1 stayed at 24x16.
        vcx.executor().advance_clock(Duration::from_millis(240));
        assert!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)) > 0,
            "250ms thumb transition must still be running at 240ms"
        );
        vcx.executor().advance_clock(Duration::from_millis(20));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            0,
            "250ms thumb transition must settle by 260ms"
        );
        let settled = thumb_rects(&vcx.update(|w, _| w.painted_quads()), scale, fill);
        assert!(
            (settled[0].2 - 21.6).abs() <= 0.6 && (settled[0].3 - 14.4).abs() <= 0.6,
            "dragged thumb 0 must settle to 0.9x scale (~21.6x14.4), got {:?}",
            settled[0]
        );
        assert!(
            (settled[1].2 - 24.).abs() < 0.2 && (settled[1].3 - 16.).abs() < 0.2,
            "undragged thumb 1 must stay at 24x16 (keyed per-thumb motion), got {:?}",
            settled[1]
        );

        // 2. Exact `Curve::Out` midpoint over `250ms`: at t = 50ms / 250ms = 0.2,
        // `Curve::Out.at(0.2) == 0.5`, so 1.0 -> 0.9 reaches 0.95 (whereas a
        // linear ramp would still be at 0.98).
        let target = Rc::new(Cell::new(1.0_f32));
        let observed = Rc::new(RefCell::new(None::<Rc<Cell<f32>>>));
        let target_in_view = target.clone();
        let observed_in_view = observed.clone();
        let (_, motion_vcx) = render_in(cx, move |window, cx| {
            let id = gpui::ElementId::Name("curve-probe".into());
            let frame = slider_thumb_motion(&id, 0, target_in_view.get(), window, cx);
            *observed_in_view.borrow_mut() = Some(frame.scale.clone());
            frame.render(gpui::div(), false)
        });
        motion_vcx.update(|w, cx| w.simulate_next_frame(cx));
        target.set(0.9);
        motion_vcx.update(|w, _| w.refresh());
        motion_vcx.run_until_parked();
        motion_vcx
            .executor()
            .advance_clock(Duration::from_millis(50));
        motion_vcx.update(|w, cx| w.simulate_next_frame(cx));
        motion_vcx.update(|w, _| w.refresh());
        motion_vcx.run_until_parked();
        let mid_scale = observed.borrow().as_ref().expect("thumb motion cell").get();
        assert!(
            (mid_scale - 0.95).abs() < 0.01,
            "50ms into a 250ms Curve::Out transition must be at 0.95, got {mid_scale}"
        );

        // 3. Reduced motion skips the drag scale animation altogether.
        cx.update(|cx| herogpui_theme::set_reduce_motion(true, cx));
        let (_, still_vcx) = render_in(cx, |_, _| {
            gpui::div()
                .w(px(300.))
                .p(px(24.))
                .child(Slider::new("drag-still", 50.0))
                .into_any_element()
        });
        let still_rest = thumb_rects(&painted_quads(still_vcx), scale, fill);
        assert_eq!(still_rest.len(), 1);
        let center = point(
            px(still_rest[0].0 + still_rest[0].2 / 2.),
            px(still_rest[0].1 + still_rest[0].3 / 2.),
        );
        still_vcx.simulate_mouse_down(center, MouseButton::Left, Modifiers::none());
        still_vcx.update(|w, cx| w.simulate_next_frame(cx));
        still_vcx.update(|w, _| w.refresh());
        still_vcx.run_until_parked();
        assert_eq!(
            still_vcx.update(|w, cx| w.simulate_next_frame(cx)),
            0,
            "reduced motion must schedule no thumb animation"
        );
        let still_drag = thumb_rects(&still_vcx.update(|w, _| w.painted_quads()), scale, fill);
        assert!(
            (still_drag[0].2 - 24.).abs() < 0.2 && (still_drag[0].3 - 16.).abs() < 0.2,
            "reduced motion keeps the resting 24x16 thumb size while dragging: {:?}",
            still_drag[0]
        );
    }

    #[gpui::test]
    fn slider_output_uses_shared_tabular_numeric_features(cx: &mut gpui::TestAppContext) {
        use crate::test_probe::{painted_quads, render_in};
        use crate::SliderMark;
        use gpui::{px, IntoElement as _, ParentElement as _, Styled as _};
        use std::{cell::RefCell, rc::Rc};

        let output_features: Rc<RefCell<Option<gpui::FontFeatures>>> = Rc::default();
        let mark_features: Rc<RefCell<Option<gpui::FontFeatures>>> = Rc::default();
        let out_sink = output_features.clone();
        let mark_sink = mark_features.clone();
        let (_, vcx) = render_in(cx, move |_, _| {
            let out_sink = out_sink.clone();
            let mark_sink = mark_sink.clone();
            Slider::new("tabular", 50.0)
                .output(move |_, _| {
                    let out_sink = out_sink.clone();
                    gpui::canvas(
                        move |_, window, _| {
                            *out_sink.borrow_mut() = Some(window.text_style().font_features);
                        },
                        |_, _, _, _| {},
                    )
                    .size(px(1.))
                    .into_any_element()
                })
                .marks([SliderMark::new(50.0).child(
                    gpui::canvas(
                        move |_, window, _| {
                            *mark_sink.borrow_mut() = Some(window.text_style().font_features);
                        },
                        |_, _, _, _| {},
                    )
                    .size(px(1.)),
                )])
                .into_any_element()
        });
        let _ = painted_quads(vcx);

        let out_ff = output_features
            .borrow()
            .clone()
            .expect("slider output probe must lay out");
        assert!(
            out_ff
                .tag_value_list()
                .iter()
                .any(|(tag, value)| tag == "tnum" && *value == 1),
            "slider output must inherit tabular numerals (`tnum`), got {out_ff:?}"
        );
        let mark_ff = mark_features
            .borrow()
            .clone()
            .expect("slider mark probe must lay out");
        assert!(
            mark_ff
                .tag_value_list()
                .iter()
                .any(|(tag, value)| tag == "tnum" && *value == 1),
            "slider marks must inherit tabular numerals (`tnum`), got {mark_ff:?}"
        );
    }

    #[test]
    fn resolve_slider_a11y_action_handles_snapping_steps_continuous_and_invalid_inputs() {
        use crate::a11y::{Action, ActionData};

        // SetValue snaps to step and clamps within finite bounds.
        assert_eq!(
            resolve_slider_a11y_action(
                Action::SetValue,
                Some(&ActionData::NumericValue(37.0)),
                0.0,
                100.0,
                5.0,
                &[],
                20.0,
            ),
            Some(35.0)
        );
        assert_eq!(
            resolve_slider_a11y_action(
                Action::SetValue,
                Some(&ActionData::NumericValue(f64::MAX)),
                0.0,
                100.0,
                5.0,
                &[],
                20.0,
            ),
            Some(100.0)
        );

        // Reject non-finite values, wrong ActionData variants, and missing data.
        for bad in [
            Some(ActionData::NumericValue(f64::NAN)),
            Some(ActionData::NumericValue(f64::INFINITY)),
            Some(ActionData::NumericValue(f64::NEG_INFINITY)),
            Some(ActionData::Value("bad".into())),
            None,
        ] {
            assert_eq!(
                resolve_slider_a11y_action(
                    Action::SetValue,
                    bad.as_ref(),
                    0.0,
                    100.0,
                    5.0,
                    &[],
                    20.0,
                ),
                None
            );
        }

        // Invalid bounds are rejected across all actions.
        for (min, max) in [
            (100.0, 0.0),
            (f32::NAN, 100.0),
            (0.0, f32::NAN),
            (f32::NEG_INFINITY, 100.0),
            (0.0, f32::INFINITY),
        ] {
            assert_eq!(
                resolve_slider_a11y_action(
                    Action::SetValue,
                    Some(&ActionData::NumericValue(50.0)),
                    min,
                    max,
                    5.0,
                    &[],
                    20.0,
                ),
                None
            );
            assert_eq!(
                resolve_slider_a11y_action(Action::Increment, None, min, max, 5.0, &[], 20.0),
                None
            );
            assert_eq!(
                resolve_slider_a11y_action(Action::Decrement, None, min, max, 5.0, &[], 20.0),
                None
            );
        }

        // Discrete .steps(...) visits exact stops.
        let steps = [10.0, 35.0, 80.0];
        let v1 = resolve_slider_a11y_action(Action::Increment, None, 0.0, 100.0, 1.0, &steps, 10.0)
            .unwrap();
        assert_eq!(v1, 35.0);
        let v2 = resolve_slider_a11y_action(Action::Increment, None, 0.0, 100.0, 1.0, &steps, v1)
            .unwrap();
        assert_eq!(v2, 80.0);
        let v3 = resolve_slider_a11y_action(Action::Decrement, None, 0.0, 100.0, 1.0, &steps, v2)
            .unwrap();
        assert_eq!(v3, 35.0);

        // Continuous step == 0.0 uses (max - min) / 100.0.
        let c1 = resolve_slider_a11y_action(Action::Increment, None, 0.0, 200.0, 0.0, &[], 25.0)
            .unwrap();
        assert_eq!(c1, 27.0);
        let c2 =
            resolve_slider_a11y_action(Action::Decrement, None, 0.0, 200.0, 0.0, &[], c1).unwrap();
        assert_eq!(c2, 25.0);
        let c3 =
            resolve_slider_a11y_action(Action::Decrement, None, 0.0, 200.0, 0.0, &[], c2).unwrap();
        assert_eq!(c3, 23.0);

        // Fractional min offset precision (min = 0.25, step = 0.1) must preserve min's decimal places.
        assert_eq!(
            resolve_slider_a11y_action(
                Action::SetValue,
                Some(&ActionData::NumericValue(0.35)),
                0.25,
                1.0,
                0.1,
                &[],
                0.25,
            ),
            Some(0.35)
        );
        assert_eq!(
            resolve_slider_a11y_action(Action::Increment, None, 0.25, 1.0, 0.1, &[], 0.25,),
            Some(0.35)
        );
    }

    #[gpui::test]
    fn range_set_thumb_clamps_to_neighbor_and_reports_end_values(cx: &mut gpui::TestAppContext) {
        use gpui::AppContext;
        use std::sync::{Arc, Mutex};

        let (_, vcx) = cx.add_window_view(|_, _| gpui::Empty);
        let all_changes: Arc<Mutex<Vec<Vec<f32>>>> = Arc::new(Mutex::new(Vec::new()));
        let recorded = all_changes.clone();
        let on_all: Option<OnChangeAll> = Some(Arc::new(move |vals: &[f32], _, _| {
            recorded.lock().expect("test mutex").push(vals.to_vec());
        }));

        vcx.update(|window, cx| {
            let range_own = Some(cx.new(|_| vec![20.0_f32, 80.0]));
            let next_raw = resolve_slider_a11y_action(
                crate::a11y::Action::SetValue,
                Some(&crate::a11y::ActionData::NumericValue(f64::MAX)),
                0.0,
                100.0,
                5.0,
                &[],
                20.0,
            )
            .unwrap();
            let result = set_thumb(
                0,
                next_raw,
                &[20.0, 80.0],
                ThumbSinks {
                    range_mode: true,
                    range_own: &range_own,
                    on_change: &None,
                    on_change_all: &on_all,
                    own: &None,
                },
                window,
                cx,
            );
            assert_eq!(result, vec![80.0, 80.0]);
            assert_eq!(
                range_own.as_ref().unwrap().read(cx).as_slice(),
                [80.0, 80.0]
            );
            assert_eq!(
                all_changes.lock().expect("test mutex").as_slice(),
                [vec![80.0, 80.0]]
            );
        });
    }

    #[test]
    fn resolve_slider_a11y_action_handles_sub_f32_steps_and_invalid_steps() {
        use crate::a11y::{Action, ActionData};

        // `0..1` with `step = 1e-39` must not overflow f32 division into infinity/NaN.
        assert_eq!(
            resolve_slider_a11y_action(
                Action::SetValue,
                Some(&ActionData::NumericValue(0.5)),
                0.0,
                1.0,
                1e-39,
                &[],
                0.0,
            ),
            Some(0.5)
        );

        // Negative or non-finite step and non-finite current values are rejected.
        for bad_step in [-1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(
                resolve_slider_a11y_action(
                    Action::SetValue,
                    Some(&ActionData::NumericValue(50.0)),
                    0.0,
                    100.0,
                    bad_step,
                    &[],
                    20.0,
                ),
                None
            );
        }
        assert_eq!(
            resolve_slider_a11y_action(Action::Increment, None, 0.0, 100.0, 1.0, &[], f32::NAN,),
            None
        );
    }

    #[gpui::test]
    fn apply_slider_a11y_action_handles_unsnapped_range_consecutive_actions_form_sync_and_end_callbacks(
        cx: &mut gpui::TestAppContext,
    ) {
        use crate::a11y::Action;
        use gpui::AppContext;
        use std::{
            cell::RefCell,
            collections::HashSet,
            rc::Rc,
            sync::{Arc, Mutex},
        };

        let (_, vcx) = cx.add_window_view(|_, _| gpui::Empty);

        vcx.update(|window, cx| {
            // 1. Uncontrolled range with initially unsnapped `[27., 80.]` and `steps([10., 35., 80.])`:
            // Increment then Decrement before repaint moves `27 -> 35 -> 80 -> 35`, syncing form and end callbacks.
            let steps = [10.0_f32, 35.0, 80.0];
            let range_own = Some(cx.new(|_| vec![27.0_f32, 80.0]));
            let initial_snapped: Vec<f32> = range_own
                .as_ref()
                .unwrap()
                .read(cx)
                .iter()
                .copied()
                .map(|v| snap_value(v, 0.0, 100.0, 1.0, &steps))
                .collect();
            assert_eq!(initial_snapped, vec![35.0, 80.0]);
            let pending = Rc::new(RefCell::new(initial_snapped));
            let range_changes: Arc<Mutex<Vec<Vec<f32>>>> = Arc::new(Mutex::new(Vec::new()));
            let range_ends: Arc<Mutex<Vec<Vec<f32>>>> = Arc::new(Mutex::new(Vec::new()));
            let rc_log = range_changes.clone();
            let re_log = range_ends.clone();
            let on_all: Option<OnChangeAll> = Some(Arc::new(move |vals: &[f32], _, _| {
                rc_log.lock().unwrap().push(vals.to_vec());
            }));
            let on_end_all: Option<OnChangeAll> = Some(Arc::new(move |vals: &[f32], _, _| {
                re_log.lock().unwrap().push(vals.to_vec());
            }));
            let form_state = live_form_state();
            let thumb0_state = live_form_state();
            let form_thumbs = Rc::new(RefCell::new(vec![thumb0_state.clone()]));
            let disabled_keys = HashSet::new();
            let range_commit = SliderCommitContext {
                range_mode: true,
                range_own: range_own.clone(),
                own: None,
                on_change: None,
                on_change_all: on_all,
                on_change_end: None,
                on_change_end_all: on_end_all,
                form_state,
                form_thumb_states: form_thumbs,
                disabled_keys: disabled_keys.clone(),
                is_disabled: false,
            };

            apply_slider_a11y_action(
                SliderA11yAction {
                    action: Action::Increment,
                    data: None,
                },
                0,
                SliderScale {
                    min: 0.0,
                    max: 100.0,
                    step: 1.0,
                    steps: &steps,
                },
                &pending,
                &range_commit,
                window,
                cx,
            );
            apply_slider_a11y_action(
                SliderA11yAction {
                    action: Action::Decrement,
                    data: None,
                },
                0,
                SliderScale {
                    min: 0.0,
                    max: 100.0,
                    step: 1.0,
                    steps: &steps,
                },
                &pending,
                &range_commit,
                window,
                cx,
            );

            assert_eq!(
                range_own.as_ref().unwrap().read(cx).as_slice(),
                [35.0, 80.0]
            );
            assert_eq!(
                range_changes.lock().unwrap().as_slice(),
                [vec![80.0, 80.0], vec![35.0, 80.0]]
            );
            assert_eq!(
                range_ends.lock().unwrap().as_slice(),
                [vec![80.0, 80.0], vec![35.0, 80.0]]
            );
            assert_eq!(
                thumb0_state.borrow().value,
                crate::form::FormValue::Number(35.0)
            );

            // 2. Controlled single slider (`own = None`): consecutive Increment then Decrement before
            // repaint advances `pending_thumbs` cleanly `20 -> 25 -> 20`.
            let single_pending = Rc::new(RefCell::new(vec![20.0_f32]));
            let single_changes: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
            let single_ends: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
            let sc_log = single_changes.clone();
            let se_log = single_ends.clone();
            let on_one: Option<OnChange> = Some(Arc::new(move |val: &f32, _, _| {
                sc_log.lock().unwrap().push(*val);
            }));
            let on_end_one: Option<OnChange> = Some(Arc::new(move |val: &f32, _, _| {
                se_log.lock().unwrap().push(*val);
            }));
            let single_form = live_form_state();
            let single_form_thumbs = Rc::new(RefCell::new(Vec::new()));
            let single_commit = SliderCommitContext {
                range_mode: false,
                range_own: None,
                own: None,
                on_change: on_one,
                on_change_all: None,
                on_change_end: on_end_one,
                on_change_end_all: None,
                form_state: single_form.clone(),
                form_thumb_states: single_form_thumbs,
                disabled_keys,
                is_disabled: false,
            };

            apply_slider_a11y_action(
                SliderA11yAction {
                    action: Action::Increment,
                    data: None,
                },
                0,
                SliderScale {
                    min: 0.0,
                    max: 100.0,
                    step: 5.0,
                    steps: &[],
                },
                &single_pending,
                &single_commit,
                window,
                cx,
            );
            apply_slider_a11y_action(
                SliderA11yAction {
                    action: Action::Decrement,
                    data: None,
                },
                0,
                SliderScale {
                    min: 0.0,
                    max: 100.0,
                    step: 5.0,
                    steps: &[],
                },
                &single_pending,
                &single_commit,
                window,
                cx,
            );

            assert_eq!(single_changes.lock().unwrap().as_slice(), [25.0, 20.0]);
            assert_eq!(single_ends.lock().unwrap().as_slice(), [25.0, 20.0]);
            assert_eq!(
                single_form.borrow().value,
                crate::form::FormValue::Number(20.0)
            );
        });
    }

    /// What a screen reader reaches on a rendered range slider: the AccessKit
    /// handlers the thumbs registered, delivered through
    /// `test_probe::a11y_frame` because the test platform cannot send a request.
    fn range_slider_frame(
        cx: &mut gpui::TestAppContext,
        slider: impl Fn() -> Slider + 'static,
    ) -> (&mut gpui::VisualTestContext, crate::test_probe::A11yFrame) {
        use gpui::IntoElement as _;
        let (_, vcx) = crate::test_probe::render_in(cx, move |_, _| slider().into_any_element());
        let frame = crate::test_probe::a11y_frame(vcx);
        (vcx, frame)
    }

    #[gpui::test]
    fn a11y_set_value_clamps_to_the_neighbouring_thumb_and_ends_the_change(
        cx: &mut gpui::TestAppContext,
    ) {
        use crate::a11y::{Action, ActionData};
        use std::{cell::RefCell, rc::Rc};

        let changes: Rc<RefCell<Vec<Vec<f32>>>> = Rc::default();
        let ends: Rc<RefCell<Vec<Vec<f32>>>> = Rc::default();
        let (changed, ended) = (changes.clone(), ends.clone());
        let (vcx, frame) = range_slider_frame(cx, move || {
            let (changed, ended) = (changed.clone(), ended.clone());
            Slider::new("range", 20.0)
                .aria_label("Range")
                .step(5.0)
                .default_values([20.0, 80.0])
                .on_change_all(move |values, _, _| changed.borrow_mut().push(values.to_vec()))
                .on_change_end_all(move |values, _, _| ended.borrow_mut().push(values.to_vec()))
        });
        assert_eq!(frame.count(Action::SetValue), 2, "one handler per thumb");
        // Past the second thumb: the first thumb stops at its neighbour.
        frame.invoke(
            vcx,
            Action::SetValue,
            0,
            Some(ActionData::NumericValue(95.0)),
        );
        assert_eq!(changes.borrow().last(), Some(&vec![80.0, 80.0]));
        assert_eq!(ends.borrow().as_slice(), [vec![80.0, 80.0]]);
        // A value that is not a number changes nothing and ends nothing.
        frame.invoke(
            vcx,
            Action::SetValue,
            1,
            Some(ActionData::NumericValue(f64::NAN)),
        );
        frame.invoke(vcx, Action::SetValue, 1, None);
        assert_eq!(changes.borrow().len(), 1);
        assert_eq!(ends.borrow().len(), 1);
    }

    #[gpui::test]
    fn a11y_increment_and_decrement_move_one_step(cx: &mut gpui::TestAppContext) {
        use crate::a11y::Action;
        use std::{cell::RefCell, rc::Rc};

        let changes: Rc<RefCell<Vec<f32>>> = Rc::default();
        let changed = changes.clone();
        let (vcx, frame) = range_slider_frame(cx, move || {
            let changed = changed.clone();
            Slider::new("single", 20.0)
                .aria_label("Single")
                .step(5.0)
                .default_value(20.0)
                .on_change(move |value, _, _| changed.borrow_mut().push(*value))
        });
        frame.invoke(vcx, Action::Increment, 0, None);
        assert_eq!(changes.borrow().as_slice(), [25.0]);
        let frame = crate::test_probe::a11y_frame(vcx);
        frame.invoke(vcx, Action::Decrement, 0, None);
        frame.invoke(vcx, Action::Decrement, 0, None);
        assert_eq!(changes.borrow().as_slice(), [25.0, 20.0, 15.0]);
    }

    #[gpui::test]
    fn a_disabled_thumb_or_slider_registers_no_a11y_actions(cx: &mut gpui::TestAppContext) {
        use crate::a11y::Action;

        let (_, frame) = range_slider_frame(cx, || {
            Slider::new("range", 20.0)
                .aria_label("Range")
                .default_values([20.0, 80.0])
                .disabled_keys([1usize])
        });
        for action in [Action::SetValue, Action::Increment, Action::Decrement] {
            assert_eq!(frame.count(action), 1, "{action:?}: only the enabled thumb");
        }
        let (_, frame) = range_slider_frame(cx, || {
            Slider::new("off", 20.0).aria_label("Off").is_disabled(true)
        });
        for action in [Action::SetValue, Action::Increment, Action::Decrement] {
            assert_eq!(frame.count(action), 0, "{action:?}: disabled slider");
        }
    }

    #[gpui::test]
    fn invalid_bounds_ignore_every_a11y_action(cx: &mut gpui::TestAppContext) {
        use crate::a11y::{Action, ActionData};
        use std::{cell::RefCell, rc::Rc};

        let changes: Rc<RefCell<Vec<f32>>> = Rc::default();
        let changed = changes.clone();
        let (vcx, frame) = range_slider_frame(cx, move || {
            let changed = changed.clone();
            Slider::new("invalid", 20.0)
                .aria_label("Invalid")
                .min_value(100.0)
                .max_value(0.0)
                .default_value(20.0)
                .on_change(move |value, _, _| changed.borrow_mut().push(*value))
        });
        frame.invoke(vcx, Action::Increment, 0, None);
        frame.invoke(vcx, Action::Decrement, 0, None);
        frame.invoke(
            vcx,
            Action::SetValue,
            0,
            Some(ActionData::NumericValue(50.0)),
        );
        assert!(changes.borrow().is_empty());
    }
}
