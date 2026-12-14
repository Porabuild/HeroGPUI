//! AccessKit contracts and independent control identity.
//!
//! GPUI 0.3.0's test window can simulate a screen reader connecting. Check
//! the resulting roles, names and live values alongside keyboard behavior.
//! Its debug JSON omits flags such as disabled and current. Those are tested
//! directly on AccessKit nodes in a11y.rs and through the native AX driver.
//!
//! - **The derivations.** `a11y::Name::field`'s description join, `Range`'s
//!   clamp and its indeterminate case, and the mixed-checkbox mapping are pure
//!   functions with unit tests beside them in
//!   `crates/herogpui-components/src/a11y.rs`.
//! - **The id paths.** An AccessKit node id is a hash of the element's
//!   `GlobalElementId`, so several components had to acquire ids they did not
//!   have: `CheckboxGroup` and `RadioGroup` roots, `Slider`'s group and each of
//!   its thumbs, `NumberField`'s group. Every one of those nests its existing
//!   descendants one level deeper in the id path, which is also the key for
//!   gpui's per-element state. Two instances of a control that now share a
//!   path would share one hover slot, one press latch and one a11y node — and
//!   would look completely normal on screen. The tests below drive two
//!   instances of each and assert they still answer separately.
//!
//! Everything is keyboard-driven where it can be, so no assertion depends on a
//! measured coordinate that a layout change would silently move.
//!
//! Wave 2 — the overlays and the disclosure family — is driven the same way in
//! the sibling binary `a11y_overlays_deep.rs`. Wave 3 is `a11y_collections_deep.rs`.
//! Wave 5 — calendars and overlay-backed fields — is `a11y_pickers_deep.rs`.

use crate::harness;

use std::collections::HashSet;

use gpui::{prelude::*, px, SharedString, TestAppContext};
use herogpui_components::{
    Checkbox, CheckboxGroup, CheckboxOption, InputState, NumberField, NumberState, RadioGroup,
    RadioOption, SearchField, Slider, ToggleButton, ToggleButtonGroup,
};

use harness::{click, events, open_host, press};

/// A pair of controls side by side, each in its own fixed-width column so a
/// click coordinate is arithmetic rather than a guess.
fn side_by_side(left: gpui::AnyElement, right: gpui::AnyElement) -> gpui::AnyElement {
    gpui::div()
        .flex()
        .flex_row()
        .child(gpui::div().w(px(COLUMN)).child(left))
        .child(gpui::div().w(px(COLUMN)).child(right))
        .into_any_element()
}

const COLUMN: f32 = 200.;

// ---------------------------------------------------------------------------
// What the harness can and cannot see
// ---------------------------------------------------------------------------

/// A re-render must keep the same two nodes and update only the toggled
/// control. This also exercises GPUI's callback for the read-only node.
#[gpui::test]
fn screen_reader_activation_reports_independent_checkbox_nodes(cx: &mut TestAppContext) {
    let cx = open_host(cx, || {
        side_by_side(
            Checkbox::new("updates").label("Updates").into_any_element(),
            Checkbox::new("locked")
                .label("Locked")
                .is_read_only(true)
                .default_selected(true)
                .into_any_element(),
        )
    });
    cx.update(|window, _| assert!(!window.is_a11y_active()));
    cx.simulate_accessibility_activation();
    let checkboxes = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert!(window.is_a11y_active());
            let json = window
                .debug_a11y_tree_json()
                .expect("active AccessKit tree");
            let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
            let mut result = std::collections::BTreeMap::new();
            for node in tree["nodes"].as_object().unwrap().values() {
                let aria = &node["aria"];
                if aria["role"] == "CheckBox" {
                    let label = aria["label"].as_str().unwrap().to_owned();
                    let id = node["accesskit_id"].as_str().unwrap().to_owned();
                    let toggled = aria["toggled"].as_str().unwrap().to_owned();
                    assert!(result.insert(label, (id, toggled)).is_none());
                }
            }
            result
        })
    };
    let before = checkboxes(cx);
    assert_eq!(before.len(), 2);
    assert_eq!(before["Updates"].1, "False");
    assert_eq!(before["Locked"].1, "True");
    press(cx, "tab");
    press(cx, "space");
    let after = checkboxes(cx);
    assert_eq!(after["Updates"].0, before["Updates"].0);
    assert_eq!(after["Updates"].1, "True");
    assert_eq!(after["Locked"], before["Locked"]);
}

// ---------------------------------------------------------------------------
// The ids the roles needed
// ---------------------------------------------------------------------------

#[gpui::test]
fn linear_tracks_expose_names_without_visible_labels(cx: &mut TestAppContext) {
    use herogpui_components::{Meter, ProgressBar};
    let cx = open_host(cx, || {
        gpui::div()
            .flex()
            .flex_col()
            .child(
                ProgressBar::new("bar")
                    .aria_label("Loading progress")
                    .is_indeterminate(true),
            )
            .child(Meter::new("meter", 45.).aria_label("Storage usage"))
            .child(
                Meter::new("visible", 60.)
                    .label("Storage")
                    .aria_label("Fallback"),
            )
            .into_any_element()
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let json = window
            .debug_a11y_tree_json()
            .expect("active AccessKit tree");
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        for (role, name) in [
            ("ProgressIndicator", "Loading progress"),
            ("Meter", "Storage usage"),
            ("Meter", "Storage"),
        ] {
            assert_eq!(
                nodes
                    .values()
                    .filter(|n| n["aria"]["role"] == role && n["aria"]["label"] == name)
                    .count(),
                1,
                "{json}"
            );
        }
    });
}

/// v3's professions picker composes a label-less `SearchField` with only
/// `aria-label="Search occupations"`. The explicit name must reach the
/// accessibility tree without drawing a visible label next to the search box.
#[gpui::test]
fn search_field_aria_label_names_the_box_without_a_visible_label(cx: &mut TestAppContext) {
    let state = cx.new(|cx| InputState::new(cx));
    let state_for_view = state.clone();
    let cx = open_host(cx, move || {
        gpui::div()
            .flex()
            .flex_col()
            .child(
                SearchField::new(state_for_view.clone())
                    .aria_label("Search occupations")
                    .placeholder("Search"),
            )
            .into_any_element()
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let json = window
            .debug_a11y_tree_json()
            .expect("active AccessKit tree");
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        let named: Vec<&serde_json::Value> = nodes
            .values()
            .filter(|n| n["aria"]["label"] == "Search occupations")
            .collect();
        assert_eq!(named.len(), 1, "{json}");
        assert_eq!(
            named[0]["aria"]["role"], "SearchInput",
            "the named node must be the search input itself: {json}"
        );
    });
}

#[gpui::test]
fn rings_with_the_same_label_keep_separate_progress_nodes(cx: &mut TestAppContext) {
    use herogpui_components::ProgressCircle;
    let cx = open_host(cx, || {
        side_by_side(
            ProgressCircle::new()
                .id("first")
                .aria_label("Loading")
                .value(60.)
                .into_any_element(),
            ProgressCircle::new()
                .id("second")
                .aria_label("Loading")
                .is_indeterminate(true)
                .into_any_element(),
        )
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let json = window
            .debug_a11y_tree_json()
            .expect("active AccessKit tree");
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let rings: Vec<_> = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .filter(|node| node["aria"]["role"] == "ProgressIndicator")
            .collect();
        assert_eq!(rings.len(), 2, "{json}");
        assert_ne!(rings[0]["accesskit_id"], rings[1]["accesskit_id"]);
        assert!(rings.iter().all(|node| node["aria"]["label"] == "Loading"));
    });
}

/// `CheckboxGroup`'s root took an id so the group can report `role="group"`.
/// Its options' ids already derived from the same group id, so they are now one
/// segment deeper — and two groups that collided would tick together.
#[gpui::test]
fn two_checkbox_groups_keep_separate_selections(cx: &mut TestAppContext) {
    let picked = events();
    let recorded = picked.clone();
    let cx = open_host(cx, move || {
        let left = picked.clone();
        let right = picked.clone();
        side_by_side(
            CheckboxGroup::new("left-group", vec![CheckboxOption::new("a", "A")])
                .on_change(move |keys: &HashSet<SharedString>, _, _| {
                    left.borrow_mut().push(format!("left:{}", keys.len()));
                })
                .into_any_element(),
            CheckboxGroup::new("right-group", vec![CheckboxOption::new("a", "A")])
                .on_change(move |keys: &HashSet<SharedString>, _, _| {
                    right.borrow_mut().push(format!("right:{}", keys.len()));
                })
                .into_any_element(),
        )
    });

    click(cx, 8., 24.);
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:1"],
        "clicking the left group's only option must change the left group alone"
    );

    click(cx, COLUMN + 8., 24.);
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:1", "right:1"],
        "the right group must have its own selection, not the left group's"
    );
}

/// `RadioGroup`'s root took an id for `role="radiogroup"`, and every option's
/// id already hung off it. A radio group is one tab stop, so two of them are
/// two stops — which is also what proves the roving focus handles did not
/// collide.
#[gpui::test]
fn two_radio_groups_keep_separate_selections(cx: &mut TestAppContext) {
    let picked = events();
    let recorded = picked.clone();
    let cx = open_host(cx, move || {
        let left = picked.clone();
        let right = picked.clone();
        side_by_side(
            RadioGroup::new(
                "left-radios",
                vec![RadioOption::new("One"), RadioOption::new("Two")],
            )
            .on_change(move |value: &SharedString, _, _| {
                left.borrow_mut().push(format!("left:{value}"));
            })
            .into_any_element(),
            RadioGroup::new(
                "right-radios",
                vec![RadioOption::new("One"), RadioOption::new("Two")],
            )
            .on_change(move |value: &SharedString, _, _| {
                right.borrow_mut().push(format!("right:{value}"));
            })
            .into_any_element(),
        )
    });

    press(cx, "tab");
    press(cx, "down");
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:Two"],
        "the first tab stop is the left group, and Down selects within it"
    );

    press(cx, "tab");
    press(cx, "down");
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:Two", "right:Two"],
        "the second tab stop must be the right group: one focus handle each, or \
         the two groups share a roving stop"
    );
}

/// `Slider` took an id on its group (`role="group"`) and one per thumb
/// (`role="slider"`), which is the deepest new nesting in the wave. Two
/// sliders that shared a path would move together.
#[gpui::test]
fn two_sliders_move_independently(cx: &mut TestAppContext) {
    let moved = events();
    let recorded = moved.clone();
    let cx = open_host(cx, move || {
        let left = moved.clone();
        let right = moved.clone();
        side_by_side(
            Slider::new("left-slider", 50.)
                .on_change(move |value: &f32, _, _| {
                    left.borrow_mut().push(format!("left:{value}"));
                })
                .into_any_element(),
            Slider::new("right-slider", 50.)
                .on_change(move |value: &f32, _, _| {
                    right.borrow_mut().push(format!("right:{value}"));
                })
                .into_any_element(),
        )
    });

    press(cx, "tab");
    press(cx, "right");
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:51"],
        "the first tab stop is the left slider, and Right steps it once"
    );

    press(cx, "tab");
    press(cx, "right");
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:51", "right:51"],
        "the right slider must hold its own value, not the left one's"
    );
}

/// `NumberField`'s box took an id for `role="group"`, and each stepper is
/// named "Increase {label}" / "Decrease {label}" on a `role="button"` node.
/// The steppers' ids already derived from the state entity, so the group id
/// nests them one segment deeper; two fields that collided would step
/// together.
#[gpui::test]
fn two_number_fields_step_independently(cx: &mut TestAppContext) {
    let stepped = events();
    let recorded = stepped.clone();
    let left_state = cx.new(|cx| NumberState::new(cx, 1.));
    let right_state = cx.new(|cx| NumberState::new(cx, 10.));
    let left_view = left_state.clone();
    let right_view = right_state.clone();
    let cx = open_host(cx, move || {
        let left = stepped.clone();
        let right = stepped.clone();
        side_by_side(
            NumberField::new(left_view.clone())
                .label("Left")
                .full_width(true)
                .on_change(move |value: &f64, _, _| {
                    left.borrow_mut().push(format!("left:{value}"));
                })
                .into_any_element(),
            NumberField::new(right_view.clone())
                .label("Right")
                .full_width(true)
                .on_change(move |value: &f64, _, _| {
                    right.borrow_mut().push(format!("right:{value}"));
                })
                .into_any_element(),
        )
    });

    press(cx, "tab");
    press(cx, "up");
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:2"],
        "the first tab stop is the left field, and Up steps it once"
    );

    press(cx, "tab");
    press(cx, "up");
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:2", "right:11"],
        "the right field must hold its own number, not the left one's"
    );

    let values = cx.update(|_, cx| (left_state.read(cx).value(), right_state.read(cx).value()));
    assert_eq!(
        values,
        (2., 11.),
        "each field's own state must carry its own value"
    );
}

/// A toggle button inside a single-selection group reports `role="radio"`
/// instead of `role="button"`, which is a *conditional* contract: the member
/// only learns which one it is from the group. Two groups must not hand each
/// other their selection.
#[gpui::test]
fn two_toggle_button_groups_select_independently(cx: &mut TestAppContext) {
    let picked = events();
    let recorded = picked.clone();
    let cx = open_host(cx, move || {
        let left = picked.clone();
        let right = picked.clone();
        side_by_side(
            ToggleButtonGroup::new("left-toggles")
                .child_toggle(ToggleButton::new("left-bold").label("B"))
                .child_toggle(ToggleButton::new("left-italic").label("I"))
                .on_change(move |keys: &[SharedString], _, _| {
                    left.borrow_mut().push(format!("left:{}", keys.join(",")));
                })
                .into_any_element(),
            ToggleButtonGroup::new("right-toggles")
                .child_toggle(ToggleButton::new("right-bold").label("B"))
                .child_toggle(ToggleButton::new("right-italic").label("I"))
                .on_change(move |keys: &[SharedString], _, _| {
                    right.borrow_mut().push(format!("right:{}", keys.join(",")));
                })
                .into_any_element(),
        )
    });

    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:left-bold"],
        "the first tab stop is the left group's first member"
    );

    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(
        recorded.borrow().as_slice(),
        ["left:left-bold", "right:right-bold"],
        "the right group must keep its own selection"
    );
}

/// The optional host adapter must work even when GPUI has never received
/// platform activation, including changes after the first paint.
#[cfg(feature = "gallery-source")]
#[gpui::test]
fn gallery_semantics_track_identity_geometry_and_live_state(cx: &mut TestAppContext) {
    use herogpui_components::a11y::{
        observer::{self, Observer, PaintedControl},
        Role, Toggled,
    };
    thread_local! {
        static FRAME: std::cell::RefCell<Vec<PaintedControl>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let visible = std::rc::Rc::new(std::cell::Cell::new(true));
    let show = visible.clone();
    let cx = open_host(cx, move || {
        if !show.get() {
            return gpui::div().into_any_element();
        }
        side_by_side(
            Checkbox::new("updates").label("Updates").into_any_element(),
            Checkbox::new("locked")
                .label("Locked")
                .is_disabled(true)
                .default_selected(true)
                .into_any_element(),
        )
    });
    let draw = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, cx| {
            assert!(!window.is_a11y_active());
            cx.set_global(Observer(|controls, _| FRAME.set(controls)));
            observer::begin_frame(window, cx);
            window.draw(cx).clear(cx);
        });
        FRAME.take()
    };
    let before = draw(cx);
    assert_eq!(before.len(), 2);
    assert_ne!(before[0].path, before[1].path);
    assert_eq!(before[0].node.role(), Role::CheckBox);
    assert_eq!(before[0].node.label(), Some("Updates"));
    assert_eq!(before[0].node.toggled(), Some(Toggled::False));
    assert!(before[1].node.is_disabled());
    assert_eq!(before[1].node.toggled(), Some(Toggled::True));
    cx.simulate_click(before[0].bounds.center(), gpui::Modifiers::none());
    let after = draw(cx);
    assert_eq!(after[0].path, before[0].path);
    assert_eq!(after[0].node.toggled(), Some(Toggled::True));
    assert!(after[1].node == before[1].node);
    visible.set(false);
    assert!(draw(cx).is_empty());
}

#[gpui::test]
fn static_text_captions_expose_distinct_values_without_focus(cx: &mut TestAppContext) {
    use herogpui_components::a11y;
    struct Captions;
    impl Render for Captions {
        fn render(&mut self, _: &mut gpui::Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
            gpui::div()
                .flex()
                .flex_col()
                .child(a11y::static_text("shimmer-caption", "Shimmer", cx))
                .child(a11y::static_text("pulse-caption", "Pulse", cx))
                .child(a11y::styled_text(
                    "inline-caption",
                    "Call open()",
                    cx,
                    |text| text.with_font_family_overrides([(5..11, "monospace".into())]),
                ))
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Captions);
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let json = window
            .debug_a11y_tree_json()
            .expect("active AccessKit tree");
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let mut values: Vec<_> = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .map(|node| &node["aria"])
            .filter(|aria| aria["role"] == "Label")
            .map(|aria| aria["value"].as_str().expect("static text value"))
            .collect();
        values.sort_unstable();
        assert_eq!(values, ["Call open()", "Pulse", "Shimmer"]);
        assert!(window.focused(cx).is_none());
    });
    #[cfg(feature = "gallery-source")]
    {
        use a11y::observer::{self, Observer, PaintedControl};
        thread_local! {
            static FRAME: std::cell::RefCell<Vec<PaintedControl>> = const { std::cell::RefCell::new(Vec::new()) };
        }
        cx.update(|window, cx| {
            cx.set_global(Observer(|controls, _| FRAME.set(controls)));
            observer::begin_frame(window, cx);
            window.draw(cx).clear(cx);
        });
        let labels = FRAME.take();
        assert_eq!(labels.len(), 3);
        assert_ne!(labels[0].path, labels[1].path);
        for (row, value) in labels.iter().zip(["Shimmer", "Pulse", "Call open()"]) {
            assert_eq!(row.node.role(), a11y::Role::Label);
            assert_eq!(row.node.value(), Some(value));
            assert!(row.focus.is_none());
        }
    }
}

#[gpui::test]
fn password_accessibility_value_excludes_plaintext(cx: &mut TestAppContext) {
    use herogpui_components::{Input, InputState, InputType};
    let state = cx.new(|cx| InputState::with_value(cx, "😀secret"));
    let cx = open_host(cx, move || {
        Input::new(state.clone())
            .input_type(InputType::Password)
            .label("Account password")
            .into_any_element()
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let tree = window
            .debug_a11y_tree_json()
            .expect("active AccessKit tree");
        assert!(tree.contains("PasswordInput"));
        assert!(!tree.contains("secret"));
    });
}

#[gpui::test]
fn group_names_are_distinct_from_option_names(cx: &mut TestAppContext) {
    use herogpui_components::{ColorSwatchPicker, ListBox, ListBoxItem, PickerColor};
    use herogpui_core::SelectionMode;
    let cx = open_host(cx, || {
        gpui::div()
            .flex()
            .flex_col()
            .w(px(300.))
            .child(ListBox::new("users", vec![ListBoxItem::new("bob", "Bob")]).aria_label("Users"))
            .child(
                ColorSwatchPicker::new("colors", vec![PickerColor::hsb(210., 1., 1.)])
                    .aria_label("Colors"),
            )
            .child(RadioGroup::new("plans", vec![RadioOption::new("Pro")]).aria_label("Plan"))
            .child(
                RadioGroup::new("plans-visible", vec![RadioOption::new("Pro")])
                    .aria_label("Fallback")
                    .label("Visible plan"),
            )
            .child(
                ToggleButtonGroup::new("period")
                    .aria_label("Time scale")
                    .child_toggle(ToggleButton::new("day").label("Day")),
            )
            .child(
                ToggleButtonGroup::new("style")
                    .aria_label("Text style")
                    .selection_mode(SelectionMode::Multiple)
                    .child_toggle(ToggleButton::new("bold").label("Bold")),
            )
            .into_any_element()
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let json = window
            .debug_a11y_tree_json()
            .expect("active AccessKit tree");
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        for (role, name) in [
            ("ListBox", "Users"),
            ("ListBoxOption", "Bob"),
            ("RadioGroup", "Colors"),
            ("RadioGroup", "Plan"),
            ("RadioGroup", "Visible plan"),
            ("RadioGroup", "Time scale"),
            ("Toolbar", "Text style"),
        ] {
            assert_eq!(
                nodes
                    .values()
                    .filter(|n| n["aria"]["role"] == role && n["aria"]["label"] == name)
                    .count(),
                1,
                "{role} {name}: {json}"
            );
        }
    });
}

#[gpui::test]
fn editable_color_field_and_swatch_keep_their_accessible_names(cx: &mut TestAppContext) {
    use herogpui_components::{ColorField, ColorSwatch, InputState, PickerColor};
    let state = cx.new(|cx| InputState::with_value(cx, "#0485F7"));
    let cx = open_host(cx, move || {
        let color = PickerColor::from_hex("#0485F7").unwrap();
        side_by_side(
            ColorField::new("brand-input", color)
                .state(state.clone())
                .label("Visible label")
                .aria_label("Brand hex")
                .into_any_element(),
            ColorSwatch::new(color)
                .id("brand-swatch")
                .color_name("Ocean Blue")
                .aria_label("Primary brand color")
                .into_any_element(),
        )
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let json = window
            .debug_a11y_tree_json()
            .expect("active AccessKit tree");
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        for (role, label) in [
            ("TextInput", "Brand hex"),
            ("Image", "Ocean Blue, Primary brand color"),
        ] {
            assert!(
                nodes
                    .values()
                    .any(|node| node["aria"]["role"] == role && node["aria"]["label"] == label),
                "{role}: {json}"
            );
        }
    });
}
