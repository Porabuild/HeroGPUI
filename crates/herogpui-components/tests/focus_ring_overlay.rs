//! Every control draws `status-focused` as the paint-time SVG overlay ring.
//!
//! The ring's accent band is rasterised at paint time into a sprite the
//! headless scene does not expose, but an *offset* ring also paints its
//! `ring-offset` gap as a quad (see `harness::Painted::ring_gaps`). So for
//! the offset controls — Switch, ToggleButton, Checkbox — the tests focus the
//! control with Tab and read that band: it exists only when the overlay ring
//! is up, sits `gap` outside the control, and its content mask shows whether
//! a clipping ancestor would cut the ring. An `sx` refinement that leaves no
//! single radius must fall back to the spread-shadow ring, so no overlay band
//! appears.
//!
//! The field family's rings are *not* offset: they are the SVG band alone,
//! with nothing a quad readback can see. Their structure (the ringless
//! chrome, the non-clipping carrier) stays pinned by the scoped source checks
//! at the bottom of this file.

use crate::harness;

use gpui::{prelude::*, px, AnyElement, TestAppContext};
use harness::{open_host, painted, press, settle, still, Painted};
use herogpui_components::{
    Checkbox, DateField, Input, InputState, NumberField, NumberState, Switch, TextArea,
    ToggleButton,
};
use herogpui_theme::ActiveTheme;

/// Renders `build()` 24px in, optionally Tabs into it, and returns the scene
/// with the page background and ring gap it was painted under.
fn focused(
    cx: &mut TestAppContext,
    build: fn() -> AnyElement,
    tab: bool,
) -> (Painted, gpui::Hsla, f32) {
    still();
    let vcx = open_host(cx, move || {
        gpui::div()
            .flex()
            .items_start()
            .p(px(24.))
            .child(build())
            .into_any_element()
    });
    settle(vcx);
    if tab {
        press(vcx, "tab");
    }
    let scene = painted(vcx);
    let (bg, gap) = vcx.update(|_, cx| {
        (
            cx.colors().background,
            f32::from(cx.layout().ring_offset_width),
        )
    });
    (scene, bg, gap)
}

/// Asserts the overlay ring is up exactly when focused, and never clipped.
fn assert_overlay_ring(cx: &mut TestAppContext, name: &str, build: fn() -> AnyElement) {
    let (idle, bg, gap) = focused(cx, build, false);
    assert!(
        idle.ring_gaps(bg, gap).is_empty(),
        "{name}: no ring before focus\n{}",
        idle.describe()
    );
    let (scene, _, _) = focused(cx, build, true);
    let rings = scene.ring_gaps(bg, gap);
    assert_eq!(
        rings.len(),
        1,
        "{name}: a focused control must paint one overlay ring\n{}",
        scene.describe()
    );
    assert!(
        !scene.band_is_clipped(rings[0]),
        "{name}: no ancestor may clip the overlay ring {:?}\n{}",
        scene.bounds(rings[0]),
        scene.describe()
    );
}

/// Asserts a focused control whose corners have no single radius paints no
/// overlay band (its ring is the spread shadow).
fn assert_shadow_fallback(cx: &mut TestAppContext, name: &str, build: fn() -> AnyElement) {
    let (scene, bg, gap) = focused(cx, build, true);
    assert!(
        scene.ring_gaps(bg, gap).is_empty(),
        "{name}: asymmetric corners must fall back to the shadow ring\n{}",
        scene.describe()
    );
}

#[gpui::test]
fn switch_rings_a_carrier_around_the_clipping_track(cx: &mut TestAppContext) {
    assert_overlay_ring(cx, "Switch", || Switch::new("sw").into_any_element());
    assert_shadow_fallback(cx, "Switch with an sx corner", || {
        Switch::new("sw")
            .sx(|s| s.rounded_tl(px(3.)))
            .into_any_element()
    });
}

#[gpui::test]
fn toggle_button_rings_without_a_clip(cx: &mut TestAppContext) {
    assert_overlay_ring(cx, "ToggleButton", || {
        ToggleButton::new("tb").label("Bold").into_any_element()
    });
    assert_shadow_fallback(cx, "ToggleButton with an sx corner", || {
        ToggleButton::new("tb")
            .label("Bold")
            .sx(|s| s.rounded_tl(px(3.)))
            .into_any_element()
    });
}

#[gpui::test]
fn checkbox_rings_without_a_clip(cx: &mut TestAppContext) {
    assert_overlay_ring(cx, "Checkbox", || Checkbox::new("cb").into_any_element());
}

// ---------------------------------------------------------------------------
// Field-family focus rings: captured from paint-time ring overlays so both
// inline overlays (single-line Input) and non-clipping carrier overlays
// (NumberField, DateField, multiline Input) are verified without clipping or
// duplicate rings across ramp + settled states.
// ---------------------------------------------------------------------------

fn assert_field_focus_ring_unclipped(
    cx: &mut TestAppContext,
    name: &str,
    build: impl Fn() -> AnyElement + 'static,
) {
    use herogpui_components::__private::capture_painted_focus_rings;

    let vcx = open_host(cx, move || {
        gpui::div()
            .flex()
            .items_start()
            .p(px(24.))
            .child(build())
            .into_any_element()
    });
    settle(vcx);
    let before = vcx.update(capture_painted_focus_rings);
    assert!(
        before.is_empty(),
        "{name}: must paint 0 focus rings before focus, got {before:?}"
    );

    press(vcx, "tab");
    harness::wait_ms(vcx, 30);
    let early = vcx.update(capture_painted_focus_rings);
    assert_eq!(
        early.len(),
        1,
        "{name}: focused control must paint exactly 1 ring on initial focus frame, got {early:?}"
    );
    assert!(
        early[0].content_mask.contains(&early[0].bounds.origin)
            && early[0].content_mask.right() >= early[0].bounds.right()
            && early[0].content_mask.bottom() >= early[0].bounds.bottom(),
        "{name}: early focus ring must not be clipped by overflow_hidden: {:?}",
        early[0]
    );

    harness::wait_ms(vcx, 220);
    settle(vcx);
    let settled = vcx.update(capture_painted_focus_rings);
    assert_eq!(
        settled.len(),
        1,
        "{name}: settled focused control must paint exactly 1 ring (no duplicate ramp + settled rings), got {settled:?}"
    );
    assert!(
        settled[0].content_mask.contains(&settled[0].bounds.origin)
            && settled[0].content_mask.right() >= settled[0].bounds.right()
            && settled[0].content_mask.bottom() >= settled[0].bounds.bottom(),
        "{name}: settled focus ring must not be clipped by overflow_hidden: {:?}",
        settled[0]
    );
}

#[gpui::test]
fn number_field_group_hands_its_ring_to_a_carrier(cx: &mut TestAppContext) {
    let state = cx.new(|cx| NumberState::new(cx, 12.));
    assert_field_focus_ring_unclipped(cx, "NumberField", move || {
        NumberField::new(state.clone()).into_any_element()
    });
}

#[gpui::test]
fn date_field_group_hands_its_ring_to_a_carrier(cx: &mut TestAppContext) {
    let state = cx.new(|cx| InputState::with_value(cx, "2025-12-25"));
    assert_field_focus_ring_unclipped(cx, "DateField", move || {
        DateField::new(state.clone()).into_any_element()
    });
}

#[gpui::test]
fn input_rings_both_spellings_as_an_overlay(cx: &mut TestAppContext) {
    let single = cx.new(|cx| InputState::new(cx));
    assert_field_focus_ring_unclipped(cx, "Input single-line", move || {
        Input::new(single.clone()).into_any_element()
    });

    let multi = cx.new(|cx| InputState::new(cx));
    assert_field_focus_ring_unclipped(cx, "Input multiline", move || {
        TextArea::new(multi.clone()).into_any_element()
    });
}
