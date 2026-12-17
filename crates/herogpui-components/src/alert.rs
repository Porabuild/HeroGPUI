//! Alert — port of `@heroui/alert`.

use gpui::{
    px, AnyElement, App, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, Styled, Window,
};
use herogpui_core::Color;
use herogpui_theme::ActiveTheme;

use crate::icons;

/// HeroUI Alert.
///
/// v3.2.4's API table carries only `status`/`className`/`children`: the
/// migration guide explicitly removes `isClosable`, `onClose` and
/// `closeButtonProps`, so a close affordance is composed by the caller as an
/// ordinary child (a `CloseButton`) instead of being built in.
#[must_use = "a component does nothing until it is rendered: add it as a child or return it from `render`"]
#[derive(IntoElement)]
pub struct Alert {
    title: SharedString,
    description: Option<SharedString>,
    color: Color,
    /// `Alert.Indicator` children replace the status glyph while retaining
    /// the pinned 24px indicator box and status-owned default fallback.
    indicator: Option<AnyElement>,
    /// Rich content inside the content column after the description — v3's
    /// `Alert.Description` accepts ReactNode, so a bulleted list or link
    /// can follow the description text. The `description` builder stays
    /// text-only; this is its element tail.
    description_content: Option<AnyElement>,
    /// Composed children — v3's "Additional content like buttons, close
    /// button, etc.", appended after the content column.
    children: Vec<AnyElement>,
    /// The `sx` slot, refined over the root style at the end of render.
    sx: Option<Box<gpui::StyleRefinement>>,
    /// The corner radius, in place of the owning `control_radius` helper.
    radius: Option<Pixels>,
}

impl Alert {
    /// `status` — the v3 name for `color`; the values are the same
    /// semantic roles.
    pub fn status(mut self, status: Color) -> Self {
        self.color = status;
        self
    }

    /// Creates an alert with the given title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            color: Color::Default,
            indicator: None,
            description_content: None,
            children: Vec::new(),
            sx: None,
            radius: None,
        }
    }

    /// Sets the description shown under the title.
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// Replaces the default status glyph inside the indicator slot. The
    /// caller owns the child content; the surrounding box keeps HeroUI's
    /// 4px inset and fixed 16px glyph footprint.
    pub fn indicator(mut self, content: impl IntoElement) -> Self {
        self.indicator = Some(content.into_any_element());
        self
    }

    /// Rich content rendered inside the content column after the
    /// description — the element tail of v3's `Alert.Description`, whose
    /// ReactNode children can be a list, a link, or any markup the
    /// text-only `description` builder cannot express.
    pub fn description_content(mut self, content: impl IntoElement) -> Self {
        self.description_content = Some(content.into_any_element());
        self
    }

    /// The corner radius, in place of the owning `control_radius` helper. Not a
    /// v3 prop; the removed v2 `radius` prop is prohibited and this is a
    /// per-component repository extension.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// The one slot for caller-owned low-level styling: GPUI's styling methods
    /// (`bg`, `text_color`, `w`, `h`, `p`, `rounded`, `border_color`, …)
    /// applied to the alert's root element after every value the status and
    /// the active theme chose, so they win.
    pub fn sx(mut self, style: impl FnOnce(gpui::Div) -> gpui::Div) -> Self {
        crate::util::refine_sx(&mut self.sx, style);
        self
    }
}

impl ParentElement for Alert {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        // End content; see the struct doc for the v3 composition rationale.
        self.children.extend(elements);
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.colors();
        let layout = cx.layout();

        // v3 dropped Alert's `variant`: the color role is the only axis.
        // `.alert` is `bg-surface` for every status -- the role never paints
        // the container.
        let bg = colors.surface.background;
        let fg = colors.foreground;
        // `.alert--default` paints the title *and* the indicator
        // `text-foreground`; every status paints `text-{role}-soft-foreground`.
        let role_fg = role_foreground(self.color, cx);

        let radius = self
            .radius
            .unwrap_or_else(|| crate::util::control_radius(cx));
        let mut alert = gpui::div()
            .flex()
            .items_start()
            .justify_start()
            .gap(px(16.))
            .w_full()
            .px(px(16.))
            .py(px(12.))
            .rounded(radius)
            .bg(bg)
            .text_color(fg)
            .debug_selector(|| "alert-root".to_owned());
        // `shadow-surface` is the surface elevation token; dark mode leaves
        // the token empty, and GPUI 0.2.2 paints an empty shadow list as
        // nothing, so the token is applied unconditionally.
        alert = alert.shadow(layout.surface_shadow.clone());

        let indicator_glyph = self
            .indicator
            .unwrap_or_else(|| default_indicator_glyph(self.color, cx).into_any_element());
        alert = alert.child(
            // `.alert__indicator` is a `p-1` box around the 16px glyph, centered.
            gpui::div()
                .p(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .text_color(role_fg)
                .debug_selector(|| "alert-indicator".to_owned())
                .child(indicator_glyph),
        );

        // `.alert__content` is the column that holds the title and the
        // description, beside the indicator. It carries no gap: the pinned
        // rule is only `flex h-full grow flex-col items-start`.
        // `min_w_0` is what lets the description wrap. A flex item's automatic
        // minimum size is its content's, and gpui measures a text child's
        // minimum as the whole string, so `grow` alone pushed the column --
        // and the copy -- straight out through the alert's right edge.
        let mut text_col = gpui::div()
            .flex()
            .flex_col()
            .items_start()
            .flex_1()
            .min_w_0();
        let title_el = gpui::div()
            .text_size(px(14.)) // `.alert__title` is `text-sm leading-6 font-medium`.
            .line_height(px(24.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(role_fg)
            .debug_selector(|| "alert-title".to_owned())
            .child(self.title.to_string());
        #[cfg(test)]
        let title_el = crate::test_probe::observe_text_style("alert-title", title_el);
        text_col = text_col.child(title_el);
        text_col = text_col.debug_selector(|| "alert-content".to_owned());
        if let Some(desc) = self.description {
            let desc_el = gpui::div()
                // `.alert__description` is `text-sm`.
                .text_size(px(14.))
                // `text-sm`'s own line height is 20px.
                .line_height(px(20.))
                .text_color(colors.muted)
                .debug_selector(|| "alert-description".to_owned())
                .child(desc.to_string());
            #[cfg(test)]
            let desc_el = crate::test_probe::observe_text_style("alert-description", desc_el);
            text_col = text_col.child(desc_el);
        }
        if let Some(extra) = self.description_content {
            text_col = text_col.child(extra);
        }
        alert = alert.child(text_col);

        // Composed children go last; see the struct doc.
        alert = alert.children(self.children);

        alert = crate::util::apply_sx(alert, self.sx.as_deref());
        alert
    }
}

fn role_foreground(color: Color, cx: &App) -> gpui::Hsla {
    let colors = cx.colors();
    if color == Color::Default {
        colors.foreground
    } else {
        cx.role(color).soft_foreground(colors.foreground)
    }
}

fn default_indicator_glyph(color: Color, cx: &App) -> gpui::Svg {
    // `alert.tsx`'s `getDefaultIcon`: accent and the `default` fall-through
    // both draw the Info glyph; success the circled check (the pinned
    // `SuccessIcon`), warning the triangle, danger the circle-exclamation.
    let glyph = match color {
        Color::Default | Color::Accent => icons::INFO_CIRCLE,
        Color::Success => icons::CHECK_CIRCLE,
        Color::Warning => icons::WARNING_TRIANGLE,
        Color::Danger => icons::CIRCLE_EXCLAMATION,
    };
    gpui::svg()
        .size(px(16.))
        .path(glyph)
        .text_color(role_foreground(color, cx))
        .flex_shrink_0()
}

// The pinned `.alert` is `bg-surface` for every status: the role paints the
// indicator and the title only, never the container. A soft wash looks
// plausible on screen, so every status is checked on the painted frame.
#[cfg(test)]
mod painted_tokens {
    use std::{cell::RefCell, rc::Rc};

    use super::*;
    use crate::test_probe::{painted_quads, paints_fill, render_in};

    const STATUSES: [Color; 5] = [
        Color::Default,
        Color::Accent,
        Color::Success,
        Color::Warning,
        Color::Danger,
    ];

    #[gpui::test]
    fn the_alert_container_is_always_surface(cx: &mut gpui::TestAppContext) {
        for status in STATUSES {
            let (_, window) = render_in(cx, move |_, _| {
                Alert::new("Heads up")
                    .status(status)
                    .description("Details")
                    .into_any_element()
            });
            let (surface_bg, role_soft) =
                window.update(|_, cx| (cx.colors().surface.background, cx.role(status).soft()));
            let quads = painted_quads(window);
            assert!(
                paints_fill(&quads, surface_bg),
                "{status:?}: every status must paint `bg-surface` (pinned `.alert`)"
            );
            assert!(
                !paints_fill(&quads, role_soft),
                "{status:?}: no alert container may paint a role soft background"
            );
        }
    }

    #[gpui::test]
    fn the_indicator_follows_the_status_soft_foreground(cx: &mut gpui::TestAppContext) {
        for status in STATUSES {
            let seen: Rc<RefCell<Option<gpui::Hsla>>> = Rc::default();
            let probe = seen.clone();
            let (_, window) = render_in(cx, move |_, _| {
                let probe = probe.clone();
                Alert::new("Heads up")
                    .status(status)
                    .indicator(
                        gpui::canvas(
                            move |_, window, _| {
                                *probe.borrow_mut() = Some(window.text_style().color);
                            },
                            |_, _, _, _| {},
                        )
                        .size(px(16.)),
                    )
                    .into_any_element()
            });
            let (expected, muted, svg_color) = window.update(|_, cx| {
                let colors = cx.colors().clone();
                let expected = if status == Color::Default {
                    colors.foreground
                } else {
                    cx.role(status).soft_foreground(colors.foreground)
                };
                let mut svg = default_indicator_glyph(status, cx);
                (expected, colors.muted, svg.style().text.color)
            });
            assert_eq!(
                svg_color,
                Some(expected),
                "{status:?}: default indicator glyph must paint `text-foreground` on default \
                 and `text-{{role}}-soft-foreground` otherwise"
            );
            assert_ne!(
                svg_color,
                Some(muted),
                "{status:?}: the indicator must not fall back to the muted tone"
            );
            assert_eq!(
                *seen.borrow(),
                Some(expected),
                "{status:?}: the indicator box must inherit the same status foreground"
            );
        }
    }

    #[gpui::test]
    fn custom_indicator_keeps_the_shared_indicator_box(cx: &mut gpui::TestAppContext) {
        let (_, window) = render_in(cx, |_, _| Alert::new("Heads up").into_any_element());
        let default_box = window
            .debug_bounds("alert-indicator")
            .expect("default alert indicator box must lay out");
        assert_eq!(
            (default_box.size.width, default_box.size.height),
            (px(24.), px(24.)),
            "default indicator must be a 16px glyph inside the shared 4px padded box"
        );
        let default_size = window.update(|_, cx| {
            let mut svg = default_indicator_glyph(Color::Default, cx);
            svg.style().size.clone()
        });
        assert_eq!(default_size.width, Some(px(16.).into()));
        assert_eq!(default_size.height, Some(px(16.).into()));

        let (_, window) = render_in(cx, |_, _| {
            Alert::new("Heads up")
                .indicator(
                    gpui::div()
                        .size(px(10.))
                        .debug_selector(|| "custom-indicator".to_owned()),
                )
                .into_any_element()
        });
        let custom_box = window
            .debug_bounds("alert-indicator")
            .expect("custom alert indicator box must lay out");
        let custom_child = window
            .debug_bounds("custom-indicator")
            .expect("custom indicator child must replace the default glyph");
        assert_eq!(
            (custom_box.size.width, custom_box.size.height),
            (px(18.), px(18.)),
            "custom 10px indicator keeps the shared 4px padding on every side"
        );
        assert_eq!(
            (
                custom_child.origin.x - custom_box.origin.x,
                custom_child.origin.y - custom_box.origin.y,
            ),
            (px(4.), px(4.)),
            "custom indicator sits at the shared 4px inset inside alert-indicator"
        );
    }

    #[gpui::test]
    fn title_and_description_text_styles_match_status_tokens(cx: &mut gpui::TestAppContext) {
        for status in [
            None,
            Some(Color::Default),
            Some(Color::Accent),
            Some(Color::Success),
            Some(Color::Warning),
            Some(Color::Danger),
        ] {
            let (rendered, vcx) = render_in(cx, move |_, _| {
                let alert = Alert::new("Heads up").description("Details");
                match status {
                    Some(color) => alert.status(color),
                    None => alert,
                }
                .into_any_element()
            });
            let (expected_fg, muted) = vcx.read(|cx| {
                let role = status.unwrap_or(Color::Default);
                (role_foreground(role, cx), cx.colors().muted)
            });
            let title = rendered.text_style("alert-title");
            assert_eq!(title.font_size, gpui::AbsoluteLength::Pixels(px(14.)));
            assert_eq!(
                title.line_height,
                gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(24.)))
            );
            assert_eq!(title.font_weight, gpui::FontWeight::MEDIUM);
            assert!(crate::test_probe::same_hsla(title.color, expected_fg));

            let desc = rendered.text_style("alert-description");
            assert_eq!(desc.font_size, gpui::AbsoluteLength::Pixels(px(14.)));
            assert_eq!(
                desc.line_height,
                gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(20.)))
            );
            assert!(crate::test_probe::same_hsla(desc.color, muted));
        }
    }
}

crate::util::impl_component_styled!(Alert);
