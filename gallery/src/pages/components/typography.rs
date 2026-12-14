//! Typography gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

impl Gallery {
    // Typography
    // -----------------------------------------------------------------------

    pub fn page_kbd(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let muted = cx.colors().muted;
        // v3 `Kbd.Abbr keyValue` + `Kbd.Content` chord, and its abbr-only and
        // content-only forms.
        let chord = |key: h::KbdKey, letter: &'static str| {
            h::Kbd::new()
                .child(h::KbdAbbr::new(key))
                .child(h::KbdContent::new().child(letter))
                .into_any_element()
        };
        let abbr = |key: h::KbdKey| h::Kbd::new().child(h::KbdAbbr::new(key)).into_any_element();
        let content = |text: &'static str| {
            h::Kbd::new()
                .child(h::KbdContent::new().child(text))
                .into_any_element()
        };
        let light_chord = |key: h::KbdKey, letter: &'static str| {
            h::Kbd::new()
                .variant(h::KbdVariant::Light)
                .child(h::KbdAbbr::new(key))
                .child(h::KbdContent::new().child(letter))
                .into_any_element()
        };
        let spaced_rows = |rows: Vec<AnyElement>| {
            gpui::div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(16.))
                .children(rows)
                .into_any_element()
        };
        // v3's inline `{" "}` joins have no inline flow in gpui, so each prose
        // line is a wrapping items-center row with the word-space gap.
        let prose = |children: Vec<AnyElement>| {
            gpui::div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(3.))
                .text_size(px(14.))
                .children(children)
                .into_any_element()
        };
        let word = |text: &'static str| gpui::div().child(text).into_any_element();
        component_doc_page!(
            "Kbd",
            crate::pages::Page::Kbd.description(),
            crate::pages::Page::Kbd.import_line(),
            vec![
                (
                    "Usage",
                    gpui::div()
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .children(vec![
                            chord(h::KbdKey::Command, "K"),
                            chord(h::KbdKey::Shift, "P"),
                            chord(h::KbdKey::Ctrl, "C"),
                            chord(h::KbdKey::Option, "D"),
                        ])
                        .into_any_element(),
                ),
                (
                    "Variants",
                    spaced_rows(vec![
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child("Copy:")
                            .child(chord(h::KbdKey::Command, "C"))
                            .child(light_chord(h::KbdKey::Command, "C"))
                            .into_any_element(),
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child("Paste:")
                            .child(chord(h::KbdKey::Command, "V"))
                            .child(light_chord(h::KbdKey::Command, "V"))
                            .into_any_element(),
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child("Cut:")
                            .child(chord(h::KbdKey::Command, "X"))
                            .child(light_chord(h::KbdKey::Command, "X"))
                            .into_any_element(),
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child("Undo:")
                            .child(chord(h::KbdKey::Command, "Z"))
                            .child(light_chord(h::KbdKey::Command, "Z"))
                            .into_any_element(),
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child("Redo:")
                            .child(
                                h::Kbd::new()
                                    .child(h::KbdAbbr::new(h::KbdKey::Command))
                                    .child(h::KbdAbbr::new(h::KbdKey::Shift))
                                    .child(h::KbdContent::new().child("Z")),
                            )
                            .child(
                                h::Kbd::new()
                                    .variant(h::KbdVariant::Light)
                                    .child(h::KbdAbbr::new(h::KbdKey::Command))
                                    .child(h::KbdAbbr::new(h::KbdKey::Shift))
                                    .child(h::KbdContent::new().child("Z")),
                            )
                            .into_any_element(),
                    ]),
                ),
                (
                    "Navigation Keys",
                    spaced_rows(vec![
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                gpui::div()
                                    .text_size(px(14.))
                                    .text_color(muted)
                                    .child("Arrow Keys:"),
                            )
                            .child(abbr(h::KbdKey::Up))
                            .child(abbr(h::KbdKey::Down))
                            .child(abbr(h::KbdKey::Left))
                            .child(abbr(h::KbdKey::Right))
                            .into_any_element(),
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                gpui::div()
                                    .text_size(px(14.))
                                    .text_color(muted)
                                    .child("Page Navigation:"),
                            )
                            .child(abbr(h::KbdKey::PageUp))
                            .child(abbr(h::KbdKey::PageDown))
                            .child(abbr(h::KbdKey::Home))
                            .child(abbr(h::KbdKey::End))
                            .into_any_element(),
                    ]),
                ),
                (
                    "Inline Usage",
                    spaced_rows(vec![
                        prose(vec![
                            word("Press"),
                            content("Esc"),
                            word("to close the dialog."),
                        ]),
                        prose(vec![
                            word("Use"),
                            chord(h::KbdKey::Command, "K"),
                            word("to open the command palette."),
                        ]),
                        prose(vec![
                            word("Navigate with"),
                            abbr(h::KbdKey::Up),
                            word("and"),
                            abbr(h::KbdKey::Down),
                            word("arrow keys."),
                        ]),
                        prose(vec![
                            word("Save your work with"),
                            chord(h::KbdKey::Command, "S"),
                            word("regularly."),
                        ]),
                    ]),
                ),
                (
                    "Instructional Text",
                    gpui::div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .rounded(cx.layout().radius_lg())
                        .bg(cx.colors().surface.background)
                        .p(px(16.))
                        .child(
                            gpui::div()
                                .text_size(px(14.))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child("Quick Actions"),
                        )
                        .children(
                            [
                                ("• Open search:", h::KbdKey::Command, "K"),
                                ("• Toggle sidebar:", h::KbdKey::Command, "B"),
                                ("• New file:", h::KbdKey::Command, "N"),
                                ("• Quick save:", h::KbdKey::Command, "S"),
                            ]
                            .into_iter()
                            .map(|(label, key, letter)| {
                                prose(vec![
                                    word(label),
                                    chord(key, letter),
                                ])
                            })
                            .collect::<Vec<_>>(),
                        )
                        .into_any_element(),
                ),
                (
                    "Special Keys",
                    col(vec![
                        prose(vec![
                            word("Press"),
                            abbr(h::KbdKey::Enter),
                            word("to confirm or"),
                            abbr(h::KbdKey::Escape),
                            word("to cancel."),
                        ]),
                        prose(vec![
                            word("Use"),
                            abbr(h::KbdKey::Tab),
                            word("to navigate between form fields and"),
                            h::Kbd::new()
                                .child(h::KbdAbbr::new(h::KbdKey::Shift))
                                .child(h::KbdAbbr::new(h::KbdKey::Tab))
                                .into_any_element(),
                            word("to go back."),
                        ]),
                        prose(vec![
                            word("Hold"),
                            abbr(h::KbdKey::Space),
                            word("to temporarily enable panning mode."),
                        ]),
                    ]),
                ),
                (
                    "Styling Overrides",
                    "`radius(px)` replaces the `--radius-lg` corners; the arrow keys show it on the same symbols v3's Navigation Keys composes.",
                    row(vec![
                        h::KbdKey::Left,
                        h::KbdKey::Right,
                        h::KbdKey::Up,
                        h::KbdKey::Down,
                        h::KbdKey::Home,
                        h::KbdKey::End,
                    ]
                    .into_iter()
                    .map(|key| {
                        h::Kbd::new()
                            .radius(px(3.))
                            .child(h::KbdAbbr::new(key))
                            .into_any_element()
                    })
                    .collect()),
                ),
            ],
            cx,
        )
    }

    pub fn page_typography(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let scale = [
            (
                h::TypographyType::H1,
                "h1",
                "36px / 600 / 1.11 / tight",
                "Build better interfaces",
            ),
            (
                h::TypographyType::H2,
                "h2",
                "30px / 600 / 1.17 / tight",
                "Built for the intelligence age",
            ),
            (
                h::TypographyType::H3,
                "h3",
                "24px / 600 / 1.25 / tight",
                "Pricing on your terms",
            ),
            (
                h::TypographyType::H4,
                "h4",
                "20px / 600 / 1.33 / tight",
                "Apply to the startup program",
            ),
            (
                h::TypographyType::H5,
                "h5",
                "18px / 600 / 1.39 / tight",
                "Card titles",
            ),
            (
                h::TypographyType::H6,
                "h6",
                "16px / 600 / 1.50 / tight",
                "Smaller feature headers",
            ),
            (
                h::TypographyType::Body,
                "body",
                "16px / 400 / 1.75",
                "Primary body text used across documentation, marketing copy, and descriptions.",
            ),
            (
                h::TypographyType::BodySm,
                "body-sm",
                "14px / 400 / 1.50",
                "Secondary body, table cells, navigation, and sidebar items.",
            ),
            (
                h::TypographyType::BodyXs,
                "body-xs",
                "12px / 400 / 1.25",
                "Captions, badges, helper text, and fine print.",
            ),
            (
                h::TypographyType::Code,
                "code",
                "14px / mono",
                "pnpm add @heroui/react",
            ),
        ];
        let muted = cx.colors().muted;
        // Like the scale samples, allow the space at a line break to hang
        // outside the column. The final space keeps the last word subject
        // to the same width limit as every other word.
        let text = cx.text_system();
        let body_space = text.layout_width(
            text.resolve_font(&gpui::font(crate::app::BODY_FONT)),
            h::TypographyType::Body.metrics().0,
            ' ',
        );
        let paragraph = |copy: &'static str| {
            BodyCopy(
                gpui::div().flex().flex_col().child(
                    h::Typography::paragraph(h::ParagraphSize::Base, format!("{copy} "))
                        .font_family(crate::app::BODY_FONT)
                        .sx(|el| el.mr(-body_space)),
                ),
            )
        };
        component_doc_page!(
            "Typography",
            crate::pages::Page::Typography.description(),
            crate::pages::Page::Typography.import_line(),
            vec![
                (
                    "Usage",
                    wide_col(vec![
                        h::Typography::new("Build better interfaces")
                            .kind(h::TypographyType::H1).font_family(crate::app::HEADING_FONT)
                            .into_any_element(),
                        h::Typography::new("Typography that stays semantic")
                            .kind(h::TypographyType::H2).font_family(crate::app::HEADING_FONT)
                            .into_any_element(),
                        h::Typography::new("Composable by default")
                            .kind(h::TypographyType::H3).font_family(crate::app::HEADING_FONT)
                            .into_any_element(),
                        h::Typography::new("Small heading")
                            .kind(h::TypographyType::H4).font_family(crate::app::HEADING_FONT)
                            .into_any_element(),
                        paragraph("HeroUI Typography uses React Aria Components Text as the \
                             primitive, with semantic typography types and render-prop \
                             polymorphism.")
                        .into_any_element(),
                        h::Typography::new("Smaller muted body copy for secondary descriptions.")
                            .kind(h::TypographyType::BodySm)
                            .color(h::TextColor::Muted)
                            .into_any_element(),
                        h::Typography::new("pnpm add @heroui/react")
                            .kind(h::TypographyType::Code)
                            .into_any_element(),
                    ]),
                ),
                (
                    "Scale",
                    gpui::div()
                        .id("typography-scale")
                        .flex().flex_col().w_full().min_h_0().overflow_scroll()
                        .children(scale.iter().enumerate().map(|(i, (kind, name, meta, sample))| {
                            let family = match kind {
                                h::TypographyType::Code => crate::app::MONO_FONT,
                                h::TypographyType::Body => crate::app::BODY_FONT,
                                h::TypographyType::BodySm | h::TypographyType::BodyXs => crate::app::FONT_FAMILY,
                                _ => crate::app::HEADING_FONT,
                            };
                            // GPUI counts the space after a word before deciding
                            // to wrap it. CSS discards that space at the break.
                            // Reserve one measured space beyond the column, and
                            // give the last word the same fit test as the others.
                            let (sample, hanging_space) = if matches!(kind, h::TypographyType::H1 | h::TypographyType::H2 | h::TypographyType::H3 | h::TypographyType::H4 | h::TypographyType::H5 | h::TypographyType::H6) {
                                let mut font = gpui::font(family);
                                font.weight = gpui::FontWeight::SEMIBOLD;
                                let text = cx.text_system();
                                let space = text.layout_width(text.resolve_font(&font), kind.metrics().0, ' ');
                                (format!("{sample} "), space)
                            } else {
                                (sample.to_string(), px(0.))
                            };
                            // The tagged grid keeps the 160px metadata column even
                            // on phones. Only the sample wraps, after the 32px gap.
                            gpui::div().flex().flex_shrink_0().min_w(px(360.))
                                .items_center().gap_x(px(32.)).py(px(20.))
                                .when(i > 0, |row| row.border_t_1().border_color(cx.colors().border))
                                .child(gpui::div().w(px(160.)).flex_shrink_0().flex().flex_col().gap(px(2.))
                                    .child(gpui::div().text_size(px(14.)).line_height(px(20.)).font_weight(gpui::FontWeight::SEMIBOLD).child(*name))
                                    .child(gpui::div().text_size(px(12.)).line_height(px(16.)).whitespace_nowrap().text_color(muted).child(*meta)))
                                .child(h::Typography::new(sample).kind(*kind).font_family(family)
                                    .sx(|el| el.flex_1().min_w_0().mr(-hanging_space)))
                        })).into_any_element(),
                ),
                (
                    "Primitives",
                    wide_col(vec![
                        h::Typography::heading(1, "Dashboard").font_family(crate::app::HEADING_FONT).into_any_element(),
                        paragraph("Convenience primitives are thin wrappers over Typography, so you can choose explicit composition without learning a second styling system.").into_any_element(),
                        h::Typography::paragraph(h::ParagraphSize::Sm,
                            "Paragraph supports base, sm, and xs sizes.")
                            .color(h::TextColor::Muted).into_any_element(),
                        h::Typography::code("Typography.Code").into_any_element(),
                    ]),
                ),
                (
                    "Prose",
                    h::Prose::new()
                        .sx(|el| el.w_full().max_w(px(576.)).flex().flex_col().gap(px(12.)))
                        .child(h::Typography::heading(1, "Prose title").font_family(crate::app::HEADING_FONT))
                        .child(paragraph("Prose is for authored content where the markup is already semantic and HeroUI applies the default typography rhythm."))
                        .child(h::Typography::heading(2, "Section title").font_family(crate::app::HEADING_FONT))
                        .child(
                            BodyCopy(gpui::div().flex().flex_wrap().items_center().gap_x(px(4.))
                                .children("Inline code like render receives the same code treatment as the Typography primitive."
                                    .split_whitespace().map(|word| {
                                        if word == "render" {
                                            h::Typography::code(word).sx(|el| el.py_0().relative().top(px(1.)))
                                        } else {
                                            h::Typography::new(word).font_family(crate::app::BODY_FONT)
                                        }
                                    }))),
                        )
                        .into_any_element(),
                ),
                (
                    "Render Props", "In GPUI the parent supplies semantics separately from the visual type.",
                    wide_col(vec![
                        h::Typography::heading(1, "H1 visual style, h2 semantic element").font_family(crate::app::HEADING_FONT).into_any_element(),
                        paragraph("The render prop can swap the underlying element while preserving HeroUI props and styles.").into_any_element(),
                    ]),
                ),
                (
                    "Colors & weights",
                    col(vec![
                        h::Typography::new("Default foreground").font_family(crate::app::BODY_FONT).into_any_element(),
                        h::Typography::new("Muted foreground").font_family(crate::app::BODY_FONT)
                            .color(h::TextColor::Muted)
                            .into_any_element(),
                        h::Typography::new("Medium body")
                            .weight(h::FontWeight::Medium)
                            .into_any_element(),
                        h::Typography::new("Semibold body")
                            .weight(h::FontWeight::Semibold)
                            .into_any_element(),
                        h::Typography::new("Bold body")
                            .weight(h::FontWeight::Bold)
                            .into_any_element(),
                    ]),
                ),
                (
                    "Alignment & truncation",
                    wide_col(vec![
                        h::Typography::new("Centered against the measure")
                            .font_family(crate::app::BODY_FONT).align(h::TextAlign::Center)
                            .into_any_element(),
                        h::Typography::new("Aligned to the end")
                            .font_family(crate::app::BODY_FONT).align(h::TextAlign::End)
                            .into_any_element(),
                        h::Typography::new(
                            "Justify falls back to start alignment: gpui has no text-justify.",
                        )
                        .font_family(crate::app::BODY_FONT).align(h::TextAlign::Justify)
                        .into_any_element(),
                        gpui::div()
                            .w(px(220.))
                            .child(
                                h::Typography::new(
                                    "A long line that truncates to a single ellipsis at the \
                                     edge of its 220px box instead of wrapping.",
                                )
                                .font_family(crate::app::BODY_FONT).truncate(true),
                            )
                            .into_any_element(),
                    ]),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}
