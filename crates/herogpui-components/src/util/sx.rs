use super::*;

// The `sx` slot: this port's answer to React's `sx`. One slot per component
// where the caller restyles the component's root element with GPUI's own
// styling methods. The closure styles a scratch `Div`; only the refinement it
// leaves behind is kept, and each component merges it over its root style at
// the very end of render, so an override wins over every token-driven value
// the component set.

/// Captures the styling a caller's `sx` closure leaves on a scratch `Div`.
///
/// Children, listeners and ids the closure adds to the scratch are dropped on
/// purpose: the slot restyles the component's own root, it does not substitute
/// a new one.
pub fn capture_sx(style: impl FnOnce(Div) -> Div) -> Box<gpui::StyleRefinement> {
    Box::new(style(gpui::div()).style().clone())
}

/// Adds a closure's root refinement to one already set through GPUI's
/// `Styled` methods (or an earlier `sx` call). Builder order stays meaningful
/// for fields both calls set; unrelated fields remain in place.
pub(crate) fn refine_sx(
    sx: &mut Option<Box<gpui::StyleRefinement>>,
    style: impl FnOnce(Div) -> Div,
) {
    let next = capture_sx(style);
    if let Some(current) = sx {
        current.as_mut().refine(&next);
    } else {
        *sx = Some(next);
    }
}

pub(crate) fn split_press_style(
    style: &gpui::StyleRefinement,
) -> (gpui::StyleRefinement, gpui::StyleRefinement) {
    let mut skin = style.clone();
    let mut slot = gpui::StyleRefinement::default();
    macro_rules! move_field {
        ($($field:ident),+ $(,)?) => { $(slot.$field = std::mem::take(&mut skin.$field);)+ };
    }
    move_field!(
        position,
        inset,
        margin,
        align_self,
        flex_basis,
        flex_grow,
        flex_shrink,
        grid_location,
        opacity
    );
    slot.size = skin.size.clone();
    slot.min_size = skin.min_size.clone();
    slot.max_size = skin.max_size.clone();
    slot.aspect_ratio = skin.aspect_ratio;
    slot.display = skin.display;
    slot.visibility = skin.visibility;
    slot.mouse_cursor = skin.mouse_cursor;
    slot.overflow = skin.overflow.clone();
    if matches!(
        slot.size.width,
        Some(gpui::Length::Definite(gpui::DefiniteLength::Fraction(_)))
    ) {
        skin.size.width = Some(gpui::relative(1.).into());
    }
    if matches!(
        slot.size.height,
        Some(gpui::Length::Definite(gpui::DefiniteLength::Fraction(_)))
    ) {
        skin.size.height = Some(gpui::relative(1.).into());
    }
    (skin, slot)
}

/// Merges a captured `sx` refinement over a root element's own style.
///
/// Call this after every value the component derived from its variant and the
/// active theme: `refine` replaces exactly the fields the closure set and
/// leaves the rest of the component's styling alone.
pub fn apply_sx<T: Styled>(el: T, sx: Option<&gpui::StyleRefinement>) -> T {
    let Some(sx) = sx else { return el };
    let mut el = el;
    el.style().refine(sx);
    el
}

/// The solid colour an `sx` override painted as the root background, if any.
///
/// Components that draw state-driven fills of their own — Button's hover fade
/// is one — read this so the override holds across states, not only at rest.
pub fn sx_background(sx: Option<&gpui::StyleRefinement>) -> Option<Hsla> {
    match sx?.background {
        Some(gpui::Fill::Color(background)) => background.as_solid(),
        _ => None,
    }
}

/// The solid border colour an `sx` override set on the root, if any.
///
/// Components that paint their border as a child overlay (so an edge control
/// can paint above it) use this to preserve the same root-level customization
/// that [`apply_sx`] would otherwise provide directly.
pub fn sx_border_color(sx: Option<&gpui::StyleRefinement>) -> Option<Hsla> {
    sx?.border_color
}

/// The definite pixel size an `sx` override set on the root, axis by axis.
///
/// Fractions and rems resolve against the parent and the rem size, which a
/// component's own geometry cannot know; those stay with the plain refine in
/// [`apply_sx`].
pub fn sx_pixel_size(sx: Option<&gpui::StyleRefinement>) -> gpui::Size<Option<Pixels>> {
    fn definite(length: gpui::Length) -> Option<Pixels> {
        match length {
            gpui::Length::Definite(gpui::DefiniteLength::Absolute(
                gpui::AbsoluteLength::Pixels(pixels),
            )) => Some(pixels),
            _ => None,
        }
    }
    let Some(sx) = sx else {
        return gpui::Size {
            width: None,
            height: None,
        };
    };
    gpui::Size {
        width: sx.size.width.and_then(definite),
        height: sx.size.height.and_then(definite),
    }
}

/// The pair [`crate::anim::hover_fade`] eases between, resolving a component's
/// resting pair against the two caller-owned overrides.
///
/// Precedence, in one place because the three cases are easy to conflate:
///
/// - `hover_bg` set: the fade runs from the resting background — the `sx`
///   background if there is one, the component's resting colour otherwise —
///   to the named hover colour.
/// - only an `sx` background: both endpoints are that colour, so the fade
///   paints the override rather than easing the component colour back over it.
/// - neither: the component's own pair, untouched.
///
/// Pure so the precedence is table-testable without a window.
pub(crate) fn fade_endpoints(
    variant: Option<(Hsla, Hsla)>,
    sx_background: Option<Hsla>,
    hover_bg: Option<Hsla>,
) -> Option<(Hsla, Hsla)> {
    let resting = sx_background.or_else(|| variant.map(|(idle, _)| idle));
    match (hover_bg, resting) {
        (Some(hover), Some(resting)) => Some((resting, hover)),
        _ => variant.map(|colors| sx_background.map_or(colors, |color| (color, color))),
    }
}

/// The leading v3 pairs with a Tailwind text step: 12/16, 14/20 and 16/24.
///
/// `None` for a size outside the table, so an override keeps the component's
/// own leading rather than guessing.
pub(crate) fn leading_for(text_size: Pixels) -> Option<Pixels> {
    let size = f32::from(text_size);
    if (size - 12.0).abs() < f32::EPSILON {
        Some(gpui::px(16.))
    } else if (size - 14.0).abs() < f32::EPSILON {
        Some(gpui::px(20.))
    } else if (size - 16.0).abs() < f32::EPSILON {
        Some(gpui::px(24.))
    } else {
        None
    }
}

/// Refines `el`'s corners with the explicit `sx` corners, leaving each corner
/// with the component's own radius when the override did not name it.
///
/// Child painted parts (a slider's track/fill/knob, a switch's track/thumb)
/// call this after their own radius so an `sx` corner wins per corner.
/// Fill corners the caller did not name, so a theme radius reaches every
/// painted part while an explicit `sx` corner still wins per corner.
pub(crate) fn fill_unspecified_corners(
    mut corners: gpui::Corners<Option<Pixels>>,
    radius: Option<Pixels>,
) -> gpui::Corners<Option<Pixels>> {
    let Some(radius) = radius else {
        return corners;
    };
    if corners.top_left.is_none() {
        corners.top_left = Some(radius);
    }
    if corners.top_right.is_none() {
        corners.top_right = Some(radius);
    }
    if corners.bottom_right.is_none() {
        corners.bottom_right = Some(radius);
    }
    if corners.bottom_left.is_none() {
        corners.bottom_left = Some(radius);
    }
    corners
}

pub(crate) fn round_sx_corners<T: Styled>(el: T, corners: &gpui::Corners<Option<Pixels>>) -> T {
    let mut el = el;
    if let Some(pixels) = corners.top_left {
        el = el.rounded_tl(pixels);
    }
    if let Some(pixels) = corners.top_right {
        el = el.rounded_tr(pixels);
    }
    if let Some(pixels) = corners.bottom_right {
        el = el.rounded_br(pixels);
    }
    if let Some(pixels) = corners.bottom_left {
        el = el.rounded_bl(pixels);
    }
    el
}

/// The definite pixel padding an `sx` override set on the root, edge by edge.
///
/// Only pixels extract: a rem resolves against the root font size and a
/// fraction against the parent's size, neither of which a component's own
/// geometry can know. An unsupported edge reads `None` here while the plain
/// [`apply_sx`] refinement still carries the real value to the root; child
/// geometry simply cannot reconcile it yet.
// No component reconciles child geometry against an `sx` padding yet; the
// extraction is kept (and unit-tested) as the documented contract for the
// first one that does, beside `sx_radius` and `sx_border_color`.
pub fn sx_padding(sx: Option<&gpui::StyleRefinement>) -> gpui::Edges<Option<Pixels>> {
    fn definite(length: gpui::DefiniteLength) -> Option<Pixels> {
        match length {
            gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(pixels)) => Some(pixels),
            _ => None,
        }
    }
    let Some(sx) = sx else {
        return gpui::Edges::all(None);
    };
    gpui::Edges {
        top: sx.padding.top.and_then(definite),
        right: sx.padding.right.and_then(definite),
        bottom: sx.padding.bottom.and_then(definite),
        left: sx.padding.left.and_then(definite),
    }
}

/// The definite pixel corner radii an `sx` override set on the root.
///
/// `corner_radii` holds [`gpui::AbsoluteLength`]s, so the unsupported case is
/// a rem rather than a percentage; that corner reads `None` while the others
/// keep their values and [`apply_sx`] still refines the root.
pub fn sx_radius(sx: Option<&gpui::StyleRefinement>) -> gpui::Corners<Option<Pixels>> {
    fn absolute(length: gpui::AbsoluteLength) -> Option<Pixels> {
        match length {
            gpui::AbsoluteLength::Pixels(pixels) => Some(pixels),
            gpui::AbsoluteLength::Rems(_) => None,
        }
    }
    let Some(sx) = sx else {
        return gpui::Corners::default();
    };
    gpui::Corners {
        top_left: sx.corner_radii.top_left.and_then(absolute),
        top_right: sx.corner_radii.top_right.and_then(absolute),
        bottom_right: sx.corner_radii.bottom_right.and_then(absolute),
        bottom_left: sx.corner_radii.bottom_left.and_then(absolute),
    }
}
