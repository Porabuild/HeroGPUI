//! Phase 2 hover overrides: every owner resolves the named fill and its
//! painted consumer uses the resolved value on the rendered scene.
//!
//! Each control is mounted with an override colour (`OVERRIDE`) that no theme
//! token uses; moving the pointer over the target part and letting the fade
//! settle must paint `OVERRIDE` on the scene (and disabled controls must not).

use crate::harness;

use gpui::{
    point, prelude::*, px, AnyElement, Modifiers, MouseButton, TestAppContext, VisualTestContext,
};
#[cfg(any(feature = "gallery-source", feature = "test-support"))]
use herogpui_components::a11y::{observer, Role};
use herogpui_components::{
    Autocomplete, Button, Checkbox, DateRangePicker, DateRangeState, Input, InputGroup, InputOTP,
    InputState, ListBox, ListBoxItem, Menu, MenuItem, NumberField, NumberState, OtpState,
    Pagination, PickerItem, Select, Switch, Table, Tag, TagGroup, TimeField, TimeState,
    ToggleButton, Variant,
};
#[cfg(any(feature = "gallery-source", feature = "test-support"))]
use herogpui_components::{
    Calendar, CalendarState, ComboBox, Dropdown, RangeCalendar, Toast, ToastStore, ToastViewport,
};
use herogpui_theme::ActiveTheme;

#[gpui::test]
fn remaining_hover_overrides_paint_on_hovered_parts(cx: &mut TestAppContext) {
    // Controls that expose direct row/control hover override builders at known
    // rest/hover coordinates without a panel open step.
    let vcx = open(cx, || {
        Pagination::new("ho-pg", 1, 3)
            .hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(hover_paints_override(vcx, 90., 16.), "Pagination::hover_bg");

    let vcx = open(cx, || {
        TagGroup::new("ho-tg", vec![Tag::new("a", "Tag")])
            .hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(hover_paints_override(vcx, 20., 12.), "TagGroup::hover_bg");

    let tbl = open(cx, || {
        Table::new(vec!["Name".into()])
            .id("ho-tbl")
            .row(vec![gpui::div().child("Alpha").into_any_element()])
            .row_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let row_center = tbl
        .debug_bounds("table-row-track-0-0")
        .expect("table row bounds")
        .center();
    assert!(
        hover_paints_override(tbl, f32::from(row_center.x), f32::from(row_center.y)),
        "Table::row_hover_bg"
    );

    let vcx = open(cx, || {
        ListBox::new("ho-lb", vec![ListBoxItem::new("a", "Alpha")])
            .row_hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(
        hover_paints_override(vcx, 40., 22.),
        "ListBox::row_hover_bg"
    );

    let vcx = open(cx, || {
        Menu::new("ho-menu", vec![MenuItem::new("a", "One")])
            .row_hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(hover_paints_override(vcx, 40., 24.), "Menu::row_hover_bg");

    let state = cx.new(|cx| TimeState::new(cx));
    let vcx = open(cx, move || {
        gpui::div()
            .flex()
            .items_start()
            .child(TimeField::new(state.clone()).stepper_hover_bg(OVERRIDE))
            .child(harness::probe("tf-end"))
            .into_any_element()
    });
    let tf_end = vcx.debug_bounds("tf-end").expect("tf-end bounds");
    assert!(
        hover_paints_override(vcx, f32::from(tf_end.origin.x) - 21., 11.),
        "TimeField::stepper_hover_bg"
    );

    let state = cx.new(|cx| OtpState::with_length(cx, 2));
    let vcx = open(cx, move || {
        InputOTP::new(state.clone())
            .slot_hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(
        hover_paints_override(vcx, 19., 20.),
        "InputOTP::slot_hover_bg"
    );

    let state = cx.new(|cx| InputState::with_value(cx, "clear me"));
    let clear_id =
        Box::leak(format!("input-clear-{}", state.entity_id().as_u64()).into_boxed_str());
    let vcx = open(cx, move || {
        Input::new(state.clone())
            .is_clearable(true)
            .clear_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let clear_center = vcx.debug_bounds(clear_id).expect("clear bounds").center();
    assert!(
        hover_paints_override(vcx, f32::from(clear_center.x), f32::from(clear_center.y)),
        "Input::clear_hover_bg"
    );

    let range = cx.new(|cx| DateRangeState::new(cx));
    let vcx = open(cx, move || {
        DateRangePicker::new(range.clone())
            .trigger_hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(
        hover_paints_override(vcx, 40., 18.),
        "DateRangePicker::trigger_hover_bg"
    );

    let vcx = open(cx, || {
        Switch::new("ho-sw").hover_bg(OVERRIDE).into_any_element()
    });
    assert!(hover_paints_override(vcx, 20., 12.), "Switch::hover_bg");

    let vcx = open(cx, || {
        Checkbox::new("ho-cb")
            .default_selected(true)
            .hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(hover_paints_override(vcx, 8., 10.), "Checkbox::hover_bg");
}

// Painted-scene checks for the field-trigger hover seams: the pointer is
// moved onto the control and the 150ms fade is allowed to settle on the real
// clock, then the frame's quads must hold the override colour. The colour is
// one no theme token uses, so finding it proves the seam reached the fill.

const OVERRIDE: gpui::Hsla = gpui::Hsla {
    h: 0.83,
    s: 0.7,
    l: 0.42,
    a: 1.0,
};

fn picker_items() -> Vec<PickerItem> {
    ["Rust", "Go"]
        .iter()
        .map(|l| PickerItem::new(l.to_string(), l.to_string()))
        .collect()
}

fn paints_override(cx: &mut VisualTestContext) -> bool {
    harness::has_color(&harness::painted(cx).solids(), OVERRIDE)
}

/// Steps the executor clock in 100ms increments (two seconds of clock
/// time at most) until `want` holds.
fn eventually(cx: &mut VisualTestContext, want: bool) -> bool {
    for _ in 0..20 {
        if paints_override(cx) == want {
            return true;
        }
        harness::wait_ms(cx, 100);
    }
    paints_override(cx) == want
}

/// Whether hovering (`x`, `y`) settles on a frame that paints `OVERRIDE`.
fn hover_paints_override(cx: &mut VisualTestContext, x: f32, y: f32) -> bool {
    // The first frame is laid out with the pointer at the origin, before the
    // host parks it outside; that crossing's fade runs out first, and the
    // override is a hover endpoint only, so nothing paints it at rest.
    assert!(
        eventually(cx, false),
        "the override is a hover endpoint only; nothing paints it at rest"
    );
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::none());
    eventually(cx, true)
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn() -> AnyElement + 'static,
) -> &mut VisualTestContext {
    harness::open_host(cx, build)
}

#[gpui::test]
fn select_trigger_hover_bg_is_the_trigger_hover_endpoint(cx: &mut TestAppContext) {
    let cx = open(cx, || {
        Select::new("hover-select", picker_items())
            .trigger_hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(hover_paints_override(cx, 20., 18.));
}

#[gpui::test]
fn a_disabled_select_never_paints_its_trigger_hover_bg(cx: &mut TestAppContext) {
    let cx = open(cx, || {
        Select::new("hover-select-off", picker_items())
            .trigger_hover_bg(OVERRIDE)
            .is_disabled(true)
            .into_any_element()
    });
    assert!(
        !hover_paints_override(cx, 20., 18.),
        "disabled outranks the hover override"
    );
}

#[gpui::test]
fn autocomplete_trigger_hover_bg_is_the_trigger_hover_endpoint(cx: &mut TestAppContext) {
    let state = cx.new(|cx| InputState::new(cx));
    let cx = open(cx, move || {
        Autocomplete::new(state.clone(), picker_items())
            .trigger_hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(hover_paints_override(cx, 20., 18.));
}

#[gpui::test]
fn autocomplete_clear_hover_bg_fills_the_hovered_clear_button(cx: &mut TestAppContext) {
    let state = cx.new(|cx| InputState::new(cx));
    let base = format!("autocomplete-{}", state.entity_id().as_u64());
    let cx = open(cx, move || {
        Autocomplete::new(state.clone(), picker_items())
            .default_value(["Rust"])
            .clear_hover_bg(OVERRIDE)
            .into_any_element()
    });
    cx.update(|window, _| window.refresh());
    let clear: &'static str = Box::leak(format!("{base}-clear-visual").into_boxed_str());
    let bounds = cx
        .debug_bounds(clear)
        .expect("a selected Autocomplete renders its clear button");
    let centre = bounds.center();
    assert!(hover_paints_override(
        cx,
        f32::from(centre.x),
        f32::from(centre.y)
    ));
}

#[gpui::test]
fn number_field_group_hover_bg_is_the_group_hover_endpoint(cx: &mut TestAppContext) {
    let state = cx.new(|cx| NumberState::new(cx, 4.));
    let cx = open(cx, move || {
        NumberField::new(state.clone())
            .group_hover_bg(OVERRIDE)
            .into_any_element()
    });
    assert!(hover_paints_override(cx, 20., 18.));
}

#[gpui::test]
fn input_group_group_hover_bg_is_the_group_hover_endpoint(cx: &mut TestAppContext) {
    let state = cx.new(|cx| InputState::new(cx));
    let cx = open(cx, move || {
        InputGroup::new()
            .group_hover_bg(OVERRIDE)
            .input(Input::new(state.clone()))
            .into_any_element()
    });
    assert!(hover_paints_override(cx, 20., 18.));
}

#[cfg(any(feature = "gallery-source", feature = "test-support"))]
fn center_of_role(cx: &mut VisualTestContext, role: Role, label_substr: &str) -> (f32, f32) {
    let nodes = cx.update(observer::snapshot_window);
    let bounds = nodes
        .iter()
        .find(|c| c.node.role() == role && c.node.label().is_some_and(|l| l.contains(label_substr)))
        .unwrap_or_else(|| panic!("missing semantic target ({role:?}, *{label_substr}*)"))
        .bounds;
    let c = bounds.center();
    (f32::from(c.x), f32::from(c.y))
}

#[cfg(any(feature = "gallery-source", feature = "test-support"))]
#[gpui::test]
fn overlay_menu_toast_tag_and_calendar_hover_overrides_paint_on_hovered_parts(
    cx: &mut TestAppContext,
) {
    let vcx = open(cx, || {
        Select::new("ho-sel-row", picker_items())
            .default_open(true)
            .row_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::ListBoxOption, "Rust");
    assert!(hover_paints_override(vcx, x, y), "Select::row_hover_bg");

    let cb_state = cx.new(|cx| InputState::new(cx));
    let vcx = open(cx, move || {
        ComboBox::new(cb_state.clone(), picker_items())
            .default_open(true)
            .row_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::ListBoxOption, "Rust");
    assert!(hover_paints_override(vcx, x, y), "ComboBox::row_hover_bg");

    let ac_state = cx.new(|cx| InputState::new(cx));
    let vcx = open(cx, move || {
        Autocomplete::new(ac_state.clone(), picker_items())
            .default_open(true)
            .row_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::ListBoxOption, "Rust");
    assert!(
        hover_paints_override(vcx, x, y),
        "Autocomplete::row_hover_bg"
    );

    let vcx = open(cx, || {
        Dropdown::new(
            "ho-dd-row",
            Button::new("ho-dd-btn").label("Menu"),
            vec![MenuItem::new("a", "Alpha")],
            true,
        )
        .row_hover_bg(OVERRIDE)
        .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::MenuItem, "Alpha");
    assert!(hover_paints_override(vcx, x, y), "Dropdown::row_hover_bg");

    let vcx = open(cx, || {
        TagGroup::new("ho-tg-rm", vec![Tag::new("a", "Tag")])
            .on_remove(|_, _, _| {})
            .remove_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::Button, "Remove");
    assert!(
        hover_paints_override(vcx, x, y),
        "TagGroup::remove_hover_bg"
    );

    let toast_store = cx.update(|cx| {
        herogpui_theme::ThemeProvider::init(cx);
        let store = ToastStore::create(cx);
        Toast::new("Notice")
            .timeout(std::time::Duration::ZERO)
            .close_hover_bg(OVERRIDE)
            .push_to(&store, None, cx);
        store
    });
    harness::still();
    let vcx = open(cx, move || {
        ToastViewport::new()
            .queue(toast_store.clone())
            .into_any_element()
    });
    harness::settle(vcx);
    let (x, y) = center_of_role(vcx, Role::Button, "Close");
    assert!(hover_paints_override(vcx, x, y), "Toast::close_hover_bg");

    let cal_state = cx.new(|_| CalendarState {
        view_year: 2026,
        view_month: 1,
        view_day: 1,
        selected: None,
        selected_dates: Vec::new(),
        user_navigated: false,
    });
    let vcx = open(cx, move || {
        Calendar::new(cal_state.clone())
            .day_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::Button, "15");
    assert!(hover_paints_override(vcx, x, y), "Calendar::day_hover_bg");

    let cal_nav = cx.new(|cx| CalendarState::new(cx));
    let vcx = open(cx, move || {
        Calendar::new(cal_nav.clone())
            .nav_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::Button, "Previous");
    assert!(hover_paints_override(vcx, x, y), "Calendar::nav_hover_bg");

    let cal_yr = cx.new(|_| CalendarState {
        view_year: 2026,
        view_month: 1,
        view_day: 1,
        selected: None,
        selected_dates: Vec::new(),
        user_navigated: false,
    });
    let vcx = open(cx, move || {
        Calendar::new(cal_yr.clone())
            .year_picker(true)
            .default_year_picker_open(true)
            .year_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::Button, "2025");
    assert!(hover_paints_override(vcx, x, y), "Calendar::year_hover_bg");

    let rcal_day = cx.new(|_| DateRangeState {
        view_year: 2026,
        view_month: 1,
        view_day: 1,
        start: None,
        end: None,
        hovered: None,
        user_navigated: false,
    });
    let vcx = open(cx, move || {
        RangeCalendar::new(rcal_day.clone())
            .day_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::Button, "15");
    assert!(
        hover_paints_override(vcx, x, y),
        "RangeCalendar::day_hover_bg"
    );

    let rcal_nav = cx.new(|cx| DateRangeState::new(cx));
    let vcx = open(cx, move || {
        RangeCalendar::new(rcal_nav.clone())
            .nav_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::Button, "Previous");
    assert!(
        hover_paints_override(vcx, x, y),
        "RangeCalendar::nav_hover_bg"
    );

    let rcal_yr = cx.new(|_| DateRangeState {
        view_year: 2026,
        view_month: 1,
        view_day: 1,
        start: None,
        end: None,
        hovered: None,
        user_navigated: false,
    });
    let vcx = open(cx, move || {
        RangeCalendar::new(rcal_yr.clone())
            .year_picker(true)
            .default_year_picker_open(true)
            .year_hover_bg(OVERRIDE)
            .into_any_element()
    });
    let (x, y) = center_of_role(vcx, Role::Button, "2025");
    assert!(
        hover_paints_override(vcx, x, y),
        "RangeCalendar::year_hover_bg"
    );
}

// ---------------------------------------------------------------------------
// The hover fade's painted contract
// ---------------------------------------------------------------------------
//
// `anim::hover_fade` mounts one absolutely-positioned fill that owns the
// state colour; the element underneath stays transparent. These checks pin
// the three ways that contract was once broken: a translucent endpoint
// composited twice, a mid-flight reversal snapping to the far endpoint, and
// a held press painting its colour under the fill instead of on it.

/// The quads whose non-transparent solid fill is `color`, within
/// [`harness::same_color`]'s float tolerance — `Painted::filled` compares
/// exactly, and a fade that settles through `mix_oklab` can land a hair off
/// the literal endpoint.
fn fill_quads(scene: &harness::Painted, color: gpui::Hsla) -> Vec<&gpui::Quad> {
    scene
        .quads
        .iter()
        .filter(|q| {
            q.background
                .as_solid()
                .is_some_and(|c| c.a > 0. && harness::same_color(c, color))
        })
        .collect()
}

/// DangerSoft's resting fill is translucent, so the element and the fill
/// painting the same endpoint used to composite twice — the resting colour
/// read darker forever after the first hover. Once the fill is mounted the
/// element stays transparent and exactly one quad may carry `soft()`.
#[gpui::test]
fn danger_soft_rest_paints_the_soft_endpoint_exactly_once(cx: &mut TestAppContext) {
    let cx = open(cx, || {
        Button::new("fade-rest")
            .label("Delete")
            .variant(Variant::DangerSoft)
            .into_any_element()
    });
    let (soft, soft_hover) =
        cx.update(|_window, cx| (cx.colors().danger.soft(), cx.colors().danger.soft_hover()));
    cx.simulate_mouse_move(point(px(20.), px(18.)), None, Modifiers::none());
    harness::wait_ms(cx, 200);
    cx.simulate_mouse_move(point(px(-100.), px(-100.)), None, Modifiers::none());
    harness::wait_ms(cx, 200);
    let scene = harness::painted(cx);
    assert_eq!(
        fill_quads(&scene, soft).len(),
        1,
        "the resting DangerSoft fill must be painted exactly once; painted {}",
        scene.describe()
    );
    assert!(
        fill_quads(&scene, soft_hover).is_empty(),
        "no layer may still hold the hover endpoint after the pointer left; painted {}",
        scene.describe()
    );
}

/// A held press resolves to the pressed endpoint on the same single fill.
/// DangerSoft's pressed colour *is* `soft_hover()`, and it must appear once —
/// the variant's `.active` refinement and the press ramp's colour track used
/// to paint it under the fill as well.
#[gpui::test]
fn danger_soft_held_press_paints_the_pressed_endpoint_exactly_once(cx: &mut TestAppContext) {
    let cx = open(cx, || {
        Button::new("fade-press")
            .label("Delete")
            .variant(Variant::DangerSoft)
            .into_any_element()
    });
    let soft_hover = cx.update(|_window, cx| cx.colors().danger.soft_hover());
    cx.simulate_mouse_move(point(px(20.), px(18.)), None, Modifiers::none());
    cx.simulate_mouse_down(
        point(px(20.), px(18.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    harness::wait_ms(cx, 200);
    let scene = harness::painted(cx);
    assert_eq!(
        fill_quads(&scene, soft_hover).len(),
        1,
        "the held press must paint the pressed endpoint exactly once; painted {}",
        scene.describe()
    );
}

/// Reversing mid-fade resumes from the colour on screen: hover part-way into
/// the ease, leave, and the fill's next frame must still be the mid colour —
/// deriving `from`/`to` from the hovered bit used to snap it to `soft_hover()`
/// for a frame, the flash a pointer sweeping a row of buttons produced.
#[gpui::test]
fn a_mid_fade_reversal_resumes_from_the_painted_colour(cx: &mut TestAppContext) {
    let cx = open(cx, || {
        Button::new("fade-reverse")
            .label("Delete")
            .variant(Variant::DangerSoft)
            .into_any_element()
    });
    let soft_hover = cx.update(|_window, cx| cx.colors().danger.soft_hover());
    cx.simulate_mouse_move(point(px(20.), px(18.)), None, Modifiers::none());
    harness::wait_ms(cx, 30);
    cx.simulate_mouse_move(point(px(-100.), px(-100.)), None, Modifiers::none());
    // The reversal's first frames, with the clock held: the fill must still
    // show the mid-fade colour, not the far endpoint.
    harness::settle(cx);
    let scene = harness::painted(cx);
    let fill_color = scene
        .quads
        .iter()
        .filter_map(|q| q.background.as_solid())
        .find(|c| c.a > 0.)
        .expect("the fade's fill must be painting mid-reversal");
    assert!(
        !harness::same_color(fill_color, soft_hover),
        "the reversal must resume from the painted mid-fade colour ({fill_color:?}), \
         not snap to the far endpoint; painted {}",
        scene.describe()
    );
}

/// A keyboard press flips the same pressed bit a pointer press does, so the
/// fill eases to the pressed endpoint even with the pointer elsewhere — the
/// opaque idle fill the pointer left behind must not hide it.
#[gpui::test]
fn a_keyboard_press_reaches_the_painted_fill(cx: &mut TestAppContext) {
    let cx = open(cx, || {
        Button::new("fade-keyboard")
            .label("Go")
            .variant(Variant::Primary)
            .into_any_element()
    });
    let (idle, pressed) =
        cx.update(|_window, cx| (cx.colors().accent.color, cx.colors().accent.hover()));
    // Hover in and back out first: the fill stays mounted, resting on the
    // opaque idle colour — the layer that used to hide the pressed endpoint.
    cx.simulate_mouse_move(point(px(20.), px(18.)), None, Modifiers::none());
    harness::wait_ms(cx, 200);
    cx.simulate_mouse_move(point(px(-100.), px(-100.)), None, Modifiers::none());
    harness::wait_ms(cx, 200);
    let resting = harness::painted(cx);
    let fill = resting
        .quads
        .iter()
        .find(|q| {
            q.background
                .as_solid()
                .is_some_and(|c| harness::same_color(c, idle))
        })
        .expect("the resting fill must be mounted and painting the idle endpoint");
    let centre = resting.bounds(fill).center();
    let centre_bounds = gpui::Bounds {
        origin: centre,
        size: gpui::size(px(0.), px(0.)),
    };
    // Focus and hold Space: the key down begins the press and stays held.
    harness::press(cx, "tab");
    cx.simulate_keystrokes("space");
    harness::wait_ms(cx, 200);
    let scene = harness::painted(cx);
    let topmost = scene
        .around(centre_bounds)
        .into_iter()
        .rev()
        .filter_map(|q| q.background.as_solid())
        .find(|c| c.a > 0.)
        .expect("the button must still paint a fill over its centre");
    assert!(
        harness::same_color(topmost, pressed),
        "the topmost fill over the button must be the pressed endpoint \
         ({pressed:?}), painted {topmost:?}; scene {}",
        scene.describe()
    );
}

/// A selected toggle's pressed endpoint is the translucent
/// `accent.soft_hover()` — the press ramp's colour track used to paint it
/// on the element under the fade fill as well, compositing twice while held.
/// The fade owns the pressed endpoint now, so exactly one quad may carry it.
#[gpui::test]
fn a_selected_toggle_held_press_paints_the_pressed_fill_once(cx: &mut TestAppContext) {
    let cx = open(cx, || {
        ToggleButton::new("fade-toggle")
            .label("Bold")
            .is_selected(true)
            .into_any_element()
    });
    let soft_hover = cx.update(|_window, cx| cx.colors().accent.soft_hover());
    cx.simulate_mouse_move(point(px(20.), px(18.)), None, Modifiers::none());
    cx.simulate_mouse_down(
        point(px(20.), px(18.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    harness::wait_ms(cx, 200);
    let scene = harness::painted(cx);
    assert_eq!(
        fill_quads(&scene, soft_hover).len(),
        1,
        "the held press must paint the pressed endpoint exactly once; painted {}",
        scene.describe()
    );
}

/// `anim::hover_fade` appends its fill as the element's last child, so it
/// paints over any child already present — a page number or nav chevron added
/// before the fade call was hidden under the hover colour. The label now
/// joins after the fill and paints on top of it; this pins the order on the
/// painted scene through `Pagination.Link`'s render prop, which draws a
/// solid quad text runs cannot.
#[gpui::test]
fn a_page_label_paints_over_the_hover_fill(cx: &mut TestAppContext) {
    let cx = open(cx, || {
        Pagination::new("fade-pages", 1, 3)
            .link(|n, _| {
                gpui::div()
                    .size_full()
                    .bg(gpui::Hsla {
                        h: 0.,
                        s: 1.,
                        l: 0.5,
                        a: 1.,
                    })
                    .child(n.to_string())
                    .into_any_element()
            })
            .into_any_element()
    });
    let hover_bg = cx.update(|_window, cx| cx.colors().default.hover());
    let red = gpui::Hsla {
        h: 0.,
        s: 1.,
        l: 0.5,
        a: 1.,
    };
    // Page 2's cell spans x 74..106 (see collections.rs), centre (90, 16).
    cx.simulate_mouse_move(point(px(90.), px(16.)), None, Modifiers::none());
    harness::wait_ms(cx, 200);
    let scene = harness::painted(cx);
    let probe = gpui::Bounds {
        origin: point(px(90.), px(16.)),
        size: gpui::size(px(1.), px(1.)),
    };
    let painted_at = |color: gpui::Hsla| {
        scene
            .quads
            .iter()
            .enumerate()
            .find(|(_, q)| {
                harness::contains(scene.bounds(q), probe)
                    && q.background
                        .as_solid()
                        .is_some_and(|c| c.a > 0. && harness::same_color(c, color))
            })
            .map(|(index, _)| index)
    };
    let fill = painted_at(hover_bg).expect("the hover fill must paint the cell");
    let label = painted_at(red).expect("the page label must paint its own fill");
    assert!(
        label > fill,
        "the label must paint after — over — the fade's fill; scene {}",
        scene.describe()
    );
}

/// A just-closed accordion row under a stationary pointer must take its
/// hover wash back without any pointer movement: browsers recompute
/// `:hover` every frame, but GPUI only delivers `on_hover` on crossings,
/// so the fade has to stay mounted (hover bit live) while the row is
/// open, with both endpoints at idle.
#[gpui::test]
fn accordion_hover_wash_returns_after_close_without_pointer_move(cx: &mut TestAppContext) {
    use herogpui_components::{Accordion, AccordionItem, AccordionVariant};
    let cx = open(cx, || {
        Accordion::new(vec![AccordionItem::new("only", "Only row")
            .content(gpui::div().child("Body copy").into_any_element())])
        .id("acc-hover-remount")
        .variant(AccordionVariant::Surface)
        .hover_bg(OVERRIDE)
        .into_any_element()
    });
    // Hovered and closed: the override fill paints.
    assert!(hover_paints_override(cx, 100., 26.));
    // Open the row by clicking under the stationary pointer: open rows
    // never hover, so the wash must lift.
    harness::click(cx, 100., 26.);
    assert!(
        eventually(cx, false),
        "an open row must not paint the hover wash"
    );
    // Close it again without moving the pointer: the wash must return
    // on the remounted fade's live hover bit alone.
    harness::click(cx, 100., 26.);
    assert!(
        eventually(cx, true),
        "the just-closed row under the pointer must take its hover wash back without a pointer move"
    );
}
