//! Layout gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

fn separator_links(id: &'static str) -> gpui::Div {
    gpui::div()
        .flex()
        .items_center()
        .gap(px(16.))
        .h(px(20.))
        .font_family(crate::app::BODY_FONT)
        .text_size(px(16.))
        .line_height(px(24.))
        .child(BodyCopy(gpui::div().child("Blog")))
        .child(
            h::Separator::new()
                .id((id, 0usize))
                .orientation(Orientation::Vertical),
        )
        .child(BodyCopy(gpui::div().child("Docs")))
        .child(
            h::Separator::new()
                .id((id, 1usize))
                .orientation(Orientation::Vertical),
        )
        .child(BodyCopy(gpui::div().child("Source")))
}

impl Gallery {
    // Layout
    // -----------------------------------------------------------------------

    pub fn page_card(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Card",
            crate::pages::Page::Card.description(),
            crate::pages::Page::Card.import_line(),
            vec![
                (
                    "Usage",
                    // v3's card is 400px wide, leads with an icon above the
                    // header and closes on a link in the footer.
                    specimen_body(
                        "card-main",
                        row(vec![
                            h::Card::new()
                                .w(px(400.))
                                .child(
                                    // v3's `CircleDollar` glyph; the lucide set
                                    // has no circled variant, so the plain
                                    // dollar sign stands in at the same size.
                                    h::Icon::new(h::IconName::DollarSign)
                                        .size(px(24.))
                                        .color(cx.colors().accent.color),
                                )
                                .child(
                                    h::CardHeader::new()
                                        .child(h::CardTitle::new().child("Become an Acme Creator!"))
                                        .child(
                                            h::CardDescription::new().child(CARD_USAGE_DESCRIPTION),
                                        ),
                                )
                                .child(
                                    h::CardFooter::new().child(
                                        h::Link::new("card-usage-link")
                                            .label("Creator Hub")
                                            .href("https://heroui.com")
                                            .icon(
                                                gpui::svg()
                                                    .size(px(12.))
                                                    .path(h::icons::EXTERNAL_LINK)
                                                    .text_color(cx.colors().link),
                                            ),
                                    ),
                                )
                                .into_any_element()
                        ]),
                        cx
                    ),
                ),
                (
                    "Variants",
                    specimen_body(
                        "card-variants",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .gap(px(16.))
                            .children(
                                [
                                    (
                                        h::CardVariant::Transparent,
                                        "Minimal prominence with transparent background",
                                        "Use for less important content or nested cards"
                                    ),
                                    (
                                        h::CardVariant::Default,
                                        "Standard card appearance (bg-surface)",
                                        "The default card variant for most use cases"
                                    ),
                                    (
                                        h::CardVariant::Secondary,
                                        "Medium prominence (bg-surface-secondary)",
                                        "Use to draw moderate attention"
                                    ),
                                    (
                                        h::CardVariant::Tertiary,
                                        "Higher prominence (bg-surface-tertiary)",
                                        "Use for primary or featured content"
                                    ),
                                ]
                                .into_iter()
                                .map(
                                    |(variant, description, content)| {
                                        h::Card::new()
                                            .variant(variant)
                                            .w(px(320.))
                                            .child(
                                                h::CardHeader::new()
                                                    .child(
                                                        h::CardTitle::new().child(variant.label()),
                                                    )
                                                    .child(
                                                        h::CardDescription::new()
                                                            .child(description),
                                                    ),
                                            )
                                            .child(
                                                h::CardContent::new().child(
                                                    gpui::div()
                                                        .text_size(px(16.))
                                                        .line_height(px(24.))
                                                        .font_family(crate::app::BODY_FONT)
                                                        .child(content),
                                                ),
                                            )
                                    }
                                )
                            )
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Horizontal Layout",
                    specimen_body(
                        "card-horizontal",
                        row(vec![h::Card::new()
                            .w(px(420.))
                            .child(
                                h::CardContent::new().child(
                                    gpui::div()
                                        .flex()
                                        .items_center()
                                        .gap(px(16.))
                                        .child(
                                            gpui::div()
                                                .size(px(72.))
                                                .flex_shrink_0()
                                                .rounded(px(12.))
                                                .bg(cx.colors().default.color),
                                        )
                                        .child(
                                            gpui::div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.))
                                                .child(gpui::div().child("Weekly digest"))
                                                .child(
                                                    gpui::div()
                                                        .text_size(px(12.5))
                                                        .text_color(cx.colors().muted)
                                                        .child("Every Monday, 9am"),
                                                ),
                                        ),
                                ),
                            )
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "With Avatar",
                    specimen_body(
                        "card-avatar",
                        row(vec![h::Card::new()
                            .w(px(200.))
                            .child(
                                gpui::div()
                                    .size(px(56.))
                                    .rounded(h::extend::soft_radius(cx))
                                    .bg(cx.colors().default.color),
                            )
                            .child(
                                h::CardHeader::new()
                                    .child(h::CardTitle::new().child("Indie Hackers"))
                                    .child(h::CardDescription::new().child("148 members")),
                            )
                            .child(
                                h::CardFooter::new()
                                    .child(
                                        h::Avatar::new("card-martha").name("Martha").size(Size::Sm)
                                    )
                                    .child("By Martha"),
                            )
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "With Images",
                    specimen_body(
                        "card-images",
                        row(vec![h::Card::new()
                            .w(px(280.))
                            .child(
                                h::CardContent::new().child(
                                    gpui::div()
                                        .h(px(140.))
                                        .w_full()
                                        .rounded(px(12.))
                                        .bg(cx.colors().default.color),
                                ),
                            )
                            .child(h::CardFooter::new().child("A placeholder for cover art."))
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "With Form",
                    specimen_body(
                        "card-form",
                        {
                            let email = self.demo_text("card-email", "", cx);
                            let password = self.demo_text("card-password", "", cx);
                            let form = h::Form::new()
                                .field(h::FormField::text(email.clone()).name("email"))
                                .field(h::FormField::text(password.clone()).name("password"))
                                .on_submit(|_, _, cx| {
                                    h::Toast::new("Form submitted successfully!")
                                        .push(Some(std::time::Duration::from_secs(4)), cx);
                                });
                            let submit = form.submit_handler();
                            h::Card::new()
                                .w(px(448.))
                                .max_w_full()
                                .child(
                                    h::CardHeader::new()
                                        .child(h::CardTitle::new().child("Login"))
                                        .child(h::CardDescription::new().child(
                                            "Enter your credentials to access your account",
                                        )),
                                )
                                .child(
                                    form.child(
                                        h::CardContent::new().child(
                                            gpui::div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(16.))
                                                .child(
                                                    h::TextField::new(email)
                                                        .name("email")
                                                        .label("Email")
                                                        .placeholder("email@example.com")
                                                        .variant(FieldVariant::Secondary)
                                                        .input_type(h::InputType::Email)
                                                        .full_width(),
                                                )
                                                .child(
                                                    h::TextField::new(password)
                                                        .name("password")
                                                        .label("Password")
                                                        .placeholder("••••••••")
                                                        .variant(FieldVariant::Secondary)
                                                        .input_type(h::InputType::Password)
                                                        .full_width(),
                                                ),
                                        ),
                                    )
                                    .child(
                                        h::CardFooter::new()
                                            .sx(|el| el.flex_col().gap(px(8.)))
                                            .child(
                                                h::Button::new("card-signin")
                                                    .label("Sign In")
                                                    .full_width(true)
                                                    .on_press(move |_, w, cx| submit(w, cx)),
                                            )
                                            .child(
                                                h::Link::new("card-forgot")
                                                    .label("Forgot password?")
                                                    .sx(|el| {
                                                        el.text_size(px(14.)).line_height(px(20.))
                                                    }),
                                            ),
                                    ),
                                )
                                .into_any_element()
                        },
                        cx
                    ),
                ),
            ],
            cx,
        )
    }

    pub fn page_separator(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Separator",
            crate::pages::Page::Separator.description(),
            crate::pages::Page::Separator.import_line(),
            vec![
                (
                    "Usage",
                    // v3's basic separator sits in a `max-w-md` column between
                    // a heading block and a `Blog | Docs | Source` row.
                    gpui::div()
                        .max_w(px(448.)).flex().flex_col()
                        .font_family(crate::app::FONT_FAMILY).text_size(px(16.)).line_height(px(24.))
                        .child(gpui::div().flex().flex_col().gap(px(4.))
                            .child(gpui::div().font_weight(gpui::FontWeight::MEDIUM)
                                .child("HeroUI v3 Components"))
                            .child(BodyCopy(gpui::div().child("Beautiful, fast and modern React UI library."))))
                        .child(h::Separator::new().id("separator-intro").my(px(16.)))
                        .child(separator_links("separator-links"))
                        .into_any_element(),
                ),
                (
                    "Variants",
                    gpui::div().flex().flex_col().items_center().gap(px(12.))
                        .max_w(px(448.)).font_family(crate::app::BODY_FONT).text_size(px(16.)).line_height(px(24.))
                        .children(h::SeparatorVariant::ALL.iter().enumerate().flat_map(|(index, v)| [
                            BodyCopy(gpui::div().child(format!("{} Variant", v.label()))).into_any_element(),
                            h::Separator::new().id(("separator-variant", index)).variant(*v).into_any_element(),
                        ])).into_any_element(),
                ),
                (
                    "With Surface",
                    gpui::div().id("separator-surfaces").flex().flex_col().gap(px(32.))
                        .w(px(320.)).max_w_full().max_h_full().overflow_y_scroll()
                        .children([
                            ("Default Surface", h::SurfaceVariant::Default, h::SeparatorVariant::Default),
                            ("Secondary Surface", h::SurfaceVariant::Secondary, h::SeparatorVariant::Secondary),
                            ("Tertiary Surface", h::SurfaceVariant::Tertiary, h::SeparatorVariant::Tertiary),
                            ("Transparent Surface", h::SurfaceVariant::Transparent, h::SeparatorVariant::Default),
                        ].into_iter().enumerate().map(|(index, (label, variant, rule))| {
                            let border = cx.colors().border;
                            h::Surface::new().variant(variant).padding(px(24.)).gap(px(12.))
                                .sx(move |el| el.w_full().flex_shrink_0().rounded(px(24.))
                                    .when(variant == h::SurfaceVariant::Transparent, |el| {
                                        el.border_1().border_color(border)
                                    }))
                                .child(gpui::div().text_size(px(16.)).line_height(px(24.))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(cx.colors().foreground).child(label))
                                .child(h::Separator::new().id(("separator-surface", index)).variant(rule))
                                .child(gpui::div().text_size(px(14.)).line_height(px(20.))
                                    .text_color(cx.colors().muted).child("Surface Content"))
                        })).into_any_element(),
                ),
                (
                    "Vertical",
                    separator_links("separator-vertical").into_any_element(),
                ),
                (
                    "With Content",
                    // v3's separator is childless: the example separates
                    // content blocks with a `my-4` rule between them.
                    col(vec![gpui::div()
                        .max_w(px(448.))
                        .children(
                            [
                                ("Set Up Notifications", "Receive account activity updates"),
                                (
                                    "Set up Browser Extension",
                                    "Connect your browser to your account",
                                ),
                                ("Mint Collectible", "Create your first collectible"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(index, (title, subtitle))| {
                                gpui::div()
                                    .child(
                                        gpui::div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                gpui::div()
                                                    .text_size(px(14.))
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .child(title),
                                            )
                                            .child(
                                                gpui::div()
                                                    .text_size(px(14.))
                                                    .text_color(cx.colors().muted)
                                                    .child(subtitle),
                                            ),
                                    )
                                    .when(index < 2, |el| el.child(h::Separator::new().id(("separator-content", index)).my(px(16.))))
                            }),
                        )
                        .into_any_element()]),
                ),
                ("Decorative", "Omitting the id keeps this rule decorative in the web gallery. Native AccessKit has no separator role.", col(vec![gpui::div()
                    .w(px(320.))
                    .child(h::Separator::new())
                    .into_any_element()])),

                (
                    "Resizable Panels", "HeroGPUI extension, not a HeroUI v3 example: `ResizablePanelGroup` shares its space between `ResizablePanel`s by percentage, with a drag handle between each pair. Drag a handle, or Tab to it and use the arrow keys (Shift for a larger step, Home and End to the limits); each panel stays within its minimum and maximum. The right-hand panel holds a vertical group.",
                    specimen_body("sep-resizable", col(vec![
                        gpui::div()
                            .w(px(560.))
                            .h(px(240.))
                            .rounded(px(12.))
                            .border_1()
                            .border_color(cx.colors().border)
                            .overflow_hidden()
                            .child(
                                h::ResizablePanelGroup::new("sep-resizable-group")
                                    .panel(
                                        h::ResizablePanel::new()
                                            .default_size(30.)
                                            .min_size(20.)
                                            .max_size(50.)
                                            .child(resizable_pane("Sidebar", cx)),
                                    )
                                    .panel(
                                        h::ResizablePanel::new().min_size(30.).child(
                                            h::ResizablePanelGroup::new("sep-resizable-nested")
                                                .orientation(Orientation::Vertical)
                                                .panel(
                                                    h::ResizablePanel::new()
                                                        .default_size(65.)
                                                        .min_size(25.)
                                                        .child(resizable_pane("Editor", cx)),
                                                )
                                                .panel(
                                                    h::ResizablePanel::new()
                                                        .min_size(15.)
                                                        .child(resizable_pane("Terminal", cx)),
                                                ),
                                        ),
                                    )
                                    .on_resize({
                                        let view = cx.entity().downgrade();
                                        move |sizes, _, cx| {
                                            let text: Vec<String> = sizes.iter().map(|v| format!("{v:.0}")).collect();
                                            view.update(cx, |this, cx| {
                                                this.resizable_sizes = SharedString::from(text.join(", "));
                                                cx.notify();
                                            })
                                            .ok();
                                        }
                                    }),
                            )
                            .into_any_element(),
                        para(&format!("Sidebar and main, in percent: {}", self.resizable_sizes), cx),
                    ]), cx),
                ),
                (
                    "Collapsible Panels", "HeroGPUI extension: the sidebar is at least 120px wide whatever the group's width (`min_size_px`) and is `collapsible`. Drag its handle past halfway to its minimum to collapse it and back to expand it, or focus the handle and press Enter to collapse and restore it. `on_resize_end` reports once per gesture, when a drag is released or a key lands, which is where a layout would be saved.",
                    specimen_body("sep-collapsible", col(vec![
                        gpui::div()
                            .w(px(560.))
                            .h(px(200.))
                            .rounded(px(12.))
                            .border_1()
                            .border_color(cx.colors().border)
                            .overflow_hidden()
                            .child(
                                h::ResizablePanelGroup::new("sep-collapsible-group")
                                    .panel(
                                        h::ResizablePanel::new()
                                            .default_size(25.)
                                            .min_size_px(px(120.))
                                            .max_size(50.)
                                            .collapsible(true)
                                            .child(resizable_pane("Sidebar", cx)),
                                    )
                                    .panel(h::ResizablePanel::new().child(resizable_pane("Main", cx)))
                                    .on_resize_end({
                                        let view = cx.entity().downgrade();
                                        move |sizes, _, cx| {
                                            let text: Vec<String> = sizes.iter().map(|v| format!("{v:.0}")).collect();
                                            view.update(cx, |this, cx| {
                                                this.resizable_settled = SharedString::from(text.join(", "));
                                                cx.notify();
                                            })
                                            .ok();
                                        }
                                    }),
                            )
                            .into_any_element(),
                        para(&format!("Last settled layout, in percent: {}", self.resizable_settled), cx),
                    ]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_surface(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Surface",
            crate::pages::Page::Surface.description(),
            crate::pages::Page::Surface.import_line(),
            vec![
                (
                    "Usage",
                    h::Surface::new()
                        .padding(px(24.))
                        .gap(px(12.))
                        .sx(|el| el.min_w(px(320.)).max_w_full().rounded(px(24.)))
                        .child(gpui::div().text_size(px(16.)).line_height(px(24.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(cx.colors().foreground)
                            .child("Surface Content"))
                        .child(gpui::div().text_size(px(14.)).line_height(px(20.))
                            .text_color(cx.colors().muted)
                            .child("This is a default surface variant. It uses bg-surface styling."))
                        .into_any_element(),
                ),
                (
                    "Variants",
                    gpui::div().id("surface-variants").flex().flex_col().gap(px(16.))
                        .max_w_full().max_h_full().overflow_y_scroll()
                        .children([
                            ("Default", h::SurfaceVariant::Default,
                                "This is a default surface variant. It uses bg-surface styling."),
                            ("Secondary", h::SurfaceVariant::Secondary,
                                "This is a secondary surface variant. It uses bg-surface-secondary styling."),
                            ("Tertiary", h::SurfaceVariant::Tertiary,
                                "This is a tertiary surface variant. It uses bg-surface-tertiary styling."),
                            ("Transparent", h::SurfaceVariant::Transparent,
                                "This is a transparent surface variant. It has no background, suitable for overlays and cards with custom backgrounds."),
                        ].into_iter().map(|(label, variant, description)| {
                            let border = cx.colors().border;
                            gpui::div().flex().flex_col().flex_shrink_0().gap(px(8.))
                                .child(gpui::div().text_size(px(14.)).line_height(px(20.))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(cx.colors().muted)
                                    .child(label))
                                .child(h::Surface::new()
                                    .variant(variant)
                                    .padding(px(24.))
                                    .gap(px(12.))
                                    .sx(move |el| el.min_w(px(320.)).rounded(px(24.))
                                        .when(variant == h::SurfaceVariant::Transparent, |el| {
                                            el.border_1().border_color(border)
                                        }))
                                    .child(gpui::div().text_size(px(16.)).line_height(px(24.))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(cx.colors().foreground)
                                        .child("Surface Content"))
                                    .child(gpui::div().text_size(px(14.)).line_height(px(20.))
                                        .text_color(cx.colors().muted).child(description)))
                        }))
                        .into_any_element(),
                ),
                (
                    "With Form Components",
                    h::Surface::new()
                        .sx(|el| el.w(px(320.)).max_w_full().rounded(px(24.)))
                        .padding(px(24.))
                        .gap(px(16.))
                        .child(
                            h::Input::new(self.input_name.clone())
                                .aria_label("Input with secondary variant")
                                .placeholder("Input with secondary variant")
                                .variant(FieldVariant::Secondary)
                                .full_width(),
                        )
                        .child(
                            h::TextArea::new(self.input_bio.clone())
                                .aria_label("TextArea with secondary variant")
                                .placeholder("TextArea with secondary variant")
                                .variant(FieldVariant::Secondary)
                                .full_width(),
                        )
                        .into_any_element(),
                ),
            ],
            cx,
        )
    }

    pub fn page_toolbar(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let bar = |key: &str, attached: bool, orientation: Orientation| {
            h::Toolbar::new()
                // Names the instance: the toolbar's keyed focus state is per
                // id, and three toolbars share this page.
                .id(el_id(format!("toolbar-{key}")))
                .label("Text formatting")
                .is_attached(attached)
                .orientation(orientation)
                .child(
                    h::ToggleButtonGroup::new(el_id(format!("toolbar-toggle-{key}")))
                        .aria_label("Text style")
                        .selection_mode(SelectionMode::Multiple)
                        .separators(true)
                        .child_toggle(
                            h::ToggleButton::new(el_id(format!("tbar-{key}-b"))).label("B"),
                        )
                        .child_toggle(
                            h::ToggleButton::new(el_id(format!("tbar-{key}-i"))).label("I"),
                        ),
                )
                // The bar crosses its own flow, so the divider needs no
                // orientation here.
                .separator()
                .child(
                    h::ButtonGroup::new()
                        .variant(Variant::Tertiary)
                        .size(Size::Sm)
                        .separators(true)
                        .button(h::Button::new(el_id(format!("tbar-{key}-copy"))).label("Copy"))
                        .button(h::Button::new(el_id(format!("tbar-{key}-cut"))).label("Cut")),
                )
        };
        component_doc_page!(
            "Toolbar",
            crate::pages::Page::Toolbar.description(),
            crate::pages::Page::Toolbar.import_line(),
            vec![
                (
                    "Usage",
                    // v3's toolbar: a multiple-selection ToggleButtonGroup of
                    // icon-only Bold/Italic/Underline, a Separator, then a
                    // tertiary ButtonGroup of icon-only Copy/Cut.
                    col(vec![h::Toolbar::new()
                        .id("tb-usage")
                        .label("Text formatting")
                        .child(
                            h::ToggleButtonGroup::new("tb-usage-styles")
                                .aria_label("Text style")
                                .selection_mode(SelectionMode::Multiple)
                                .separators(true)
                                .child_toggle(
                                    h::ToggleButton::new("tb-usage-bold")
                                        .is_icon_only(true)
                                        .label("Bold")
                                        .content(|_| {
                                            h::Icon::new(h::IconName::Bold).into_any_element()
                                        }),
                                )
                                .child_toggle(
                                    h::ToggleButton::new("tb-usage-italic")
                                        .is_icon_only(true)
                                        .label("Italic")
                                        .content(|_| {
                                            h::Icon::new(h::IconName::Italic).into_any_element()
                                        }),
                                )
                                .child_toggle(
                                    h::ToggleButton::new("tb-usage-underline")
                                        .is_icon_only(true)
                                        .label("Underline")
                                        .content(|_| {
                                            h::Icon::new(h::IconName::Underline)
                                                .into_any_element()
                                        }),
                                ),
                        )
                        .separator()
                        .child(
                            h::ButtonGroup::new()
                                .variant(Variant::Tertiary)
                                .separators(true)
                                .button(
                                    h::Button::new("tb-usage-copy")
                                        .is_icon_only(true)
                                        .label("Copy")
                                        .content(|_| {
                                            h::Icon::new(h::IconName::Copy).into_any_element()
                                        }),
                                )
                                .button(
                                    h::Button::new("tb-usage-cut")
                                        .is_icon_only(true)
                                        .label("Cut")
                                        .content(|_| {
                                            h::Icon::new(h::IconName::Scissors).into_any_element()
                                        }),
                                ),
                        )
                        .into_any_element()]),
                ),
                (
                    "Vertical",
                    col(vec![
                        bar("v", false, Orientation::Vertical).into_any_element()
                    ]),
                ),
                (
                    "Attached",
                    col(vec![
                        bar("attached", true, Orientation::Horizontal).into_any_element()
                    ]),
                ),
                (
                    "With ButtonGroup",
                    col(vec![h::Toolbar::new()
                        .id("tb-button-group")
                        .label("Text alignment")
                        .child(
                            h::ButtonGroup::new()
                                .variant(Variant::Secondary)
                                .size(Size::Sm)
                                .separators(true)
                                .button(h::Button::new("tb-bg-1").label("Left"))
                                .button(h::Button::new("tb-bg-2").label("Center"))
                                .button(h::Button::new("tb-bg-3").label("Right")),
                        )
                        .separator()
                        .child(
                            h::Button::new("tb-bg-4")
                                .label("Reset")
                                .variant(Variant::Tertiary)
                                .size(Size::Sm),
                        )
                        .into_any_element()]),
                ),
                (
                    "Horizontal",
                    col(vec![bar("h", false, Orientation::Horizontal)
                        .full_width(true)
                        .into_any_element()]),
                ),
                (
                    "Sized Controls", "HeroGPUI extension, not a HeroUI v3 example (after gpui-kit's toolbar): `Toolbar::size` reaches every control added with `sized_child`, whatever the order of the builder calls, so the whole bar is sized in one place; controls added with `child` keep their own size. `label` names the toolbar (or the group a nested toolbar becomes) for assistive technology.",
                    col(vec![h::Toolbar::new()
                        .id("tb-sized")
                        .label("Formatting")
                        .size(Size::Sm)
                        .sized_children([
                            h::Button::new("tb-sized-undo").label("Undo").variant(Variant::Tertiary),
                            h::Button::new("tb-sized-redo").label("Redo").variant(Variant::Tertiary),
                        ])
                        .separator()
                        .sized_child(
                            h::ToggleButton::new("tb-sized-bold").label("Bold"),
                        )
                        .into_any_element()]),
                ),
                (
                    "Title Bar", "HeroGPUI extension, not a HeroUI v3 example: `TitleBar` is custom window chrome for a frameless window (open it with `TitleBar::window_options()`). Its empty area drags the window and a double-click zooms it; children such as the Share button keep their own presses. `TitleBarControls::Custom` draws minimize, maximize and close on every platform (`Auto` keeps the macOS traffic lights and lets Windows perform its caption buttons). This demo intercepts every action with `on_window_action` and only a drag is performed, so dragging the bar below moves the gallery window.",
                    specimen_body("tb-title-bar", col(vec![
                        gpui::div()
                            .w(px(560.))
                            .rounded(px(12.))
                            .border_1()
                            .border_color(cx.colors().border)
                            .overflow_hidden()
                            .child(
                                h::TitleBar::new("tb-title-bar-chrome")
                                    .title("Untitled — HeroGPUI")
                                    .controls(h::TitleBarControls::Custom)
                                    .on_window_action(cx.listener(|this, action: &h::WindowAction, window, cx| {
                                        if *action == h::WindowAction::Move {
                                            action.perform(window);
                                        }
                                        this.title_bar_last = SharedString::from(format!("{action:?}"));
                                        cx.notify();
                                    }))
                                    .child(
                                        h::Button::new("tb-title-bar-share")
                                            .label("Share")
                                            .variant(Variant::Tertiary)
                                            .size(Size::Sm),
                                    ),
                            )
                            .child(gpui::div().h(px(96.)).bg(cx.colors().background))
                            .into_any_element(),
                        para(&format!("Last window action: {}", self.title_bar_last), cx),
                    ]), cx),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}

/// One labelled pane of the Resizable Panels demo.
fn resizable_pane(label: &'static str, cx: &gpui::App) -> AnyElement {
    gpui::div()
        .size_full()
        .p(px(12.))
        .text_size(px(14.))
        .text_color(cx.colors().muted)
        .child(label)
        .into_any_element()
}
