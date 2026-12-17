use super::*;

/// Apply the gallery's Inter metrics only to its regular-weight default
/// field text. Leave application faces, explicit overrides and 1x layout
/// alone. At 2x a 12px helper and a 16px value start one physical pixel
/// below the pinned CSS baseline. 14px labels already agree.
pub(crate) fn field_text_offset(window: &gpui::Window, size: Pixels) -> Pixels {
    if cfg!(all(
        feature = "gallery-source",
        any(target_family = "wasm", target_os = "macos")
    )) && (size == gpui::px(12.) || size == gpui::px(16.))
        && (window.scale_factor() - 2.).abs() < f32::EPSILON
        && window.text_style().font_family.as_ref() == "Inter Variable"
        && window.text_style().font_weight == gpui::FontWeight::NORMAL
    {
        gpui::px(-0.5)
    } else {
        gpui::px(0.)
    }
}

/// CoreText automatically chooses optical size 16. The gallery's web
/// renderer needs the corresponding static instance for the same advances.
pub(crate) fn field_value_family(
    window: &gpui::Window,
    size: Pixels,
    explicit: &Option<gpui::SharedString>,
) -> Option<gpui::SharedString> {
    if cfg!(all(feature = "gallery-source", target_family = "wasm"))
        && explicit.is_none()
        && size == gpui::px(16.)
        && window.text_style().font_family.as_ref() == "Inter Variable"
        && window.text_style().font_weight == gpui::FontWeight::NORMAL
    {
        return Some("HeroGPUI Body".into());
    }
    explicit.clone()
}

/// Input and the value slots in Select and Autocomplete use
/// `text-base sm:text-sm` with 8px above and below a single line.
/// Return height, font size and line height in logical pixels.
pub(crate) fn field_value_metrics(window: &gpui::Window) -> (Pixels, Pixels, Pixels) {
    if window.viewport_size().width < gpui::px(640.) {
        (gpui::px(40.), gpui::px(16.), gpui::px(24.))
    } else {
        (FIELD_HEIGHT, FIELD_TEXT, gpui::px(20.))
    }
}

/// Only the inner date-input-group__input switches typography at sm.
/// Keep the h-9 shell, adornments and range separator at their own sizes.
pub(crate) fn date_segment_style(
    window: &gpui::Window,
    family: &Option<gpui::SharedString>,
) -> Div {
    let (_, size, line) = field_value_metrics(window);
    gpui::div()
        .text_size(size)
        .line_height(line)
        .when(family.is_none(), |el| {
            el.relative().top(field_text_offset(window, size))
        })
        .when_some(field_value_family(window, size, family), |el, font| {
            el.font_family(font)
        })
}

/// GPUI rounds each intrinsic text width up to a whole logical pixel
/// (gpui 0.3.0 elements/text.rs). Across a date range that adds up to
/// visible drift. Retain the shaped advance for each built-in run. Custom
/// segment renderers continue to measure their own content.
pub(crate) fn date_segment_text(
    window: &gpui::Window,
    family: &Option<gpui::SharedString>,
    text: impl Into<gpui::SharedString>,
) -> Div {
    let text = text.into();
    let (_, size, _) = field_value_metrics(window);
    let mut font = window.text_style().font();
    if let Some(name) = field_value_family(window, size, family) {
        font.family = name;
    }
    let width = shape_multiline_max_width(&text, &font, size, window);
    gpui::div().w(width).whitespace_nowrap().child(text)
}

/// The desktop single-line height and the fixed height of `h-9` controls.
pub const FIELD_HEIGHT: Pixels = gpui::px(36.);
/// Type size inside a form field.
pub const FIELD_TEXT: Pixels = gpui::px(14.);

/// HeroUI's date and time segments share placeholder, invalid and focus colors.
/// A disabled group and each segment have distinct opacity rules.
pub(crate) fn date_segment_chrome<T: Styled>(
    mut segment: T,
    placeholder: bool,
    focused: bool,
    invalid: bool,
    disabled: bool,
    cx: &App,
) -> T {
    let colors = cx.colors();
    if disabled {
        segment = segment.opacity(cx.layout().disabled_opacity);
    }
    if focused {
        let selection = if invalid {
            &colors.danger
        } else {
            &colors.accent
        };
        segment
            .bg(selection.soft())
            .text_color(selection.soft_foreground(colors.foreground))
    } else if invalid {
        segment.text_color(colors.danger.color)
    } else if placeholder {
        segment.text_color(colors.field.placeholder)
    } else {
        segment
    }
}

/// Glyph size for an icon inside a form field.
pub const FIELD_ICON: Pixels = gpui::px(16.);

/// Optional box geometry and chrome overrides shared by the field family.
///
/// `Input` keeps its own copies — its grouped padding rules predate this
/// struct — and `DateField` keeps its embedded bare flags; the rest of the
/// family stores one of these and resolves the values in render. All defaults
/// reproduce the stock field box exactly.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FieldBox {
    pub(crate) height: Option<Pixels>,
    pub(crate) padding_x: Option<Pixels>,
    /// Optional vertical padding override for wrapping picker triggers.
    pub(crate) padding_y: Option<Pixels>,
    pub(crate) is_bare: bool,
    pub(crate) is_bare_is_set: bool,
    /// Whether the focused field should paint its focus ring. `None` keeps the
    /// stock treatment; `Some(false)` hides only that visual indicator while
    /// retaining focus, editing and validation feedback.
    pub(crate) focus_ring: Option<bool>,
}

impl FieldBox {
    /// The explicit single-line height, or the stock [`FIELD_HEIGHT`].
    pub(crate) fn resolved_height(&self) -> Pixels {
        self.height.unwrap_or(FIELD_HEIGHT)
    }

    /// HeroUI py-2 leaves breathing room on both edges of a wrapped value.
    /// Preserve custom heights and bare layouts unless explicitly padded.
    pub(crate) fn picker_padding_y(&self, invalid: bool, cx: &App) -> Option<Pixels> {
        self.padding_y.or_else(|| {
            (self.height.is_none() && !self.is_bare).then(|| {
                // Keep the trigger height stable when chrome paints a border.
                let border = if invalid {
                    cx.layout().border_width.max(gpui::px(1.))
                } else {
                    cx.layout().field_border_width
                };
                (gpui::px(8.) - border).max(gpui::px(0.))
            })
        })
    }

    /// The explicit horizontal padding, or v3's `px-3`.
    pub(crate) fn resolved_padding_x(&self) -> Pixels {
        self.padding_x.unwrap_or(gpui::px(12.))
    }
}

/// Applies the v3 field chrome: background, radius, border and — for
/// `primary` only — the `--field-shadow`.
///
/// The chrome paints the caller's resolved radius, so a per-component
/// `radius` override survives it: pass `Some` with the value the override
/// resolved to, or `None` to keep the shared `field_radius` helper.
///
/// Generic over [`Styled`] so a field that needed an `.id()` first (and is
/// therefore a `Stateful<Div>`) can share it. Six components used to hand-roll
/// this, and every one of them filled the `secondary` variant with
/// `surface_secondary` instead of `--default`.
pub fn apply_field_chrome<T: Styled>(
    el: T,
    variant: FieldVariant,
    is_invalid: bool,
    is_focused: bool,
    radius_override: Option<Pixels>,
    cx: &App,
) -> T {
    apply_field_chrome_with_focus_ring(
        el,
        variant,
        is_invalid,
        is_focused,
        true,
        radius_override,
        cx,
    )
}

/// GPUI fades each primitive separately. An ordinary drop shadow would
/// therefore darken the inside of a translucent disabled field. Paint the
/// drop layers only in four disjoint exterior strips, keeping inset layers
/// on the field. The rounded corner cutouts stay clear.
pub(crate) fn exterior_field_shadow<T: Styled + ParentElement>(mut el: T, radius: Pixels) -> T {
    let Some(layers) = el.style().box_shadow.take() else {
        return el;
    };
    let (insets, drops): (Vec<_>, Vec<_>) = layers.into_iter().partition(|s| s.inset);
    let el = el.shadow(insets);
    if drops.is_empty() {
        return el;
    }
    el.child(
        gpui::canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let clip = window.content_mask().bounds;
                let radii = gpui::Corners::all(radius).clamp_radii_for_quad_size(bounds.size);
                for (left, top, right, bottom) in [
                    (clip.left(), clip.top(), clip.right(), bounds.top()),
                    (clip.left(), bounds.bottom(), clip.right(), clip.bottom()),
                    (clip.left(), bounds.top(), bounds.left(), bounds.bottom()),
                    (bounds.right(), bounds.top(), clip.right(), bounds.bottom()),
                ] {
                    if left >= right || top >= bottom {
                        continue;
                    }
                    let mask = gpui::ContentMask {
                        bounds: gpui::Bounds::from_corners(
                            gpui::point(left, top),
                            gpui::point(right, bottom),
                        ),
                    };
                    window.with_content_mask(Some(mask), |window| {
                        window.paint_drop_shadows(bounds, radii, &drops);
                    });
                }
            },
        )
        .absolute()
        .inset_0(),
    )
}

/// Applies the v3 field chrome with an explicit focus-ring switch.
///
/// `show_focus_ring` changes only the focused visual treatment. The element
/// remains focusable and editable, and an invalid field still reports its
/// danger state through the one-pixel border when the focus ring is disabled.
pub fn apply_field_chrome_with_focus_ring<T: Styled>(
    el: T,
    variant: FieldVariant,
    is_invalid: bool,
    is_focused: bool,
    show_focus_ring: bool,
    radius_override: Option<Pixels>,
    cx: &App,
) -> T {
    let colors = cx.colors();
    let layout = cx.layout();

    let radius = radius_override.unwrap_or_else(|| field_radius(cx));
    let mut el = el.rounded(radius).bg(match variant {
        FieldVariant::Primary => colors.field.background,
        // `.input--secondary` sets `--input-bg: var(--default)` and drops the
        // shadow. This used to use `surface_secondary`, which is a different
        // token (oklch 95.24% vs 94% in light mode) and a shade too light.
        FieldVariant::Secondary => colors.default.color,
    });

    // `--field-border-width` is 0, so a field's states are *rings*, not borders:
    // `status-focused-field` is `ring-2 ring-focus` with no offset, and
    // `status-invalid-field` is a 1px danger outline that becomes a 2px danger
    // ring once the field takes focus. Both ride on the field's own shadow,
    // because `shadow()` replaces the list rather than adding to it.
    let mut shadows = if variant == FieldVariant::Primary {
        layout.field_shadow.clone()
    } else {
        Vec::new()
    };

    if is_invalid {
        if is_focused && show_focus_ring {
            shadows.push(gpui::BoxShadow {
                color: colors.danger.color,
                offset: gpui::point(gpui::px(0.), gpui::px(0.)),
                blur_radius: gpui::px(1.),
                spread_radius: gpui::px(2.),
                inset: false,
            });
        } else {
            el = el
                .border(layout.border_width.max(gpui::px(1.)))
                .border_color(colors.danger.color);
        }
    } else if is_focused && show_focus_ring {
        shadows.extend(focus_ring_shadows(false, cx));
    } else if layout.field_border_width > gpui::px(0.) {
        el = el
            .border(layout.field_border_width)
            .border_color(colors.field.border);
    }

    if shadows.is_empty() {
        el
    } else {
        el.shadow(shadows)
    }
}

/// [`apply_field_chrome_with_focus_ring`] without the state ring, for a shell
/// whose ring is painted by a non-clipping wrapper around it.
///
/// A field that clips its children -- `Input` while multi-line, and the
/// `NumberField` and `DateField` groups, whose shells are `overflow-hidden`
/// around segments and steppers -- cannot host the overlay ring itself: the
/// ring hangs outside the box and the clip is the first thing to cut it.
/// Those shells keep the fill, border and shadow here and hand the ring to
/// their wrapper through [`field_ring_color`] and [`with_field_ring_overlay`].
/// The focused (and focused-invalid) states paint no border at all, exactly as
/// they do when the ring is a child: the ring replaces the chrome border.
pub fn apply_field_chrome_ringless<T: Styled>(
    el: T,
    variant: FieldVariant,
    is_invalid: bool,
    is_focused: bool,
    show_focus_ring: bool,
    radius_override: Option<Pixels>,
    cx: &App,
) -> T {
    let colors = cx.colors();
    let layout = cx.layout();

    let radius = radius_override.unwrap_or_else(|| field_radius(cx));
    let mut el = el.rounded(radius).bg(match variant {
        FieldVariant::Primary => colors.field.background,
        FieldVariant::Secondary => colors.default.color,
    });

    let shadows = if variant == FieldVariant::Primary {
        layout.field_shadow.clone()
    } else {
        Vec::new()
    };

    // The ring, wherever it is painted, replaces the chrome border; the
    // else-if chain the shadow and overlay spellings share is the same one.
    if field_ring_color(is_invalid, is_focused, show_focus_ring, cx).is_none() {
        if is_invalid {
            el = el
                .border(layout.border_width.max(gpui::px(1.)))
                .border_color(colors.danger.color);
        } else if layout.field_border_width > gpui::px(0.) {
            el = el
                .border(layout.field_border_width)
                .border_color(colors.field.border);
        }
    }

    if shadows.is_empty() {
        el
    } else {
        el.shadow(shadows)
    }
}

/// The colour of the state ring a field shell shows, or `None` for a state
/// that shows none.
///
/// `status-focused-field` is `ring-2 ring-focus`; `status-invalid-field`'s
/// focused form is the same geometry in `danger`. One place resolves which,
/// so a shell that paints its ring on a wrapper cannot drift from one that
/// paints it as its own child.
pub fn field_ring_color(
    is_invalid: bool,
    is_focused: bool,
    show_focus_ring: bool,
    cx: &App,
) -> Option<Hsla> {
    if !(is_focused && show_focus_ring) {
        return None;
    }
    Some(if is_invalid {
        cx.colors().danger.color
    } else {
        cx.colors().focus
    })
}

/// CSS outline-1 sits outside the control without consuming layout space.
pub(crate) fn invalid_field_outline(radius: Pixels, color: Hsla) -> Div {
    gpui::div()
        .absolute()
        .inset(-gpui::px(1.))
        .rounded(radius + gpui::px(1.))
        .border_1()
        .border_color(color)
}

/// Hangs the ring [`field_ring_color`] resolved on an element, as an overlay
/// child drawn at `radius`.
pub fn with_field_ring_overlay<T: ParentElement>(
    el: T,
    ring: Option<Hsla>,
    radius: Pixels,
    cx: &App,
) -> T {
    match ring {
        Some(color) => el.child(ring_overlay_in(radius, false, color, cx)),
        None => el,
    }
}

/// A non-clipping carrier for a field shell that clips, so its state ring has
/// somewhere to hang.
///
/// The shells that need one -- the multi-line `Input`, the `NumberField` and
/// `DateField` groups -- are `overflow-hidden` around text, segments or
/// steppers, and an overlay ring drawn in the margin is the first thing such a
/// clip cuts. The carrier takes the shell's place in the tree and the shell
/// becomes its only child, so the ring hangs outside the shell's box but
/// inside nothing. It carries no id, no listeners and no chrome: hit-testing,
/// the focus path and the shell's own paint are unchanged.
///
/// Column flow, because that is what the shell sat in: a flex column stretches
/// its children across its width, so the shell keeps the width it had as a
/// direct child of the field's label-to-error column, and the carrier's height
/// is the shell's.
pub fn field_ring_carrier(
    shell: impl gpui::IntoElement,
    ring: Option<Hsla>,
    radius: Pixels,
    cx: &App,
) -> Div {
    with_field_ring_overlay(
        gpui::div().relative().flex().flex_col().child(shell),
        ring,
        radius,
        cx,
    )
}

/// [`field_ring_carrier`] for a ring the caller already built — the chrome
/// ramp's clip-escaping overlay, whose opacity its own tween drives — hung
/// in the same non-clipping position after the shell.
pub fn field_ring_carrier_overlay(
    shell: impl gpui::IntoElement,
    overlay: impl gpui::IntoElement,
) -> Div {
    gpui::div()
        .relative()
        .flex()
        .flex_col()
        .child(shell)
        .child(overlay)
}

/// [`apply_field_chrome_with_focus_ring`] with the ring as an overlay child.
///
/// Same chrome, except that the focused ring -- and the focused *invalid*
/// ring, which is the same geometry in `danger` -- is painted by
/// `ring_overlay_in` rather than by a blurred spread shadow. For a field
/// shell that does not clip its children; the ones that do put the same
/// overlay on a non-clipping wrapper instead and take
/// [`apply_field_chrome_ringless`] themselves.
pub fn apply_field_chrome_overlay<T: Styled + ParentElement>(
    el: T,
    variant: FieldVariant,
    is_invalid: bool,
    is_focused: bool,
    show_focus_ring: bool,
    radius_override: Option<Pixels>,
    cx: &App,
) -> T {
    let radius = radius_override.unwrap_or_else(|| field_radius(cx));
    let ring = field_ring_color(is_invalid, is_focused, show_focus_ring, cx);
    let el = apply_field_chrome_ringless(
        el,
        variant,
        is_invalid,
        is_focused,
        show_focus_ring,
        Some(radius),
        cx,
    );
    with_field_ring_overlay(el, ring, radius, cx)
}
