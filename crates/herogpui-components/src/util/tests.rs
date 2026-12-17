#[cfg(test)]
mod sx_extraction_tests {
    use super::super::*;
    use gpui::{px, relative, rems, Div, Styled};

    fn captured(style: impl FnOnce(Div) -> Div) -> Option<Box<gpui::StyleRefinement>> {
        Some(capture_sx(style))
    }

    #[test]
    fn field_box_defaults_are_the_stock_field_metrics() {
        let field = FieldBox::default();
        assert_eq!(field.resolved_height(), FIELD_HEIGHT);
        assert_eq!(f32::from(field.resolved_padding_x()), 12.);
    }

    #[test]
    fn no_override_extracts_nothing() {
        assert_eq!(sx_padding(None), gpui::Edges::all(None));
        assert_eq!(sx_radius(None), gpui::Corners::default());
        assert_eq!(sx_border_color(None), None);
    }

    #[test]
    fn border_color_override_is_preserved_for_child_chrome() {
        let color = gpui::hsla(0.58, 0.7, 0.4, 1.0);
        let sx = captured(|d| d.border_color(color));
        assert_eq!(sx_border_color(sx.as_deref()), Some(color));
    }

    #[test]
    fn uniform_pixel_padding_extracts_on_every_edge() {
        let sx = captured(|d| d.p(px(8.)));
        assert_eq!(sx_padding(sx.as_deref()), gpui::Edges::all(Some(px(8.))));
    }

    #[test]
    fn per_edge_padding_preserves_each_edge() {
        let sx = captured(|d| d.pt(px(1.)).pr(px(2.)).pb(px(3.)).pl(px(4.)));
        assert_eq!(
            sx_padding(sx.as_deref()),
            gpui::Edges {
                top: Some(px(1.)),
                right: Some(px(2.)),
                bottom: Some(px(3.)),
                left: Some(px(4.)),
            }
        );
    }

    #[test]
    fn zero_padding_is_a_real_override() {
        let sx = captured(|d| d.p(px(0.)));
        assert_eq!(sx_padding(sx.as_deref()), gpui::Edges::all(Some(px(0.))));
    }

    #[test]
    fn rems_and_fractions_stay_unsupported_edge_by_edge() {
        let sx = captured(|d| d.pt(px(2.)).pb(rems(1.)).pl(relative(0.5)));
        assert_eq!(
            sx_padding(sx.as_deref()),
            gpui::Edges {
                top: Some(px(2.)),
                right: None,
                bottom: None,
                left: None,
            }
        );
        // The override itself stays on the refinement for `apply_sx`; only the
        // extracted geometry drops it.
        let raw = sx.as_ref().unwrap();
        assert!(matches!(
            raw.padding.bottom,
            Some(gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Rems(
                _
            )))
        ));
        assert!(matches!(
            raw.padding.left,
            Some(gpui::DefiniteLength::Fraction(_))
        ));
    }

    #[test]
    fn uniform_and_per_corner_radius_extract() {
        let sx = captured(|d| d.rounded(px(6.)));
        assert_eq!(
            sx_radius(sx.as_deref()),
            gpui::Corners {
                top_left: Some(px(6.)),
                top_right: Some(px(6.)),
                bottom_right: Some(px(6.)),
                bottom_left: Some(px(6.)),
            }
        );

        let sx = captured(|d| d.rounded_tl(px(1.)).rounded_br(px(3.)));
        assert_eq!(
            sx_radius(sx.as_deref()),
            gpui::Corners {
                top_left: Some(px(1.)),
                top_right: None,
                bottom_right: Some(px(3.)),
                bottom_left: None,
            }
        );
    }

    #[test]
    fn leading_pairs_follow_the_v3_steps() {
        assert_eq!(leading_for(px(12.)), Some(px(16.)));
        assert_eq!(leading_for(px(14.)), Some(px(20.)));
        assert_eq!(leading_for(px(16.)), Some(px(24.)));
        assert_eq!(leading_for(px(13.)), None, "an unpairable size stays unset");
    }

    #[test]
    fn explicit_sx_corners_refine_each_corner_individually() {
        let sx = captured(|d| d.rounded_tl(px(2.)).rounded_br(px(6.)));
        let corners = sx_radius(sx.as_deref());
        let mut el = round_sx_corners(gpui::div().rounded(px(4.)), &corners);
        let radii = el.style().corner_radii.clone();
        assert_eq!(
            radii.top_left,
            Some(gpui::AbsoluteLength::Pixels(px(2.))),
            "the explicit top-left corner must win"
        );
        assert_eq!(
            radii.bottom_right,
            Some(gpui::AbsoluteLength::Pixels(px(6.))),
            "the explicit bottom-right corner must win"
        );
        assert_eq!(
            radii.top_right,
            Some(gpui::AbsoluteLength::Pixels(px(4.))),
            "an unnamed corner keeps the component's own radius"
        );
        assert_eq!(
            radii.bottom_left,
            Some(gpui::AbsoluteLength::Pixels(px(4.))),
            "an unnamed corner keeps the component's own radius"
        );
    }

    #[test]
    fn rem_radius_stays_unsupported_for_that_corner() {
        let sx = captured(|d| d.rounded_tl(rems(1.)).rounded_br(px(3.)));
        assert_eq!(
            sx_radius(sx.as_deref()),
            gpui::Corners {
                top_left: None,
                top_right: None,
                bottom_right: Some(px(3.)),
                bottom_left: None,
            }
        );
    }
}

#[cfg(test)]
mod overlay_stack_tests {
    use super::super::*;
    use gpui::AppContext;

    fn registration(
        cx: &mut gpui::TestAppContext,
        window_id: gpui::WindowId,
        order: u64,
    ) -> gpui::Entity<OverlayRegistration> {
        cx.new(|_| OverlayRegistration {
            window_id,
            order,
            phase: OverlayPhase::Open,
            keep_exiting: false,
            exit_generation: 0,
            escape_capture: None,
        })
    }

    #[gpui::test]
    fn sibling_order_is_stable_when_open_registrations_repaint(cx: &mut gpui::TestAppContext) {
        let outer = registration(cx, gpui::WindowId::from(1), 1);
        let inner = registration(cx, gpui::WindowId::from(1), 2);
        cx.update(|cx| {
            sync_overlay_stack(&outer, cx);
            sync_overlay_stack(&inner, cx);
            sync_overlay_stack(&outer, cx);
            sync_overlay_stack(&inner, cx);
            let stack = cx.global::<OverlayStack>();
            assert_eq!(stack.entries.len(), 2);
            assert_eq!(stack.entries[0].upgrade().unwrap().read(cx).order, 1);
            assert_eq!(stack.entries[1].upgrade().unwrap().read(cx).order, 2);
        });
    }

    #[gpui::test]
    fn topmost_registration_is_window_scoped(cx: &mut gpui::TestAppContext) {
        let first = registration(cx, gpui::WindowId::from(1), 1);
        let second = registration(cx, gpui::WindowId::from(2), 2);
        let first_token = OverlayToken {
            registration: first.downgrade(),
            window_id: gpui::WindowId::from(1),
        };
        let second_token = OverlayToken {
            registration: second.downgrade(),
            window_id: gpui::WindowId::from(2),
        };
        cx.update(|cx| {
            cx.set_global(OverlayStack {
                entries: vec![first.downgrade(), second.downgrade()],
                next_order: 2,
            });
            assert!(is_topmost(&first_token, cx));
            assert!(is_topmost(&second_token, cx));
        });
    }

    #[gpui::test]
    fn dead_registration_is_pruned_from_the_stack(cx: &mut gpui::TestAppContext) {
        let registration = registration(cx, gpui::WindowId::from(1), 1);
        let weak = registration.downgrade();
        cx.update(|cx| {
            cx.set_global(OverlayStack {
                entries: vec![weak.clone()],
                next_order: 1,
            });
        });
        drop(registration);
        cx.update(|cx| {
            cx.update_global::<OverlayStack, _>(|stack, cx| {
                prune_overlay_stack(stack, cx);
                assert!(stack.entries.is_empty());
            });
        });
    }
}

/// Model-based check of the overlay stack: random operation sequences are run
/// through the real `overlay_scope` in two test windows and compared, after every
/// step, with a small pure model of what each window's stack should answer.
#[cfg(test)]
mod overlay_stack_model {
    use super::super::*;
    use gpui::AppContext as _;
    use proptest::prelude::*;
    use std::{cell::RefCell, collections::BTreeMap, rc::Rc, time::Duration};

    const WINDOWS: usize = 2;
    const KEYS: usize = 3;
    type Slot = (usize, usize);

    #[derive(Clone, Copy, Debug)]
    enum Op {
        /// Mount (if needed) and open an overlay; re-opens an exiting or closed one.
        Open(usize, usize),
        /// Begin the exit of a mounted overlay.
        Close(usize, usize),
        /// Let every exit timer run out.
        FinishExits,
        /// Drop the overlay from the tree, so its registration is released.
        Unmount(usize, usize),
        /// Register a captured-escape handler on a mounted overlay.
        CaptureEscape(usize, usize),
        /// Dispatch the document-level Escape in one window.
        Escape(usize),
    }

    fn op() -> impl Strategy<Value = Op> {
        let w = 0..WINDOWS;
        let k = 0..KEYS;
        prop_oneof![
            4 => (w.clone(), k.clone()).prop_map(|(w, k)| Op::Open(w, k)),
            3 => (w.clone(), k.clone()).prop_map(|(w, k)| Op::Close(w, k)),
            1 => Just(Op::FinishExits),
            2 => (w.clone(), k.clone()).prop_map(|(w, k)| Op::Unmount(w, k)),
            2 => (w.clone(), k).prop_map(|(w, k)| Op::CaptureEscape(w, k)),
            2 => w.prop_map(Op::Escape),
        ]
    }

    /// What the abstract model remembers about one mounted overlay.
    #[derive(Clone, Copy)]
    struct Model {
        order: u64,
        phase: OverlayPhase,
        capture: bool,
    }

    #[derive(Default)]
    struct Abstract {
        slots: BTreeMap<Slot, Model>,
        next_order: u64,
    }

    impl Abstract {
        /// The newest open registration in a window, optionally only capturing ones.
        fn newest_open(&self, window: usize, capturing: bool) -> Option<Slot> {
            self.slots
                .iter()
                .filter(|((w, _), m)| {
                    *w == window && m.phase == OverlayPhase::Open && (!capturing || m.capture)
                })
                .max_by_key(|(_, m)| m.order)
                .map(|(slot, _)| *slot)
        }
    }

    /// The shared description the host windows render from.
    #[derive(Default)]
    struct Desired {
        /// `Some(is_open)` while the overlay is in the tree.
        mounted: BTreeMap<Slot, bool>,
        tokens: BTreeMap<Slot, OverlayToken>,
    }

    struct Host {
        window: usize,
        desired: Rc<RefCell<Desired>>,
    }

    impl gpui::Render for Host {
        fn render(
            &mut self,
            window: &mut gpui::Window,
            cx: &mut gpui::Context<'_, Self>,
        ) -> impl gpui::IntoElement {
            let mounted: Vec<(Slot, bool)> = self
                .desired
                .borrow()
                .mounted
                .iter()
                .filter(|((w, _), _)| *w == self.window)
                .map(|(slot, open)| (*slot, *open))
                .collect();
            for ((w, k), open) in mounted {
                let (_, token) = overlay_scope(window, cx, format!("overlay-{k}"), open, true);
                self.desired.borrow_mut().tokens.insert((w, k), token);
            }
            gpui::div()
        }
    }

    struct Harness {
        cx: gpui::TestAppContext,
        windows: Vec<gpui::AnyWindowHandle>,
        desired: Rc<RefCell<Desired>>,
        escaped: Rc<RefCell<Vec<Slot>>>,
        model: Abstract,
        stale: Vec<OverlayToken>,
    }

    impl Harness {
        fn new(dispatcher: gpui::TestDispatcher) -> Self {
            let mut cx = gpui::TestAppContext::build(dispatcher, None);
            cx.update(herogpui_theme::ThemeProvider::init);
            let desired = Rc::new(RefCell::new(Desired::default()));
            let windows = (0..WINDOWS)
                .map(|window| {
                    let desired = desired.clone();
                    cx.add_window(move |_, _| Host { window, desired }).into()
                })
                .collect();
            Self {
                cx,
                windows,
                desired,
                escaped: Rc::default(),
                model: Abstract::default(),
                stale: Vec::new(),
            }
        }

        /// Redraws every window; twice, so a released registration is gone.
        fn draw(&mut self) {
            for _ in 0..2 {
                for handle in &self.windows {
                    self.cx
                        .update(|cx| {
                            cx.update_window(*handle, |_, window, cx| {
                                window.refresh();
                                window.draw(cx).clear(cx);
                            })
                        })
                        .unwrap();
                }
            }
        }

        fn topmost(&mut self, token: &OverlayToken) -> bool {
            self.cx.update(|cx| is_topmost(token, cx))
        }

        fn apply(&mut self, op: Op) {
            match op {
                Op::Open(w, k) => {
                    self.desired.borrow_mut().mounted.insert((w, k), true);
                    let next = self.model.next_order + 1;
                    let slot = self.model.slots.entry((w, k)).or_insert(Model {
                        order: 0,
                        phase: OverlayPhase::Closed,
                        capture: false,
                    });
                    if slot.phase != OverlayPhase::Open {
                        slot.order = next;
                        slot.phase = OverlayPhase::Open;
                        self.model.next_order = next;
                    }
                }
                Op::Close(w, k) => {
                    if let Some(slot) = self.model.slots.get_mut(&(w, k)) {
                        self.desired.borrow_mut().mounted.insert((w, k), false);
                        if slot.phase == OverlayPhase::Open {
                            slot.phase = OverlayPhase::Exiting;
                        }
                    }
                }
                Op::FinishExits => {
                    self.cx.executor().advance_clock(Duration::from_millis(500));
                    self.cx.run_until_parked();
                    for slot in self.model.slots.values_mut() {
                        if slot.phase == OverlayPhase::Exiting {
                            slot.phase = OverlayPhase::Closed;
                        }
                    }
                }
                Op::Unmount(w, k) => {
                    if self.model.slots.remove(&(w, k)).is_some() {
                        let mut desired = self.desired.borrow_mut();
                        desired.mounted.remove(&(w, k));
                        self.stale.extend(desired.tokens.remove(&(w, k)));
                    }
                }
                Op::CaptureEscape(w, k) => {
                    if let Some(slot) = self.model.slots.get_mut(&(w, k)) {
                        slot.capture = true;
                        let token = self.desired.borrow().tokens[&(w, k)].clone();
                        let escaped = self.escaped.clone();
                        self.cx.update(|cx| {
                            capture_escape(
                                &token,
                                move |_, _| {
                                    escaped.borrow_mut().push((w, k));
                                    DismissResult::Handled
                                },
                                cx,
                            );
                        });
                    }
                }
                Op::Escape(w) => {
                    self.escaped.borrow_mut().clear();
                    let handled = self
                        .cx
                        .update(|cx| {
                            cx.update_window(self.windows[w], |_, window, cx| {
                                dismiss_captured_escape(window, cx)
                            })
                        })
                        .unwrap();
                    let expected = self.model.newest_open(w, true);
                    assert_eq!(
                        self.escaped.borrow().as_slice(),
                        expected.as_slice(),
                        "the captured Escape handler must be the newest open capturing one in window {w}"
                    );
                    assert_eq!(handled, expected.is_some());
                }
            }
            self.draw();
        }

        fn check(&mut self) {
            for w in 0..WINDOWS {
                let expected = self.model.newest_open(w, false);
                let tokens: Vec<(Slot, OverlayToken)> = self
                    .desired
                    .borrow()
                    .tokens
                    .iter()
                    .filter(|((tw, _), _)| *tw == w)
                    .map(|(slot, token)| (*slot, token.clone()))
                    .collect();
                let topmost: Vec<Slot> = tokens
                    .iter()
                    .filter(|(_, token)| self.topmost(token))
                    .map(|(slot, _)| *slot)
                    .collect();
                assert_eq!(
                    topmost.as_slice(),
                    expected.as_slice(),
                    "window {w}: exactly the newest open registration is topmost"
                );
            }
            for token in self.stale.clone() {
                assert!(!self.topmost(&token), "a released token must be inert");
            }
            // Pruning drops exactly the registrations that are no longer open and live.
            let mut orders: Vec<u64> = self.cx.update(|cx| {
                cx.try_global::<OverlayStack>()
                    .into_iter()
                    .flat_map(|stack| stack.entries.iter())
                    .filter_map(|entry| entry.upgrade())
                    .map(|entry| entry.read(cx).order)
                    .collect()
            });
            orders.sort_unstable();
            let mut open: Vec<u64> = self
                .model
                .slots
                .values()
                .filter(|m| m.phase == OverlayPhase::Open)
                .map(|m| m.order)
                .collect();
            open.sort_unstable();
            assert_eq!(
                orders, open,
                "the stack holds every open live entry and no other"
            );
        }
    }

    fn run(ops: Vec<Op>) -> Result<(), String> {
        gpui::run_test_once(
            0,
            Box::new(move |dispatcher| {
                let mut harness = Harness::new(dispatcher);
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    for op in &ops {
                        harness.apply(*op);
                        harness.check();
                    }
                }))
                .map_err(|payload| {
                    payload
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                        .unwrap_or_default()
                })
            }),
        )
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]

        #[test]
        fn overlay_stack_matches_the_abstract_model(
            ops in proptest::collection::vec(op(), 0..40)
        ) {
            prop_assert_eq!(run(ops), Ok(()));
        }
    }
}

#[cfg(test)]
mod focus_ring_overlay_tests {
    use super::super::focus::{ring_overlay_band, ring_overlay_gap, ring_overlay_radius};
    use super::super::*;
    use gpui::{px, AbsoluteLength, Length, Styled};

    fn inset(el: &mut Div) -> Length {
        el.style().inset.top.unwrap()
    }

    fn radius(el: &mut Div) -> AbsoluteLength {
        el.style().corner_radii.top_left.unwrap()
    }

    fn border(el: &mut Div) -> AbsoluteLength {
        el.style().border_widths.top.unwrap()
    }

    #[test]
    fn pill_rings_use_one_radius_for_both_svg_axes() {
        // A 200x36 control, with a 2px gap and 5px SVG reach on each edge.
        // Its gap outline is a circle of radius 18+2, on either orientation.
        for (width, height) in [(214., 50.), (50., 214.), (50., 50.)] {
            assert!((ring_overlay_radius(width, height, 26.) - 20.).abs() < f32::EPSILON);
        }
        assert!((ring_overlay_radius(214., 50., 10.) - 10.).abs() < f32::EPSILON);
    }

    #[test]
    fn ring_spread_keeps_the_inner_edge_fixed_and_caps_at_two_pixels() {
        for (progress, expected) in [
            (-1., 0.),
            (0., 0.),
            (0.25, 0.5),
            (0.5, 1.),
            (1., 2.),
            (2., 2.),
        ] {
            let (width, center) = ring_stroke(progress);
            assert_eq!(px(width), px(expected));
            assert_eq!(px(center + width / 2.), RING_WIDTH + RING_CANVAS_PADDING);
        }
    }

    /// Without the offset the carrier is the control's own box.
    #[test]
    fn unoffset_ring_carrier_is_the_control_box() {
        let mut carrier = ring_overlay_band(px(8.), px(0.), gpui::red());
        assert_eq!(inset(&mut carrier), Length::Definite(px(0.).into()));
        assert_eq!(radius(&mut carrier), AbsoluteLength::Pixels(px(8.)));
        assert!(carrier.style().border_widths.top.is_none());
        assert!(
            carrier.style().box_shadow.is_none(),
            "the band is an svg, not a shadow"
        );
    }

    /// With the offset the carrier moves out by the gap, and the gap band
    /// fills it as a `gap`-wide border in the background colour, bridging the
    /// element's radius `r` to the band's inner radius `r + gap`.
    #[test]
    fn offset_ring_pushes_the_carrier_out_and_paints_the_gap() {
        let gap = px(2.);
        let mut carrier = ring_overlay_band(px(8.), gap, gpui::red());
        assert_eq!(inset(&mut carrier), Length::Definite(px(-2.).into()));
        assert_eq!(radius(&mut carrier), AbsoluteLength::Pixels(px(10.)));

        let mut inner = ring_overlay_gap(px(8.), gap, gpui::blue());
        assert_eq!(inset(&mut inner), Length::Definite(px(0.).into()));
        assert_eq!(radius(&mut inner), AbsoluteLength::Pixels(px(10.)));
        assert_eq!(border(&mut inner), AbsoluteLength::Pixels(gap));
    }

    /// The gap the offset ring leaves is the theme's `ring_offset_width`, not a
    /// literal, and the unoffset ring leaves none.
    #[gpui::test]
    fn the_offset_gap_comes_from_the_layout_theme(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            herogpui_theme::ThemeProvider::init(cx);
            let gap = cx.layout().ring_offset_width;
            let mut ring = focus_ring_overlay(px(8.), true, cx);
            assert_eq!(inset(&mut ring), Length::Definite((-gap).into()));
            assert_eq!(radius(&mut ring), AbsoluteLength::Pixels(px(8.) + gap));

            let mut flat = focus_ring_overlay(px(8.), false, cx);
            assert_eq!(inset(&mut flat), Length::Definite(px(0.).into()));
            assert_eq!(radius(&mut flat), AbsoluteLength::Pixels(px(8.)));
        });
    }
}
