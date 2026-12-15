//! Toast card chrome and motion, observed through painted geometry, hit
//! testing and the animation clock instead of the card's source text.
//!
//! The card sits at the default bottom centre of the 1920x1080 test window:
//! 460px wide, so it spans x 730..1190; a single-line card is 44px
//! tall on y 1020..1064.

use crate::harness;

use std::time::Duration;

use gpui::{point, prelude::*, px, Bounds, Modifiers, Pixels, TestAppContext, VisualTestContext};
use harness::{open_host, painted, press, still};
use herogpui_components::{Toast, ToastViewport};
use herogpui_theme::{ActiveTheme, ThemeProvider};

const CARD_LEFT: f32 = (1920. - 460.) / 2.;

fn frame(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} paints"))
}

fn viewport() -> gpui::AnyElement {
    ToastViewport::new().into_any_element()
}

/// The quad painted for the 20px close surface, if any.
fn close_surface(cx: &mut VisualTestContext) -> Option<gpui::Quad> {
    let scene = painted(cx);
    scene
        .quads
        .iter()
        .find(|q| scene.bounds(q).size == gpui::size(px(20.), px(20.)))
        .copied()
}

fn close_alpha(cx: &mut VisualTestContext) -> f32 {
    close_surface(cx)
        .and_then(|q| q.background.as_solid())
        .map_or(0., |c| c.a)
}

#[gpui::test]
fn a_custom_indicator_keeps_the_shared_indicator_box(cx: &mut TestAppContext) {
    still();
    cx.update(|cx| {
        Toast::new("Custom")
            .timeout(Duration::ZERO)
            .indicator_content(|_| {
                gpui::div()
                    .size(px(16.))
                    .debug_selector(|| "custom-indicator".into())
            })
            .push(None, cx);
    });
    let cx = open_host(cx, viewport);
    frame(cx);
    let indicator = bounds(cx, "custom-indicator");
    let title = bounds(cx, "toast-title");
    // 16px card padding then the box's 4px inset; the 6px gap and the same
    // 4px inset follow the content.
    assert_eq!(indicator.left(), px(CARD_LEFT + 16. + 4.));
    assert_eq!(title.left() - indicator.right(), px(4. + 6.));
}

#[gpui::test]
fn the_card_has_no_border_in_light_and_only_the_hairline_in_dark(cx: &mut TestAppContext) {
    still();
    cx.update(|cx| {
        Toast::new("Edge").timeout(Duration::ZERO).push(None, cx);
    });
    let cx = open_host(cx, viewport);
    frame(cx);
    // Every border drawn on top of the card's own surface quad.
    let card_borders = |cx: &mut VisualTestContext| {
        let fill = cx.update(|_, cx| cx.colors().surface.background);
        let center = bounds(cx, "toast-title").center();
        let scene = painted(cx);
        let card = scene
            .filled(fill)
            .into_iter()
            .find(|q| scene.bounds(q).contains(&center))
            .map(|q| scene.bounds(q))
            .expect("the card paints its surface");
        scene
            .quads
            .iter()
            .filter(|q| scene.bounds(q) == card)
            .filter(|q| scene.borders(q).iter().any(|w| *w > 0.))
            .map(|q| (scene.borders(q), q.border_color))
            .collect::<Vec<_>>()
    };
    assert!(card_borders(cx).is_empty(), "light mode: no border at all");
    cx.update(|_, cx| herogpui_theme::toggle_light_dark(cx));
    frame(cx);
    let hairline = cx
        .update(|_, cx| cx.layout().overlay_hairline)
        .expect("dark mode carries the overlay hairline");
    let dark = card_borders(cx);
    assert_eq!(dark.len(), 1, "dark mode: one inset hairline, got {dark:?}");
    assert!(dark[0].0.iter().all(|w| *w > 0.));
    assert_eq!(dark[0].1, hairline, "never the ordinary border colour");
}

#[gpui::test]
fn long_titles_wrap_and_the_description_sits_flush_below(cx: &mut TestAppContext) {
    still();
    cx.update(|cx| {
        Toast::new("A very long toast title that keeps going past the width of the card so it has to wrap onto a second line")
            .description("Details")
            .timeout(Duration::ZERO)
            .push(None, cx);
    });
    let cx = open_host(cx, viewport);
    frame(cx);
    let title = bounds(cx, "toast-title");
    let description = bounds(cx, "toast-description");
    assert!(
        title.size.height >= px(40.),
        "the title wraps instead of truncating, got {:?}",
        title.size.height
    );
    assert_eq!(
        description.top(),
        title.bottom(),
        "no extra gap between the title and the description"
    );
}

#[gpui::test]
fn the_close_surface_reveals_with_the_card_hover_and_the_focus(cx: &mut TestAppContext) {
    still();
    cx.update(|cx| {
        Toast::new("Reveal").timeout(Duration::ZERO).push(None, cx);
    });
    let cx = open_host(cx, viewport);
    frame(cx);
    assert_eq!(close_alpha(cx), 0., "hidden at rest");
    let title = bounds(cx, "toast-title").center();
    cx.simulate_mouse_move(title, None, Modifiers::none());
    frame(cx);
    assert_eq!(close_alpha(cx), 1., "shown while the card is hovered");
    cx.simulate_mouse_move(point(px(-100.), px(-100.)), None, Modifiers::none());
    frame(cx);
    assert_eq!(close_alpha(cx), 0., "hidden again when the pointer leaves");
    press(cx, "tab");
    frame(cx);
    assert_eq!(
        close_alpha(cx),
        1.,
        "shown while the close button holds focus"
    );
}

/// The fill of the close surface while the pointer rests on it.
fn hovered_close_fill(cx: &mut TestAppContext, over: Option<gpui::Hsla>) -> gpui::Hsla {
    still();
    cx.update(|cx| {
        let toast = Toast::new("Hover").timeout(Duration::ZERO);
        match over {
            Some(color) => toast.close_hover_bg(color),
            None => toast,
        }
        .push(None, cx);
    });
    let cx = open_host(cx, viewport);
    frame(cx);
    cx.simulate_mouse_move(point(px(1184.), px(1026.)), None, Modifiers::none());
    frame(cx);
    close_surface(cx)
        .and_then(|q| q.background.as_solid())
        .expect("the hovered close surface paints")
}

#[gpui::test]
fn the_close_hover_fill_is_the_full_default(cx: &mut TestAppContext) {
    let fill = hovered_close_fill(cx, None);
    let colors = cx.update(|cx| cx.colors().clone());
    assert_eq!(fill, colors.default.color);
    assert_ne!(fill, colors.default.soft(), "never a soft token");
}

#[gpui::test]
fn the_close_hover_fill_honours_the_named_override(cx: &mut TestAppContext) {
    let blue = gpui::hsla(0.6, 0.9, 0.5, 1.);
    assert_eq!(hovered_close_fill(cx, Some(blue)), blue);
}

#[gpui::test]
fn the_close_fades_in_over_its_own_150ms_track(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ThemeProvider::init(cx);
        herogpui_theme::set_reduce_motion(false, cx);
        Toast::new("Fade").timeout(Duration::ZERO).push(None, cx);
    });
    let cx = open_host(cx, viewport);
    cx.executor().advance_clock(Duration::from_millis(500));
    frame(cx);
    let title = bounds(cx, "toast-title").center();
    cx.simulate_mouse_move(title, None, Modifiers::none());
    frame(cx);
    let start = close_alpha(cx);
    assert!(start < 0.5, "the fade starts from hidden, got {start}");
    cx.executor().advance_clock(Duration::from_millis(60));
    frame(cx);
    let mid = close_alpha(cx);
    assert!(mid > start && mid < 1., "mid-fade, got {mid}");
    cx.executor().advance_clock(Duration::from_millis(150));
    frame(cx);
    assert_eq!(close_alpha(cx), 1., "settled after the 150ms track");
}

#[gpui::test]
fn the_card_is_clamped_to_the_live_window_width(cx: &mut TestAppContext) {
    still();
    cx.update(|cx| {
        Toast::new("Narrow").timeout(Duration::ZERO).push(None, cx);
    });
    let cx = open_host(cx, viewport);
    frame(cx);
    let wide = bounds(cx, "toast-slot-1").size.width;
    assert_eq!(wide, px(460.));
    cx.simulate_resize(gpui::size(px(300.), px(600.)));
    frame(cx);
    let narrow = bounds(cx, "toast-slot-1").size.width;
    assert_eq!(
        narrow,
        px(300. - 2. * 16.),
        "window minus the inset on each side"
    );
}

/// The most opaque card surface painted, 0 when none is.
fn card_alpha(cx: &mut VisualTestContext) -> f32 {
    let fill = cx.update(|_, cx| cx.colors().surface.background);
    let scene = painted(cx);
    scene
        .quads
        .iter()
        .filter_map(|q| q.background.as_solid())
        .filter(|c| (c.h, c.s, c.l) == (fill.h, fill.s, fill.l))
        .map(|c| c.a)
        .fold(0., f32::max)
}

#[gpui::test]
fn the_card_fades_in_over_the_150ms_opacity_track(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ThemeProvider::init(cx);
        herogpui_theme::set_reduce_motion(false, cx);
    });
    cx.update(|cx| Toast::new("Fade").timeout(Duration::ZERO).push(None, cx));
    let vcx = open_host(cx, viewport);
    frame(vcx);
    let first = card_alpha(vcx);
    assert!(first < 0.9, "a new card starts transparent, got {first}");
    vcx.executor().advance_clock(Duration::from_millis(160));
    frame(vcx);
    assert_eq!(
        card_alpha(vcx),
        1.,
        "fully opaque once the 150ms track ends, not the 350ms translation"
    );
}
