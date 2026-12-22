//! A pointer crossing must repaint the view for every control whose hover
//! feedback is an interpolated ramp.
//!
//! `anim::hover_fade` and `anim::field_chrome_ramp` keep the pointer state in
//! keyed state and record it from an `on_hover` listener that deliberately does
//! not call `cx.notify()` — notifying there turns gpui's paint-time listener
//! reconciliation into an unbounded re-render whenever the element's id is not
//! stable across frames. What repaints instead is gpui's own capture-phase
//! `MouseMoveEvent` handler, and that handler is installed *and notifies* only
//! when the element carries a hover style, so both helpers set one themselves.
//!
//! These tests are the guard on that substitution. They move the pointer and
//! never call `window.refresh()`, so the redraw they observe can only have come
//! from the notify path; with the hover style removed from either helper, every
//! case here fails. The controls are chosen to cover both listeners and both
//! shapes of the fade's hover style: `Input` carries the immediate border
//! endpoint, `Pagination`'s buttons carry none, and `NumberField`'s group goes
//! through `field_chrome_ramp`'s empty refinement.

use crate::harness;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{point, prelude::*, px, AnyElement, Modifiers, TestAppContext};
use herogpui_components::{Input, InputState, NumberField, NumberState, Pagination};

use harness::open_host;

/// A point inside the control the host draws at the window origin, and one far
/// outside it. `open_host` already parks the pointer outside the window.
const INSIDE: (f32, f32) = (12., 12.);

/// Renders `content` under a render counter and returns the count and context.
///
/// The host calls the content closure once per render, so the counter is a
/// direct read of "did this view redraw", which is what a notify buys.
fn counted(
    cx: &mut TestAppContext,
    content: impl Fn() -> AnyElement + 'static,
) -> (Rc<Cell<usize>>, &mut gpui::VisualTestContext) {
    let renders = Rc::new(Cell::new(0usize));
    let counter = renders.clone();
    let cx = open_host(cx, move || {
        counter.set(counter.get() + 1);
        content()
    });
    (renders, cx)
}

/// Moves the pointer onto the control and reports whether the view redrew.
///
/// No `window.refresh()`: a redraw here is the notify, not the harness.
fn redraws_on_crossing(cx: &mut gpui::VisualTestContext, renders: &Rc<Cell<usize>>, label: &str) {
    // Settle whatever the first frames scheduled, so the count below moves only
    // for the crossing itself.
    cx.update(|window, _| window.refresh());
    let before = renders.get();
    cx.simulate_mouse_move(point(px(INSIDE.0), px(INSIDE.1)), None, Modifiers::none());
    let after = renders.get();
    assert!(
        after > before,
        "{label}: moving the pointer onto the control must repaint the view \
         ({before} renders before the crossing, {after} after). The hover ramp \
         records without notifying, so the redraw has to come from the gpui \
         hover style the helper installs."
    );
}

#[gpui::test]
fn input_repaints_when_the_pointer_crosses_it(cx: &mut TestAppContext) {
    let state = cx.new(|cx| InputState::new(cx));
    let (renders, cx) = counted(cx, move || Input::new(state.clone()).into_any_element());
    redraws_on_crossing(cx, &renders, "Input");
}

#[gpui::test]
fn number_field_group_repaints_when_the_pointer_crosses_it(cx: &mut TestAppContext) {
    let state = cx.new(|cx| NumberState::new(cx, 42.));
    let (renders, cx) = counted(cx, move || {
        NumberField::new(state.clone()).into_any_element()
    });
    redraws_on_crossing(cx, &renders, "NumberField");
}

#[gpui::test]
fn pagination_button_repaints_when_the_pointer_crosses_it(cx: &mut TestAppContext) {
    // Page 3 of 5, so the leading "previous" arrow the pointer lands on is
    // enabled: `nav_button` installs the fade only for an enabled arrow.
    let (renders, cx) = counted(cx, || {
        Pagination::new("hover-repaint-pager", 3, 5).into_any_element()
    });
    redraws_on_crossing(cx, &renders, "Pagination");
}

/// Hovering Next, advancing to the last page (disabling Next), moving to
/// Previous, and stepping back (re-enabling Next while the pointer stays on
/// Previous) must leave Next at rest with no frozen hover fill.
#[gpui::test]
fn pagination_nav_button_disabling_and_reenabling_clears_stale_hover(cx: &mut TestAppContext) {
    use gpui::{MouseButton, ScaledPixels};
    use herogpui_theme::ActiveTheme;

    let page = Rc::new(Cell::new(1usize));
    let page_for_view = page.clone();
    let vcx = open_host(cx, move || {
        let current = page_for_view.get();
        let state = page_for_view.clone();
        gpui::div()
            .flex()
            .child(Pagination::new("stale-hover-pager", current, 2).on_change(
                move |next, window, _| {
                    state.set(*next);
                    window.refresh();
                },
            ))
            .into_any_element()
    });
    let settle = |vcx: &mut gpui::VisualTestContext| {
        for _ in 0..4 {
            vcx.update(|window, _| window.refresh());
            vcx.executor()
                .advance_clock(std::time::Duration::from_millis(120));
        }
    };
    settle(vcx);

    let (hover_fill, scale) =
        vcx.update(|window, cx| (cx.colors().default.hover(), window.scale_factor()));
    let row = vcx
        .debug_bounds("pagination-row")
        .expect("pagination-row bounds");
    let prev_pos = point(row.left() + px(16.), row.center().y);
    let next_pos = point(row.right() - px(16.), row.center().y);
    let next_scaled = point(
        ScaledPixels(f32::from(next_pos.x) * scale),
        ScaledPixels(f32::from(next_pos.y) * scale),
    );
    let close = |a: gpui::Hsla, b: gpui::Hsla| {
        let ra = gpui::Rgba::from(a);
        let rb = gpui::Rgba::from(b);
        (ra.r - rb.r).abs() < 0.02
            && (ra.g - rb.g).abs() < 0.02
            && (ra.b - rb.b).abs() < 0.02
            && (ra.a - rb.a).abs() < 0.02
    };
    let next_has_hover_fill = |vcx: &mut gpui::VisualTestContext| {
        vcx.update(|window, _| {
            window.painted_quads().into_iter().any(|q| {
                let near_next = q.bounds.contains(&next_scaled)
                    && q.bounds.size.height.0 / scale <= 36.
                    && q.bounds.size.width.0 / scale >= 24.
                    && q.bounds.size.width.0 / scale <= 60.;
                near_next
                    && q.background
                        .as_solid()
                        .is_some_and(|bg| close(bg, hover_fill))
            })
        })
    };

    // Hover Next -> hover wash appears.
    vcx.simulate_mouse_move(next_pos, None, Modifiers::none());
    settle(vcx);
    assert!(
        next_has_hover_fill(vcx),
        "hovered Next must paint hover fill"
    );

    // Click Next -> advances to page 2 (Next becomes disabled).
    vcx.simulate_mouse_down(next_pos, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(next_pos, MouseButton::Left, Modifiers::none());
    settle(vcx);
    assert_eq!(page.get(), 2);

    // Move to Previous and click back to page 1 (Next re-enables while pointer stays on Previous).
    vcx.simulate_mouse_move(prev_pos, None, Modifiers::none());
    settle(vcx);
    vcx.simulate_mouse_down(prev_pos, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(prev_pos, MouseButton::Left, Modifiers::none());
    settle(vcx);
    assert_eq!(page.get(), 1);
    assert!(
        !next_has_hover_fill(vcx),
        "re-enabled Next must not retain a stale hover fill while pointer is on Previous"
    );
}

/// Covering a hovered `Input` (`hover_fade`) or `NumberField`
/// (`field_chrome_ramp`) with a blocking overlay WITHOUT moving the pointer
/// must trigger paint-time `true -> false` reconciliation and repaint the view.
#[gpui::test]
fn hover_ramps_clear_and_repaint_when_covered_without_mouse_move(cx: &mut TestAppContext) {
    let input_state = cx.new(|cx| InputState::new(cx));
    let number_state = cx.new(|cx| NumberState::new(cx, 10.));
    let covered = Rc::new(Cell::new(false));
    let renders = Rc::new(Cell::new(0usize));

    for (label, use_number) in [("Input", false), ("NumberField", true)] {
        let covered_flag = covered.clone();
        let input_state = input_state.clone();
        let number_state = number_state.clone();
        let counter = renders.clone();
        covered_flag.set(false);
        counter.set(0);

        let vcx = open_host(cx, move || {
            counter.set(counter.get() + 1);
            let is_covered = covered_flag.get();
            let control = if use_number {
                NumberField::new(number_state.clone()).into_any_element()
            } else {
                Input::new(input_state.clone()).into_any_element()
            };
            gpui::div()
                .relative()
                .w(px(240.))
                .h(px(60.))
                .child(control)
                .when(is_covered, |el| {
                    el.child(
                        gpui::div()
                            .id("blocking-cover")
                            .occlude()
                            .absolute()
                            .inset_0()
                            .bg(gpui::black()),
                    )
                })
                .into_any_element()
        });
        vcx.update(|window, _| window.refresh());
        vcx.simulate_mouse_move(point(px(INSIDE.0), px(INSIDE.1)), None, Modifiers::none());
        vcx.update(|window, _| window.refresh());

        let before = renders.get();
        covered.set(true);
        vcx.update(|window, _| window.refresh());
        // `App::flush_effects` runs the initial cover frame (before + 1) plus
        // the deferred `true -> false` leave notification (at least before + 2)
        // with NO MouseMoveEvent sent.
        let after = renders.get();
        assert!(
            after >= before + 2,
            "{label}: covering a hovered control without a mouse move must trigger a leave repaint \
             (renders before={before}, after={after})"
        );
    }
}
