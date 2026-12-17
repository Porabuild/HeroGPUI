//! Part-scoped `sx` ownership contracts verified on rendered geometry and the
//! painted scene.
//!
//! - **Wired parts** paint over the surface root `sx` refines (`Button`,
//!   `ToggleButton`, `CloseButton`, `Scrollbar`, `Tabs` tray, `Accordion`
//!   surface), so root `.sx(|s| s.bg(..))` reaches their resting surface/thumb.
//! - **Independent parts** (`Switch`, `Checkbox`, `ListBox`, `Pagination`,
//!   `InputGroup`, `NumberField`) paint their own hover/control tokens via named
//!   seams rather than borrowing the wrapper's `sx` background.

use crate::harness;

use gpui::{point, prelude::*, px, Modifiers, ScrollHandle, TestAppContext};
#[cfg(any(feature = "gallery-source", feature = "test-support"))]
use herogpui_components::a11y::{observer, Role};
use herogpui_components::{
    Accordion, AccordionItem, AccordionVariant, Autocomplete, Button, Checkbox, CloseButton, Input,
    InputGroup, InputOTP, InputState, ListBox, ListBoxItem, NumberField, NumberState, OtpState,
    Pagination, PickerItem, Scrollbar, Select, Switch, TabItem, Tabs, Tag, TagGroup, TimeField,
    TimeState, ToggleButton,
};
#[cfg(any(feature = "gallery-source", feature = "test-support"))]
use herogpui_components::{
    Calendar, CalendarState, ComboBox, DateRangeState, Dropdown, MenuItem, RangeCalendar,
};

const ROOT_BG: gpui::Hsla = gpui::Hsla {
    h: 0.42,
    s: 0.72,
    l: 0.40,
    a: 1.0,
};

const INNER_HOVER: gpui::Hsla = gpui::Hsla {
    h: 0.12,
    s: 0.85,
    l: 0.50,
    a: 1.0,
};

#[gpui::test]
fn wired_sx_parts_receive_root_overrides(cx: &mut TestAppContext) {
    harness::still();

    for (name, build) in [
        (
            "Button",
            Box::new(|| {
                Button::new("sx-btn")
                    .label("Save")
                    .sx(|s| s.bg(ROOT_BG))
                    .into_any_element()
            }) as Box<dyn Fn() -> gpui::AnyElement>,
        ),
        (
            "ToggleButton",
            Box::new(|| {
                ToggleButton::new("sx-tb")
                    .label("Pin")
                    .sx(|s| s.bg(ROOT_BG))
                    .into_any_element()
            }),
        ),
        (
            "CloseButton",
            Box::new(|| {
                CloseButton::new("sx-cb")
                    .sx(|s| s.bg(ROOT_BG))
                    .into_any_element()
            }),
        ),
        (
            "Accordion(Surface)",
            Box::new(|| {
                Accordion::new(vec![
                    AccordionItem::new("a", "Header").content(gpui::div().child("Body"))
                ])
                .id("sx-acc")
                .variant(AccordionVariant::Surface)
                .sx(|s| s.bg(ROOT_BG))
                .into_any_element()
            }),
        ),
        (
            "Tabs",
            Box::new(|| {
                Tabs::new(
                    "sx-tabs",
                    vec![TabItem::new("a", "One"), TabItem::new("b", "Two")],
                    "a",
                )
                .sx(|s| s.bg(ROOT_BG))
                .into_any_element()
            }),
        ),
    ] {
        let vcx = harness::open_host(cx, build);
        let scene = harness::painted(vcx);
        assert!(
            harness::has_color(&scene.solids(), ROOT_BG),
            "{name}: root sx background must paint on wired surface"
        );
    }

    let handle = ScrollHandle::new();
    let scroll_handle = handle.clone();
    let vcx = harness::open_host(cx, move || {
        gpui::div()
            .relative()
            .w(px(200.))
            .h(px(120.))
            .child(
                gpui::div()
                    .id("sx-scroll-host")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll_handle)
                    .child(gpui::div().w_full().h(px(400.))),
            )
            .child(
                Scrollbar::new("sx-scroll", handle.clone())
                    .auto_hide(false)
                    .sx(|s| s.bg(ROOT_BG).w(px(14.)).rounded(px(2.))),
            )
            .into_any_element()
    });
    vcx.update(|window, _| window.refresh());
    harness::settle(vcx);
    let scene = harness::painted(vcx);
    let track = scene
        .quads
        .iter()
        .find(|q| (f32::from(scene.bounds(q).size.width) - 14.).abs() < 0.5);
    assert!(
        track.is_some(),
        "Scrollbar root sx width (14px) must reach the track box"
    );

    let vcx = harness::open_host(cx, || {
        Tabs::new(
            "sx-tabs-hover",
            vec![
                TabItem::new("a", "One").width(px(100.)),
                TabItem::new("b", "Two").width(px(100.)),
            ],
            "a",
        )
        .sx(|s| s.bg(ROOT_BG))
        .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(150.), px(18.)), None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    let scene = harness::painted(vcx);
    assert!(
        harness::has_color(&scene.solids(), ROOT_BG.alpha(0.3)),
        "Tabs hover wash on an unselected tab must inherit ROOT_BG.alpha(0.3)"
    );
}

#[gpui::test]
fn independent_sx_parts_keep_own_state_tokens(cx: &mut TestAppContext) {
    harness::still();

    let vcx = harness::open_host(cx, || {
        Switch::new("ind-sw")
            .hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(20.), px(12.)), None, Modifiers::none());
    let scene = harness::painted(vcx);
    assert!(
        harness::has_color(&scene.solids(), INNER_HOVER),
        "Switch track hover fill must keep its hover_bg token when wrapper carries sx bg"
    );

    let vcx = harness::open_host(cx, || {
        Checkbox::new("ind-cb")
            .default_selected(true)
            .hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(8.), px(10.)), None, Modifiers::none());
    let scene = harness::painted(vcx);
    assert!(
        harness::has_color(&scene.solids(), INNER_HOVER),
        "Checkbox fill hover must keep its hover_bg token when wrapper carries sx bg"
    );

    let vcx = harness::open_host(cx, || {
        ListBox::new("ind-lb", vec![ListBoxItem::new("a", "Alpha")])
            .row_hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(40.), px(22.)), None, Modifiers::none());
    let scene = harness::painted(vcx);
    assert!(
        harness::has_color(&scene.solids(), INNER_HOVER),
        "ListBox row hover must keep row_hover_bg independently of root sx bg"
    );

    let vcx = harness::open_host(cx, || {
        Pagination::new("ind-pg", 1, 3)
            .hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(90.), px(16.)), None, Modifiers::none());
    let scene = harness::painted(vcx);
    assert!(
        harness::has_color(&scene.solids(), INNER_HOVER),
        "Pagination hover must keep hover_bg independently of root sx bg"
    );

    let state = cx.new(|cx| NumberState::new(cx, 1.));
    let vcx = harness::open_host(cx, move || {
        NumberField::new(state.clone())
            .group_hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(20.), px(18.)), None, Modifiers::none());
    let scene = harness::painted(vcx);
    assert!(
        harness::has_color(&scene.solids(), INNER_HOVER),
        "NumberField group hover must keep group_hover_bg independently of wrapper sx bg"
    );

    let state = cx.new(|cx| InputState::new(cx));
    let vcx = harness::open_host(cx, move || {
        InputGroup::new()
            .group_hover_bg(INNER_HOVER)
            .input(Input::new(state.clone()))
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(20.), px(18.)), None, Modifiers::none());
    let scene = harness::painted(vcx);
    assert!(
        harness::has_color(&scene.solids(), INNER_HOVER),
        "InputGroup hover must keep group_hover_bg independently of wrapper sx bg"
    );

    let picker_items = || vec![PickerItem::new("r", "Rust"), PickerItem::new("g", "Go")];

    let vcx = harness::open_host(cx, move || {
        Select::new("ind-sel", picker_items())
            .trigger_hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(20.), px(18.)), None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "Select trigger hover must keep trigger_hover_bg independently of root sx bg"
    );

    let ac_state = cx.new(|cx| InputState::new(cx));
    let vcx = harness::open_host(cx, move || {
        Autocomplete::new(ac_state.clone(), picker_items())
            .trigger_hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(20.), px(18.)), None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "Autocomplete trigger hover must keep trigger_hover_bg independently of root sx bg"
    );

    let vcx = harness::open_host(cx, || {
        TagGroup::new("ind-tg", vec![Tag::new("a", "Tag")])
            .hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(20.), px(12.)), None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "TagGroup hover must keep hover_bg independently of root sx bg"
    );

    let tf_state = cx.new(|cx| TimeState::new(cx));
    let vcx = harness::open_host(cx, move || {
        gpui::div()
            .flex()
            .items_start()
            .child(
                TimeField::new(tf_state.clone())
                    .stepper_hover_bg(INNER_HOVER)
                    .sx(|s| s.bg(ROOT_BG)),
            )
            .child(harness::probe("ind-tf-end"))
            .into_any_element()
    });
    let tf_end = vcx.debug_bounds("ind-tf-end").expect("ind-tf-end");
    vcx.simulate_mouse_move(
        point(tf_end.origin.x - px(21.), px(11.)),
        None,
        Modifiers::none(),
    );
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "TimeField stepper hover must keep stepper_hover_bg independently of root sx bg"
    );

    let otp_state = cx.new(|cx| OtpState::with_length(cx, 2));
    let vcx = harness::open_host(cx, move || {
        InputOTP::new(otp_state.clone())
            .slot_hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    vcx.simulate_mouse_move(point(px(19.), px(20.)), None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "InputOTP slot hover must keep slot_hover_bg independently of root sx bg"
    );

    let in_state = cx.new(|cx| InputState::with_value(cx, "clear me"));
    let clear_id: &'static str =
        Box::leak(format!("input-clear-{}", in_state.entity_id().as_u64()).into_boxed_str());
    let vcx = harness::open_host(cx, move || {
        Input::new(in_state.clone())
            .is_clearable(true)
            .clear_hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    let clear_center = vcx.debug_bounds(clear_id).expect("input clear").center();
    vcx.simulate_mouse_move(clear_center, None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "Input clear hover must keep clear_hover_bg independently of root sx bg"
    );
}

#[cfg(any(feature = "gallery-source", feature = "test-support"))]
#[gpui::test]
fn independent_sx_overlay_and_calendar_parts_keep_own_state_tokens(cx: &mut TestAppContext) {
    harness::still();
    let picker_items = || vec![PickerItem::new("r", "Rust"), PickerItem::new("g", "Go")];

    let cal_state = cx.new(|_| CalendarState {
        view_year: 2026,
        view_month: 1,
        view_day: 1,
        selected: None,
        selected_dates: Vec::new(),
        user_navigated: false,
    });
    let vcx = harness::open_host(cx, move || {
        Calendar::new(cal_state.clone())
            .day_hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    let nodes = vcx.update(observer::snapshot_window);
    let day_center = nodes
        .iter()
        .find(|c| c.node.role() == Role::Button && c.node.label().is_some_and(|l| l.contains("15")))
        .expect("calendar day 15")
        .bounds
        .center();
    vcx.simulate_mouse_move(day_center, None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "Calendar day hover must keep day_hover_bg independently of root sx bg"
    );

    let rcal_state = cx.new(|_| DateRangeState {
        view_year: 2026,
        view_month: 1,
        view_day: 1,
        start: None,
        end: None,
        hovered: None,
        user_navigated: false,
    });
    let vcx = harness::open_host(cx, move || {
        RangeCalendar::new(rcal_state.clone())
            .day_hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    let nodes = vcx.update(observer::snapshot_window);
    let day_center = nodes
        .iter()
        .find(|c| c.node.role() == Role::Button && c.node.label().is_some_and(|l| l.contains("15")))
        .expect("range calendar day 15")
        .bounds
        .center();
    vcx.simulate_mouse_move(day_center, None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "RangeCalendar day hover must keep day_hover_bg independently of root sx bg"
    );

    let cb_state = cx.new(|cx| InputState::new(cx));
    let vcx = harness::open_host(cx, move || {
        ComboBox::new(cb_state.clone(), picker_items())
            .default_open(true)
            .row_hover_bg(INNER_HOVER)
            .sx(|s| s.bg(ROOT_BG))
            .into_any_element()
    });
    let nodes = vcx.update(observer::snapshot_window);
    let row_center = harness::find_semantic(&nodes, Role::ListBoxOption, "Rust")
        .bounds
        .center();
    vcx.simulate_mouse_move(row_center, None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "ComboBox row hover must keep row_hover_bg independently of root sx bg"
    );

    let vcx = harness::open_host(cx, || {
        Dropdown::new(
            "ind-dd",
            Button::new("ind-dd-btn").label("Menu"),
            vec![MenuItem::new("a", "Alpha")],
            true,
        )
        .row_hover_bg(INNER_HOVER)
        .sx(|s| s.bg(ROOT_BG))
        .into_any_element()
    });
    let item_center = harness::find_semantic(
        &vcx.update(observer::snapshot_window),
        Role::MenuItem,
        "Alpha",
    )
    .bounds
    .center();
    vcx.simulate_mouse_move(item_center, None, Modifiers::none());
    harness::wait_ms(vcx, 200);
    assert!(
        harness::has_color(&harness::painted(vcx).solids(), INNER_HOVER),
        "Dropdown row hover must keep row_hover_bg independently of root sx bg"
    );
}
