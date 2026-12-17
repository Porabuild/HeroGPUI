#[cfg(test)]
mod suite {
    use super::super::*;

    #[gpui::test]
    fn input_group_context_preserves_editor_overrides(cx: &mut gpui::TestAppContext) {
        let state = cx.new(|cx| InputState::new(cx));
        let label = SharedString::from("Price");
        let hint = SharedString::from("In dollars");
        let error = SharedString::from("Negative amount");
        let grouped =
            Input::new(&state).group_context(Some(&label), Some(&hint), Some(&error), true, true);
        assert_eq!(grouped.a11y_label.as_ref(), Some(&label));
        assert!(grouped.description.is_none());
        assert_eq!(grouped.error_message.as_ref(), Some(&error));
        assert!(grouped.is_required && grouped.is_invalid);

        let named = Input::new(&state)
            .aria_label("Wholesale price")
            .is_required(true)
            .group_context(Some(&label), Some(&hint), None, false, false);
        assert_eq!(named.a11y_label.as_deref(), Some("Wholesale price"));
        assert_eq!(named.description.as_ref(), Some(&hint));
        assert!(named.is_required && !named.is_invalid);
    }

    /// Backspace, Delete and the arrow keys step by extended grapheme
    /// cluster: an emoji with a skin-tone modifier, a ZWJ family, a flag and
    /// a decomposed accent are each one caret stop and one deletion.
    #[gpui::test]
    fn editing_steps_by_grapheme_cluster(cx: &mut gpui::TestAppContext) {
        // "e" + COMBINING ACUTE, thumbs-up + skin tone, family ZWJ sequence,
        // the Ukrainian flag (two regional indicators).
        let value = "ae\u{301}b\u{1F44D}\u{1F3FD}\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{1F1FA}\u{1F1E6}";
        let state = cx.new(|cx| InputState::with_value(cx, value));
        cx.update(|cx| {
            state.update(cx, |s, _| {
                let len = s.value.chars().count();
                s.cursor = len;
                // One Backspace removes the whole flag.
                assert!(backspace(s));
                assert_eq!(s.value, value.trim_end_matches(['\u{1F1FA}', '\u{1F1E6}']));
                // One Left skips the whole ZWJ family; Delete removes it.
                move_left(s, false);
                assert!(delete(s));
                assert_eq!(s.value, "ae\u{301}b\u{1F44D}\u{1F3FD}");
                // Backspace takes the thumbs-up and its modifier together.
                move_right(s, false);
                assert!(backspace(s));
                assert_eq!(s.value, "ae\u{301}b");
                // Left from the end lands before "b", then before "é" as one
                // stop; Right returns past the combining mark, never inside.
                move_left(s, false);
                move_left(s, false);
                assert_eq!(s.cursor, 1);
                move_right(s, false);
                assert_eq!(s.cursor, 3);
                // Backspace removes the base letter and its accent at once.
                assert!(backspace(s));
                assert_eq!(s.value, "ab");
                assert_eq!(s.cursor, 1);
                // Shift+Right extends the selection by one cluster.
                move_right(s, true);
                assert_eq!(s.selection(), Some((1, 2)));
            });
        });
    }

    #[gpui::test]
    fn platform_multi_character_insert_keeps_all_characters(cx: &mut gpui::TestAppContext) {
        use gpui::InputHandler;
        let cx = cx.add_empty_window();
        cx.update(|window, cx| {
            let state = cx.new(|cx| InputState::new(cx));
            let mut handler = PlatformTextInput {
                state: state.clone(),
                on_edit: crate::util::shared(|_, _, _| {}),
                input_type: InputType::Text,
                max_length: None,
                multiline: false,
                bounds: gpui::Bounds::default(),
                font: window.text_style().font(),
                text_left: None,
                font_size: crate::util::FIELD_TEXT,
                line_height: px(20.),
                paragraphs: cx.new(|_| Vec::new()),
            };
            handler.replace_text_in_range(None, "Go", window, cx);
            assert_eq!(state.read(cx).value(), "Go");
            assert_eq!(
                handler
                    .selected_text_range(false, window, cx)
                    .unwrap()
                    .range,
                2..2
            );
        });
    }

    #[gpui::test]
    fn platform_composition_replaces_marked_utf16_ranges(cx: &mut gpui::TestAppContext) {
        use gpui::InputHandler;
        let cx = cx.add_empty_window();
        cx.update(|window, cx| {
            let state = cx.new(|cx| InputState::with_value(cx, "a😀z"));
            let mut handler = PlatformTextInput {
                state: state.clone(),
                on_edit: crate::util::shared(|_, _, _| {}),
                input_type: InputType::Text,
                max_length: None,
                multiline: false,
                bounds: gpui::Bounds::default(),
                font: window.text_style().font(),
                text_left: None,
                font_size: crate::util::FIELD_TEXT,
                line_height: px(20.),
                paragraphs: cx.new(|_| Vec::new()),
            };
            handler.set_selected_text_range(1..3, window, cx);
            handler.replace_and_mark_text_in_range(None, "に", Some(1..1), window, cx);
            assert_eq!(state.read(cx).value(), "aにz");
            assert_eq!(handler.marked_text_range(window, cx), Some(1..2));
            handler.replace_and_mark_text_in_range(None, "日本😀", Some(2..4), window, cx);
            assert_eq!(state.read(cx).value(), "a日本😀z");
            assert_eq!(handler.marked_text_range(window, cx), Some(1..5));
            assert_eq!(
                handler
                    .selected_text_range(false, window, cx)
                    .unwrap()
                    .range,
                3..5
            );
            let mut actual = None;
            assert_eq!(
                handler
                    .text_for_range(3..5, &mut actual, window, cx)
                    .as_deref(),
                Some("😀")
            );
            assert_eq!(actual, Some(3..5));
            handler.replace_text_in_range(None, "東京", window, cx);
            assert_eq!(state.read(cx).value(), "a東京z");
            assert_eq!(handler.marked_text_range(window, cx), None);
            assert_eq!(
                handler
                    .selected_text_range(false, window, cx)
                    .unwrap()
                    .range,
                3..3
            );
            handler.replace_text_in_range(Some(1..3), "", window, cx);
            assert_eq!(state.read(cx).value(), "az");
        });
    }

    #[gpui::test]
    fn platform_edits_preserve_filters_and_read_only_state(cx: &mut gpui::TestAppContext) {
        use gpui::InputHandler;
        let cx = cx.add_empty_window();
        cx.update(|window, cx| {
            let state = cx.new(|cx| InputState::with_value(cx, "12"));
            let changes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let recorded = changes.clone();
            let mut handler = PlatformTextInput {
                state: state.clone(),
                on_edit: crate::util::shared(move |value, _, _| {
                    recorded.borrow_mut().push(value.to_owned());
                }),
                input_type: InputType::Number,
                max_length: Some(3),
                multiline: false,
                bounds: gpui::Bounds::default(),
                font: window.text_style().font(),
                text_left: None,
                font_size: crate::util::FIELD_TEXT,
                line_height: px(20.),
                paragraphs: cx.new(|_| Vec::new()),
            };
            handler.set_selected_text_range(0..2, window, cx);
            handler.replace_text_in_range(None, "abc", window, cx);
            assert_eq!(state.read(cx).value(), "12");
            assert_eq!(
                handler
                    .selected_text_range(false, window, cx)
                    .unwrap()
                    .range,
                0..2
            );
            handler.replace_text_in_range(None, "3x456", window, cx);
            assert_eq!(state.read(cx).value(), "345");
            assert_eq!(changes.borrow().as_slice(), ["345"]);
            state.update(cx, |state, _| state.set_read_only(true));
            handler.replace_text_in_range(Some(0..3), "7", window, cx);
            assert_eq!(state.read(cx).value(), "345");
            assert_eq!(changes.borrow().as_slice(), ["345"]);
            assert!(!handler.accepts_text_input(window, cx));
        });
    }

    #[gpui::test]
    fn platform_geometry_uses_rendered_row_spacing_and_password_offsets(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::InputHandler;
        let cx = cx.add_empty_window();
        cx.update(|window, cx| {
            let state = cx.new(|cx| InputState::with_value(cx, "😀secret"));
            let origin = gpui::point(px(30.), px(70.));
            let bounds = gpui::Bounds::new(origin, gpui::size(px(80.), px(20.)));
            let mut handler = PlatformTextInput {
                state: state.clone(),
                on_edit: crate::util::shared(|_, _, _| {}),
                input_type: InputType::Password,
                max_length: None,
                multiline: false,
                bounds,
                font: window.text_style().font(),
                text_left: Some(origin.x + px(12.)),
                font_size: crate::util::FIELD_TEXT,
                line_height: px(20.),
                paragraphs: cx.new(|_| vec![bounds]),
            };
            let mut actual = None;
            assert_eq!(
                handler
                    .text_for_range(0..8, &mut actual, window, cx)
                    .as_deref(),
                Some("••••••••")
            );
            assert_eq!(actual, Some(0..8));
            assert_eq!(state.read(cx).value(), "😀secret");
            let caret = handler.bounds_for_range(2..2, window, cx).unwrap();
            assert!(caret.left() > origin.x + px(12.));
            assert_eq!(caret.top(), origin.y);
            assert_eq!(
                handler.character_index_for_point(caret.origin, window, cx),
                Some(2)
            );
            state.update(cx, |state, _| state.set_value(""));
            assert_eq!(
                handler.bounds_for_range(0..0, window, cx).unwrap().origin,
                gpui::point(origin.x + px(12.), origin.y)
            );
            state.update(cx, |state, _| {
                state.set_value("one two three four five six seven eight nine ten");
            });
            handler.input_type = InputType::Text;
            handler.multiline = true;
            handler.font_size = px(16.);
            handler.line_height = px(24.);
            let text = state.read(cx).value.clone();
            let run = gpui::TextRun {
                len: text.len(),
                font: handler.font.clone(),
                color: gpui::black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let shaped = window
                .text_system()
                .shape_text(
                    text.clone().into(),
                    px(16.),
                    &[run],
                    Some(bounds.size.width),
                    None,
                )
                .unwrap();
            let third_row = (0..text.len())
                .find(|&index| {
                    shaped[0]
                        .position_for_index(index, px(24.))
                        .is_some_and(|point| point.y == px(48.))
                })
                .expect("fixture must wrap into at least three rows");
            let caret = handler
                .bounds_for_range(third_row..third_row, window, cx)
                .unwrap();
            assert_eq!(caret.top(), origin.y + px(48.));
            assert_eq!(caret.size.height, px(24.));
        });
    }

    #[gpui::test]
    fn composition_enter_does_not_submit_or_insert_a_newline(cx: &mut gpui::TestAppContext) {
        struct View {
            state: Entity<InputState>,
            submitted: std::rc::Rc<std::cell::Cell<usize>>,
            multiline: bool,
        }
        impl Render for View {
            fn render(&mut self, _: &mut Window, _: &mut Context<'_, Self>) -> impl IntoElement {
                let submitted = self.submitted.clone();
                Input::new(self.state.clone())
                    .multiline(self.multiline)
                    .on_submit(move |_, _, _| {
                        submitted.set(submitted.get() + 1);
                    })
            }
        }
        cx.update(herogpui_theme::ThemeProvider::init);
        for multiline in [false, true] {
            let state = cx.new(|cx| InputState::with_value(cx, "ab日本z"));
            let submitted = std::rc::Rc::new(std::cell::Cell::new(0));
            let window = cx.add_window(|window, cx| {
                let focus = state.read(cx).focus_handle.clone();
                window.focus(&focus, cx);
                View {
                    state: state.clone(),
                    submitted: submitted.clone(),
                    multiline,
                }
            });
            let mut visual = gpui::VisualTestContext::from_window(window.into(), cx);
            visual.update(|window, cx| {
                state.update(cx, |state, cx| {
                    state.marked = Some(2..4);
                    state.cursor = 4;
                    cx.notify();
                });
                window.refresh();
            });
            visual.simulate_keystrokes("enter");
            assert_eq!(submitted.get(), 0);
            assert_eq!(
                state.read_with(&visual, |state, _| state.value.clone()),
                "ab日本z"
            );
            visual.simulate_keystrokes("escape");
            assert_eq!(
                state.read_with(&visual, |state, _| state.marked.clone()),
                None
            );
        }
    }

    fn check(
        value: &str,
        ty: InputType,
        min_length: Option<usize>,
        min: Option<f64>,
        max: Option<f64>,
        step: Option<f64>,
    ) -> InputValidity {
        validate_value(value, ty, min_length, min, max, step, None)
    }

    #[test]
    fn empty_is_valid_regardless_of_bounds() {
        // Emptiness is `is_required`'s business, not the bounds'.
        assert_eq!(
            check(
                "",
                InputType::Number,
                Some(5),
                Some(10.0),
                Some(20.0),
                Some(2.0)
            ),
            InputValidity::Valid
        );
    }

    #[test]
    fn min_length_counts_chars_not_bytes() {
        assert_eq!(
            check("ab", InputType::Text, Some(3), None, None, None),
            InputValidity::TooShort
        );
        assert_eq!(
            check("abc", InputType::Text, Some(3), None, None, None),
            InputValidity::Valid
        );
        // Two-byte chars still count as one each.
        assert_eq!(
            check("éé", InputType::Text, Some(3), None, None, None),
            InputValidity::TooShort
        );
    }

    #[test]
    fn numeric_bounds_are_inclusive() {
        let n = InputType::Number;
        assert_eq!(
            check("9", n, None, Some(10.0), None, None),
            InputValidity::BelowMin
        );
        assert_eq!(
            check("10", n, None, Some(10.0), None, None),
            InputValidity::Valid
        );
        assert_eq!(
            check("20", n, None, None, Some(20.0), None),
            InputValidity::Valid
        );
        assert_eq!(
            check("21", n, None, None, Some(20.0), None),
            InputValidity::AboveMax
        );
    }

    #[test]
    fn bounds_are_ignored_for_non_numeric_types() {
        // A text field holding "5" is not subject to `min`.
        assert_eq!(
            check("5", InputType::Text, None, Some(10.0), None, None),
            InputValidity::Valid
        );
    }

    #[test]
    fn unparsable_numeric_input_is_not_a_bounds_error() {
        assert_eq!(
            check("-", InputType::Number, None, Some(0.0), Some(9.0), None),
            InputValidity::Valid
        );
    }

    #[test]
    fn step_is_measured_from_min() {
        let n = InputType::Number;
        // Steps of 3 from 1: 1, 4, 7 ...
        assert_eq!(
            check("4", n, None, Some(1.0), None, Some(3.0)),
            InputValidity::Valid
        );
        assert_eq!(
            check("5", n, None, Some(1.0), None, Some(3.0)),
            InputValidity::OffStep
        );
        // With no min, the base is 0.
        assert_eq!(
            check("6", n, None, None, None, Some(3.0)),
            InputValidity::Valid
        );
        assert_eq!(
            check("5", n, None, None, None, Some(3.0)),
            InputValidity::OffStep
        );
    }

    #[test]
    fn fractional_steps_tolerate_float_error() {
        assert_eq!(
            check("0.3", InputType::Number, None, None, None, Some(0.1)),
            InputValidity::Valid
        );
    }

    #[test]
    fn zero_step_is_ignored_rather_than_dividing_by_zero() {
        assert_eq!(
            check("5", InputType::Number, None, None, None, Some(0.0)),
            InputValidity::Valid
        );
    }

    #[test]
    fn pattern_is_checked_before_the_other_rules() {
        let deny = |_: &str| false;
        assert_eq!(
            validate_value(
                "ab",
                InputType::Text,
                Some(10),
                None,
                None,
                None,
                Some(&deny)
            ),
            InputValidity::PatternMismatch
        );
        let allow = |v: &str| v.starts_with('a');
        assert_eq!(
            validate_value("abc", InputType::Text, None, None, None, None, Some(&allow)),
            InputValidity::Valid
        );
    }

    #[test]
    fn validity_helper_reports_valid() {
        assert!(InputValidity::Valid.is_valid());
        assert!(!InputValidity::TooShort.is_valid());
    }

    #[test]
    fn number_type_rejects_letters() {
        assert!(accepts_char(2, 0, '3', InputType::Number, None));
        assert!(accepts_char(2, 0, '-', InputType::Number, None));
        assert!(accepts_char(2, 0, '.', InputType::Number, None));
        assert!(!accepts_char(2, 0, 'a', InputType::Number, None));
    }

    #[test]
    fn text_type_accepts_anything() {
        assert!(accepts_char(2, 0, 'c', InputType::Text, None));
        assert!(accepts_char(2, 0, '!', InputType::Text, None));
    }

    #[test]
    fn no_max_length_never_blocks() {
        assert!(accepts_char(9999, 0, 'x', InputType::Text, None));
    }

    #[test]
    fn max_length_blocks_at_the_limit() {
        assert!(accepts_char(2, 0, 'c', InputType::Text, Some(3)));
        assert!(!accepts_char(3, 0, 'd', InputType::Text, Some(3)));
        // Already over the limit (e.g. set_value bypassed the gate).
        assert!(!accepts_char(4, 0, 'd', InputType::Text, Some(3)));
    }

    #[test]
    fn max_length_counts_a_replaced_selection_as_free() {
        // 3 chars, all selected: the keystroke replaces them, so it fits.
        assert!(accepts_char(3, 3, 'd', InputType::Text, Some(3)));
        // Only one selected: 2 survive, still room for one more.
        assert!(accepts_char(3, 1, 'd', InputType::Text, Some(3)));
    }

    #[test]
    fn type_filter_wins_over_available_room() {
        assert!(!accepts_char(0, 0, 'a', InputType::Number, Some(10)));
    }

    #[test]
    fn password_masking_preserves_char_count() {
        let value = "sécret";
        let masked = "•".repeat(value.chars().count());
        assert_eq!(masked.chars().count(), value.chars().count());
    }

    #[test]
    fn word_motion_crosses_the_separators_then_the_word() {
        let v = "hello world, again";
        assert_eq!(word_target(v, 0, true), 5); // end of "hello"
        assert_eq!(word_target(v, 5, true), 11); // end of "world"
        assert_eq!(word_target(v, 11, false), 6); // start of "world"
        assert_eq!(word_target(v, 0, false), 0); // nowhere left to go
        assert_eq!(word_target(v, 18, true), 18);
    }

    #[test]
    fn line_bounds_exclude_the_newlines() {
        let value = "one
two
three";
        assert_eq!(line_bounds(value, 0), (0, 3));
        assert_eq!(line_bounds(value, 5), (4, 7));
        assert_eq!(line_bounds(value, 13), (8, 13));
    }

    #[test]
    fn vertical_motion_keeps_the_column_where_the_line_is_long_enough() {
        let v = "hello
hi
world";
        assert_eq!(vertical_target(v, 3, true), 8); // "hi" is shorter: its end
        assert_eq!(vertical_target(v, 8, true), 11); // column 2 of "world"
        assert_eq!(vertical_target(v, 11, false), 8);
    }

    #[test]
    fn vertical_motion_runs_to_the_ends_at_the_edges() {
        let v = "one
two";
        assert_eq!(vertical_target(v, 1, false), 0);
        assert_eq!(vertical_target(v, 5, true), 7);
    }

    #[test]
    fn a_selection_slices_on_char_boundaries() {
        assert_eq!(
            slice_selection("hello world", Some((6, 11))).as_deref(),
            Some("world")
        );
        // Multi-byte: the indices are chars, not bytes.
        assert_eq!(
            slice_selection("sécret", Some((0, 2))).as_deref(),
            Some("sé")
        );
        assert_eq!(slice_selection("hello", None), None);
    }
}

// The field's hover fill is the pinned 150ms ease-smooth transition; the
// pinned `.search-field__clear-button` hover (`bg-default-hover`) and its
// override wiring stay in the `tests/hover_overrides.rs` inventory entry for
// `input.rs` `clear_hover_bg`.
#[cfg(test)]
mod hover_tokens {
    use super::super::*;

    #[gpui::test]
    fn the_field_uses_the_pinned_hover_transition(cx: &mut gpui::TestAppContext) {
        use herogpui_theme::ActiveTheme as _;
        for variant in [FieldVariant::Primary, FieldVariant::Secondary] {
            let state = cx.new(|cx| InputState::with_value(cx, ""));
            let rendered = crate::test_probe::render(cx, move |_, _| {
                Input::new(state.clone())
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
            assert_eq!(fade.hover_border, Some(colors.field.border_hover()));
            assert_eq!(fade.duration_ms, Some(150));
            assert_eq!(fade.easing, crate::anim::HoverFadeEasing::EaseSmooth);
        }
    }
}

#[cfg(test)]
mod dim_tests {
    use super::super::*;
    use crate::test_probe::{painted_quads, paints_fill, render_in};

    /// A disabled field dims its own coat; one inside a dimmed group is told
    /// (`group_dim`) that the group already dims the box, so it must not dim
    /// again.
    #[gpui::test]
    fn a_group_dimmed_field_skips_its_own_coat(cx: &mut gpui::TestAppContext) {
        for group_dim in [false, true] {
            let state = cx.new(|cx| InputState::with_value(cx, ""));
            let (_, window) = render_in(cx, move |_, _| {
                Input::new(state.clone())
                    .is_disabled(true)
                    .group_dim(group_dim)
                    .into_any_element()
            });
            let (background, dim) =
                window.update(|_, cx| (cx.colors().field.background, cx.layout().disabled_opacity));
            let quads = painted_quads(window);
            assert_eq!(
                paints_fill(&quads, background.opacity(dim)),
                !group_dim,
                "group_dim={group_dim}"
            );
        }
    }
}
