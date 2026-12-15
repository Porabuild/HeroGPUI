//! Accessibility action registration and behavior checks for `Select` and `Slider`.
//!
//! The test platform can activate the AccessKit tree
//! (`simulate_accessibility_activation`) and `Window::debug_a11y_tree_json`
//! lists each node's `on_action` set, so this suite observes which actions an
//! enabled or disabled control actually offers. It cannot deliver an AccessKit
//! request (`handle_a11y_action` is `pub(crate)` in this GPUI), so the handlers
//! themselves are exercised in-crate through `test_probe::a11y_frame`
//! (`slider::tests::a11y_*`) and by direct unit tests of
//! `apply_select_a11y_action` / `resolve_slider_a11y_action`. Actual OS
//! adapters (UIA/NSAccessibility/AT-SPI) still need host verification.

use crate::harness;

use std::{cell::RefCell, rc::Rc};

use gpui::{prelude::*, px, TestAppContext};
use harness::{click, open_host, press, settle, still, wait_ms};
use herogpui_components::{PickerItem, Select, Slider};

/// The AccessKit nodes of the active tree whose element id contains `needle`,
/// as `(element_id, node)` pairs.
fn a11y_nodes(cx: &mut gpui::VisualTestContext, needle: &str) -> Vec<(String, serde_json::Value)> {
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let tree: serde_json::Value =
            serde_json::from_str(&window.debug_a11y_tree_json().expect("active tree")).unwrap();
        let mut nodes: Vec<_> = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .filter(|n| {
                n["element_id"]
                    .as_str()
                    .is_some_and(|id| id.contains(needle))
            })
            .map(|n| (n["element_id"].as_str().unwrap().to_owned(), n.clone()))
            .collect();
        nodes.sort_by(|a, b| a.0.cmp(&b.0));
        nodes
    })
}

fn actions(node: &serde_json::Value) -> Vec<String> {
    node["aria"]["on_action"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect()
}

#[gpui::test]
fn select_trigger_offers_expand_and_collapse_only_when_it_can_open(cx: &mut TestAppContext) {
    still();
    let vcx = open_host(cx, || {
        gpui::div()
            .flex()
            .flex_col()
            .child(
                Select::new("live", vec![PickerItem::new("a", "Alpha")])
                    .aria_label("Live")
                    .on_open_change(|_, _, _| {}),
            )
            .child(
                Select::new("held", vec![PickerItem::new("a", "Alpha")])
                    .aria_label("Held")
                    .is_open(false)
                    .on_open_change(|_, _, _| {}),
            )
            .child(Select::new("plain", vec![PickerItem::new("a", "Alpha")]).aria_label("Plain"))
            .child(
                Select::new("fixed", vec![PickerItem::new("a", "Alpha")])
                    .aria_label("Fixed")
                    .is_open(false),
            )
            .child(
                Select::new("off", vec![PickerItem::new("a", "Alpha")])
                    .aria_label("Off")
                    .is_disabled(true)
                    .on_open_change(|_, _, _| {}),
            )
            .into_any_element()
    });
    vcx.simulate_accessibility_activation();
    for (id, expand) in [
        ("live", true),
        ("held", true),
        ("plain", true),
        ("fixed", false),
        ("off", false),
    ] {
        let nodes = a11y_nodes(vcx, &format!("Name(\"{id}\"), \"trigger\""));
        assert_eq!(nodes.len(), 1, "{id}: one trigger node");
        let offered = actions(&nodes[0].1);
        for action in ["Expand", "Collapse"] {
            assert_eq!(
                offered.iter().any(|a| a == action),
                expand,
                "{id}: {action} in {offered:?}"
            );
        }
    }
}

#[gpui::test]
fn slider_thumbs_offer_value_actions_and_report_neighbour_limits(cx: &mut TestAppContext) {
    still();
    let vcx = open_host(cx, || {
        gpui::div()
            .flex()
            .flex_col()
            .w(px(220.))
            .child(
                Slider::new("range", 20.0)
                    .aria_label("Range")
                    .step(5.0)
                    .default_values([20.0, 80.0])
                    .disabled_keys([1usize]),
            )
            .child(Slider::new("off", 20.0).aria_label("Off").is_disabled(true))
            .into_any_element()
    });
    vcx.simulate_accessibility_activation();
    let thumbs = a11y_nodes(vcx, "\"range\"), \"thumb\"");
    assert_eq!(thumbs.len(), 2);
    let value_actions = ["Increment", "Decrement", "SetValue"];
    let first = actions(&thumbs[0].1);
    assert!(
        value_actions.iter().all(|a| first.iter().any(|f| f == a)),
        "{first:?}"
    );
    let second = actions(&thumbs[1].1);
    assert!(
        value_actions.iter().all(|a| !second.iter().any(|f| f == a)),
        "the disabled thumb offers no value action: {second:?}"
    );
    // Each thumb reports the span it may move in: bounded by its neighbour.
    let limits = |n: &serde_json::Value| {
        (
            n["aria"]["min_numeric_value"].as_f64().unwrap(),
            n["aria"]["max_numeric_value"].as_f64().unwrap(),
        )
    };
    assert_eq!(limits(&thumbs[0].1), (0.0, 80.0));
    assert_eq!(limits(&thumbs[1].1), (20.0, 100.0));
    let off = a11y_nodes(vcx, "\"off\"), \"thumb\"");
    assert_eq!(off.len(), 1);
    assert!(actions(&off[0].1)
        .iter()
        .all(|a| !value_actions.contains(&a.as_str())));
}

#[gpui::test]
fn disabled_select_ignores_open_attempts_and_controlled_select_round_trips(
    cx: &mut TestAppContext,
) {
    still();
    let disabled_events: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
    let disabled_seen = disabled_events.clone();
    let controlled_open: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));
    let controlled_events: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
    let controlled_seen = controlled_events.clone();

    let vcx = open_host(cx, move || {
        let disabled_cb = disabled_events.clone();
        let controlled_flag = controlled_open.clone();
        let is_open_now = *controlled_flag.borrow();
        let controlled_cb = controlled_events.clone();
        gpui::div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                Select::new("disabled-select", vec![PickerItem::new("a", "Alpha")])
                    .aria_label("Disabled select")
                    .is_disabled(true)
                    .on_open_change(move |open, _, _| disabled_cb.borrow_mut().push(*open)),
            )
            .child(
                Select::new("controlled-select", vec![PickerItem::new("a", "Alpha")])
                    .aria_label("Controlled select")
                    .is_open(is_open_now)
                    .on_open_change(move |open, _, _| {
                        *controlled_flag.borrow_mut() = *open;
                        controlled_cb.borrow_mut().push(*open);
                    }),
            )
            .into_any_element()
    });

    click(vcx, 20., 16.);
    assert!(
        disabled_seen.borrow().is_empty(),
        "disabled Select must not emit open changes"
    );

    press(vcx, "tab");
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(controlled_seen.borrow().as_slice(), [true]);
    assert!(vcx
        .debug_bounds("select-list-controlled-select-panel")
        .is_some());

    press(vcx, "escape");
    settle(vcx);
    wait_ms(vcx, 150);
    assert_eq!(controlled_seen.borrow().as_slice(), [true, false]);
    assert!(vcx
        .debug_bounds("select-list-controlled-select-panel")
        .is_none());
}

#[gpui::test]
fn slider_disabled_thumb_range_steps_and_invalid_bounds_behave_consistently(
    cx: &mut TestAppContext,
) {
    still();
    let range_events: Rc<RefCell<Vec<Vec<f32>>>> = Rc::new(RefCell::new(Vec::new()));
    let range_seen = range_events.clone();
    let step_events: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
    let step_seen = step_events.clone();
    let invalid_events: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
    let invalid_seen = invalid_events.clone();

    let vcx = open_host(cx, move || {
        let r_cb = range_events.clone();
        let s_cb = step_events.clone();
        let i_cb = invalid_events.clone();
        gpui::div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .w(px(220.))
            .child(
                Slider::new("range", 20.0)
                    .aria_label("Range slider")
                    .min_value(0.0)
                    .max_value(100.0)
                    .step(5.0)
                    .default_values([20.0, 80.0])
                    .disabled_keys([1usize])
                    .on_change_all(move |vals, _, _| r_cb.borrow_mut().push(vals.to_vec())),
            )
            .child(
                Slider::new("steps", 10.0)
                    .aria_label("Step slider")
                    .min_value(0.0)
                    .max_value(100.0)
                    .steps([10.0, 35.0, 80.0])
                    .default_value(10.0)
                    .on_change(move |v, _, _| s_cb.borrow_mut().push(*v)),
            )
            .child(
                Slider::new("invalid", 20.0)
                    .aria_label("Invalid bounds")
                    .min_value(100.0)
                    .max_value(0.0)
                    .default_value(20.0)
                    .on_change(move |v, _, _| i_cb.borrow_mut().push(*v)),
            )
            .into_any_element()
    });

    // Tab to range slider (thumb 0 is enabled; thumb 1 is disabled).
    press(vcx, "tab");
    press(vcx, "right");
    assert_eq!(range_seen.borrow().as_slice(), [vec![25.0, 80.0]]);

    // Tabbing again skips the disabled second thumb and moves to the discrete-step slider.
    press(vcx, "tab");
    press(vcx, "right");
    press(vcx, "right");
    press(vcx, "left");
    assert_eq!(step_seen.borrow().as_slice(), [35.0, 80.0, 35.0]);

    // Invalid-bounds slider never emits changes on key steps.
    press(vcx, "tab");
    press(vcx, "right");
    press(vcx, "left");
    assert!(invalid_seen.borrow().is_empty());
}
