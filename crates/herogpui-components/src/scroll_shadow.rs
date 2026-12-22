//! ScrollShadow — port of `@heroui/scroll-shadow` (v3).
//!
//! A scrollable container with soft fading edges. Mirrors the React API:
//! `orientation`, `variant`, `size`, `offset`, `hideScrollBar`, `isEnabled`
//! and `visibility`.

use gpui::{
    canvas, div, prelude::*, px, AnyElement, App, ElementId, IntoElement, ParentElement, Pixels,
    RenderOnce, ScrollHandle, Styled, Window,
};
use herogpui_core::{element_id, Orientation};
use herogpui_theme::ActiveTheme;

/// The shadow effect style. v3 ships one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollShadowVariant {
    /// A fading shadow.
    #[default]
    Fade,
}

/// Which edges show a shadow (`visibility`).
///
/// `Auto` is derived from the live scroll offset: a tracked `ScrollHandle`
/// reports where the content sits, so the leading fade appears once it has been
/// scrolled away from the start and the trailing one goes when the end is
/// reached. The canvas reads the current range after the scroller prepaints
/// and reports a change in the same frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollShadowVisibility {
    /// Derived from the scroll position.
    #[default]
    Auto,
    /// Both edges of the scroll axis.
    Both,
    /// Shadow at the top edge only.
    Top,
    /// Shadow at the bottom edge only.
    Bottom,
    /// Shadow at the left edge only.
    Left,
    /// Shadow at the right edge only.
    Right,
    /// No shadow.
    None,
}

impl ScrollShadowVisibility {
    /// Whether the leading edge (top / left) should be shaded.
    fn shows_start(self, orientation: Orientation) -> bool {
        match self {
            // `Auto` is resolved before this is asked; `Both` is unconditional.
            Self::Auto | Self::Both => true,
            Self::Top => !orientation.is_horizontal(),
            Self::Left => orientation.is_horizontal(),
            _ => false,
        }
    }

    /// Whether the trailing edge (bottom / right) should be shaded.
    fn shows_end(self, orientation: Orientation) -> bool {
        match self {
            Self::Auto | Self::Both => true,
            Self::Bottom => !orientation.is_horizontal(),
            Self::Right => orientation.is_horizontal(),
            _ => false,
        }
    }
}

// The scroll timeline grows each edge linearly over `size` pixels after
// `offset`. The independent JS visibility callback allows one trailing
// pixel of rounding. Explicit visibility uses the full fixed CSS mask.
fn fade_edges(
    orientation: Orientation,
    visibility: ScrollShadowVisibility,
    position: Pixels,
    limit: Pixels,
    size: Pixels,
    offset: Pixels,
) -> (ScrollShadowVisibility, [Pixels; 2]) {
    use ScrollShadowVisibility as Edge;
    let zero = px(0.);
    let size = size.max(zero);
    if visibility != Edge::Auto {
        return (
            visibility,
            [
                if visibility.shows_start(orientation) {
                    size
                } else {
                    zero
                },
                if visibility.shows_end(orientation) {
                    size
                } else {
                    zero
                },
            ],
        );
    }
    if limit <= zero {
        return (Edge::None, [zero; 2]);
    }
    let position = position.clamp(zero, limit);
    let before = position - offset;
    let after = limit - position - offset;
    let edge = match (before > zero, after > px(1.)) {
        (true, true) => Edge::Both,
        (true, false) if orientation.is_horizontal() => Edge::Left,
        (true, false) => Edge::Top,
        (false, true) if orientation.is_horizontal() => Edge::Right,
        (false, true) => Edge::Bottom,
        (false, false) => Edge::None,
    };
    (edge, [before.clamp(zero, size), after.clamp(zero, size)])
}

// A gradient spans just one edge. Only round its two outside corners,
// leaving the transparent end square and the reserved scrollbar lane clear.
fn fade_corners(
    corners: gpui::Corners<Option<Pixels>>,
    horizontal: bool,
    start: bool,
    depth: Pixels,
    lane: Pixels,
) -> gpui::Corners<Pixels> {
    let radius = |corner: Option<Pixels>, edge, inset: Pixels| {
        if edge {
            (corner.unwrap_or_default() - inset).clamp(px(0.), depth)
        } else {
            px(0.)
        }
    };
    gpui::Corners {
        top_left: radius(corners.top_left, start, px(0.)),
        top_right: radius(
            corners.top_right,
            start != horizontal,
            if horizontal { px(0.) } else { lane },
        ),
        bottom_left: radius(
            corners.bottom_left,
            start == horizontal,
            if horizontal { lane } else { px(0.) },
        ),
        bottom_right: radius(corners.bottom_right, !start, lane),
    }
}

/// HeroUI ScrollShadow.
#[must_use = "a component does nothing until it is rendered: add it as a child or return it from `render`"]
#[derive(IntoElement)]
pub struct ScrollShadow {
    id: ElementId,
    orientation: Orientation,
    /// Gradient depth in pixels (`size`, default 40).
    size: Pixels,
    fade_color: Option<gpui::Hsla>,
    /// Scroll distance before the shadow appears (`offset`).
    offset: Pixels,
    is_enabled: bool,
    visibility: ScrollShadowVisibility,
    /// `onVisibilityChange` — reports the edges that are shaded, whenever that
    /// changes.
    on_visibility_change:
        Option<std::sync::Arc<dyn Fn(&ScrollShadowVisibility, &mut Window, &mut App) + 'static>>,
    max_h: Option<Pixels>,
    max_w: Option<Pixels>,
    gap: Pixels,
    children: Vec<AnyElement>,
    hide_scroll_bar: bool,
    /// Makes the scroll axis fill its parent. Standalone shadows keep their
    /// intrinsic/max-constrained sizing; composed controls opt into a bounded
    /// viewport when they own an adjacent panel.
    fill_axis: bool,
    /// An owner can provide its existing scroll handle so edge shadows and
    /// external controls observe the same offset and max range.
    external_scroll: Option<ScrollHandle>,
    /// The `sx` slot, refined over the root style at the end of render.
    sx: Option<Box<gpui::StyleRefinement>>,
}

impl ScrollShadow {
    /// Creates a scroll shadow with the given element id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            orientation: Orientation::Vertical,
            size: px(40.),
            fade_color: None,
            offset: px(0.),
            is_enabled: true,
            visibility: ScrollShadowVisibility::Auto,
            on_visibility_change: None,
            max_h: Some(px(240.)),
            max_w: None,
            gap: px(8.),
            children: Vec::new(),
            hide_scroll_bar: false,
            fill_axis: false,
            external_scroll: None,
            sx: None,
        }
    }

    /// `hideScrollBar` — omit the painted overlay thumb. GPUI has no native
    /// scrollbar on a overflow div; this is the port of v3's CSS hide.
    pub fn hide_scroll_bar(mut self, v: bool) -> Self {
        self.hide_scroll_bar = v;
        self
    }

    /// Reuses a caller-owned scroll handle for composed controls.
    pub(crate) fn scroll_handle(mut self, handle: ScrollHandle) -> Self {
        self.external_scroll = Some(handle);
        self
    }

    /// Sets the scroll direction (v3 `orientation`).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Gradient depth in pixels.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Sets the scroll distance before the shadow appears (v3 `offset`).
    pub fn offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.offset = offset.into();
        self
    }

    /// Turns shadow rendering off while keeping the scroll behaviour.
    pub fn is_enabled(mut self, v: bool) -> Self {
        self.is_enabled = v;
        self
    }

    /// `onVisibilityChange` — fires when the shaded edges change, with the
    /// resolved visibility (never `Auto`: the resolved value is what changed).
    pub fn on_visibility_change(
        mut self,
        handler: impl Fn(&ScrollShadowVisibility, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_visibility_change = Some(std::sync::Arc::new(handler));
        self
    }

    /// Sets which edges show a shadow (v3 `visibility`).
    pub fn visibility(mut self, visibility: ScrollShadowVisibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// Removes the standalone 240px height cap when the caller supplies a
    /// full-height viewport.
    pub(crate) fn unbounded_h(mut self) -> Self {
        self.max_h = None;
        self
    }

    pub(crate) fn fill_axis(mut self, value: bool) -> Self {
        self.fill_axis = value;
        self
    }

    /// Opaque surface beneath the content. GPUI emulates the CSS alpha mask
    /// with a gradient over the content. Unset falls back to any solid `sx`
    /// background and then the page background; translucent values are
    /// source-over composited against the page background.
    pub fn fade_color(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.fade_color = Some(color.into());
        self
    }

    /// Sets the maximum height.
    pub fn max_h(mut self, v: impl Into<Pixels>) -> Self {
        self.max_h = Some(v.into());
        self
    }

    /// Sets the maximum width.
    pub fn max_w(mut self, v: impl Into<Pixels>) -> Self {
        self.max_w = Some(v.into());
        self
    }

    /// Gap between children inside the scroll area.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into();
        self
    }

    /// The one slot for caller-owned low-level styling: GPUI's styling methods
    /// (`bg`, `text_color`, `w`, `h`, `p`, `rounded`, `border_color`, …)
    /// applied to the scroll shadow's root element after every value the
    /// orientation, the size and the active theme chose, so they win.
    pub fn sx(mut self, style: impl FnOnce(gpui::Div) -> gpui::Div) -> Self {
        crate::util::refine_sx(&mut self.sx, style);
        self
    }
}

impl ParentElement for ScrollShadow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollShadow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Where the content sits, as of the last frame: `use_keyed_state` takes
        // `cx` mutably, so both slots precede the theme borrow.
        let scroll = self.external_scroll.clone().unwrap_or_else(|| {
            element_id::keyed_state(window, cx, &self.id, "scroll", |_, _| ScrollHandle::new())
                .read(cx)
                .clone()
        });
        let reported =
            element_id::keyed_state(window, cx, &self.id, "shadow-visibility", |_, _| {
                ScrollShadowVisibility::None
            });
        let raw_bg = self
            .fade_color
            .or_else(|| crate::util::sx_background(self.sx.as_deref()))
            .unwrap_or(cx.colors().background);
        let bg = herogpui_core::composite_over(raw_bg, cx.colors().background);
        let horizontal = self.orientation.is_horizontal();

        let mut scroller = div()
            .id(self.id.clone())
            .track_scroll(&scroll)
            .restrict_scroll_to_axis()
            .overflow_hidden()
            .flex()
            .gap(self.gap);

        scroller = if horizontal {
            scroller.flex_row().overflow_x_scroll()
        } else {
            scroller.flex_col().overflow_y_scroll()
        };

        // A mouse wheel reports only `deltaY`, and the web platform forwards
        // the raw axes, so shift+wheel never reaches a horizontal scroller
        // there (native platforms translate it themselves). Until that lands
        // upstream, drive the handle's x offset from the vertical delta here;
        // see `util::shift_wheel_scroll_x`. `restrict_scroll_to_axis` already
        // drops the vertical component from `track_scroll`, so the two do not
        // double-scroll. Native builds keep flowing through `track_scroll`
        // untouched: the helper is a web-only no-op elsewhere.
        if horizontal {
            let wheel_scroll = scroll.clone();
            scroller = scroller.on_scroll(move |event, window, _cx| {
                crate::util::shift_wheel_scroll_x(&wheel_scroll, event, window);
            });
        }

        if self.fill_axis {
            scroller = if horizontal {
                scroller.w_full().min_w(px(0.))
            } else {
                scroller.h_full().min_h(px(0.))
            };
        }

        if let Some(h) = self.max_h {
            scroller = scroller.max_h(h);
        }
        if let Some(w) = self.max_w {
            scroller = scroller.max_w(w);
        }

        scroller = scroller.children(self.children);

        let bar = (!self.hide_scroll_bar).then(|| {
            crate::scrollbar::Scrollbar::new(
                element_id::scoped(&self.id, "scrollbar"),
                scroll.clone(),
            )
            .orientation(self.orientation)
        });

        if !self.is_enabled || self.visibility == ScrollShadowVisibility::None {
            let mut root = div().relative().child(scroller);
            if let Some(bar) = bar {
                root = root.child(bar);
            }
            return crate::util::apply_sx(root, self.sx.as_deref()).into_any_element();
        }

        // The scroll handle is populated by the preceding child's prepaint.
        // Read it now so the first frame, resizes and wheel events all use
        // the range that is actually being drawn.
        let orientation = self.orientation;
        let visibility = self.visibility;
        let size = self.size;
        let offset = self.offset;
        let handler = self.on_visibility_change;
        let lane = if self.hide_scroll_bar {
            px(0.)
        } else {
            px(10.)
        };
        let corners = crate::util::sx_radius(self.sx.as_deref());
        let max_before_layout = scroll.max_offset();
        let fades = canvas(
            move |_, window, cx| {
                let max = scroll.max_offset();
                let pos = scroll.offset();
                let (position, limit) = if horizontal {
                    (-pos.x, max.x)
                } else {
                    (-pos.y, max.y)
                };
                let (resolved, depths) =
                    fade_edges(orientation, visibility, position, limit, size, offset);
                // Scrollbar reads the previous layout during render.
                if !self.hide_scroll_bar && max != max_before_layout {
                    window.request_animation_frame();
                }
                if visibility == ScrollShadowVisibility::Auto && *reported.read(cx) != resolved {
                    reported.update(cx, |value, _| *value = resolved);
                    if let Some(f) = &handler {
                        f(&resolved, window, cx);
                        // A listener can change a caption whose layout was
                        // already computed. WASM otherwise displays the prior
                        // edge until the next wheel or pointer event.
                        window.request_animation_frame();
                    }
                }
                (scroll.bounds(), depths)
            },
            move |_, (viewport, depths), window, _| {
                let clear = bg.alpha(0.);
                let angle = if horizontal { 90. } else { 180. };
                for (index, depth) in depths.into_iter().enumerate() {
                    let mut bounds = viewport;
                    let (along, across, origin) = if horizontal {
                        (
                            &mut bounds.size.width,
                            &mut bounds.size.height,
                            &mut bounds.origin.x,
                        )
                    } else {
                        (
                            &mut bounds.size.height,
                            &mut bounds.size.width,
                            &mut bounds.origin.y,
                        )
                    };
                    if depth <= px(0.) || *across <= lane || *along <= px(0.) {
                        continue;
                    }
                    *across -= lane;
                    let depth = depth.min(*along);
                    let stops = if index == 0 {
                        (bg, clear)
                    } else {
                        *origin += *along - depth;
                        (clear, bg)
                    };
                    *along = depth;
                    window.paint_quad(
                        gpui::fill(
                            bounds,
                            gpui::linear_gradient(
                                angle,
                                gpui::linear_color_stop(stops.0, 0.),
                                gpui::linear_color_stop(stops.1, 1.),
                            ),
                        )
                        .corner_radii(fade_corners(
                            corners,
                            horizontal,
                            index == 0,
                            depth,
                            lane,
                        )),
                    );
                }
            },
        )
        .absolute()
        .inset_0();
        let root = div()
            .relative()
            .child(scroller)
            .child(fades)
            .when_some(bar, |el, bar| el.child(bar));
        crate::util::apply_sx(root, self.sx.as_deref()).into_any_element()
    }
}

crate::util::impl_component_styled!(ScrollShadow);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scroll_shadow_rounds_the_outer_edge_and_reserves_the_lane() {
        let corners = gpui::Corners {
            top_left: Some(px(24.)),
            top_right: Some(px(24.)),
            bottom_left: Some(px(24.)),
            bottom_right: Some(px(24.)),
        };
        let bottom = fade_corners(corners, false, false, px(40.), px(10.));
        assert_eq!((bottom.top_left, bottom.top_right), (px(0.), px(0.)));
        assert_eq!(
            (bottom.bottom_left, bottom.bottom_right),
            (px(24.), px(14.))
        );
        let left = fade_corners(corners, true, true, px(4.), px(0.));
        assert_eq!((left.top_left, left.bottom_left), (px(4.), px(4.)));
        assert_eq!((left.top_right, left.bottom_right), (px(0.), px(0.)));
    }

    #[test]
    fn scroll_shadow_auto_tracks_distance_and_fixed_edges_ignore_offset() {
        use ScrollShadowVisibility as Edge;
        let edges = |v, position, limit| {
            fade_edges(
                Orientation::Horizontal,
                v,
                px(position),
                px(limit),
                px(40.),
                px(8.),
            )
        };
        for (at, name, depths) in [
            (-20., Edge::Right, [0., 40.]),
            (8., Edge::Right, [0., 40.]),
            (9., Edge::Both, [1., 40.]),
            (28., Edge::Both, [20., 40.]),
            (60., Edge::Both, [40., 40.]),
            (100., Edge::Both, [40., 12.]),
            (111., Edge::Left, [40., 1.]),
            (130., Edge::Left, [40., 0.]),
        ] {
            assert_eq!(edges(Edge::Auto, at, 120.), (name, depths.map(px)));
        }
        assert_eq!(edges(Edge::Auto, 12., 24.), (Edge::Both, [px(4.); 2]));
        assert_eq!(edges(Edge::Both, 0., 0.), (Edge::Both, [px(40.); 2]));
    }
}
