//! Utilities gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

/// The tagged photos are remote. Keep the offline alt text inside the
/// responsive image slot, including at the 640px breakpoint.
#[derive(gpui::IntoElement)]
struct ShadowCardArt(gpui::ElementId);

impl RenderOnce for ShadowCardArt {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let size = if window.viewport_size().width < px(640.) {
            64.
        } else {
            80.
        };
        h::a11y::static_text(self.0, "Lorem Card", cx)
            .size(px(size))
            .flex_none()
            .text_size(px(16.))
            .line_height(px(24.))
    }
}

impl Gallery {
    // Utilities
    // -----------------------------------------------------------------------

    pub fn page_scroll_shadow(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let column = || gpui::div().w_full().max_w(px(384.)).flex().flex_col();
        let paragraphs = |id: &'static str, inset, cx: &gpui::App| {
            let text = concat!(
                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Nullam pulvinar risus non ",
                "risus hendrerit venenatis. Pellentesque sit amet hendrerit risus, sed porttitor quam. ",
                "Morbi accumsan cursus enim, sed ultricies sapien.",
            );
            gpui::div()
                .flex()
                .flex_col()
                .flex_none()
                .gap(px(16.))
                .px(px(16.))
                .py(px(inset))
                .font_family(crate::app::BODY_FONT)
                .text_size(px(16.))
                .line_height(px(24.))
                .children((0..10usize).map(|i| h::a11y::static_text((id, i), text, cx).flex_none()))
        };
        let cards = |id: &'static str, cx: &gpui::App| {
            gpui::div()
                .flex()
                .flex_none()
                .gap(px(16.))
                .p(px(16.))
                .children((0..10).map(|i| {
                    let caption = |part, text| {
                        h::a11y::static_text(el_id(format!("ss-{id}-{i}-{part}")), text, cx)
                    };
                    h::Card::new()
                        .variant(h::CardVariant::Transparent)
                        .sx(|el| el.flex_row().flex_none().w(px(200.)).p(px(4.)).gap(px(12.)))
                        .child(ShadowCardArt(el_id(format!("ss-{id}-{i}-art"))))
                        .child(
                            gpui::div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .whitespace_normal()
                                .justify_center()
                                .gap(px(4.))
                                .child(
                                    h::CardTitle::new()
                                        .sx(|el| el.text_size(px(14.)))
                                        .child(caption("title", "Bridging the Future")),
                                )
                                .child(
                                    h::CardDescription::new()
                                        .sx(|el| el.text_size(px(12.)))
                                        .child(caption("date", "Today, 6:30 PM")),
                                ),
                        )
                }))
        };
        let lines: Vec<AnyElement> = (1..=20)
            .map(|i| {
                gpui::div()
                    .py(px(4.))
                    .child(format!("Row {i}"))
                    .into_any_element()
            })
            .collect();
        component_doc_page!(
            "Scroll Shadow",
            crate::pages::Page::ScrollShadow.description(),
            crate::pages::Page::ScrollShadow.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body("ss-usage", column()
                        .child(h::ScrollShadow::new("ss-usage").max_h(px(240.))
                            .child(paragraphs("usage", 16., cx)))
                        .into_any_element(), cx),
                ),
                (
                    "Orientation",
                    specimen_body("ss-orientation", {
                        let surface = cx.colors().surface.background;
                        let radius = cx.layout().capped(cx.layout().radius_3xl());
                        let card = || h::Card::new().sx(|el| el.w_full().p(px(0.)));
                        let group = |title| gpui::div().flex().flex_col().gap(px(8.))
                            .child(h::a11y::static_text(title, title, cx).font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_size(px(14.)).line_height(px(20.)));
                        column().gap(px(32.))
                            .child(group("Vertical").child(card().child(
                                h::ScrollShadow::new("ss-or-v").max_h(px(240.)).fade_color(surface).sx(|el| el.rounded(radius))
                                    .child(paragraphs("vertical", 16., cx)))))
                            .child(group("Horizontal").child(card().child(
                                h::ScrollShadow::new("ss-or-h").orientation(Orientation::Horizontal)
                                    .fade_color(surface).sx(|el| el.rounded(radius)).child(cards("orientation", cx)))))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Shadow Size",
                    specimen_body("ss-size", column()
                        .child(h::ScrollShadow::new("ss-size-lg").size(px(80.)).max_h(px(240.))
                            .child(paragraphs("size", 16., cx)))
                        .into_any_element(), cx),
                ),
                (
                    "With Card",
                    specimen_body("ss-card", h::Card::new().sx(|el| el.w_full().max_w(px(400.)))
                        .child(h::CardHeader::new()
                            .child(h::CardTitle::new().child(h::a11y::static_text("ss-terms", "Terms and Conditions", cx)))
                            .child(h::CardDescription::new().child(h::a11y::static_text("ss-review", "Please review before proceeding", cx))))
                        .child(h::CardContent::new().child(
                            h::ScrollShadow::new("ss-card").max_h(px(300.)).size(px(80.))
                                .fade_color(cx.colors().surface.background)
                                .child(paragraphs("terms", 0., cx))))
                        .child(h::CardFooter::new().sx(|el| el.mt(px(16.)).gap(px(8.)))
                            .child(h::Button::new("ss-cancel").label("Cancel").variant(Variant::Secondary)
                                .sx(|el| el.flex_1()))
                            .child(h::Button::new("ss-accept").label("Accept").sx(|el| el.flex_1())))
                        .into_any_element(), cx),
                ),
                (
                    "Hide Scroll Bar",
                    specimen_body("ss-hide", column()
                        .child(h::ScrollShadow::new("ss-no-bar").hide_scroll_bar(true).max_h(px(240.))
                            .child(paragraphs("hidden", 16., cx)))
                        .into_any_element(), cx),
                ),
                (
                    "Visibility Change",
                    specimen_body("ss-visibility", {
                        let group = |axis, key: &'static str| {
                            let value = self.demo_text_value(key);
                            let edge = if value.is_empty() { "none" } else { &value };
                            gpui::div().flex().flex_col().gap(px(8.))
                                .child(h::a11y::static_text(key, format!("{axis} Shadow State: {edge}"), cx)
                                    .bg(cx.colors().default.color).p(px(16.)).rounded(px(4.))
                                    .text_size(px(14.)).line_height(px(20.)).font_weight(gpui::FontWeight::SEMIBOLD))
                                .child(h::ScrollShadow::new(el_id(format!("{key}-scroll")))
                                    .orientation(if axis == "Vertical" { Orientation::Vertical } else { Orientation::Horizontal })
                                    .on_visibility_change(cx.listener(move |this, edge: &h::ScrollShadowVisibility, _, cx| {
                                        this.set_demo_text_value(key, format!("{edge:?}").to_ascii_lowercase());
                                        cx.notify();
                                    }))
                                    .child(if axis == "Vertical" {
                                        paragraphs("visibility", 16., cx).into_any_element()
                                    } else {
                                        cards("visibility", cx).into_any_element()
                                    }))
                        };
                        column().gap(px(32.)).child(group("Vertical", "ss-vis-v"))
                            .child(group("Horizontal", "ss-vis-h")).into_any_element()
                    }, cx),
                ),
                (
                    "Custom Styles",
                    specimen_body("ss-custom", {
                        let entries = [
                            "Reviewed quarterly goals with the design team.",
                            "Shipped dark mode tokens to production.",
                            "Merged accessibility fixes for form fields.",
                            "Published updated component documentation.",
                            "Scheduled performance audit for next sprint.",
                            "Added scroll shadow demos to the docs site.",
                        ];
                        let (top, bottom, ink) = if cx.is_dark_theme() {
                            (gpui::rgba(0x171717cc), gpui::rgb(0x171717), gpui::rgb(0xa1a1a1))
                        } else {
                            (gpui::rgba(0xfafafae6), gpui::rgb(0xffffff), gpui::rgb(0x525252))
                        };
                        column().child(h::ScrollShadow::new("ss-custom-styles").max_h(px(190.)).size(px(48.))
                            .hide_scroll_bar(true).fade_color(bottom)
                            .sx(|el| el.rounded(px(12.)).border_1().border_color(cx.colors().border.alpha(0.8))
                                .overflow_hidden().bg(gpui::linear_gradient(180.,
                                    gpui::linear_color_stop(top, 0.), gpui::linear_color_stop(bottom, 1.))))
                            .child(gpui::div().flex().flex_col().flex_none().gap(px(12.)).p(px(16.))
                                .text_size(px(14.)).line_height(px(22.75)).text_color(ink)
                                .children(entries.into_iter().enumerate().map(|(i, entry)| {
                                    h::a11y::static_text(("ss-entry", i), entry, cx)
                                })))).into_any_element()
                    }, cx),
                ),
                (
                    "Fixed Visibility",
                    specimen_body("ss-fixed", column().gap(px(16.)).children([
                        ("ss-vis-both", "Both edges, always", h::ScrollShadowVisibility::Both),
                        ("ss-vis-top", "Top only", h::ScrollShadowVisibility::Top),
                    ].map(|(key, title, visibility)| {
                        gpui::div().flex().flex_col().gap(px(8.))
                            .child(h::a11y::static_text(title, title, cx).text_size(px(12.))
                                .line_height(px(16.)).text_color(cx.colors().muted))
                            .child(h::ScrollShadow::new(key).visibility(visibility)
                                .max_h(px(120.)).child(paragraphs(key, 16., cx)))
                    })).into_any_element(), cx),
                ),
                (
                    "Vertical",
                    col(vec![h::ScrollShadow::new("ss-main")
                        .max_h(px(200.))
                        .children(lines)
                        .into_any_element()]),
                ),
                (
                    "Horizontal",
                    "Scroll sideways to reveal more cards. Vertical wheel input continues to the page.",
                    col(vec![h::ScrollShadow::new("ss-h")
                        .orientation(Orientation::Horizontal)
                        .max_w(px(520.))
                        .size(px(56.))
                        .children((1..=14).map(|i| {
                            gpui::div()
                                .flex_shrink_0()
                                .px(px(16.))
                                .py(px(10.))
                                .rounded(px(10.))
                                .bg(cx.colors().surface_secondary)
                                .child(format!("Card {i}"))
                                .into_any_element()
                        }))
                        .into_any_element()]),
                ),
                (
                    "Shadows disabled",
                    col(vec![h::ScrollShadow::new("ss-off")
                        .max_h(px(140.))
                        .is_enabled(false)
                        .children((1..=10).map(|i| {
                            gpui::div()
                                .py(px(4.))
                                .child(format!("Row {i}"))
                                .into_any_element()
                        }))
                        .into_any_element()]),
                ),
            ],
            cx,
        )
    }
}
