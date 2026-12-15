//! Behaviour probe for in-crate render tests.
//!
//! Tests here observe what a component *resolved* while rendering -- the
//! colour pair, duration, easing and suppression it handed to
//! [`crate::anim::hover_fade`], and the geometry it handed to the press
//! helpers -- instead of pattern-matching the component's source text. A
//! source pin breaks on a pure refactor and passes when the call site is
//! reachable but wrong; the probe fails only when the rendered behaviour
//! changes. The recorder is thread-local and compiled for `cfg(test)` only, so
//! release builds carry nothing.

use std::cell::RefCell;

use gpui::{prelude::*, AnyElement, Hsla, TestAppContext, VisualTestContext, Window};

use crate::anim::HoverFadeEasing;

/// What one `anim::hover_fade` call was asked to ease.
#[derive(Clone, Debug)]
pub(crate) struct HoverFadeCall {
    /// The element id the fade was keyed by.
    pub id: String,
    /// The resting endpoint.
    pub idle: Hsla,
    /// The hovered endpoint.
    pub hovered: Hsla,
    /// The immediate border endpoint, when the caller set one.
    pub hover_border: Option<Hsla>,
    /// The endpoint a held press eases to, when the call set one.
    pub pressed: Option<Hsla>,
    /// Whether the pointer is currently ignored for this fade.
    pub suppressed: bool,
    /// The component's own duration, replacing the theme's.
    pub duration_ms: Option<u64>,
    /// The component's named curve.
    pub easing: HoverFadeEasing,
}

/// What one `anim::pressed*` call was asked to apply.
#[derive(Clone, Debug)]
pub(crate) struct PressCall {
    /// The scale the control presses down to.
    pub scale: f32,
    /// The pressed-state background, when the call carried one.
    pub background: Option<Hsla>,
    /// The control's resting corner radius.
    pub radius: gpui::Pixels,
    /// Whether the call is the animated ramp (as opposed to the instant press).
    pub ramp: bool,
}

/// What one colour-track motion (a Switch's track or thumb fill) was asked to
/// run over.
#[derive(Clone, Debug)]
pub(crate) struct MotionCall {
    /// The animation slot the track uses.
    pub key: &'static str,
    /// The transition duration.
    pub duration_ms: u64,
    /// The named curve.
    pub curve: crate::anim::Curve,
}

thread_local! {
    static MOTIONS: RefCell<Vec<MotionCall>> = const { RefCell::new(Vec::new()) };
    static HOVER_FADES: RefCell<Vec<HoverFadeCall>> = const { RefCell::new(Vec::new()) };
    static PRESSES: RefCell<Vec<PressCall>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn record_hover_fade(call: HoverFadeCall) {
    HOVER_FADES.with_borrow_mut(|calls| calls.push(call));
}

pub(crate) fn record_motion(call: MotionCall) {
    MOTIONS.with_borrow_mut(|calls| calls.push(call));
}

pub(crate) fn record_press(call: PressCall) {
    PRESSES.with_borrow_mut(|calls| calls.push(call));
}

/// Everything resolved while rendering one frame of an element.
#[derive(Default)]
pub(crate) struct Rendered {
    /// The `hover_fade` calls, in render order.
    pub hover_fades: Vec<HoverFadeCall>,
    /// The press helper calls, in render order.
    pub presses: Vec<PressCall>,
    /// The colour-track motions, in render order.
    pub motions: Vec<MotionCall>,
}

impl Rendered {
    /// The latest frame's fade whose element id contains `needle`. A window
    /// draws more than once before it settles, so the last call is the one
    /// that reflects the settled render.
    pub(crate) fn fade(&self, needle: &str) -> &HoverFadeCall {
        self.hover_fades
            .iter()
            .rfind(|c| c.id.contains(needle))
            .unwrap_or_else(|| panic!("no hover fade with an id containing {needle:?}"))
    }

    /// Whether any fade id contains `needle`.
    pub(crate) fn has_fade(&self, needle: &str) -> bool {
        self.hover_fades.iter().any(|c| c.id.contains(needle))
    }
}

struct Host(Box<dyn Fn(&mut Window, &mut gpui::App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        gpui::div().size_full().child((self.0)(window, cx))
    }
}

/// Renders `content` in a real test window (stock theme) and returns what the
/// helpers resolved over the first frames. The pointer starts outside the
/// window, so the control is at rest.
pub(crate) fn render(
    cx: &mut TestAppContext,
    content: impl Fn(&mut Window, &mut gpui::App) -> AnyElement + 'static,
) -> Rendered {
    let (rendered, _) = render_in(cx, content);
    rendered
}

/// [`render`], also returning the window context for further interaction.
pub(crate) fn render_in(
    cx: &mut TestAppContext,
    content: impl Fn(&mut Window, &mut gpui::App) -> AnyElement + 'static,
) -> (Rendered, &mut VisualTestContext) {
    // A test may install its own theme first; keep it.
    cx.update(|cx| {
        if !cx.has_global::<herogpui_theme::ThemeProvider>() {
            herogpui_theme::ThemeProvider::init(cx);
        }
    });
    HOVER_FADES.with_borrow_mut(Vec::clear);
    PRESSES.with_borrow_mut(Vec::clear);
    MOTIONS.with_borrow_mut(Vec::clear);
    let (_view, cx) = cx.add_window_view(|_, _| Host(Box::new(content)));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    (take(), cx)
}

/// Drains what was recorded since the last drain.
pub(crate) fn take() -> Rendered {
    Rendered {
        hover_fades: HOVER_FADES.with_borrow_mut(std::mem::take),
        presses: PRESSES.with_borrow_mut(std::mem::take),
        motions: MOTIONS.with_borrow_mut(std::mem::take),
    }
}

/// The quads of the last painted frame (split perimeter strips included).
pub(crate) fn painted_quads(cx: &mut VisualTestContext) -> Vec<gpui::Quad> {
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    cx.update(|window, _| window.painted_quads())
}

/// Whether any painted quad has `color` as its solid fill.
pub(crate) fn paints_fill(quads: &[gpui::Quad], color: Hsla) -> bool {
    quads
        .iter()
        .filter_map(|q| q.background.as_solid())
        .any(|c| {
            let hue = (c.h - color.h).abs();
            (hue < 2e-3 || hue > 1. - 2e-3)
                && (c.s - color.s).abs() < 2e-3
                && (c.l - color.l).abs() < 2e-3
                && (c.a - color.a).abs() < 2e-3
        })
}
