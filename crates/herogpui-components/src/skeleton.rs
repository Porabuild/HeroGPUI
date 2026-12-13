//! Skeleton — port of `@heroui/skeleton` (v3).
//!
//! `animationType` selects between the sweeping shimmer, a pulse, and no
//! motion; it defaults to the theme's `--skeleton-animation` token.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    div, prelude::*, px, Animation, AnimationExt, AnyElement, App, ElementId, IntoElement,
    ParentElement, Pixels, RenderOnce, Styled, Window,
};
use herogpui_theme::{ActiveTheme, SkeletonAnimation};

/// Loading placeholder (`Skeleton`).
#[must_use = "a component does nothing until it is rendered: add it as a child or return it from `render`"]
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    w: Option<Pixels>,
    h: Option<Pixels>,
    /// `animationType`. `None` defers to `--skeleton-animation`.
    animation_type: Option<SkeletonAnimation>,
    /// The corner radius, in place of the owning `hairline_radius` helper.
    radius: Option<Pixels>,
    children: Vec<AnyElement>,
    /// The `sx` slot, refined over the root style at the end of render.
    sx: Option<Box<gpui::StyleRefinement>>,
}

impl Skeleton {
    /// Creates a skeleton.
    pub fn new() -> Self {
        Self {
            id: "skeleton".into(),
            w: None,
            // A leaf keeps the pinned 24px fallback. A composed Skeleton
            // sizes itself from its children unless the caller supplies an
            // explicit height, which is how the upstream parent shimmer can
            // cover a profile/card/list shape without collapsing it to one
            // line.
            h: None,
            animation_type: None,
            radius: None,
            children: Vec::new(),
            sx: None,
        }
    }

    /// Distinct id per skeleton; required when several animate on one page.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the width.
    pub fn w(mut self, v: impl Into<Pixels>) -> Self {
        self.w = Some(v.into());
        self
    }

    /// Sets the height.
    pub fn h(mut self, v: impl Into<Pixels>) -> Self {
        self.h = Some(v.into());
        self
    }

    /// Sets the animation type.
    pub fn animation_type(mut self, animation: SkeletonAnimation) -> Self {
        self.animation_type = Some(animation);
        self
    }

    /// The corner radius, in place of the owning `hairline_radius` helper. Not
    /// a v3 prop; the removed v2 `radius` prop is prohibited and this is a
    /// per-component repository extension.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// The one slot for caller-owned low-level styling: GPUI's styling methods
    /// (`bg`, `text_color`, `w`, `h`, `p`, `rounded`, `border_color`, …)
    /// applied to the skeleton's root element after every value the component
    /// and the active theme chose, so they win.
    pub fn sx(mut self, style: impl FnOnce(gpui::Div) -> gpui::Div) -> Self {
        crate::util::refine_sx(&mut self.sx, style);
        self
    }
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Skeleton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Skeleton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.colors();
        let has_children = !self.children.is_empty();
        // `.skeleton` is `bg-surface-tertiary/70`, not the solid token: the
        // placeholder is meant to read as a tint of whatever it sits on. This
        // painted it opaque, so every skeleton came out the full tertiary fill
        // -- (234,234,235) on the light page against v3's (237,237,238).
        let base_color = colors.surface_tertiary.alpha(0.7);
        // Reduced motion collapses every animation type to `None`.
        let animation = if ActiveTheme::reduce_motion(cx) {
            SkeletonAnimation::None
        } else {
            self.animation_type
                .unwrap_or(cx.layout().skeleton_animation)
        };

        // Both the tinted base and its shimmer use the resolved radius.
        let base_radius = match self.radius {
            Some(radius) => radius,
            None => crate::util::hairline_radius(cx),
        };
        let base = div()
            .bg(base_color)
            .rounded(base_radius)
            .overflow_hidden()
            .when_some(self.w, |el, w| el.w(w))
            .when_some(
                self.h.or_else(|| (!has_children).then(|| px(24.))),
                |el, h| el.h(h),
            );
        let mut base = crate::util::apply_sx(base, &self.sx);
        let corners: gpui::Corners<gpui::AbsoluteLength> = base.style().corner_radii.clone().into();

        // Each nested solid fill gets the same phase in the parent's
        // coordinates, including a child with animationType="none".
        let inherited = GROUP
            .with_borrow(|active| active.clone())
            .filter(|group| group.window == window.window_handle().window_id());
        let fill = base
            .style()
            .background
            .as_ref()
            .and_then(|f| f.color())
            .and_then(|bg| bg.as_solid());
        if let Some(group) = inherited {
            if let Some(fill) = fill.filter(|color| color.a > 0.) {
                let highlight = child_highlight(group.backdrop, fill);
                base = base.child(band(corners, highlight.alpha(0.), highlight, move || {
                    group.clock.get()
                }));
            }
            // Only the child's ::after shimmer is suppressed. A pulse
            // still animates the opacity of the whole child.
            if animation != SkeletonAnimation::Pulse {
                return base.children(self.children).into_any_element();
            }
        }
        if has_children && animation == SkeletonAnimation::Shimmer {
            let backdrop = colors.background.blend(fill.unwrap_or(base_color));
            let highlight = group_highlight(backdrop);
            let group = Group {
                window: window.window_handle().window_id(),
                clock: Rc::default(),
                backdrop,
            };
            let clock = group.clock.clone();
            let inner = base
                .child(band(corners, highlight.alpha(0.), highlight, move || {
                    clock.get()
                }))
                .children(self.children)
                .into_any_element();
            return ShimmerGroup {
                inner,
                group,
                delta: 0.,
            }
            .with_animation(self.id, cycle(), |mut el, delta| {
                el.delta = delta;
                el
            })
            .into_any_element();
        }

        let base = base.children(self.children);
        match animation {
            SkeletonAnimation::None => base.into_any_element(),
            // `with_animation` hands back an `AnimationElement`, which has no
            // style of its own to refine, so the slot lands on the box the
            // animation wraps: the pulse keeps driving opacity, everything
            // else the caller set holds.
            // Tailwind's `animate-pulse`: opacity 1 → .5 at 50% → 1 over
            // 2s, `cubic-bezier(0.4, 0, 0.6, 1)` easing each half of the
            // cycle — not the old 1.6s sine between .3 and .8.
            SkeletonAnimation::Pulse => base
                .with_animation(self.id, cycle(), |el, delta| {
                    let (from, to, t) = if delta < 0.5 {
                        (1.0, 0.5, delta * 2.0)
                    } else {
                        (0.5, 1.0, (delta - 0.5) * 2.0)
                    };
                    let eased = crate::anim::cubic_bezier(0.4, 0.0, 0.6, 1.0, t);
                    el.opacity(from + (to - from) * eased)
                })
                .into_any_element(),
            SkeletonAnimation::Shimmer => {
                let surface = colors.surface_tertiary;
                let sheen = div().absolute().inset_0().with_animation(
                    self.id,
                    cycle(),
                    move |el, delta| {
                        el.child(band(corners, surface.alpha(0.), surface, move || {
                            (None, delta)
                        }))
                    },
                );
                base.child(sheen).into_any_element()
            }
        }
    }
}

fn cycle() -> Animation {
    Animation::new(Duration::from_millis(2000)).repeat()
}

type Clock = Rc<Cell<(Option<gpui::Bounds<Pixels>>, f32)>>;

#[derive(Clone)]
struct Group {
    window: gpui::WindowId,
    clock: Clock,
    backdrop: gpui::Hsla,
}

// Div requests child layouts synchronously. Scope the shared geometry to
// just this subtree, even through intervening grid/flex containers. No
// animated state survives in the slot between layouts or across windows.
thread_local! {
    static GROUP: RefCell<Option<Group>> = const { RefCell::new(None) };
}

struct ShimmerGroup {
    inner: AnyElement,
    group: Group,
    delta: f32,
}

impl Element for ShimmerGroup {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, ()) {
        struct Restore(Option<Group>);
        impl Drop for Restore {
            fn drop(&mut self) {
                GROUP.set(self.0.take());
            }
        }
        let _restore = Restore(GROUP.replace(Some(self.group.clone())));
        (self.inner.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: gpui::Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.group.clock.set((Some(bounds), self.delta));
        self.inner.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: gpui::Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(window, cx);
    }
}

fn band(
    corners: gpui::Corners<gpui::AbsoluteLength>,
    base: gpui::Hsla,
    peak: gpui::Hsla,
    clock: impl Fn() -> (Option<gpui::Bounds<Pixels>>, f32) + 'static,
) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let radii = corners
                .to_pixels(window.rem_size())
                .clamp_radii_for_quad_size(bounds.size);
            paint_shimmer(bounds, radii, base, peak, clock(), window);
        },
    )
    .absolute()
    .inset_0()
}

/// The grouped `::before` uses half-transparent white in overlay mode.
/// Overlay against white doubles dark channels and saturates light ones.
/// GPUI has no backdrop blend mode. Apply the transfer function to the
/// group backdrop and each child fill separately. This keeps transparent
/// gutters distinct and preserves the alpha of the child at its corners.
fn group_highlight(backdrop: gpui::Hsla) -> gpui::Hsla {
    let rgb = backdrop.to_rgb();
    gpui::Rgba {
        r: (2. * rgb.r).min(1.),
        g: (2. * rgb.g).min(1.),
        b: (2. * rgb.b).min(1.),
        a: 0.5,
    }
    .into()
}

/// At the peak the parent has already brightened the backdrop behind the
/// translucent child. Solve for the remaining overlay on the child's
/// ordinary solid fill. Fade only alpha: Metal and WGPU interpolate
/// different RGB stops in different color spaces.
fn child_highlight(backdrop: gpui::Hsla, fill: gpui::Hsla) -> gpui::Hsla {
    let composed = backdrop.blend(fill);
    let target = composed.blend(group_highlight(composed)).to_rgb();
    let under = backdrop
        .blend(group_highlight(backdrop))
        .blend(fill)
        .to_rgb();
    // The CSS peak is 50% opaque, so target = (under + highlight) / 2.
    let channel = |from: f32, to: f32| (2. * to - from).clamp(0., 1.);
    gpui::Rgba {
        r: channel(under.r, target.r),
        g: channel(under.g, target.g),
        b: channel(under.b, target.b),
        a: 0.5,
    }
    .into()
}

/// Tailwind's static `translate: -100%` remains active while the keyframe
/// animates `transform: translateX(200%)`. Their sum moves the band from
/// −100% to +100%. GPUI accepts two stops per gradient and only rectangular
/// masks. Move the stops on two stationary rounded fills and split the
/// masks at their common peak. This preserves the full travel distance
/// without letting either half paint through a corner.
fn paint_shimmer(
    bounds: gpui::Bounds<Pixels>,
    radii: gpui::Corners<Pixels>,
    base: gpui::Hsla,
    surface: gpui::Hsla,
    (group, delta): (Option<gpui::Bounds<Pixels>>, f32),
    window: &mut Window,
) {
    let parent = group.unwrap_or(bounds);
    if bounds.is_empty() || parent.is_empty() {
        return;
    }
    let peak = -0.5 + 2.0 * delta;
    let center = parent.left() + parent.size.width * peak;
    let position = (center - bounds.left()) / bounds.size.width;
    let half = parent.size.width / bounds.size.width * 0.5;
    // GPUI rounds masks outward. Snap the shared edge once so a
    // fractional peak cannot paint a column twice.
    let split = window
        .pixel_snap(center)
        .clamp(bounds.left(), bounds.right());
    for (left, right, start, end, from, to) in [
        (
            bounds.left(),
            split,
            position - half,
            position,
            base,
            surface,
        ),
        (
            split,
            bounds.right(),
            position,
            position + half,
            surface,
            base,
        ),
    ] {
        if base.a == 0. && (end <= 0. || start >= 1.) {
            continue;
        }
        if left >= right {
            continue;
        }
        let gradient = gpui::linear_gradient(
            90.,
            gpui::linear_color_stop(from, start),
            gpui::linear_color_stop(to, end),
        );
        let mask = gpui::ContentMask {
            bounds: gpui::Bounds::from_corners(
                gpui::point(left, bounds.top()),
                gpui::point(right, bounds.bottom()),
            ),
        };
        window.with_content_mask(Some(mask), |window| {
            window.paint_quad(gpui::fill(bounds, gradient).corner_radii(radii));
        });
    }
}

#[cfg(test)]
mod tests {
    fn implementation() -> String {
        let source = include_str!("skeleton.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("the implementation section is always present");
        source.split_whitespace().collect()
    }

    #[test]
    fn composed_skeletons_keep_children_visible_for_a_parent_shimmer() {
        let source = include_str!("skeleton.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("the implementation section is always present");
        assert!(source.contains("self.h.or_else(|| (!has_children).then(|| px(24.)))"));
        assert!(source.contains(".children(self.children)"));
        assert!(
            !source.contains("div().opacity(0.).children(self.children)"),
            "composed Skeleton children must remain visible beneath the parent shimmer"
        );
    }

    /// v3's shimmer `::after` is a full-box band, `transparent →
    /// surface-tertiary → transparent`, travelling two box widths over 2s.
    #[test]
    fn the_shimmer_band_matches_v3s_sheen() {
        let compact = implementation();
        assert!(
            compact.contains("letsurface=colors.surface_tertiary;"),
            "the sheen must be surface-tertiary, not the page background"
        );

        assert!(
            compact.contains("Animation::new(Duration::from_millis(2000)).repeat()")
                && compact.contains("letpeak=-0.5+2.0*delta;"),
            "the center of the full-width band must travel -50% to +150% over 2s"
        );
    }

    #[test]
    fn grouped_shimmer_uses_half_white_overlay_in_both_themes() {
        for (backdrop, expected) in [(0xededee, 0xffffff), (0x1c1c1e, 0x38383c)] {
            let actual = super::group_highlight(gpui::rgb(backdrop).into()).to_rgb();
            let expected = gpui::rgb(expected).alpha(0.5);
            for (got, want) in [
                (actual.r, expected.r),
                (actual.g, expected.g),
                (actual.b, expected.b),
                (actual.a, expected.a),
            ] {
                assert!((got - want).abs() < 0.00001);
            }
        }
    }

    #[test]
    fn grouped_peak_matches_overlay_after_compositing_the_child() {
        for (background, foreground) in [(0xf5f5f5, 0xeaebea), (0x060607, 0x262628)] {
            let backdrop = gpui::Hsla::from(gpui::rgb(background));
            let fill = gpui::Hsla::from(gpui::rgb(foreground)).alpha(0.7);
            let composed = backdrop.blend(fill);
            let expected = composed.blend(super::group_highlight(composed)).to_rgb();
            let actual = backdrop
                .blend(super::group_highlight(backdrop))
                .blend(fill)
                .blend(super::child_highlight(backdrop, fill))
                .to_rgb();
            for (got, want) in [
                (actual.r, expected.r),
                (actual.g, expected.g),
                (actual.b, expected.b),
            ] {
                assert!((got - want).abs() < 0.00001);
            }
        }
    }

    /// Tailwind `animate-pulse`: 2s `cubic-bezier(0.4,0,0.6,1)`, opacity
    /// 1 → .5 at the midpoint → 1 — not a sine between other extremes.
    #[test]
    fn the_pulse_matches_tailwinds_animate_pulse() {
        let compact = implementation();
        assert!(
            compact.contains("crate::anim::cubic_bezier(0.4,0.0,0.6,1.0,t)"),
            "the pulse easing must be Tailwind's cubic-bezier(0.4,0,0.6,1)"
        );
        assert!(
            compact.contains("(1.0,0.5,delta*2.0)")
                && compact.contains("(0.5,1.0,(delta-0.5)*2.0)"),
            "opacity must go 1 → .5 → 1 across the 2s cycle"
        );
        assert!(
            compact.contains("Animation::new(Duration::from_millis(2000)).repeat()"),
            "animate-pulse runs on a 2s cycle"
        );
        assert!(
            !compact.contains("0.55+0.25*t"),
            "the old 1.6s sine pulse must be gone"
        );
    }
}

crate::util::impl_component_styled!(Skeleton);
