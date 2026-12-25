//! Navigation gallery pages.

use super::*;

fn accordion_column() -> gpui::Div {
    gpui::div().flex().flex_col().w(px(448.)).max_w_full()
}

fn order_questions(id: &'static str, hide_separator: bool) -> h::Accordion {
    let mut items = vec![
        h::AccordionItem::new("1", "How do I place an order?").content(gpui::div().child(
            "Browse our products, add items to your cart, and proceed to \
                                 checkout. You'll need to provide shipping and payment \
                                 information to complete your purchase.",
        )),
        h::AccordionItem::new("2", "Can I modify or cancel my order?").content(gpui::div().child(
            "Yes, you can modify or cancel your order before it's shipped. \
                                 Once your order is processed, you can't make changes.",
        )),
        h::AccordionItem::new("3", "What payment methods do you accept?").content(
            gpui::div().child(
                "We accept all major credit cards, including Visa, Mastercard, \
                                 and American Express.",
            ),
        ),
        h::AccordionItem::new("4", "How much does shipping cost?").content(gpui::div().child(
            "Shipping costs vary based on your location and the size of \
                                     your order. We offer free shipping for orders over $50.",
        )),
        h::AccordionItem::new("5", "Do you ship internationally?").content(gpui::div().child(
            "Yes, we ship to most countries. Please check our shipping rates \
                                 and policies for more information.",
        )),
        h::AccordionItem::new("6", "How do I request a refund?").content(gpui::div().child(
            "If you're not satisfied with your purchase, you can request a \
                                     refund within 30 days of purchase. Please contact our \
                                     customer support team for assistance.",
        )),
    ];
    if hide_separator {
        items.truncate(3);
    }
    h::Accordion::new(items)
        .id(id)
        .hide_separator(hide_separator)
        .indicator_icon(|_, _| "herogpui/icons/accordion-chevron-down.svg".into())
        .trigger_content(|item, _, _, cx| {
            let path = match item.key.as_ref() {
                "1" => "herogpui/icons/accordion-shopping-bag.svg",
                "2" => "herogpui/icons/accordion-receipt.svg",
                "3" => "herogpui/icons/accordion-credit-card.svg",
                "4" => "herogpui/icons/accordion-box.svg",
                "5" => "herogpui/icons/accordion-planet-earth.svg",
                _ => "herogpui/icons/accordion-arrows-rotate-left.svg",
            };
            gpui::div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    gpui::svg()
                        .path(path)
                        .size(px(16.))
                        .flex_shrink_0()
                        .text_color(cx.colors().muted),
                )
                .child(gpui::div().min_w(px(0.)).child(item.title.clone()))
                .into_any_element()
        })
}

fn guide_items() -> Vec<h::AccordionItem> {
    vec![
        h::AccordionItem::new("getting-started", "Getting Started").content(gpui::div().child(
            "Learn the basics of HeroUI and how to integrate it into your React project. This section covers installation, setup, and your first component.")),
        h::AccordionItem::new("core-concepts", "Core Concepts").content(gpui::div().child(
            "Understand the fundamental concepts behind HeroUI, including the compound component pattern, styling with Tailwind CSS, and accessibility features.")),
        h::AccordionItem::new("advanced-usage", "Advanced Usage").content(gpui::div().child(
            "Explore advanced features like custom variants, theme customization, and integration with other libraries in your React ecosystem.")),
    ]
}

fn controlled_accordion(open: &HashSet<SharedString>, cx: &mut Context<'_, Gallery>) -> AnyElement {
    let items = guide_items();
    let current = items.iter().position(|item| open.contains(&item.key));
    let caption = current.map_or_else(|| SharedString::from("none"), |i| items[i].key.clone());
    let index = current.unwrap_or(0);
    let mut buttons = gpui::div().flex().gap(px(8.));
    for (label, icon, target) in [
        (
            "Previous item",
            "herogpui/icons/accordion-chevron-up.svg",
            index.checked_sub(1),
        ),
        (
            "Next item",
            "herogpui/icons/accordion-chevron-down.svg",
            Some(index + 1),
        ),
    ] {
        let key = target
            .and_then(|i| items.get(i))
            .map(|item| item.key.clone());
        buttons = buttons.child(
            h::Button::new(label)
                .size(Size::Sm)
                .variant(Variant::Secondary)
                .aria_label(label)
                .is_icon_only(true)
                .is_disabled(key.is_none())
                .child(
                    gpui::svg()
                        .path(icon)
                        .size(px(16.))
                        .text_color(cx.colors().accent.color),
                )
                .on_press(cx.listener(move |gallery, _, _, cx| {
                    if let Some(key) = &key {
                        gallery.accordion_open = HashSet::from([key.clone()]);
                        cx.notify();
                    }
                })),
        );
    }
    accordion_column()
        .gap(px(16.))
        .child(
            gpui::div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    gpui::div()
                        .flex()
                        .gap(px(4.))
                        .items_center()
                        .text_color(cx.colors().muted)
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .child("Expanded:")
                        .child(
                            gpui::div()
                                .font_weight(gpui::FontWeight::BOLD)
                                .child(caption),
                        ),
                )
                .child(buttons),
        )
        .child(
            h::Accordion::new(items)
                .id("acc-controlled")
                .expanded_keys(open.clone())
                .on_expanded_change(cx.listener(|gallery, keys: &HashSet<SharedString>, _, cx| {
                    gallery.accordion_open = keys.clone();
                    cx.notify();
                })),
        )
        .into_any_element()
}

fn disabled_accordions(cx: &gpui::App) -> AnyElement {
    let group = |title: &'static str, list: h::Accordion| {
        accordion_column()
            .gap(px(8.))
            .child(
                gpui::div()
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .text_color(cx.colors().muted)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(title),
            )
            .child(list)
    };
    accordion_column()
        .gap(px(32.))
        .child(group(
            "Entire accordion disabled",
            h::Accordion::new(
                ["Disabled Item 1", "Disabled Item 2"]
                    .into_iter()
                    .map(|title| {
                        h::AccordionItem::new(title, title).content(gpui::div().child(
                            "This content cannot be accessed when the accordion is disabled.",
                        ))
                    })
                    .collect(),
            )
            .id("acc-dis")
            .is_disabled(true),
        ))
        .child(group(
            "Individual items disabled",
            h::Accordion::new(vec![
                h::AccordionItem::new("1", "Active Item")
                    .content(gpui::div().child("This item is active and can be toggled normally.")),
                h::AccordionItem::new("2", "Disabled Item")
                    .is_disabled(true)
                    .content(
                        gpui::div()
                            .child("This content cannot be accessed when the item is disabled."),
                    ),
                h::AccordionItem::new("3", "Another Active Item")
                    .content(gpui::div().child("This item is also active and can be toggled.")),
            ])
            .id("acc-dis-one"),
        ))
        .into_any_element()
}

// The tagged panels have no data-orientation, so the conditional
// mt-4/ms-4 rules do not apply. The demo supplies pt-4 or px-4.
fn horizontal_tabs(tabs: h::Tabs, width: f32) -> h::Tabs {
    tabs.sx(move |el| el.w(px(width)).max_w_full())
        .panel_sx(|panel| panel.mt(px(0.)).pt(px(16.)))
}

fn project_tabs(id: &'static str, separators: bool) -> h::Tabs {
    let tabs = [
        (
            "overview",
            "Overview",
            "View your project overview and recent activity.",
        ),
        (
            "analytics",
            "Analytics",
            "Track your metrics and analyze performance data.",
        ),
        (
            "reports",
            "Reports",
            "Generate and download detailed reports.",
        ),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (key, label, description))| {
        let item = h::TabItem::new(key, label).content(BodyCopy(gpui::div().child(description)));
        if separators && index > 0 {
            item.separator()
        } else {
            item
        }
    })
    .collect();
    horizontal_tabs(
        h::Tabs::new(id, tabs, "overview")
            .aria_label("Options")
            .full_width(true),
        448.,
    )
}

fn settings_tabs(
    id: &'static str,
    variant: h::TabsVariant,
    start: bool,
    cx: &gpui::App,
) -> AnyElement {
    let entries: &[(&str, &str, &str, &str)] = if start {
        &[
            (
                "general",
                "General",
                "General",
                "Manage your account information and preferences.",
            ),
            (
                "billing",
                "Subscription & Billing",
                "Subscription & Billing",
                "View and manage your plan and payment methods.",
            ),
            (
                "appearance",
                "Appearance",
                "Appearance",
                "Choose a theme and adjust the interface density.",
            ),
            (
                "notifications",
                "Notifications",
                "Notifications",
                "Choose how and when you want to receive notifications.",
            ),
            (
                "privacy",
                "Privacy",
                "Privacy",
                "Control what you share and who can see your activity.",
            ),
        ]
    } else {
        &[
            (
                "account",
                "Account",
                "Account Settings",
                "Manage your account information and preferences.",
            ),
            (
                "security",
                "Security",
                "Security Settings",
                "Configure two-factor authentication and password settings.",
            ),
            (
                "notifications",
                "Notifications",
                "Notification Preferences",
                "Choose how and when you want to receive notifications.",
            ),
            (
                "billing",
                "Billing",
                "Billing Information",
                "View and manage your subscription and payment methods.",
            ),
        ]
    };
    let items = entries
        .iter()
        .map(|&(key, label, title, description)| {
            h::TabItem::new(key, label)
                // GPUI wraps the last letter when a fractional advance
                // exceeds the rounded slot. Preserve the tray width.
                .padding_x(px(15.))
                .content(
                    gpui::div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(
                            gpui::div()
                                .font_family(crate::app::FONT_FAMILY)
                                .text_size(px(16.))
                                .line_height(px(24.))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(
                            gpui::div()
                                .text_size(px(14.))
                                .line_height(px(20.))
                                .text_color(cx.colors().muted)
                                .child(description),
                        ),
                )
        })
        .collect();
    // A vertical scroller needs a definite height. Include the 4px gaps
    // and the primary tray's 4px inset on both ends.
    let height = entries.len() as f32 * 36. - 4.
        + if variant == h::TabsVariant::Primary {
            8.
        } else {
            0.
        };
    h::Tabs::new(id, items, entries[0].0)
        .aria_label(if start { "Settings" } else { "Vertical tabs" })
        .variant(variant)
        .orientation(Orientation::Vertical)
        // Reserve the intrinsic width of "Notifications" and its insets.
        // The scroll container otherwise collapses to 80px.
        .vertical_tab_min_width(px(117.))
        .align(if start {
            h::TabsAlign::Start
        } else {
            h::TabsAlign::Center
        })
        .sx(move |el| el.w(px(512.)).max_w_full().h(px(height)))
        .panel_sx(move |panel| panel.ml(px(0.)).px(px(16.)).when(start, |p| p.w_full()))
        .into_any_element()
}

fn pager(
    gallery: &Gallery,
    id: &'static str,
    total: usize,
    cx: &mut Context<'_, Gallery>,
) -> h::Pagination {
    let page = if id == "pg-main" {
        gallery.pagination_page
    } else {
        gallery.pagination_pages.get(id).copied().unwrap_or(1)
    };
    h::Pagination::new(id, page, total).on_change(cx.listener(move |this, page: &usize, _, cx| {
        if id == "pg-main" {
            this.pagination_page = *page;
        } else {
            this.pagination_pages.insert(id, *page);
        }
        cx.notify();
    }))
}

fn labeled_pager(
    gallery: &Gallery,
    id: &'static str,
    total: usize,
    cx: &mut Context<'_, Gallery>,
) -> h::Pagination {
    let chevron = |path: &'static str| {
        gpui::svg()
            .path(path)
            .size(px(16.))
            .text_color(cx.colors().foreground)
    };
    let previous = chevron("herogpui/icons/group-chevron-left.svg");
    let next = chevron("herogpui/icons/group-chevron-right.svg");
    pager(gallery, id, total, cx)
        .full_width(true)
        .previous_icon(previous)
        .next_icon(next)
        .navigation_labels("Previous", "Next")
        .sx(|root| root.justify_center())
}

fn results_pager(
    gallery: &Gallery,
    id: &'static str,
    cx: &mut Context<'_, Gallery>,
) -> h::Pagination {
    let page = gallery.pagination_pages.get(id).copied().unwrap_or(1);
    labeled_pager(gallery, id, 12, cx)
        .summary(format!(
            "Showing {}-{} of 120 results",
            (page - 1) * 10 + 1,
            page * 10
        ))
        .sx(|root| root.justify_between())
}

#[derive(gpui::IntoElement)]
struct ScrollingPager {
    pager: h::Pagination,
}

impl RenderOnce for ScrollingPager {
    fn render(self, window: &mut gpui::Window, _: &mut gpui::App) -> impl IntoElement {
        gpui::div()
            .w_full()
            .when(window.viewport_size().width < px(640.), |el| {
                el.max_w(px(288.))
            })
            .child(self.pager)
    }
}

impl Gallery {
    // Navigation
    // -----------------------------------------------------------------------

    pub fn page_accordion(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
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
                (
                    "Usage",
                    "The leading icons share each trigger's focus and press target. Opening and closing a panel animates its height and opacity.",
                    specimen_body("acc-main", accordion_column().child(order_questions("acc-usage", false)).into_any_element(), cx),
                ),
                (
                    "Surface",
                    specimen_body("acc-surface", accordion_column().child(order_questions("acc-surface", false)
                        .variant(h::AccordionVariant::Surface)).into_any_element(), cx),
                ),
                (
                    "Without Separator",
                    specimen_body("acc-no-separator", accordion_column().child(order_questions("acc-nosep", true)).into_any_element(), cx),
                ),
                (
                    "Multiple Expanded",
                    specimen_body("acc-multiple", accordion_column().child({
                        let mut guides = guide_items();
                        guides.push(h::AccordionItem::new("best-practices", "Best Practices").content(gpui::div().child(
                            "Follow our recommended best practices for building performant, accessible, and maintainable applications with HeroUI components.")));
                        h::Accordion::new(guides).id("acc-multi").allows_multiple_expanded(true)
                    }).into_any_element(), cx),
                ),
                (
                    "Disabled State",
                    specimen_body("acc-disabled", disabled_accordions(cx), cx),
                ),
                (
                    "Controlled",
                    specimen_body("acc-controlled", controlled_accordion(&self.accordion_open, cx), cx),
                ),
                (
                    "Custom Indicator",
                    specimen_body("acc-custom-indicator", accordion_column().child(h::Accordion::new(vec![
                        h::AccordionItem::new("1", "Using Plus/Minus Icon")
                            .content(gpui::div().child("This accordion uses a plus icon that transforms when expanded. The icon automatically rotates 45 degrees to form an X.")),
                        h::AccordionItem::new("2", "Using Caret Icon")
                            .content(gpui::div().child("This item uses a caret icon for the indicator. The rotation animation is applied automatically.")),
                        h::AccordionItem::new("3", "Using Arrow Icon")
                            .content(gpui::div().child("This item uses an arrow icon. Any icon you pass will receive the rotation animation when the item expands.")),
                    ]).indicator_icon(|item, state| match item.key.as_ref() {
                        "1" if state.is_expanded => "herogpui/icons/accordion-minus.svg",
                        "1" => "herogpui/icons/accordion-plus.svg",
                        "2" => "herogpui/icons/accordion-circle-chevron-down.svg",
                        _ => "herogpui/icons/accordion-chevrons-down.svg",
                    }.into()).id("acc-indicator").variant(h::AccordionVariant::Surface)).into_any_element(), cx),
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
                        .default_expanded("1")
                        .into_any_element()]), cx),
                ),
                (
                    "Hidden separator",
                    specimen_body("acc-hidden-separator", col(vec![h::Accordion::new(items())
                        .id("acc-hidden-separator")
                        .hide_separator(true)
                        .default_expanded("1")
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
                // trigger is a secondary Button (QrCode glyph, label,
                // Disclosure indicator) and whose body carries a QR image,
                // two muted paragraphs and a primary App Store button. The
                // trigger composes through Disclosure::trigger_child; the
                // QR image is bundled locally (gallery/assets) so the body
                // renders offline.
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
                            .trigger_child(
                                h::Button::new("disclosure-usage-trigger")
                                    .variant(Variant::Secondary)
                                    .aria_label("Preview HeroUI Native")
                                    // Lucide qr-code inline: adding it to the
                                    // embedded IconName enum would renumber every
                                    // later variant (a semver break), so the
                                    // gallery inlines the glyph instead.
                                    .child(gpui::svg()
                                        .data(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><rect width='5' height='5' x='3' y='3' rx='1'/><rect width='5' height='5' x='16' y='3' rx='1'/><rect width='5' height='5' x='3' y='16' rx='1'/><path d='M21 16h-3a2 2 0 0 0-2 2v3'/><path d='M21 21v.01'/><path d='M12 7v3a2 2 0 0 1-2 2H7'/><path d='M3 12h.01'/><path d='M12 3h.01'/><path d='M12 16v.01'/><path d='M16 12h1'/><path d='M21 12v.01'/><path d='M12 21v-1'/></svg>")
                                        .size(px(16.)).flex_shrink_0()
                                        .text_color(cx.colors().role(Color::Accent).soft_foreground(cx.colors().foreground)))
                                    .child(gpui::div().child("Preview HeroUI Native"))
                                    .child(if self.disclosure_usage_expanded {
                                        gpui::svg()
                                            .data(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='m6 9 6 6 6-6' transform='rotate(180 12 12)'/></svg>")
                                            .size(px(16.)).flex_shrink_0().text_color(cx.colors().role(Color::Accent).soft_foreground(cx.colors().foreground)).into_any_element()
                                    } else {
                                        gpui::svg()
                                            .path(h::icons::CHEVRON_DOWN)
                                            .size(px(16.)).flex_shrink_0().text_color(cx.colors().role(Color::Accent).soft_foreground(cx.colors().foreground)).into_any_element()
                                    }),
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
                                    // Upstream's QR image, bundled so the demo
                                    // renders offline like the reference captures'
                                    // blocked-network fallback cannot.
                                    .child(
                                        gpui::img("herogpui/qr-code-native.png")
                                            .size(px(216.))
                                            .flex_shrink_0(),
                                    )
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
        component_doc_page!(
            "Pagination",
            crate::pages::Page::Pagination.description(),
            crate::pages::Page::Pagination.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body(
                        "pagination-main",
                        labeled_pager(self, "pg-main", 3, cx).into_any_element(),
                        cx
                    ),
                ),
                (
                    "Sizes",
                    specimen_body(
                        "pagination-sizes",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .gap(px(24.))
                            .max_w_full()
                            .children(
                                [
                                    ("pg-sm", "Sm", Size::Sm),
                                    ("pg-md", "Md", Size::Md),
                                    ("pg-lg", "Lg", Size::Lg)
                                ]
                                .into_iter()
                                .map(|(id, label, size)| {
                                    gpui::div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(8.))
                                        .child(
                                            gpui::div()
                                                .text_size(px(12.))
                                                .line_height(px(16.))
                                                .text_color(cx.colors().muted)
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .child(label),
                                        )
                                        .child(labeled_pager(self, id, 3, cx).size(size))
                                })
                            )
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Disabled",
                    specimen_body(
                        "pagination-disabled",
                        labeled_pager(self, "pg-disabled", 3, cx)
                            .disabled_keys([0, 4])
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Simple (Previous / Next)",
                    specimen_body(
                        "pagination-simple",
                        {
                            let page = self.pagination_pages.get("pg-simple").copied().unwrap_or(1);
                            labeled_pager(self, "pg-simple", 10, cx)
                                .navigation_labels("Prev", "Next")
                                .show_links(false)
                                .summary(format!(
                                    "{} to {} of 50 invoices",
                                    (page - 1) * 5 + 1,
                                    page * 5
                                ))
                                .sx(|root| root.justify_between())
                        }
                        .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Controlled",
                    specimen_body(
                        "pagination-controlled",
                        results_pager(self, "pg-controlled", cx).into_any_element(),
                        cx
                    ),
                ),
                (
                    "With Ellipsis",
                    specimen_body(
                        "pagination-ellipsis",
                        ScrollingPager {
                            pager: labeled_pager(self, "pg-ellipsis", 12, cx)
                        }
                        .into_any_element(),
                        cx
                    ),
                ),
                (
                    "With Summary",
                    specimen_body(
                        "pagination-summary",
                        results_pager(self, "pg-summary", cx).into_any_element(),
                        cx
                    ),
                ),
                (
                    "Custom Icons",
                    specimen_body(
                        "pagination-custom-icons",
                        pager(self, "pg-custom", 3, cx)
                            .full_width(true)
                            .sx(|root| root.justify_center())
                            .navigation_labels("Back", "Forward")
                            .previous_icon(
                                gpui::svg()
                                    .size(px(14.))
                                    .path("herogpui/icons/pagination-left.svg")
                                    .text_color(cx.colors().foreground)
                            )
                            .next_icon(
                                gpui::svg()
                                    .size(px(14.))
                                    .path("herogpui/icons/pagination-right.svg")
                                    .text_color(cx.colors().foreground)
                            )
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Hover Colour",
                    "The hover fill applies to enabled links and navigation buttons.",
                    specimen_body(
                        "pagination-hover",
                        pager(self, "pg-hover-bg", 6, cx)
                            .hover_bg(cx.colors().accent.soft_hover())
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Disabled Links",
                    specimen_body(
                        "pagination-disabled-links",
                        pager(self, "pg-disabled-links", 8, cx)
                            .disabled_keys([0, 5, 9])
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Render Props",
                    specimen_body(
                        "pagination-render-props",
                        pager(self, "pg-render-props", 5, cx)
                            .link(|page, active| gpui::div()
                                .child(if active {
                                    format!("[{page}]")
                                } else {
                                    page.to_string()
                                })
                                .into_any_element())
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Without controls",
                    specimen_body(
                        "pagination-without-controls",
                        pager(self, "pg-plain", 10, cx)
                            .show_controls(false)
                            .into_any_element(),
                        cx
                    ),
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
                    specimen_body("tabs-main", project_tabs("tabs-usage", false).into_any_element(), cx),
                ),
                (
                    "Vertical",
                    specimen_body("tabs-vertical", settings_tabs("tabs-vertical", h::TabsVariant::Primary, false, cx), cx),
                ),
                (
                    "Overflow",
                    "More tabs than fit scroll along their axis. Wheel input from the other axis continues to the page.",
                    specimen_body("tabs-overflow", horizontal_tabs(h::Tabs::new(
                        "tabs-overflow",
                        [
                            ("overview", "Overview"), ("analytics", "Analytics"), ("reports", "Reports"),
                            ("performance", "Performance"), ("engagement", "Engagement"),
                            ("audience", "Audience"), ("acquisition", "Acquisition"),
                            ("retention", "Retention"), ("settings", "Settings"),
                        ].into_iter().map(|(id, label)| h::TabItem::new(id, label)
                            .content(BodyCopy(gpui::div().child(format!("{label} panel content."))))).collect(),
                        "overview",
                    ).aria_label("Overflow options"), 400.).into_any_element(), cx),
                ),
                (
                    "Disabled Tab",
                    specimen_body("tabs-disabled", horizontal_tabs(h::Tabs::new(
                        "tabs-disabled",
                        vec![
                            h::TabItem::new("active", "Active").content(BodyCopy(gpui::div().child("This tab is active and can be selected."))),
                            h::TabItem::new("disabled", "Disabled").is_disabled(true)
                                .content(BodyCopy(gpui::div().child("This content cannot be accessed."))),
                            h::TabItem::new("available", "Available").content(BodyCopy(gpui::div().child("This tab is also available for selection."))),
                        ],
                        "active",
                    ).aria_label("Tabs with disabled").full_width(true), 448.).into_any_element(), cx),
                ),
                (
                    "With Separator",
                    specimen_body("tabs-separator", project_tabs("tabs-separator", true).into_any_element(), cx),
                ),
                (
                    "Secondary Variant",
                    specimen_body("tabs-secondary", project_tabs("tabs-secondary", false)
                        .selected_key(secondary)
                        .variant(h::TabsVariant::Secondary)
                        .on_selection_change(cx.listener(|this, key: &SharedString, _, cx| {
                            this.tab_underline = key.clone();
                            cx.notify();
                        }))
                        .into_any_element(), cx),
                ),
                (
                    "Secondary Variant Vertical",
                    specimen_body("tabs-secondary-vertical", settings_tabs("tabs-secondary-vertical", h::TabsVariant::Secondary, false, cx), cx),
                ),
                (
                    "Alignment",
                    "Start aligns each tab label to the leading edge. Center and End keep the same selection and indicator geometry.",
                    specimen_body("tabs-alignment", settings_tabs("tabs-alignment", h::TabsVariant::Secondary, true, cx), cx),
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
                    "The fixed-box toolbar shape: `width`, `height` and `padding_x` fix every icon segment at 32px with no side padding — v3 spells that `TabsTrigger className=\"size-8 p-0\"` — while `list_padding(0)` removes the primary tray's inset the way `Tabs.List className=\"p-0\"` does, `hover_fill(false)` drops the unselected-tab wash so the pointer only changes the foreground colour, and `trigger_fn` hands each icon `state.foreground` without duplicating hover/selected state outside `Tabs`.",
                    specimen_body("tabs-icon-toolbar", col(vec![h::Tabs::new(
                        "tabs-icon-toolbar",
                        vec![
                            h::TabItem::new("preview", "Preview")
                                .width(px(32.))
                                .height(px(32.))
                                .padding_x(px(0.))
                                .trigger_fn(|state| {
                                    gpui::svg()
                                        .size(px(16.))
                                        .path(h::icons::EYE)
                                        .text_color(state.foreground)
                                }),
                            h::TabItem::new("duplicate", "Duplicate")
                                .width(px(32.))
                                .height(px(32.))
                                .padding_x(px(0.))
                                .trigger_fn(|state| {
                                    gpui::svg()
                                        .size(px(16.))
                                        .path(h::icons::COPY)
                                        .text_color(state.foreground)
                                }),
                            h::TabItem::new("discard", "Discard")
                                .width(px(32.))
                                .height(px(32.))
                                .padding_x(px(0.))
                                .trigger_fn(|state| {
                                    gpui::svg()
                                        .size(px(16.))
                                        .path(h::icons::TRASH)
                                        .text_color(state.foreground)
                                }),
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
