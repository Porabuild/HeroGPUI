//! Behaviour coverage for ScrollShadow paths not exercised by the vertical
//! visibility tests in `virtual_and_feedback.rs`.

use crate::harness;

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{point, prelude::*, px, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext};

use harness::open_host;
use herogpui_components::{Orientation, ScrollShadow, ScrollShadowVisibility};

fn flush_frame(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
}

fn wheel_h(cx: &mut VisualTestContext, x: f32, y: f32, dx: f32) {
    cx.simulate_event(ScrollEvent {
        position: point(px(x), px(y)),
        delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
        ..Default::default()
    });
    flush_frame(cx);
}

/// Horizontal orientation must derive visibility from the x-axis. Ten 40px
/// blocks with 8px gaps make 472px of content in a 160px viewport, so the
/// exact 312px range can be driven from edge to edge without relying on a
/// screenshot of the gradients.
#[gpui::test]
fn horizontal_scroll_shadow_reports_each_edge(cx: &mut TestAppContext) {
    let recorded = Rc::new(RefCell::new(Vec::new()));
    let for_view = recorded.clone();
    let cx = open_host(cx, move || {
        let recorded = for_view.clone();
        ScrollShadow::new("ss-horizontal")
            .orientation(Orientation::Horizontal)
            .max_w(px(160.))
            .visibility(ScrollShadowVisibility::Auto)
            .on_visibility_change(move |visibility, _, _| {
                recorded.borrow_mut().push(*visibility);
            })
            .children((0..10).map(|_| {
                gpui::div()
                    .w(px(40.))
                    .h(px(40.))
                    .flex_shrink_0()
                    .into_any_element()
            }))
            .into_any_element()
    });
    flush_frame(cx);

    assert_eq!(
        recorded.borrow().as_slice(),
        [ScrollShadowVisibility::Right],
        "at the left edge only the right shadow must be visible"
    );

    wheel_h(cx, 80., 20., -156.);
    assert_eq!(
        recorded.borrow().as_slice(),
        [ScrollShadowVisibility::Right, ScrollShadowVisibility::Both,],
        "mid-scroll both horizontal edges must be visible"
    );

    wheel_h(cx, 80., 20., -156.);
    assert_eq!(
        recorded.borrow().as_slice(),
        [
            ScrollShadowVisibility::Right,
            ScrollShadowVisibility::Both,
            ScrollShadowVisibility::Left,
        ],
        "at the right edge only the left shadow must be visible"
    );

    wheel_h(cx, 80., 20., 312.);
    assert_eq!(
        recorded.borrow().as_slice(),
        [
            ScrollShadowVisibility::Right,
            ScrollShadowVisibility::Both,
            ScrollShadowVisibility::Left,
            ScrollShadowVisibility::Right,
        ],
        "returning to the left edge must restore the right shadow"
    );
}

/// `offset` delays both edge transitions. With a 24px offset, exactly 24px of
/// movement must keep the leading shadow hidden; the 25th pixel reveals it.
/// The trailing shadow likewise disappears 24px before the physical end.
#[gpui::test]
fn horizontal_scroll_shadow_honours_offset_at_both_ends(cx: &mut TestAppContext) {
    let recorded = Rc::new(RefCell::new(Vec::new()));
    let for_view = recorded.clone();
    let cx = open_host(cx, move || {
        let recorded = for_view.clone();
        ScrollShadow::new("ss-horizontal-offset")
            .orientation(Orientation::Horizontal)
            .max_w(px(160.))
            .offset(px(24.))
            .on_visibility_change(move |visibility, _, _| {
                recorded.borrow_mut().push(*visibility);
            })
            .children((0..10).map(|_| {
                gpui::div()
                    .w(px(40.))
                    .h(px(40.))
                    .flex_shrink_0()
                    .into_any_element()
            }))
            .into_any_element()
    });
    flush_frame(cx);
    assert_eq!(
        recorded.borrow().as_slice(),
        [ScrollShadowVisibility::Right]
    );

    wheel_h(cx, 80., 20., -24.);
    assert_eq!(
        recorded.borrow().as_slice(),
        [ScrollShadowVisibility::Right],
        "exactly the leading offset must not reveal the left shadow"
    );
    wheel_h(cx, 80., 20., -1.);
    assert_eq!(
        recorded.borrow().as_slice(),
        [ScrollShadowVisibility::Right, ScrollShadowVisibility::Both,],
        "the first pixel past the offset must reveal both shadows"
    );

    // At -286 the right edge is 26px away. One more pixel reaches
    // the 24px offset plus the trailing one-pixel rounding allowance.
    wheel_h(cx, 80., 20., -261.);
    assert_eq!(recorded.borrow().len(), 2);
    wheel_h(cx, 80., 20., -1.);
    assert_eq!(
        recorded.borrow().as_slice(),
        [
            ScrollShadowVisibility::Right,
            ScrollShadowVisibility::Both,
            ScrollShadowVisibility::Left,
        ],
        "the trailing shadow must disappear at its offset threshold"
    );

    wheel_h(cx, 80., 20., 263.);
    assert_eq!(
        recorded.borrow().as_slice(),
        [
            ScrollShadowVisibility::Right,
            ScrollShadowVisibility::Both,
            ScrollShadowVisibility::Left,
            ScrollShadowVisibility::Right,
        ],
        "returning to exactly the leading offset must hide the left shadow"
    );
}

/// v3's `useScrollShadow` subscribes and calls `onVisibilityChange` only while
/// `visibility === "auto"`. A controlled visibility is already the caller's
/// state, so rendering it must not echo that value back as a synthetic change.
#[gpui::test]
fn controlled_visibility_does_not_report_a_synthetic_change(cx: &mut TestAppContext) {
    let recorded = Rc::new(RefCell::new(Vec::new()));
    let for_view = recorded.clone();
    let cx = open_host(cx, move || {
        let recorded = for_view.clone();
        ScrollShadow::new("ss-controlled")
            .orientation(Orientation::Horizontal)
            .max_w(px(160.))
            .visibility(ScrollShadowVisibility::Both)
            .on_visibility_change(move |visibility, _, _| {
                recorded.borrow_mut().push(*visibility);
            })
            .children((0..10).map(|_| {
                gpui::div()
                    .w(px(40.))
                    .h(px(40.))
                    .flex_shrink_0()
                    .into_any_element()
            }))
            .into_any_element()
    });
    flush_frame(cx);
    wheel_h(cx, 80., 20., -156.);

    assert!(
        recorded.borrow().is_empty(),
        "an explicit visibility must render without emitting onVisibilityChange"
    );
}

#[gpui::test]
fn scroll_shadow_uses_sx_background_and_composites_translucent_fade_color(cx: &mut TestAppContext) {
    use herogpui_theme::ActiveTheme;

    let sx_surface: gpui::Hsla = gpui::rgb(0x224466).into();
    let translucent_fade = gpui::Hsla::from(gpui::rgb(0xcc3333)).alpha(0.5);

    let vcx = open_host(cx, move || {
        gpui::div()
            .flex()
            .gap(px(20.))
            .child(
                ScrollShadow::new("ss-sx-bg")
                    .orientation(Orientation::Horizontal)
                    .max_w(px(120.))
                    .visibility(ScrollShadowVisibility::Left)
                    .sx(move |s| s.bg(sx_surface))
                    .children((0..6).map(|_| {
                        gpui::div()
                            .w(px(40.))
                            .h(px(40.))
                            .flex_shrink_0()
                            .into_any_element()
                    })),
            )
            .child(
                ScrollShadow::new("ss-translucent")
                    .orientation(Orientation::Horizontal)
                    .max_w(px(120.))
                    .visibility(ScrollShadowVisibility::Left)
                    .fade_color(translucent_fade)
                    .children((0..6).map(|_| {
                        gpui::div()
                            .w(px(40.))
                            .h(px(40.))
                            .flex_shrink_0()
                            .into_any_element()
                    })),
            )
            .into_any_element()
    });
    flush_frame(vcx);

    let (expected_composited, quads) = vcx.update(|window, cx| {
        (
            herogpui_core::composite_over(translucent_fade, cx.colors().background),
            window.painted_quads(),
        )
    });
    let expected_sx_grad = gpui::linear_gradient(
        90.,
        gpui::linear_color_stop(sx_surface, 0.),
        gpui::linear_color_stop(sx_surface.alpha(0.), 1.),
    );
    let expected_composited_grad = gpui::linear_gradient(
        90.,
        gpui::linear_color_stop(expected_composited, 0.),
        gpui::linear_color_stop(expected_composited.alpha(0.), 1.),
    );
    let backgrounds: Vec<gpui::Background> = quads.iter().map(|q| q.background).collect();
    assert!(
        backgrounds.contains(&expected_sx_grad),
        "unset fade_color must inherit solid sx background gradient {expected_sx_grad:?}; saw {backgrounds:?}"
    );
    assert!(
        backgrounds.contains(&expected_composited_grad),
        "translucent fade_color must composite over page background to gradient {expected_composited_grad:?}; saw {backgrounds:?}"
    );
}
