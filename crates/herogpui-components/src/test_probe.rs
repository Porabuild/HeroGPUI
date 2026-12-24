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

use std::{cell::RefCell, rc::Rc};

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

/// A handler registered through [`crate::a11y::A11y::a11y_action`].
pub(crate) type A11yListener =
    Rc<RefCell<dyn FnMut(Option<&crate::a11y::ActionData>, &mut Window, &mut gpui::App)>>;

/// What one rotating disclosure/sort indicator was asked to turn through.
#[derive(Clone, Debug)]
pub(crate) struct IndicatorCall {
    /// The indicator's element id.
    pub id: String,
    /// Whether the owner is open (turned) or closed.
    pub expanded: bool,
    /// The transition length.
    pub duration_ms: u64,
    /// The angle the open pose is turned through, in radians.
    pub angle: f32,
    /// Whether the curve is `--ease-out` rather than Tailwind's default.
    pub ease_out: bool,
}

thread_local! {
    static INDICATORS: RefCell<Vec<IndicatorCall>> = const { RefCell::new(Vec::new()) };
    static A11Y_ACTIONS: RefCell<Vec<(crate::a11y::Action, A11yListener)>> = const { RefCell::new(Vec::new()) };
    static SPINNERS: RefCell<Vec<Hsla>> = const { RefCell::new(Vec::new()) };
    static SPINNER_TURNS: RefCell<Vec<Option<gpui::TimedTransformation>>> = const { RefCell::new(Vec::new()) };
    static MOTIONS: RefCell<Vec<MotionCall>> = const { RefCell::new(Vec::new()) };
    static HOVER_FADES: RefCell<Vec<HoverFadeCall>> = const { RefCell::new(Vec::new()) };
    static PRESSES: RefCell<Vec<PressCall>> = const { RefCell::new(Vec::new()) };
    static TEXT_STYLES: RefCell<Vec<(String, gpui::TextStyle)>> = const { RefCell::new(Vec::new()) };
}

/// Attaches a zero-size canvas inside `el` to capture the composed `window.text_style()` at prepaint.
pub(crate) fn observe_text_style(tag: impl Into<String>, el: gpui::Div) -> gpui::Div {
    let tag = tag.into();
    el.child(
        gpui::canvas(
            move |_, window, _| {
                let style = window.text_style();
                TEXT_STYLES.with_borrow_mut(|styles| styles.push((tag.clone(), style)));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .w(gpui::px(0.))
        .h(gpui::px(0.)),
    )
}

/// Keeps `listener` for [`a11y_frame`] and hands back the closure to register.
pub(crate) fn record_a11y_action(
    action: crate::a11y::Action,
    listener: impl FnMut(Option<&crate::a11y::ActionData>, &mut Window, &mut gpui::App) + 'static,
) -> impl FnMut(Option<&crate::a11y::ActionData>, &mut Window, &mut gpui::App) + 'static {
    let shared: A11yListener = Rc::new(RefCell::new(listener));
    A11Y_ACTIONS.with_borrow_mut(|calls| calls.push((action, shared.clone())));
    move |data: Option<&crate::a11y::ActionData>, window: &mut Window, cx: &mut gpui::App| {
        (shared.borrow_mut())(data, window, cx);
    }
}

pub(crate) fn record_hover_fade(call: HoverFadeCall) {
    HOVER_FADES.with_borrow_mut(|calls| calls.push(call));
}

pub(crate) fn record_spinner_color(color: Hsla) {
    SPINNERS.with_borrow_mut(|colors| colors.push(color));
}

pub(crate) fn record_spinner_turn(turn: Option<gpui::TimedTransformation>) {
    SPINNER_TURNS.with_borrow_mut(|turns| turns.push(turn));
}

pub(crate) fn record_indicator(call: IndicatorCall) {
    INDICATORS.with_borrow_mut(|calls| calls.push(call));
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
    /// The rotating indicators, in render order.
    pub indicators: Vec<IndicatorCall>,
    /// The colour each rendered `Spinner` resolved, in render order.
    pub spinner_colors: Vec<Hsla>,
    /// The scene-level turn each rendered `Spinner` asked for, in render
    /// order: `None` when it stands still.
    pub spinner_turns: Vec<Option<gpui::TimedTransformation>>,
    /// Recorded `(tag, TextStyle)` observations in paint order.
    pub text_styles: Vec<(String, gpui::TextStyle)>,
}

impl Rendered {
    /// The latest recorded `TextStyle` for `tag`.
    pub(crate) fn text_style(&self, tag: &str) -> &gpui::TextStyle {
        &self
            .text_styles
            .iter()
            .rfind(|(name, _)| name == tag)
            .unwrap_or_else(|| panic!("no text style observed for tag {tag:?}"))
            .1
    }
    /// The latest frame's fade whose element id contains `needle`. A window
    /// draws more than once before it settles, so the last call is the one
    /// that reflects the settled render.
    pub(crate) fn fade(&self, needle: &str) -> &HoverFadeCall {
        self.hover_fades
            .iter()
            .rfind(|c| c.id.contains(needle))
            .unwrap_or_else(|| panic!("no hover fade with an id containing {needle:?}"))
    }

    /// The latest turn of the indicator whose id contains `needle`.
    pub(crate) fn indicator(&self, needle: &str) -> &IndicatorCall {
        self.indicators
            .iter()
            .rfind(|c| c.id.contains(needle))
            .unwrap_or_else(|| panic!("no indicator with an id containing {needle:?}"))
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
    SPINNERS.with_borrow_mut(Vec::clear);
    SPINNER_TURNS.with_borrow_mut(Vec::clear);
    INDICATORS.with_borrow_mut(Vec::clear);
    TEXT_STYLES.with_borrow_mut(Vec::clear);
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
        spinner_colors: SPINNERS.with_borrow_mut(std::mem::take),
        spinner_turns: SPINNER_TURNS.with_borrow_mut(std::mem::take),
        indicators: INDICATORS.with_borrow_mut(std::mem::take),
        text_styles: TEXT_STYLES.with_borrow_mut(std::mem::take),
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

/// Whether two `Hsla` colours share the same hue, saturation and lightness
/// within floating-point tolerance (ignoring alpha).
pub(crate) fn same_rgb(a: Hsla, b: Hsla) -> bool {
    let hue = (a.h - b.h).abs();
    (hue < 2e-3 || hue > 1. - 2e-3) && (a.s - b.s).abs() < 2e-3 && (a.l - b.l).abs() < 2e-3
}

/// Whether two `Hsla` colours match on every channel within tolerance.
pub(crate) fn same_hsla(a: Hsla, b: Hsla) -> bool {
    same_rgb(a, b) && (a.a - b.a).abs() < 2e-3
}

/// Whether any painted quad has `color` as its solid fill.
pub(crate) fn paints_fill(quads: &[gpui::Quad], color: Hsla) -> bool {
    quads
        .iter()
        .filter_map(|q| q.background.as_solid())
        .any(|c| same_hsla(c, color))
}

/// The highest-alpha painted focus-ring gap quad (`border_widths == gap`,
/// `border_color` matching `background` with `a > 0`), returning
/// `(alpha, corner_radii_in_logical_px)`.
pub(crate) fn ring_gap_state(
    quads: &[gpui::Quad],
    scale: f32,
    background: Hsla,
    gap: f32,
) -> Option<(f32, [f32; 4])> {
    quads
        .iter()
        .filter_map(|q| {
            let e = q.border_widths;
            let widths = [e.top, e.right, e.bottom, e.left].map(|w| w.0 / scale);
            if q.border_color.a > 0.
                && same_rgb(q.border_color, background)
                && widths.iter().all(|w| (w - gap).abs() < 0.25)
            {
                let c = q.corner_radii;
                let corners =
                    [c.top_left, c.top_right, c.bottom_right, c.bottom_left].map(|r| r.0 / scale);
                Some((q.border_color.a, corners))
            } else {
                None
            }
        })
        .max_by(|(a, _), (b, _)| a.total_cmp(b))
}

/// The AccessKit handlers one freshly drawn frame registered, in element
/// order. The test platform has no way to deliver an AccessKit request, so a
/// test invokes the handler a screen reader would have reached.
pub(crate) struct A11yFrame(Vec<(crate::a11y::Action, A11yListener)>);

/// Draws one frame and returns the handlers it registered.
pub(crate) fn a11y_frame(cx: &mut VisualTestContext) -> A11yFrame {
    A11Y_ACTIONS.with_borrow_mut(Vec::clear);
    cx.update(|window, app| {
        window.refresh();
        window.draw(app).clear(app);
    });
    A11yFrame(A11Y_ACTIONS.with_borrow_mut(std::mem::take))
}

impl A11yFrame {
    /// How many elements registered `action`.
    pub(crate) fn count(&self, action: crate::a11y::Action) -> usize {
        self.0.iter().filter(|(a, _)| *a == action).count()
    }

    /// Delivers `action` to the `nth` element that registered it.
    pub(crate) fn invoke(
        &self,
        cx: &mut VisualTestContext,
        action: crate::a11y::Action,
        nth: usize,
        data: Option<crate::a11y::ActionData>,
    ) {
        let listener = self
            .0
            .iter()
            .filter(|(a, _)| *a == action)
            .nth(nth)
            .unwrap_or_else(|| panic!("no {action:?} handler #{nth} registered"))
            .1
            .clone();
        cx.update(|window, app| (listener.borrow_mut())(data.as_ref(), window, app));
    }
}
