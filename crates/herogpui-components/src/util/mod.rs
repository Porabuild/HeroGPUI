//! Shared render helpers for HeroGPUI components.

use gpui::{
    prelude::FluentBuilder, App, BorrowAppContext, Div, Hsla, InteractiveElement, ParentElement,
    Pixels, Refineable, StatefulInteractiveElement, Styled,
};
use herogpui_core::{element_id, FieldVariant};
use herogpui_theme::ActiveTheme;

// Both galleries register JetBrains Mono. Keep the system fallback for native hosts.
pub(crate) const MONO_FONT: &str = if cfg!(any(
    target_family = "wasm",
    all(target_os = "macos", feature = "gallery-source")
)) {
    "JetBrains Mono"
} else {
    "Consolas"
};

/// Button, ToggleButton and Pagination use one extra Tailwind spacing
/// unit below `md` (48rem at the browser default of 16px). Measure the
/// viewport in logical pixels, independently of the control's own width.
pub(crate) fn responsive_control_size(desktop: Pixels, window: &gpui::Window) -> Pixels {
    if window.viewport_size().width < gpui::px(768.) {
        desktop + gpui::px(4.)
    } else {
        desktop
    }
}

/// Keep a direct SVG proportional to its shrinking visual slot without
/// replacing an existing SVG transformation. Leave relative sizes alone.
pub(crate) fn fit_press_svg(
    child: &mut gpui::AnyElement,
    resolve: impl Fn(Pixels) -> gpui::Length,
) {
    if let Some(svg) = child.downcast_mut::<gpui::Svg>() {
        let size = &mut svg.style().size;
        for edge in [&mut size.width, &mut size.height] {
            if let Some(gpui::Length::Definite(gpui::DefiniteLength::Absolute(
                gpui::AbsoluteLength::Pixels(value),
            ))) = *edge
            {
                *edge = Some(resolve(value));
            }
        }
    }
}

/// GPUI 0.3.0 only paints a monochrome `Svg` with an explicit text color on
/// the `Svg` itself rather than inheriting the parent's `text_color`. Fill
/// in `foreground` when the caller did not set one on a direct `Svg` child.
pub(crate) fn tint_unset_svg(child: &mut gpui::AnyElement, foreground: Hsla) {
    if let Some(svg) = child.downcast_mut::<gpui::Svg>() {
        svg.style().text.color.get_or_insert(foreground);
    }
}

/// HeroUI's numeric outputs use `tabular-nums` so changing a value does not
/// move the label row. GPUI exposes the equivalent OpenType feature directly;
/// keep the construction here so every numeric component uses the same
/// feature tag and no component falls back to proportional figures.
pub(crate) fn tabular_font_features() -> gpui::FontFeatures {
    gpui::FontFeatures(std::sync::Arc::new(vec![("tnum".to_owned(), 1)]))
}

// v3 does not have one "control" radius: each component names its own step, and
// they span the whole scale. `design_audit.py` diffs these against the real
// stylesheets, so the mapping here is checked rather than asserted.

/// Applies the theme's interactive cursor (`--cursor-interactive`) to `el`.
///
/// The token replacement for GPUI's `cursor_pointer()`: v3 puts
/// `cursor: pointer` on every clickable control, and a theme overrides all of
/// them at once through [`LayoutTheme::cursor_interactive`].
///
/// Sites that need the value inside a closure GPUI does not hand a `cx` — a
/// `when` or `hover` body — read [`interactive_cursor`] first and call
/// `Styled::cursor` with the copy.
///
/// [`LayoutTheme::cursor_interactive`]: herogpui_theme::LayoutTheme::cursor_interactive
pub fn cursor_interactive<T: Styled>(el: T, cx: &App) -> T {
    el.cursor(interactive_cursor(cx))
}

/// The theme's interactive cursor, for a site that must capture it by value.
pub fn interactive_cursor(cx: &App) -> gpui::CursorStyle {
    cx.layout().cursor_interactive
}

/// `rounded-3xl` — buttons, toggle buttons and avatars.
pub fn control_radius(cx: &App) -> Pixels {
    let layout = cx.layout();
    layout.capped(layout.radius_3xl())
}

/// `rounded-2xl` — chips, menu and list rows, the colour area.
pub fn soft_radius(cx: &App) -> Pixels {
    let layout = cx.layout();
    layout.capped(layout.radius_2xl())
}

/// `rounded-xl` — close buttons, tags, links, tooltips.
pub fn small_radius(cx: &App) -> Pixels {
    let layout = cx.layout();
    layout.capped(layout.radius_xl())
}

/// `rounded-md` — the checkbox control (`.checkbox__control` is
/// `size-4 rounded-md`).
pub fn mark_radius(cx: &App) -> Pixels {
    let layout = cx.layout();
    layout.capped(layout.radius_md())
}

/// `rounded-lg` — the keyboard key and the radio control, which v3 draws as a
/// rounded square rather than a circle.
pub fn key_radius(cx: &App) -> Pixels {
    let layout = cx.layout();
    layout.capped(layout.radius_lg())
}

/// `rounded-sm` — separators and skeletons, which are nearly square.
pub fn hairline_radius(cx: &App) -> Pixels {
    let layout = cx.layout();
    layout.capped(layout.radius_sm())
}

/// `rounded-xs` — the small ProgressBar track.
pub fn micro_radius(cx: &App) -> Pixels {
    let layout = cx.layout();
    layout.capped(layout.radius_xs())
}

/// Corner radius of a form field — `--field-radius`.
pub fn field_radius(cx: &App) -> Pixels {
    let layout = cx.layout();
    layout.capped(layout.field_radius)
}

/// `min(32px, --radius-3xl)` — cards, the table, and every floating panel
/// (modal, popover, toast, alert, dropdown). Surface is not on the list:
/// upstream `.surface` declares no radius.
pub fn container_radius(cx: &App) -> Pixels {
    let layout = cx.layout();
    layout.capped(layout.radius_3xl())
}

/// HeroUI v3.2.7 list popovers nest the row's 2xl radius plus its 6px inset.
pub fn picker_radius(cx: &App) -> Pixels {
    (cx.layout().radius_2xl() + gpui::px(6.)).min(gpui::px(32.))
}

/// Corner radius for a fill painted *inside* a rounded `overflow_hidden` clip
/// parent on vanilla GPUI.
///
/// Upstream clips `overflow_hidden()` to the parent's rectangle even when the
/// parent is rounded, so a square child fill or image squares off the
/// parent's corners (the retired renderer fork in
/// `docs/upstream/retired-patches/` fixed this for every component at once).
/// Until that lands upstream, each clipped fill carries the same radius as
/// its clip parent: the fill's own rounded corners hide the square bleed.
/// Subtract the border width when the parent draws one, the way a CSS
/// `border-radius` shrinks inward; clamps at zero so a hairline radius never
/// goes negative.
///
/// Where a whole stack of fills shares one clip (the color area, the color
/// slider track, checkerboards), each layer repeats the radius: GPUI's `Svg`
/// element is not an alternative here, it renders through an alpha mask
/// (`Window::paint_svg` → `render_alpha_mask`), so a multicolor gradient SVG
/// can only ever paint a monochrome silhouette.
pub fn inner_fill_radius(outer: Pixels, border: Pixels) -> Pixels {
    (outer - border).max(gpui::px(0.))
}

/// Shift+wheel horizontal scroll for mouse wheels on the web platform.
///
/// A mouse wheel reports only `deltaY`; every desktop platform reads
/// shift+wheel as the horizontal axis, and GPUI's native platforms deliver it
/// that way. The web platform forwards the raw axes instead, so a
/// horizontally scrollable region — the `Tabs` strip, a wide `Table` — cannot
/// be wheel-scrolled there at all, with no fallback. Until the platform fix
/// lands upstream (see `docs/upstream/retired-patches/`), horizontal
/// scrollers call this from `on_scroll`: when shift is held and the
/// event carries no horizontal component, the vertical delta drives the
/// handle's x offset instead, matching the platform sign convention (offsets
/// go negative as content scrolls down/right).
///
/// Web-only by construction (`cfg(target_family = "wasm")`): native platforms
/// already translate, so their events keep flowing through `track_scroll`
/// untouched. A `Lines` delta (Firefox mouse wheels) converts at 16px/line.
pub fn shift_wheel_scroll_x(
    handle: &gpui::ScrollHandle,
    event: &gpui::ScrollEvent,
    window: &mut gpui::Window,
) {
    #[cfg(target_family = "wasm")]
    {
        if !event.modifiers.shift {
            return;
        }
        let vertical = match event.delta {
            gpui::ScrollDelta::Pixels(delta) => {
                if delta.x != gpui::px(0.) {
                    return;
                }
                delta.y
            }
            gpui::ScrollDelta::Lines(delta) => {
                if delta.x != 0.0 {
                    return;
                }
                gpui::px(delta.y * 16.0)
            }
        };
        if vertical == gpui::px(0.) {
            return;
        }
        let at = handle.offset();
        handle.set_offset(gpui::point(at.x + vertical, at.y));
        window.refresh();
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let _ = (handle, event, window);
    }
}

/// Paints a filled 16-segment disc — the round cap and join completion both
/// canvas-stroked marks need (`ProgressCircle`'s arc ends, the checkbox's
/// live stroke ends and elbow), since gpui's public stroke builder has
/// neither a round cap nor a round join to pick.
pub(crate) fn paint_disc(
    center: gpui::Point<Pixels>,
    radius: Pixels,
    color: Hsla,
    window: &mut gpui::Window,
) {
    let mut builder = gpui::PathBuilder::fill();
    for step in 0..16 {
        let angle = std::f32::consts::TAU * step as f32 / 16.;
        let point = gpui::point(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        );
        if step == 0 {
            builder.move_to(point);
        } else {
            builder.line_to(point);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Wraps a callback for sharing between closures.
///
/// gpui callbacks take `&mut App` and therefore never leave the main thread;
/// `Arc` is used only because `Box<dyn Fn>` is not `Clone`. clippy's
/// `arc_with_non_send_sync` check is about cross-thread sharing, which cannot
/// happen here.
pub fn shared<F: 'static>(f: F) -> std::sync::Arc<F> {
    std::sync::Arc::new(f)
}

/// Runs `apply` on the first render only.
///
/// This is how a `default*` prop seeds a caller-owned state entity: the entity
/// outlives any one render, so writing the default unconditionally would fight
/// the user on every frame. Keyed on `key`, so two components of the same kind
/// seed independently.
pub fn seed_once(
    window: &mut gpui::Window,
    cx: &mut App,
    key: impl Into<gpui::ElementId>,
    apply: impl FnOnce(&mut App),
) {
    let done = element_id::own_state(window, cx, &key.into(), |_, _| false);
    if !*done.read(cx) {
        done.update(cx, |d, _| *d = true);
        apply(cx);
    }
}

/// Resolves a controlled prop against an uncontrolled default.
///
/// This is v3's `value` / `defaultValue` pair. When the caller supplies the
/// controlled value it owns the state and the setter is a no-op passthrough;
/// when it does not, the component keeps the value itself in element state,
/// seeded once from `default`.
///
/// Returns the value to render and, in the uncontrolled case, the entity to
/// write the next value into.
pub fn controlled<T>(
    window: &mut gpui::Window,
    cx: &mut App,
    key: impl Into<gpui::ElementId>,
    controlled: Option<T>,
    default: T,
) -> (T, Option<gpui::Entity<T>>)
where
    T: Clone + 'static,
{
    match controlled {
        // The caller drives it; nothing to remember.
        Some(v) => (v, None),
        None => {
            let held = element_id::own_state(window, cx, &key.into(), move |_, _| default);
            let current = held.read(cx).clone();
            (current, Some(held))
        }
    }
}

/// The `Styled` storage is the same root-only refinement that `sx` uses.
/// Invoke this beside each component type with an `sx` field so GPUI's full
/// style vocabulary can be used without forwarding styles into child parts.
macro_rules! impl_component_styled {
    ($($component:ty),+ $(,)?) => {
        $(
            impl gpui::Styled for $component {
                fn style(&mut self) -> &mut gpui::StyleRefinement {
                    self.sx
                        .get_or_insert_with(|| Box::new(gpui::StyleRefinement::default()))
                        .as_mut()
                }
            }
        )+
    };
}
pub(crate) use impl_component_styled;

mod field;
mod focus;
mod overlay;
mod sx;

mod tests;

pub use field::*;
pub use focus::*;
pub use overlay::*;
pub use sx::*;
