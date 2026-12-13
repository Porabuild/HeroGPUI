//! Navigation gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

impl Gallery {
    // Navigation
    // -----------------------------------------------------------------------

    pub fn page_accordion(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let open = self.accordion_open.clone();
        let items = || {
            vec![
                h::AccordionItem::new("1", "What is HeroGPUI?")
                    .content(gpui::div().child("A native Rust component library for GPUI.")),
                h::AccordionItem::new("2", "Does it support dark mode?")
                    .content(gpui::div().child("Yes — every token has a light and dark value.")),
                h::AccordionItem::new("3", "Is it production ready?")
                    .subtitle("Short answer")
                    .content(
                        gpui::div().child("The component set is complete; the API is settling."),
                    ),
            ]
        };
        component_doc_page!(
            "Accordion",
            crate::pages::Page::Accordion.description(),
            crate::pages::Page::Accordion.import_line(),
            vec![
                // v3's Usage is six FAQ items in a `max-w-md` column, all
                // collapsed. v3 draws a muted leading icon inside each
                // trigger; AccordionItem has no trigger-content slot, so
                // the icons are the one piece that cannot be ported.
                (
                    "Usage",
                    "Titles, subtitles and body text keep their line heights when used inside larger text containers; opening and closing measures the body and animates height plus opacity over 200ms.",
                    specimen_body("acc-main", col(vec![gpui::div()
                        .w(px(448.))
                        .child(h::Accordion::new(vec![
                            h::AccordionItem::new(
                                "1",
                                "How do I place an order?",
                            )
                            .content(gpui::div().child(
                                "Browse our products, add items to your cart, and proceed to \
                                 checkout. You'll need to provide shipping and payment \
                                 information to complete your purchase.",
                            )),
                            h::AccordionItem::new(
                                "2",
                                "Can I modify or cancel my order?",
                            )
                            .content(gpui::div().child(
                                "Yes, you can modify or cancel your order before it's shipped. \
                                 Once your order is processed, you can't make changes.",
                            )),
                            h::AccordionItem::new(
                                "3",
                                "What payment methods do you accept?",
                            )
                            .content(gpui::div().child(
                                "We accept all major credit cards, including Visa, Mastercard, \
                                 and American Express.",
                            )),
                            h::AccordionItem::new("4", "How much does shipping cost?")
                                .content(gpui::div().child(
                                    "Shipping costs vary based on your location and the size of \
                                     your order. We offer free shipping for orders over $50.",
                                )),
                            h::AccordionItem::new(
                                "5",
                                "Do you ship internationally?",
                            )
                            .content(gpui::div().child(
                                "Yes, we ship to most countries. Please check our shipping rates \
                                 and policies for more information.",
                            )),
                            h::AccordionItem::new("6", "How do I request a refund?")
                                .content(gpui::div().child(
                                    "If you're not satisfied with your purchase, you can request a \
                                     refund within 30 days of purchase. Please contact our \
                                     customer support team for assistance.",
                                )),
                        ])
                        .id("acc-usage")
                        .into_any_element())
                        .into_any_element()]), cx),
                ),
                (
                    "Surface", "`radius(px)` rounds the `Surface` item card; the flush `Default` variant paints no card, so it is inert there.",
                    specimen_body("acc-surface", col(vec![h::Accordion::new(items())
                        .id("acc-surface")
                        .variant(h::AccordionVariant::Surface)
                        .radius(px(8.))
                        .expanded_keys(open.clone())
                        .on_toggle(cx.listener(|this, key: &SharedString, _, cx| {
                            toggle_key(&mut this.accordion_open, key);
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Without Separator",
                    specimen_body("acc-no-separator", col(vec![h::Accordion::new(items())
                        .id("acc-nosep")
                        .hide_separator(true)
                        .default_expanded("1")
                        .into_any_element()]), cx),
                ),
                (
                    "Multiple Expanded",
                    specimen_body("acc-multiple", col(vec![h::Accordion::new(items())
                        .id("acc-multi")
                        .allows_multiple_expanded(true)
                        .default_expanded_keys(
                            [SharedString::from("1"), SharedString::from("2")]
                                .into_iter()
                                .collect(),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Disabled State",
                    specimen_body("acc-disabled", col(vec![
                        spec_block(
                            "The whole group",
                            h::Accordion::new(items()).id("acc-dis").is_disabled(true),
                            cx,
                        ),
                        spec_block(
                            "One item",
                            h::Accordion::new(items())
                                .id("acc-dis-one")
                                .disabled_keys([SharedString::from("2")]),
                            cx,
                        ),
                    ]), cx),
                ),
                (
                    "Controlled",
                    specimen_body("acc-controlled", col(vec![
                        h::Accordion::new(items())
                            .id("acc-controlled")
                            .expanded_keys(open.clone())
                            .on_expanded_change(cx.listener(
                                |this, keys: &HashSet<SharedString>, _, cx| {
                                    this.accordion_open = keys.clone();
                                    cx.notify();
                                },
                            ))
                            .on_toggle(cx.listener(|this, key: &SharedString, _, cx| {
                                toggle_key(&mut this.accordion_open, key);
                                cx.notify();
                            }))
                            .into_any_element(),
                        para(&format!("{} expanded", open.len()), cx),
                    ]), cx),
                ),
                (
                    "Custom Indicator",
                    specimen_body("acc-custom-indicator", col(vec![h::Accordion::new(vec![
                        h::AccordionItem::new("shipping", "Shipping details")
                            .content(gpui::div().child("Free shipping on orders over $50."))
                            .indicator(|state, _, cx| {
                                gpui::svg()
                                    .size(px(16.))
                                    .path(if state.is_expanded {
                                        h::icons::MINUS
                                    } else {
                                        h::icons::PLUS
                                    })
                                    .text_color(cx.colors().muted)
                                    .into_any_element()
                            }),
                        h::AccordionItem::new("returns", "Returns policy")
                            .content(gpui::div().child("Returns are accepted within thirty days."))
                            .indicator(|state, _, cx| {
                                gpui::svg()
                                    .size(px(16.))
                                    .path(if state.is_expanded {
                                        h::icons::MINUS
                                    } else {
                                        h::icons::PLUS
                                    })
                                    .text_color(cx.colors().muted)
                                    .into_any_element()
                            }),
                    ])
                    .id("acc-indicator")
                    .default_expanded("shipping")
                    .into_any_element()]), cx),
                ),
                (
                    "FAQ Layout",
                    specimen_body("acc-faq", {
                        // Like Typography Scale, allow the line-end space to
                        // hang outside the column without widening the panel.
                        let text = cx.text_system();
                        let font = text.resolve_font(&gpui::font(crate::app::FONT_FAMILY));
                        let space = text.layout_width(font, px(14.), ' ');
                        let answer = |copy: &str| gpui::div().mr(-space).child(format!("{copy} "));
                        gpui::div().id("acc-faq-scroll").w_full()
                            .flex().flex_col().gap(px(24.)).max_h_full().overflow_y_scroll()
                            .child(gpui::div().flex().flex_col().flex_shrink_0().gap(px(4.)).pb(px(16.))
                                .child(gpui::div().text_size(px(24.)).line_height(px(32.))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .child("Frequently Asked Questions"))
                                .child(gpui::div().text_size(px(18.)).line_height(px(28.))
                                    .font_weight(gpui::FontWeight::MEDIUM).text_color(cx.colors().muted)
                                    .child("Everything you need to know about licensing and usage.")))
                            .child(gpui::div().flex().flex_col().flex_shrink_0().gap(px(8.))
                                .child(gpui::div().text_size(px(16.)).line_height(px(24.))
                                    .font_weight(gpui::FontWeight::MEDIUM).text_color(cx.colors().muted)
                                    .child("General"))
                                .child(h::Accordion::new(vec![
                                    h::AccordionItem::new("order", "How do I place an order?")
                                        .content(answer(
                                            "Browse our products, add items to your cart, and proceed to checkout. You'll need to provide shipping and payment information to complete your purchase.",
                                        )),
                                    h::AccordionItem::new("cancel", "Can I modify or cancel my order?")
                                        .content(answer(
                                            "Yes, you can modify or cancel your order before it's shipped. Once your order is processed, you can't make changes.",
                                        )),
                                ])
                                .id("acc-faq-general")
                                .variant(h::AccordionVariant::Surface)))
                            .child(gpui::div().flex().flex_col().flex_shrink_0().gap(px(8.))
                                .child(gpui::div().text_size(px(16.)).line_height(px(24.))
                                    .font_weight(gpui::FontWeight::MEDIUM).text_color(cx.colors().muted)
                                    .child("Licensing"))
                                .child(h::Accordion::new(vec![
                                    h::AccordionItem::new("purchase", "How do I purchase a license?")
                                        .content(answer(
                                            "You can purchase a license directly from our website. Select the license type that fits your needs and proceed to checkout.",
                                        )),
                                    h::AccordionItem::new("compare", "What is the difference between a standard and a pro license?")
                                        .content(answer(
                                            "A standard license is for personal use or small projects, while a pro license includes commercial use rights and priority support.",
                                        )),
                                ])
                                .id("acc-faq-licensing")
                                .variant(h::AccordionVariant::Surface)))
                            .child(gpui::div().flex().flex_col().flex_shrink_0().gap(px(8.))
                                .child(gpui::div().text_size(px(16.)).line_height(px(24.))
                                    .font_weight(gpui::FontWeight::MEDIUM).text_color(cx.colors().muted)
                                    .child("Support"))
                                .child(h::Accordion::new(vec![
                                    h::AccordionItem::new("support", "How do I get support?")
                                        .content(answer(
                                            "You can reach our support team through the contact form on our website, or email us directly at support@example.com.",
                                        )),
                                ])
                                .id("acc-faq-support")
                                .variant(h::AccordionVariant::Surface)))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Hover Colour",
                    "`hover_bg` names the fill a hovered, enabled, closed trigger takes; open rows do not hover.",
                    specimen_body("acc-hover", col(vec![h::Accordion::new(items())
                        .id("acc-hover")
                        .hover_bg(cx.colors().accent.soft())
                        .into_any_element()]), cx),
                ),
                (
                    "Default",
                    specimen_body("acc-default", col(vec![h::Accordion::new(items())
                        .id("acc-default")
                        .expanded_keys(open.clone())
                        .on_toggle(cx.listener(|this, key: &SharedString, _, cx| {
                            toggle_key(&mut this.accordion_open, key);
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Hidden separator",
                    specimen_body("acc-hidden-separator", col(vec![h::Accordion::new(items())
                        .id("acc-hidden-separator")
                        .hide_separator(true)
                        .expanded_keys(open)
                        .on_toggle(cx.listener(|this, key: &SharedString, _, cx| {
                            toggle_key(&mut this.accordion_open, key);
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_breadcrumbs(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let crumbs = || {
            vec![
                h::Crumb::new("Home").href("#"),
                h::Crumb::new("Components").href("#"),
                h::Crumb::new("Breadcrumbs"),
            ]
        };
        component_doc_page!(
            "Breadcrumbs",
            crate::pages::Page::Breadcrumbs.description(),
            crate::pages::Page::Breadcrumbs.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body(
                        "bc-main",
                        col(vec![
                            // v3's Usage crumbs: Home, Products, Electronics,
                            // then the inert current page.
                            h::Breadcrumbs::new(vec![
                                h::Crumb::new("Home").href("#"),
                                h::Crumb::new("Products").href("#"),
                                h::Crumb::new("Electronics").href("#"),
                                h::Crumb::new("Laptop"),
                            ])
                            .id("bc-usage")
                            .into_any_element(),
                        ]),
                        cx
                    ),
                ),
                (
                    "Navigation Levels",
                    specimen_body(
                        "bc-levels",
                        col(vec![
                            h::Breadcrumbs::new(vec![h::Crumb::new("Home").href("#")])
                                .id("bc-level-1")
                                .into_any_element(),
                            h::Breadcrumbs::new(vec![
                                h::Crumb::new("Home").href("#"),
                                h::Crumb::new("Library"),
                            ])
                            .id("bc-level-2")
                            .into_any_element(),
                            h::Breadcrumbs::new(vec![
                                h::Crumb::new("Home").href("#"),
                                h::Crumb::new("Library").href("#"),
                                h::Crumb::new("Data"),
                            ])
                            .id("bc-level-3")
                            .into_any_element(),
                        ]),
                        cx
                    ),
                ),
                (
                    "Disabled State",
                    specimen_body(
                        "bc-disabled",
                        col(vec![h::Breadcrumbs::new(vec![
                            h::Crumb::new("Home").href("#"),
                            h::Crumb::new("Archive").href("#"),
                            h::Crumb::new("2025"),
                        ])
                        .id("bc-disabled")
                        .is_disabled(true)
                        .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Custom Separator",
                    specimen_body(
                        "bc-custom-separator",
                        col(vec![h::Breadcrumbs::new(crumbs())
                            .id("bc-sep-custom")
                            .separator_render(|_| {
                                gpui::div()
                                    .text_size(px(12.))
                                    .child("→".to_owned())
                                    .into_any_element()
                            })
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Separators",
                    specimen_body(
                        "bc-separators",
                        col(vec![
                            h::Breadcrumbs::new(crumbs())
                                .id("bc-sep-slash")
                                .separator(h::BreadcrumbSeparator::Slash)
                                .into_any_element(),
                            h::Breadcrumbs::new(crumbs())
                                .id("bc-sep-chevron")
                                .separator(h::BreadcrumbSeparator::Chevron)
                                .into_any_element(),
                            h::Breadcrumbs::new(crumbs())
                                .id("bc-sep-dash")
                                .separator(h::BreadcrumbSeparator::Dash)
                                .into_any_element(),
                        ]),
                        cx
                    ),
                ),
            ],
            cx,
        )
    }

    pub fn page_disclosure(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let expanded = self.disclosure_expanded;
        let group = self.disclosure_group_expanded.clone();
        component_doc_page!(
            "Disclosure",
            crate::pages::Page::Disclosure.description(),
            crate::pages::Page::Disclosure.import_line(),
            vec![
                // v3's Usage is a controlled Disclosure (`isExpanded` +
                // `onExpandedChange`) titled "Preview HeroUI Native" whose
                // trigger is a secondary Button and whose body carries two
                // muted paragraphs and a primary App Store button. Ours
                // keeps the title-text trigger — AccordionItem-style
                // trigger composition does not exist — and has no QR or
                // Apple glyph asset, so the body ports v3's text and
                // button without the image.
                (
                    "Usage",
                    "The trigger reports its expanded state immediately. The panel animates height and opacity over 200ms and stays mounted until it finishes closing.",
                    specimen_body(
                        "dis-main",
                        gpui::div()
                            .w_full()
                            .max_w(px(448.))
                            .flex()
                            .justify_center()
                            .child(h::Disclosure::new(
                                "disclosure-usage",
                                "Preview HeroUI Native",
                            )
                            .sx(|el| el.w_full().min_w(px(0.)).text_center())
                            .is_expanded(self.disclosure_usage_expanded)
                            .on_expanded_change(cx.listener(|this, v: &bool, _, cx| {
                                this.disclosure_usage_expanded = *v;
                                cx.notify();
                            }))
                            .child(
                                gpui::div()
                                    .w_full()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(16.))
                                    .p(px(16.))
                                    .rounded(px(24.))
                                    .bg(cx.colors().surface.background)
                                    // v3's `shadow-panel` on the body.
                                    .shadow(cx.layout().surface_shadow.clone())
                                    .child(muted_para(
                                        "Scan this QR code with your camera app to preview the HeroUI native components.",
                                        cx,
                                    ))
                                    .child(muted_para(
                                        "Expo must be installed on your device.",
                                        cx,
                                    ))
                                    .child(h::Button::new("dis-app-store").label(
                                        "Download on App Store",
                                    ))
                                    .into_any_element(),
                            )
                            .into_any_element())
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Controlled",
                    specimen_body(
                        "dis-controlled",
                        col(vec![
                            h::DisclosureGroup::new("disclosure-controlled")
                                .item("returns", "Returns", gpui::div().child("Thirty days."))
                                .item("warranty", "Warranty", gpui::div().child("Two years."))
                                .expanded_keys(group.clone())
                                .on_expanded_change(cx.listener(
                                    |this, keys: &HashSet<SharedString>, _, cx| {
                                        this.disclosure_group_expanded = keys.clone();
                                        cx.notify();
                                    },
                                ))
                                .into_any_element(),
                            para(&format!("{} expanded", group.len()), cx),
                        ]),
                        cx
                    ),
                ),
                (
                    "Render Function",
                    "The body is built from the Disclosure's current expanded and disabled state.",
                    {
                        let render_expanded = self.demo_flag("disclosure-render", true);
                        specimen_body("dis-render-props", col(vec![h::Disclosure::new("disclosure-render", "Account details")
                            .is_expanded(render_expanded)
                            .on_expanded_change(cx.listener(
                                |this, value: &bool, _, cx| {
                                    this.set_demo_flag("disclosure-render", *value);
                                    cx.notify();
                                },
                            ))
                            .content(|state| {
                                gpui::div()
                                    .child(format!(
                                        "The render closure received is_expanded={} and is_disabled={}.",
                                        state.is_expanded, state.is_disabled
                                    ))
                                    .into_any_element()
                            })
                            .into_any_element()]), cx)
                    }
                ),
                (
                    "Single",
                    specimen_body(
                        "dis-single",
                        col(vec![h::Disclosure::new(
                            "disclosure-single",
                            "Shipping details"
                        )
                        .is_expanded(expanded)
                        .on_expanded_change(cx.listener(|this, v: &bool, _, cx| {
                            this.disclosure_expanded = *v;
                            cx.notify();
                        }))
                        .child(gpui::div().child("Ships in 2-4 business days."))
                        .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Group",
                    specimen_body(
                        "dis-group",
                        col(vec![h::DisclosureGroup::new("disclosure-group")
                            .item(
                                "item-1",
                                "Returns",
                                gpui::div().child("Free returns within 30 days."),
                            )
                            .item(
                                "item-2",
                                "Warranty",
                                gpui::div().child("Two years of coverage."),
                            )
                            .default_expanded_keys(["item-1"])
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Disabled Group",
                    specimen_body(
                        "dis-disabled",
                        col(vec![h::DisclosureGroup::new("disclosure-disabled-group")
                            .item("returns", "Returns", gpui::div().child("Thirty days."))
                            .item("warranty", "Warranty", gpui::div().child("Two years."))
                            .default_expanded_keys(["returns"])
                            .is_disabled(true)
                            .into_any_element()]),
                        cx
                    ),
                ),
            ],
            cx,
        )
    }

    pub fn page_link(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Link",
            crate::pages::Page::Link.description(),
            crate::pages::Page::Link.import_line(),
            vec![
                // v3: "Call to action" with the trailing `Link.Icon`.
                (
                    "Usage",
                    specimen_body("link-main", col(vec![h::Link::new("ln-usage")
                        .label("Call to action")
                        .href("#")
                        .icon(icon(h::icons::EXTERNAL_LINK, cx))
                        .into_any_element()]), cx),
                ),
                (
                    "Icon Placement",
                    specimen_body("link-icon-placement", col(vec![
                        h::Link::new("ln-icon-end")
                            .label("Icon at end (default)")
                            .icon(icon(h::icons::EXTERNAL_LINK, cx))
                            .href("#")
                            .into_any_element(),
                        h::Link::new("ln-icon-start")
                            .label("Icon at start")
                            .icon(icon(h::icons::EXTERNAL_LINK, cx))
                            .icon_first(true)
                            .href("#")
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Custom Icon",
                    specimen_body("link-custom-icon", col(vec![h::Link::new("ln-custom-icon")
                        .label("Open the docs")
                        .icon(icon(h::icons::ARROW_RIGHT, cx))
                        .href("#")
                        .into_any_element()]), cx),
                ),
                (
                    "Render Function", "The `render` closure hands the link's interactive state to a caller-built element. The root keeps the `href`, press, focus and disabled wiring, and the closure draws the content from the state alone.",
                    specimen_body("link-render-props", col(vec![
                        h::Link::new("ln-render")
                            .label("Call to action")
                            .href("#")
                            .render(|state| {
                                gpui::div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child("Call to action")
                                    .child(
                                        gpui::div()
                                            .text_size(px(12.))
                                            .opacity(0.6)
                                            .min_w(px(96.))
                                            .child(if state.is_hovered {
                                                "hovered"
                                            } else if state.is_pressed {
                                                "pressed"
                                            } else if state.is_focus_visible {
                                                "focus-visible"
                                            } else if state.is_focused {
                                                "focused"
                                            } else if state.is_disabled {
                                                "disabled"
                                            } else {
                                                "custom render"
                                            }),
                                    )
                                    .into_any_element()
                            })
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Text Decoration", "The pinned `.link` carries `no-underline decoration-[1.5px]`; hover recolours the decoration to `decoration-muted/50` and press to `decoration-muted`. The text colour itself never changes state; a different decoration is the caller's own styling on the element they own.",
                    specimen_body("link-decoration", col(vec![
                        h::Link::new("ln-decor")
                            .label("Underlined on hover")
                            .href("#")
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius(px)` replaces the root's default `rounded-xl`; the link paints no fill of its own, so this one carries an `sx` background to show the corner.",
                    specimen_body("link-styling", col(vec![h::Link::new("ln-styling")
                        .label("Hover to see the underline")
                        .href("#")
                        .radius(px(4.))
                        .sx(|el| el.bg(gpui::rgba(0x22c55e33)))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_pagination(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let page = self.pagination_page;
        component_doc_page!(
            "Pagination",
            crate::pages::Page::Pagination.description(),
            crate::pages::Page::Pagination.import_line(),
            vec![
                (
                    "Usage",
                    // v3's Usage labels the arrows: Previous is icon-then-text,
                    // Next is text-then-icon.
                    specimen_body("pagination-main", col(vec![{
                        let fg = cx.colors().foreground;
                        let nav_content = |icon_first: bool,
                                           path: &'static str,
                                           label: &'static str| {
                            let icon = gpui::svg()
                                .size(px(14.))
                                .path(path)
                                .text_color(fg)
                                .into_any_element();
                            let text = gpui::div().child(label).into_any_element();
                            let pair = if icon_first {
                                gpui::div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(icon)
                                    .child(text)
                            } else {
                                gpui::div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(text)
                                    .child(icon)
                            };
                            pair.into_any_element()
                        };
                        h::Pagination::new("pg-main", page, 3)
                            .previous_icon(nav_content(
                                true,
                                h::icons::CHEVRON_LEFT,
                                "Previous",
                            ))
                            .next_icon(nav_content(false, h::icons::CHEVRON_RIGHT, "Next"))
                            .on_change(cx.listener(|this, p: &usize, _, cx| {
                                this.pagination_page = *p;
                                cx.notify();
                            }))
                            .into_any_element()
                    }]), cx),
                ),
                (
                    "Sizes",
                    "Summary and link typography scale together and keep their line height in larger text containers.",
                    specimen_body("pagination-sizes", col(Size::ALL
                        .iter()
                        .map(|sz| {
                            h::Pagination::new(el_id(format!("pg-{sz:?}")), page, 8).size(*sz)
                                .summary(format!("Page {page} of 8"))
                        })
                        .els()), cx),
                ),
                (
                    "Disabled",
                    specimen_body("pagination-disabled", col(vec![h::Pagination::new("pg-disabled", page, 8)
                        .is_disabled(true)
                        .into_any_element()]), cx),
                ),
                (
                    "Simple (Previous / Next)",
                    specimen_body("pagination-simple", col(vec![row(vec![
                        h::Button::new("pg-prev")
                            .label("Previous")
                            .variant(Variant::Tertiary)
                            .is_disabled(page <= 1)
                            .on_press(cx.listener(|this, _, _, cx| {
                                this.pagination_page =
                                    this.pagination_page.saturating_sub(1).max(1);
                                cx.notify();
                            }))
                            .into_any_element(),
                        gpui::div()
                            .text_size(px(13.5))
                            .child(format!("Page {page} of 8"))
                            .into_any_element(),
                        h::Button::new("pg-next")
                            .label("Next")
                            .variant(Variant::Tertiary)
                            .is_disabled(page >= 8)
                            .on_press(cx.listener(|this, _, _, cx| {
                                this.pagination_page = (this.pagination_page + 1).min(8);
                                cx.notify();
                            }))
                            .into_any_element(),
                    ])]), cx),
                ),
                (
                    "Controlled",
                    specimen_body("pagination-controlled", col(vec![
                        h::Pagination::new("pg-controlled", page, 8)
                            .on_change(cx.listener(|this, p: &usize, _, cx| {
                                this.pagination_page = *p;
                                cx.notify();
                            }))
                            .into_any_element(),
                        para(&format!("Page {page}"), cx),
                    ]), cx),
                ),
                (
                    "With Ellipsis",
                    specimen_body("pagination-ellipsis", col(vec![h::Pagination::new("pg-ellipsis", page, 24)
                        .on_change(cx.listener(|this, p: &usize, _, cx| {
                            this.pagination_page = *p;
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "With Summary",
                    specimen_body("pagination-summary", col(vec![h::Pagination::new("pg-summary", page, 12)
                        .summary(format!(
                            "Showing {}-{} of 120 items",
                            (page.saturating_sub(1)) * 10 + 1,
                            (page * 10).min(120)
                        ))
                        .on_change(cx.listener(|this, p: &usize, _, cx| {
                            this.pagination_page = *p;
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Custom Icons", "`previous_icon` and `next_icon` replace the built-in chevrons on the composed previous and next parts.",
                    specimen_body("pagination-custom-icons", col(vec![
                        h::Pagination::new("pg-custom", page, 5)
                            .previous_icon(icon(h::icons::ARROW_LEFT, cx))
                            .next_icon(icon(h::icons::ARROW_RIGHT, cx))
                            .on_change(cx.listener(|this, p: &usize, _, cx| {
                                this.pagination_page = *p;
                                cx.notify();
                            }))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Hover Colour",
                    "`hover_bg` names the fill enabled links and nav buttons take while hovered or pressed; the per-size press scale is unchanged.",
                    specimen_body("pagination-hover", col(vec![h::Pagination::new("pg-hover-bg", page, 6)
                        .hover_bg(cx.colors().accent.soft_hover())
                        .on_change(cx.listener(|this, p: &usize, _, cx| {
                            this.pagination_page = *p;
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Disabled Links",
                    specimen_body("pagination-disabled-links", col(vec![h::Pagination::new("pg-disabled-links", page, 8)
                        .disabled_keys([0, 5, 9])
                        .on_change(cx.listener(|this, p: &usize, _, cx| {
                            this.pagination_page = *p;
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Render Props", "`link` receives each page number and `isActive`, so custom page content does not have to re-derive the current page.",
                    specimen_body("pagination-render-props", col(vec![
                        h::Pagination::new("pg-render-props", page, 5)
                            .link(|page, is_active| {
                                gpui::div()
                                    .child(if is_active {
                                        format!("[{page}]")
                                    } else {
                                        page.to_string()
                                    })
                                    .into_any_element()
                            })
                            .on_change(cx.listener(|this, p: &usize, _, cx| {
                                this.pagination_page = *p;
                                cx.notify();
                            }))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Without controls",
                    specimen_body("pagination-without-controls", col(vec![h::Pagination::new("pg-plain", page, 10)
                        .on_change(cx.listener(|this, p: &usize, _, cx| {
                            this.pagination_page = *p;
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_tabs(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let primary = self.tab_solid.clone();
        let secondary = self.tab_underline.clone();
        let items = || {
            vec![
                h::TabItem::new("home", "Home").content(gpui::div().child("The home panel.")),
                h::TabItem::new("music", "Music").content(gpui::div().child("The music panel.")),
                h::TabItem::new("videos", "Videos").content(gpui::div().child("The videos panel.")),
            ]
        };
        component_doc_page!(
            "Tabs",
            crate::pages::Page::Tabs.description(),
            crate::pages::Page::Tabs.import_line(),
            vec![
                (
                    "Usage",
                    "Tab labels use a 20px line height independently of surrounding text.",
                    // v3's `w-full max-w-md` frame and `pt-4` panels.
                    specimen_body("tabs-main", gpui::div()
                        .w_full()
                        .max_w(px(448.))
                        .child(h::Tabs::new(
                            "tabs-usage",
                            vec![
                                h::TabItem::new("overview", "Overview").content(
                                    gpui::div().child("View your project overview and recent activity."),
                                ),
                                h::TabItem::new("analytics", "Analytics").content(
                                    gpui::div().child("Track your metrics and analyze performance data."),
                                ),
                                h::TabItem::new("reports", "Reports").content(
                                    gpui::div().child("Generate and download detailed reports."),
                                ),
                            ],
                            "overview",
                        )
                        .aria_label("Options")
                        .full_width(true)
                        // The tagged panel has no data-orientation attribute,
                        // so the conditional mt-4 rule does not apply.
                        .panel_sx(|panel| panel.mt(px(0.)).pt(px(16.))
                            .font_family(crate::app::BODY_FONT).text_size(px(16.)).line_height(px(24.)))
                        .into_any_element())
                        .into_any_element(), cx),
                ),
                (
                    "Vertical",
                    specimen_body("tabs-vertical", col(vec![h::Tabs::new(
                        "tabs-vertical",
                        vec![
                            h::TabItem::new("account", "Account")
                                .content(gpui::div().child("Name, email and password.")),
                            h::TabItem::new("billing", "Billing")
                                .content(gpui::div().child("Cards and invoices.")),
                            h::TabItem::new("team", "Team")
                                .content(gpui::div().child("Members and roles.")),
                        ],
                        "account",
                    )
                    .aria_label("Vertical tabs")
                    .orientation(Orientation::Vertical)
                    .into_any_element()]), cx),
                ),
                (
                    "Overflow",
                    "More tabs than fit scroll along their axis. Wheel input from the other axis continues to the page.",
                    specimen_body("tabs-overflow", col(vec![
                        para("Horizontal", cx),
                        // The list only overflows inside a bounded box, which is
                        // how v3's own example frames it.
                        gpui::div()
                            .w(px(420.))
                            .child(h::Tabs::new(
                                "tabs-overflow",
                                (1..=12)
                                    .map(|n| {
                                        h::TabItem::new(
                                            SharedString::from(format!("t{n}")),
                                            SharedString::from(format!("Section {n}")),
                                        )
                                        .content(gpui::div().child(format!("Content {n}")))
                                    })
                                    .collect(),
                                "t1",
                            ).aria_label("Overflow options"))
                            .into_any_element(),
                        para("Vertical", cx),
                        gpui::div()
                            .h(px(200.))
                            .child(
                                h::Tabs::new(
                                    "tabs-overflow-vertical",
                                    (1..=8)
                                        .map(|n| {
                                            h::TabItem::new(
                                                SharedString::from(format!("v{n}")),
                                                SharedString::from(format!("Section {n}")),
                                            )
                                            .content(gpui::div().child(format!("Content {n}")))
                                        })
                                        .collect(),
                                    "v1",
                                )
                                .aria_label("Vertical overflow options")
                                .orientation(Orientation::Vertical),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Disabled Tab",
                    specimen_body("tabs-disabled", col(vec![h::Tabs::new(
                        "tabs-disabled",
                        vec![
                            h::TabItem::new("open", "Open")
                                .content(gpui::div().child("Open items.")),
                            // v3: `<Tabs.Tab isDisabled>` on a single tab; the
                            // selected "open" tab stays live.
                            h::TabItem::new("closed", "Closed")
                                .is_disabled(true)
                                .content(gpui::div().child("Closed items.")),
                        ],
                        "open",
                    )
                    .aria_label("Status")
                    .into_any_element()]), cx),
                ),
                (
                    "With Separator",
                    specimen_body("tabs-separator", col(vec![h::Tabs::new(
                        "tabs-separator",
                        vec![
                            h::TabItem::new("one", "One").content(gpui::div().child("First.")),
                            // v3: `<Tabs.Separator />` inside every tab but
                            // the first.
                            h::TabItem::new("two", "Two")
                                .separator()
                                .content(gpui::div().child("Second.")),
                            h::TabItem::new("three", "Three")
                                .separator()
                                .content(gpui::div().child("Third.")),
                        ],
                        "one",
                    )
                    .aria_label("Options")
                    .into_any_element(),]), cx),
                ),
                (
                    "Secondary Variant",
                    specimen_body("tabs-secondary", col(vec![h::Tabs::new(
                        "tabs-secondary",
                        items(),
                        secondary.clone(),
                    )
                    .aria_label("Media")
                    .selected_key(secondary)
                    .variant(h::TabsVariant::Secondary)
                    .on_selection_change(cx.listener(|this, key: &SharedString, _, cx| {
                        this.tab_underline = key.clone();
                        cx.notify();
                    }))
                    .into_any_element()]), cx),
                ),
                (
                    "Secondary Variant Vertical",
                    specimen_body("tabs-secondary-vertical", col(vec![h::Tabs::new(
                        "tabs-secondary-vertical",
                        items(),
                        "home",
                    )
                    .aria_label("Vertical tabs")
                    .variant(h::TabsVariant::Secondary)
                    .orientation(Orientation::Vertical)
                    .into_any_element()]), cx),
                ),
                (
                    "Alignment",
                    "Align content inside each tab to Start, Center (the default), or End. Selection and the indicator keep the same geometry.",
                    specimen_body("tabs-alignment", col(h::TabsVariant::ALL.into_iter().map(|variant| {
                        row(h::TabsAlign::ALL.into_iter().map(|align| {
                            spec(
                                &format!("{} / {}", variant.label(), align.label()),
                                h::Tabs::new(
                                    format!("tabs-align-{variant:?}-{align:?}"),
                                    vec![
                                        h::TabItem::new("general", "General"),
                                        h::TabItem::new("billing", "Subscription & Billing"),
                                        h::TabItem::new("privacy", "Privacy"),
                                    ],
                                    "general",
                                )
                                .aria_label("Settings")
                                .variant(variant)
                                .orientation(Orientation::Vertical)
                                .align(align)
                                .sx(|el| el.h(px(116.))),
                                cx,
                            )
                        }).collect())
                    }).collect()), cx),
                ),
                (
                    "Label Size",
                    "`text_size` replaces the tab labels' size step; a 12/14/16px size takes v3's 16/20/24 leading. Each tab keeps its fixed height and padding.",
                    specimen_body("tabs-label-size", col(vec![h::Tabs::new(
                        "tabs-label-size",
                        vec![
                            h::TabItem::new("a", "Account")
                                .content(gpui::div().child("12px labels.")),
                            h::TabItem::new("b", "Billing")
                                .content(gpui::div().child("12px labels.")),
                        ],
                        "a",
                    )
                    .aria_label("Account settings")
                    .text_size(px(12.))
                    .into_any_element()]), cx),
                ),
                (
                    "Sizes",
                    "`size` is additive, not a v3 prop: `Md` is the pinned 32px box with 16px padding and a 14px label; `Sm` is 28/12/12 with 16px leading. The secondary underline keeps its thickness.",
                    specimen_body("tabs-sizes", col(vec![
                        h::Tabs::new(
                            "tabs-size-sm",
                            vec![
                                h::TabItem::new("a", "Account")
                                    .content(gpui::div().child("Small step.")),
                                h::TabItem::new("b", "Billing")
                                    .content(gpui::div().child("Small step.")),
                            ],
                            "a",
                        )
                        .aria_label("Small account tabs")
                        .size(h::TabsSize::Sm)
                        .into_any_element(),
                        h::Tabs::new(
                            "tabs-size-md",
                            vec![
                                h::TabItem::new("a", "Account")
                                    .content(gpui::div().child("Medium step.")),
                                h::TabItem::new("b", "Billing")
                                    .content(gpui::div().child("Medium step.")),
                            ],
                            "a",
                        )
                        .aria_label("Medium account tabs")
                        .size(h::TabsSize::Md)
                        .into_any_element(),
                    ]), cx),
                ),
                (
                    "Vertical Tab Width",
                    "`vertical_tab_min_width` replaces the 80px floor every tab of a vertical list keeps; a tab's own `width` still wins over it.",
                    specimen_body("tabs-vertical-min-width", col(vec![h::Tabs::new(
                        "tabs-vertical-min-width",
                        vec![
                            h::TabItem::new("a", "A").content(gpui::div().child("A 48px rail.")),
                            h::TabItem::new("b", "B").content(gpui::div().child("Second pane.")),
                            h::TabItem::new("c", "C").content(gpui::div().child("Third pane.")),
                        ],
                        "a",
                    )
                    .aria_label("Pages")
                    .orientation(Orientation::Vertical)
                    .vertical_tab_min_width(px(48.))
                    .into_any_element()]), cx),
                ),
                (
                    "Wrapping Labels",
                    "Labels wrap within each tab. The default 32px height fits one line. Use TabItem::height to give multiple lines enough room in either orientation.",
                    specimen_body("tabs-wrapping", col(vec![
                        h::Tabs::new(
                            "tabs-wrapping",
                            vec![
                                h::TabItem::new(
                                    "profile",
                                    "Account security",
                                )
                                .height(px(52.))
                                .padding_x(px(8.))
                                .content(gpui::div().child("Security settings.")),
                                h::TabItem::new(
                                    "notifications",
                                    "Email settings",
                                )
                                .height(px(52.))
                                .padding_x(px(8.))
                                .content(gpui::div().child("Notification settings.")),
                                h::TabItem::new("billing", "Billing history")
                                    .height(px(52.))
                                    .padding_x(px(8.))
                                    .content(gpui::div().child("Billing settings.")),
                            ],
                            "profile",
                        )
                        .aria_label("Account settings")
                        .full_width(true)
                        .sx(|el| el.w(px(320.)))
                        .into_any_element(),
                        gpui::div()
                            .w(px(320.))
                            .h(px(180.))
                            .child(
                                h::Tabs::new(
                                    "tabs-vertical-wrapping",
                                    vec![
                                        h::TabItem::new(
                                            "profile",
                                            "Account security settings",
                                        )
                                        .width(px(136.))
                                        .height(px(68.))
                                        .content(gpui::div().child("Security settings.")),
                                        h::TabItem::new("billing", "Billing history")
                                            .width(px(136.))
                                            .height(px(68.))
                                            .content(gpui::div().child("Billing settings.")),
                                    ],
                                    "profile",
                                )
                                .aria_label("Vertical account settings")
                                .orientation(Orientation::Vertical)
                                .into_any_element(),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Full Width",
                    "v3 stretches a tab list with `<Tabs.List className=\"w-full\">` and `<Tabs.Trigger className=\"flex-1\">`; `full_width(true)` is that pair.",
                    specimen_body("tabs-full-width", col(vec![gpui::div()
                        .w(px(420.))
                        .child(
                            h::Tabs::new(
                                "tabs-full-width",
                                vec![
                                    h::TabItem::new("all", "All")
                                        .content(gpui::div().child("Everything.")),
                                    h::TabItem::new("unread", "Unread")
                                        .content(gpui::div().child("Only unread.")),
                                    h::TabItem::new("archived", "Archived")
                                        .content(gpui::div().child("Put away.")),
                                ],
                                "all",
                            )
                            .aria_label("Messages")
                            .full_width(true),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Icon-Only Segmented Control",
                    "The capture-toolbar shape: `trigger` renders an element instead of the label text — `label` stays the accessible name — and `radius`, `list_bg`, `indicator_bg` and `indicator_shadow` restyle the tray and its pill. The icon carries no accessible name of its own and svg does not inherit the tab's text colour, so it is set explicitly.",
                    specimen_body("tabs-icon-segmented", col(vec![h::Tabs::new(
                        "tabs-icon-segmented",
                        vec![
                            h::TabItem::new("light", "Light").trigger(
                                gpui::svg()
                                    .size(px(16.))
                                    .path(h::icons::SUN)
                                    .text_color(cx.colors().foreground),
                            ),
                            h::TabItem::new("dark", "Dark").trigger(
                                gpui::svg()
                                    .size(px(16.))
                                    .path(h::icons::MOON)
                                    .text_color(cx.colors().foreground),
                            ),
                            h::TabItem::new("system", "System").trigger(
                                gpui::svg()
                                    .size(px(16.))
                                    .path(h::icons::GEAR)
                                    .text_color(cx.colors().foreground),
                            ),
                        ],
                        "light",
                    )
                    .aria_label("Appearance")
                    .radius(px(24.))
                    .list_bg(cx.colors().muted.alpha(0.10))
                    .indicator_bg(cx.colors().muted.alpha(0.25))
                    .indicator_shadow(false)
                    .into_any_element()]), cx),
                ),
                (
                    "Icon-Only Toolbar Segments",
                    "The fixed-box toolbar shape: `width`, `height` and `padding_x` fix every icon segment at 32px with no side padding — v3 spells that `TabsTrigger className=\"size-8 p-0\"` — while `list_padding(0)` removes the primary tray's inset the way `Tabs.List className=\"p-0\"` does, and `hover_fill(false)` drops the unselected-tab wash so the pointer only changes the label colour, not the fill.",
                    specimen_body("tabs-icon-toolbar", col(vec![h::Tabs::new(
                        "tabs-icon-toolbar",
                        vec![
                            h::TabItem::new("preview", "Preview")
                                .width(px(32.))
                                .height(px(32.))
                                .padding_x(px(0.))
                                .trigger(
                                    gpui::svg()
                                        .size(px(16.))
                                        .path(h::icons::EYE)
                                        .text_color(cx.colors().foreground),
                                ),
                            h::TabItem::new("duplicate", "Duplicate")
                                .width(px(32.))
                                .height(px(32.))
                                .padding_x(px(0.))
                                .trigger(
                                    gpui::svg()
                                        .size(px(16.))
                                        .path(h::icons::COPY)
                                        .text_color(cx.colors().foreground),
                                ),
                            h::TabItem::new("discard", "Discard")
                                .width(px(32.))
                                .height(px(32.))
                                .padding_x(px(0.))
                                .trigger(
                                    gpui::svg()
                                        .size(px(16.))
                                        .path(h::icons::TRASH)
                                        .text_color(cx.colors().foreground),
                                ),
                        ],
                        "preview",
                    )
                    .aria_label("Document actions")
                    .list_padding(px(0.))
                    .hover_fill(false)
                    .into_any_element()]), cx),
                ),
                (
                    "Primary",
                    specimen_body("tabs-primary", col(vec![h::Tabs::new("tabs-primary", items(), primary.clone())
                        .aria_label("Media")
                        .selected_key(primary)
                        .on_selection_change(cx.listener(|this, key: &SharedString, _, cx| {
                            this.tab_solid = key.clone();
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Sidebar", "HeroGPUI extension, not a HeroUI v3 example: `Sidebar` is an application sidebar with a header, groups of menu items (icon, label, badge) and a footer. The menu is one tab stop: Up and Down move over the items and the Projects heading (skipping the disabled Archive), Right and Left expand and collapse a group, Enter selects. The footer button collapses it to icons, each named by a tooltip.",
                    specimen_body("tabs-sidebar", col(vec![
                        gpui::div()
                            .h(px(420.))
                            .w(px(560.))
                            .flex()
                            .rounded(px(12.))
                            .border_1()
                            .border_color(cx.colors().border)
                            .overflow_hidden()
                            .child(
                                h::Sidebar::new(
                                    "tabs-sidebar-nav",
                                    vec![
                                        h::SidebarGroup::new("main").items(vec![
                                            h::SidebarItem::new("home", "Home").icon(h::IconName::House),
                                            h::SidebarItem::new("inbox", "Inbox").icon(h::IconName::Inbox).badge("12"),
                                            h::SidebarItem::new("calendar", "Calendar").icon(h::IconName::Calendar),
                                            h::SidebarItem::new("archive", "Archive").icon(h::IconName::Archive).is_disabled(true),
                                        ]),
                                        h::SidebarGroup::new("projects")
                                            .label("Projects")
                                            .is_collapsible(true)
                                            .items(vec![
                                                h::SidebarItem::new("website", "Website").icon(h::IconName::Globe),
                                                h::SidebarItem::new("dashboard", "Dashboard").icon(h::IconName::LayoutDashboard),
                                            ]),
                                        h::SidebarGroup::new("account").label("Account").items(vec![
                                            h::SidebarItem::new("team", "Team").icon(h::IconName::Users),
                                            h::SidebarItem::new("settings", "Settings").icon(h::IconName::Settings),
                                        ]),
                                    ],
                                )
                                .width(px(220.))
                                .header(
                                    gpui::div()
                                        .px(px(8.))
                                        .py(px(4.))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .whitespace_nowrap()
                                        .child(if self.sidebar_collapsed { "A" } else { "Acme Inc." }),
                                )
                                .active_key(Some(self.sidebar_active.clone()))
                                .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                                    this.sidebar_active = key.clone();
                                    cx.notify();
                                }))
                                .is_collapsed(self.sidebar_collapsed)
                                .on_collapsed_change(cx.listener(|this, collapsed: &bool, _, cx| {
                                    this.sidebar_collapsed = *collapsed;
                                    cx.notify();
                                })),
                            )
                            .child(
                                gpui::div()
                                    .flex_1()
                                    .p(px(20.))
                                    .text_color(cx.colors().muted)
                                    .child(format!("Page: {}", self.sidebar_active)),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}
