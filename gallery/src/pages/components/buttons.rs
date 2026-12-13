//! Buttons gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

/// The tagged flex-wrap rows start each new line at the leading edge.
fn button_row(children: Vec<AnyElement>) -> AnyElement {
    gpui::div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.))
        .max_w_full()
        .children(children)
        .into_any_element()
}

impl Gallery {
    // ---------------------------------------------------------------------------
    // Buttons
    // ---------------------------------------------------------------------------

    pub fn page_button(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let clicks = self.button_clicks;
        let pending_foreground = cx.colors().accent.foreground;
        component_doc_page!(
            "Button",
            crate::pages::Page::Button.description(),
            crate::pages::Page::Button.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body("btn-usage", row(vec![h::Button::new("btn-usage")
                        .label("Click me")
                        .on_press(|_, _, _| println!("Button pressed"))
                        .into_any_element()]), cx),
                ),
                (
                    "Variants",
                    button_row(Variant::ALL
                        .iter()
                        .filter_map(|v| {
                            let key = format!("btn-v-{v:?}");
                            crate::control::specimen_wanted(&key, cx).then(|| {
                                h::Button::new(el_id(key))
                                    .label(v.label())
                                    .variant(*v)
                            })
                        })
                        .els()),
                ),
                (
                    "Outline Variant",
                    "Compare a standalone outline with the shared border of three grouped buttons.",
                    specimen_body(
                        "btn-outline-variant",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(24.))
                            .child(
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .gap(px(8.))
                                    .child(
                                        h::a11y::static_text("outline-button-caption", "Button", cx)
                                            .text_size(px(14.))
                                            .line_height(px(20.))
                                            .text_color(cx.colors().muted),
                                    )
                                    .child(
                                        h::Button::new("outline-button")
                                            .variant(Variant::Outline)
                                            .label("Outline"),
                                    ),
                            )
                            .child(
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .gap(px(8.))
                                    .child(
                                        h::a11y::static_text("outline-group-caption", "ButtonGroup", cx)
                                            .text_size(px(14.))
                                            .line_height(px(20.))
                                            .text_color(cx.colors().muted),
                                    )
                                    .child(
                                        h::ButtonGroup::new()
                                            .id("outline-group")
                                            .variant(Variant::Outline)
                                            .button(h::Button::new("outline-first").label("First"))
                                            .button(h::Button::new("outline-second").label("Second"))
                                            .button(h::Button::new("outline-third").label("Third")),
                                    ),
                            )
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Sizes",
                    row(Size::ALL
                        .iter()
                        .filter_map(|s| {
                            let key = format!("btn-s-{s:?}");
                            crate::control::specimen_wanted(&key, cx).then(|| {
                                h::Button::new(el_id(key))
                                    .label(s.label())
                                    .size(*s)
                            })
                        })
                        .els()),
                ),
                (
                    "With Icons",
                    button_row(vec![
                        h::Button::new("btn-i-1").aria_label("Search")
                            .child(gpui::svg().path(h::icons::GLOBE))
                            .child("Search")
                            .into_any_element(),
                        h::Button::new("btn-i-2").aria_label("Add Member")
                            .variant(Variant::Secondary)
                            .child(gpui::svg().path(h::icons::PLUS))
                            .child("Add Member")
                            .into_any_element(),
                        h::Button::new("btn-i-3").aria_label("Email")
                            .variant(Variant::Tertiary)
                            .child(gpui::svg().path(h::icons::MAIL))
                            .child("Email")
                            .into_any_element(),
                        h::Button::new("btn-i-4").aria_label("Delete")
                            .variant(Variant::Danger)
                            .child(gpui::svg().path(h::icons::TRASH))
                            .child("Delete")
                            .into_any_element(),
                    ]),
                ),
                (
                    "Icon Only",
                    row(vec![
                        h::Button::new("btn-io-1").aria_label("More options")
                            .is_icon_only(true)
                            .variant(Variant::Tertiary)
                            .child(gpui::svg().path(h::icons::ELLIPSIS))
                            .into_any_element(),
                        h::Button::new("btn-io-2").aria_label("Settings")
                            .is_icon_only(true)
                            .variant(Variant::Secondary)
                            .child(gpui::svg().path(h::icons::GEAR))
                            .into_any_element(),
                        h::Button::new("btn-io-3").aria_label("Delete")
                            .is_icon_only(true)
                            .variant(Variant::Danger)
                            .child(gpui::svg().path(h::icons::TRASH))
                            .into_any_element(),
                    ]),
                ),
                (
                    "Loading", "A static pending button: the spinner replaces the label's leading slot while `is_pending` holds, and the caller decides when the work is done.",
                    specimen_body("btn-loading", row(vec![h::Button::new("btn-loading").aria_label("Uploading...")
                        .is_pending(true)
                        .content(move |state| {
                            gpui::div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .when(state.is_pending, |content| {
                                    content.child(
                                        h::Spinner::new("btn-loading-spinner")
                                            .size(h::SpinnerSize::Sm)
                                            .current_color(pending_foreground),
                                    )
                                })
                                .child("Uploading...")
                                .into_any_element()
                        })
                        .into_any_element()]), cx),
                ),
                (
                    "Loading State", "The caller owns the pending window: pressing starts an upload and the state resets itself after two seconds.",
                    specimen_body("btn-loading-state", row(vec![h::Button::new("btn-loading-state").aria_label("Upload File")
                        .is_pending(self.button_upload_pending)
                        .content(move |state| {
                            gpui::div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .when(state.is_pending, |content| {
                                    content.child(
                                        h::Spinner::new("btn-loading-state-spinner")
                                            .size(h::SpinnerSize::Sm)
                                            .current_color(pending_foreground),
                                    )
                                })
                                .child(if state.is_pending {
                                    "Uploading..."
                                } else {
                                    "Upload File"
                                })
                                .into_any_element()
                        })
                        .on_press({
                            let gallery = cx.entity().downgrade();
                            move |_, window, cx: &mut gpui::App| {
                                if let Some(gallery) = gallery.upgrade() {
                                    gallery.update(cx, |gallery, cx| {
                                        gallery.button_upload_pending = true;
                                        cx.notify();
                                    });
                                }
                                let gallery = gallery.clone();
                                window
                                    .spawn(cx, async move |cx| {
                                        cx.background_executor()
                                            .timer(std::time::Duration::from_millis(2000))
                                            .await;
                                        cx.update(|_, cx| {
                                            if let Some(gallery) = gallery.upgrade() {
                                                gallery.update(cx, |gallery, cx| {
                                                    gallery.button_upload_pending = false;
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .ok();
                                    })
                                    .detach();
                            }
                        })
                        .into_any_element()]), cx),
                ),
                (
                    "Full Width",
                    // v3 stretches two `fullWidth` buttons inside a 400px
                    // column; `full_width` resolves against its container, so
                    // the container is what has to be definite.
                    gpui::div()
                        .flex()
                        .flex_col()
                        .w_full().max_w(px(400.))
                        .gap(px(12.))
                        .child(
                            h::Button::new("btn-full")
                                .label("Primary Button")
                                .full_width(true),
                        )
                        .child(
                            h::Button::new("btn-full-icon").aria_label("With Icon")
                                .full_width(true)
                                .child(gpui::svg().path(h::icons::PLUS))
                                .child("With Icon"),
                        )
                        .into_any_element(),
                ),
                (
                    "Disabled State",
                    row(Variant::ALL
                        .iter()
                        .filter_map(|v| {
                            let key = format!("btn-d-{v:?}");
                            crate::control::specimen_wanted(&key, cx).then(|| {
                                h::Button::new(el_id(key))
                                    .label(v.label())
                                    .variant(*v)
                                    .is_disabled(true)
                            })
                        })
                        .els()),
                ),
                (
                    "Social Buttons", "Full-width tertiary buttons behind a leading brand mark. The marks are trademarks, so this example shows the same layout with its own glyphs.",
                    col(vec![
                        gpui::div()
                            .flex()
                            .flex_col()
                            .w(px(280.))
                            .gap(px(12.))
                            .child(
                                h::Button::new("btn-soc-1").aria_label("Sign in with Email")
                                    .variant(Variant::Tertiary)
                                    .full_width(true)
                                    .child(icon(h::icons::MAIL, cx))
                                    .child("Sign in with Email"),
                            )
                            .child(
                                h::Button::new("btn-soc-2").aria_label("Sign in with a passkey")
                                    .variant(Variant::Tertiary)
                                    .full_width(true)
                                    .child(icon(h::icons::KEY, cx))
                                    .child("Sign in with a passkey"),
                            )
                            .child(
                                h::Button::new("btn-soc-3").aria_label("Single sign-on")
                                    .variant(Variant::Tertiary)
                                    .full_width(true)
                                    .child(icon(h::icons::GLOBE, cx))
                                    .child("Single sign-on"),
                            )
                            .into_any_element(),
                    ]),
                ),
                (
                    "Adding custom variants", "Fix a preset in place: a constructor layers its own radius and emphasis on top of the base, and callers keep the plain `Button` API.",
                    row({
                        let custom_button = |id: &'static str, label: &'static str| {
                            h::Button::new(id)
                                .label(label)
                                .variant(Variant::Secondary)
                                .size(Size::Lg)
                                .sx(|el| el.rounded_full())
                        };
                        vec![
                            custom_button("btn-custom-primary", "Custom Button")
                                .into_any_element(),
                            custom_button("btn-custom-secondary", "Another Preset")
                                .into_any_element(),
                        ]
                    }),
                ),
                (
                    "Pixel Geometry", "`width`, `min_width`, `height` and `padding_x` set the box in place of the size ladder. An explicit pixel `width` beats `full_width`, and the pressed skin keeps the fixed box.",
                    specimen_body("btn-pixel-geometry", row(vec![gpui::div()
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .child(
                            h::Button::new("btn-geom-sized")
                                .label("200 x 56")
                                .width(px(200.))
                                .height(px(56.)),
                        )
                        .child(
                            h::Button::new("btn-geom-roomy")
                                .label("Roomy")
                                .padding_x(px(32.)),
                        )
                        .child(
                            h::Button::new("btn-geom-min")
                                .label("Min 160")
                                .min_width(px(160.)),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Text Metrics", "`text_size` and `font_weight` restyle the label in place of the size step's `text-sm font-medium`; a Tailwind step keeps its paired leading.",
                    specimen_body("btn-text-metrics", row(vec![
                        h::Button::new("btn-metrics-large")
                            .label("18px SemiBold")
                            .text_size(px(18.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .into_any_element(),
                        h::Button::new("btn-metrics-small")
                            .label("12px medium")
                            .text_size(px(12.))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Flex Fill", "`grow` is v3's `flex-1` plus `min-w-0`: the growing buttons share the row's free width and compress below their content width when the row is tight, while the fixed one keeps its own.",
                    specimen_body("btn-flex-fill", row(vec![gpui::div()
                        .flex()
                        .w(px(400.))
                        .gap(px(8.))
                        .child(h::Button::new("btn-grow-fill").label("Fill").grow(true))
                        .child(h::Button::new("btn-grow-share").label("Shares too").grow(true))
                        .child(h::Button::new("btn-grow-fixed").label("Fixed"))
                        .into_any_element()]), cx),
                ),
                (
                    "Press handler",
                    col(vec![h::Button::new("btn-press")
                        .label(format!("Pressed {clicks} times"))
                        .on_press(cx.listener(|this, _, _, cx| {
                            this.button_clicks += 1;
                            cx.notify();
                        }))
                        .into_any_element()]),
                ),
                (
                    "Sx slot", "Components with an `sx` slot also implement GPUI's `Styled` trait. Its methods and `sx` refine the same root after the variant and theme values; later calls win for properties both set.",
                    row(vec![
                        h::Button::new("btn-sx-sized")
                            .label("200x56")
                            // The slot owns the footprint: an enlargement, not
                            // a shrink, so the label's own content size never
                            // overflows the overridden box.
                            .sx(|el| el.w(px(200.)).h(px(56.)))
                            .into_any_element(),
                        h::Button::new("btn-sx-tinted")
                            .label("Orange")
                            .sx(|el| {
                                el.bg(gpui::rgba(0xffa500ff))
                                    .text_color(gpui::rgba(0x000000ff))
                            })
                            .into_any_element(),
                        h::Button::new("btn-styled-root")
                            .label("Direct Styled")
                            .bg(gpui::rgba(0x7828c8ff))
                            .text_color(gpui::rgba(0xffffffff))
                            .rounded(px(12.))
                            .into_any_element(),
                    ]),
                ),
                (
                    "Custom hover fill", "An `sx` background alone holds through hover, because the fade would otherwise ease the variant colour back over the override. `hover_bg` names the other end instead, so a caller-owned surface keeps the `transition-colors` fade.",
                    row(vec![
                        h::Button::new("btn-hover-bg-sx")
                            .label("Tinted hover")
                            .sx(|el| {
                                el.bg(gpui::rgba(0xffa500ff))
                                    .text_color(gpui::rgba(0x000000ff))
                            })
                            .hover_bg(gpui::rgba(0xcc7000ff))
                            .into_any_element(),
                        h::Button::new("btn-hover-bg-variant")
                            .label("Variant resting fill")
                            .variant(Variant::Secondary)
                            // No `sx`: the fade still rests on the variant's
                            // own colour and only the hover end is replaced.
                            .hover_bg(gpui::rgba(0x7828c8ff))
                            .into_any_element(),
                    ]),
                ),
                (
                    "Styling Overrides",
                    "`radius` sets the corners; `sx` squares the top-left corner, including while pressed.",
                    specimen_body("btn-styling", row(vec![h::Button::new("btn-styling")
                        .radius(px(8.))
                        .sx(|el| el.rounded_tl(px(0.)))
                        .label("Click me")
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_button_group(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Button Group",
            crate::pages::Page::ButtonGroup.description(),
            crate::pages::Page::ButtonGroup.import_line(),
            vec![
                (
                    "Usage",
                    // v3 composes icon+label buttons as children; `content`
                    // reproduces that order while `label` stays the accessible
                    // name (v3's `aria-label` on icon-only members). Closest
                    // glyph substitutions: CodeFork→GitBranch, QrCode→
                    // LayoutGrid, TextAlignLeft/Right/Justify→TextAlignStart/
                    // End/Menu. v3's Dropdown around the merge chevron cannot
                    // compose — `ButtonGroup::button` takes a `Button` only.
                    specimen_body(
                        "bgroup-usage",
                        {
                            let fg = cx.colors().foreground;
                            let accent_fg = cx.colors().accent.foreground;
                            let icon_only =
                                |id: &'static str,
                                 name: &'static str,
                                 ic: h::IconName,
                                 sz: Option<f32>,
                                 color: gpui::Hsla| {
                                    h::Button::new(id).is_icon_only(true).label(name).content(
                                        move |_| {
                                            let icon = h::Icon::new(ic).color(color);
                                            match sz {
                                                Some(s) => icon.size(px(s)).into_any_element(),
                                                None => icon.into_any_element(),
                                            }
                                        },
                                    )
                                };
                            let lead = |id: &'static str,
                                        name: &'static str,
                                        ic: h::IconName,
                                        sz: Option<f32>,
                                        text: &'static str,
                                        color: gpui::Hsla| {
                                h::Button::new(id).label(name).content(move |_| {
                                    let icon = h::Icon::new(ic).color(color);
                                    let icon = match sz {
                                        Some(s) => icon.size(px(s)).into_any_element(),
                                        None => icon.into_any_element(),
                                    };
                                    gpui::div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(icon)
                                        .child(text)
                                        .into_any_element()
                                })
                            };
                            gpui::div()
                                .flex()
                                .flex_col()
                                .items_start()
                                .gap(px(24.))
                                .child(
                                    h::ButtonGroup::new()
                                        .separators(true)
                                        .button(
                                            h::Button::new("bgu-merge").label("Merge pull request"),
                                        )
                                        .button(icon_only(
                                            "bgu-merge-more",
                                            "More options",
                                            h::IconName::ChevronDown,
                                            None,
                                            accent_fg,
                                        )),
                                )
                                .child(
                                    gpui::div()
                                        .flex()
                                        .flex_wrap()
                                        .gap_x(px(8.))
                                        .gap_y(px(16.))
                                        .children(vec![
                                            h::ButtonGroup::new()
                                                .variant(Variant::Tertiary)
                                                .separators(true)
                                                .button(
                                                    h::Button::new("bgu-fork")
                                                        .label("Fork 24")
                                                        .content(move |_| {
                                                            gpui::div()
                                                                .flex()
                                                                .items_center()
                                                                .gap(px(8.))
                                                                .child(
                                                                    h::Icon::new(
                                                                        h::IconName::GitBranch,
                                                                    )
                                                                    .size(px(14.))
                                                                    .color(fg),
                                                                )
                                                                .child("Fork")
                                                                .child(
                                                                    h::Chip::new()
                                                                        .color(Color::Accent)
                                                                        .size(Size::Sm)
                                                                        .variant(
                                                                            h::ChipVariant::Soft,
                                                                        )
                                                                        .child(
                                                                            h::ChipLabel::new()
                                                                                .child("24"),
                                                                        ),
                                                                )
                                                                .into_any_element()
                                                        }),
                                                )
                                                .button(icon_only(
                                                    "bgu-fork-more",
                                                    "More fork options",
                                                    h::IconName::ChevronDown,
                                                    None,
                                                    fg,
                                                )),
                                            h::ButtonGroup::new()
                                                .variant(Variant::Tertiary)
                                                .separators(true)
                                                .button(icon_only(
                                                    "bgu-qr",
                                                    "Show QR code",
                                                    h::IconName::LayoutGrid,
                                                    None,
                                                    fg,
                                                ))
                                                .button(
                                                    h::Button::new("bgu-scan").label("Scan to pay"),
                                                ),
                                            h::ButtonGroup::new()
                                                .variant(Variant::Tertiary)
                                                .separators(true)
                                                .button(
                                                    h::Button::new("bgu-like")
                                                        .label("2.4K")
                                                        .content(move |_| {
                                                            gpui::div()
                                                            .flex()
                                                            .items_center()
                                                            .gap(px(8.))
                                                            .child(
                                                                h::Icon::new(h::IconName::ThumbsUp)
                                                                    .color(fg),
                                                            )
                                                            .child(
                                                                gpui::div()
                                                                    .text_size(px(12.))
                                                                    .font_weight(
                                                                        gpui::FontWeight::SEMIBOLD,
                                                                    )
                                                                    .child("2.4K"),
                                                            )
                                                            .into_any_element()
                                                        }),
                                                )
                                                .button(icon_only(
                                                    "bgu-dislike",
                                                    "Dislike",
                                                    h::IconName::ThumbsDown,
                                                    None,
                                                    fg,
                                                )),
                                            h::ButtonGroup::new()
                                                .variant(Variant::Tertiary)
                                                .separators(true)
                                                .button(lead(
                                                    "bgu-star",
                                                    "Star",
                                                    h::IconName::Star,
                                                    Some(14.),
                                                    "Star",
                                                    fg,
                                                ))
                                                .button(
                                                    h::Button::new("bgu-star-count")
                                                        .label("104")
                                                        .padding_x(px(8.))
                                                        .content(move |_| {
                                                            h::Chip::new()
                                                                .color(Color::Accent)
                                                                .size(Size::Sm)
                                                                .variant(h::ChipVariant::Soft)
                                                                .child(
                                                                    h::ChipLabel::new()
                                                                        .child("104"),
                                                                )
                                                                .into_any_element()
                                                        }),
                                                ),
                                            h::ButtonGroup::new()
                                                .variant(Variant::Tertiary)
                                                .separators(true)
                                                .button(lead(
                                                    "bgu-pin",
                                                    "Pinned",
                                                    h::IconName::Pin,
                                                    None,
                                                    "Pinned",
                                                    fg,
                                                ))
                                                .button(icon_only(
                                                    "bgu-pin-more",
                                                    "More pin options",
                                                    h::IconName::ChevronDown,
                                                    None,
                                                    fg,
                                                )),
                                        ]),
                                )
                                .child(
                                    h::ButtonGroup::new()
                                        .variant(Variant::Tertiary)
                                        .separators(true)
                                        .button(lead(
                                            "bgu-prev",
                                            "Previous",
                                            h::IconName::ChevronLeft,
                                            None,
                                            "Previous",
                                            fg,
                                        ))
                                        .button(h::Button::new("bgu-next").label("Next").content(
                                            move |_| {
                                                gpui::div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(8.))
                                                    .child("Next")
                                                    .child(
                                                        h::Icon::new(h::IconName::ChevronRight)
                                                            .color(fg),
                                                    )
                                                    .into_any_element()
                                            },
                                        )),
                                )
                                .child(
                                    h::ButtonGroup::new()
                                        .variant(Variant::Tertiary)
                                        .separators(true)
                                        .button(lead(
                                            "bgu-photos",
                                            "Photos",
                                            h::IconName::Image,
                                            None,
                                            "Photos",
                                            fg,
                                        ))
                                        .button(lead(
                                            "bgu-videos",
                                            "Videos",
                                            h::IconName::Video,
                                            None,
                                            "Videos",
                                            fg,
                                        ))
                                        .button(icon_only(
                                            "bgu-content-more",
                                            "More options",
                                            h::IconName::Ellipsis,
                                            None,
                                            fg,
                                        )),
                                )
                                .child(
                                    h::ButtonGroup::new()
                                        .variant(Variant::Tertiary)
                                        .separators(true)
                                        .button(h::Button::new("bgu-left").label("Left"))
                                        .button(h::Button::new("bgu-center").label("Center"))
                                        .button(h::Button::new("bgu-right").label("Right")),
                                )
                                .child(
                                    h::ButtonGroup::new()
                                        .variant(Variant::Tertiary)
                                        .separators(true)
                                        .button(icon_only(
                                            "bgu-align-left",
                                            "Align left",
                                            h::IconName::TextAlignStart,
                                            None,
                                            fg,
                                        ))
                                        .button(icon_only(
                                            "bgu-align-center",
                                            "Align center",
                                            h::IconName::TextAlignCenter,
                                            None,
                                            fg,
                                        ))
                                        .button(icon_only(
                                            "bgu-align-right",
                                            "Align right",
                                            h::IconName::TextAlignEnd,
                                            None,
                                            fg,
                                        ))
                                        .button(icon_only(
                                            "bgu-align-justify",
                                            "Justify",
                                            h::IconName::Menu,
                                            None,
                                            fg,
                                        )),
                                )
                                .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "Variants",
                    gpui::div()
                        .flex()
                        .flex_col()
                        .gap(px(24.))
                        .children(
                            Variant::GROUP
                                .into_iter()
                                .filter(|v| *v != Variant::DangerSoft)
                                .filter_map(|v| {
                                    let key = format!("bgroup-v-{v:?}");
                                    crate::control::specimen_wanted(&key, cx).then(|| {
                                        gpui::div()
                                            .flex()
                                            .flex_col()
                                            .items_start()
                                            .gap(px(8.))
                                            .child(
                                                gpui::div()
                                                    .text_size(px(14.))
                                                    .line_height(px(20.))
                                                    .text_color(cx.colors().muted)
                                                    .child(v.label()),
                                            )
                                            .child(
                                                h::ButtonGroup::new()
                                                    .variant(v)
                                                    .separators(true)
                                                    .button(
                                                        h::Button::new(el_id(format!(
                                                            "bgv-{v:?}-1"
                                                        )))
                                                        .label("First"),
                                                    )
                                                    .button(
                                                        h::Button::new(el_id(format!(
                                                            "bgv-{v:?}-2"
                                                        )))
                                                        .label("Second"),
                                                    )
                                                    .button(
                                                        h::Button::new(el_id(format!(
                                                            "bgv-{v:?}-3"
                                                        )))
                                                        .label("Third"),
                                                    ),
                                            )
                                    })
                                })
                        )
                        .into_any_element(),
                ),
                (
                    "Danger Soft",
                    "ButtonGroup also inherits the danger-soft variant from Button.",
                    specimen_body(
                        "bgroup-v-DangerSoft",
                        h::ButtonGroup::new()
                            .variant(Variant::DangerSoft)
                            .separators(true)
                            .button(h::Button::new("bgv-DangerSoft-1").label("First"))
                            .button(h::Button::new("bgv-DangerSoft-2").label("Second"))
                            .button(h::Button::new("bgv-DangerSoft-3").label("Third"))
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Sizes",
                    gpui::div()
                        .flex()
                        .flex_col()
                        .gap(px(16.))
                        .children(Size::ALL.into_iter().filter_map(|sz| {
                            let key = format!("bgroup-size-{sz:?}");
                            crate::control::specimen_wanted(&key, cx).then(|| {
                                let label = if sz == Size::Md {
                                    "Medium (default)"
                                } else {
                                    sz.label()
                                };
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .gap(px(8.))
                                    .child(
                                        gpui::div()
                                            .text_size(px(14.))
                                            .line_height(px(20.))
                                            .text_color(cx.colors().muted)
                                            .child(label),
                                    )
                                    .child(
                                        h::ButtonGroup::new()
                                            .variant(Variant::Secondary)
                                            .size(sz)
                                            .separators(true)
                                            .button(
                                                h::Button::new(el_id(format!("bgs-{sz:?}-1")))
                                                    .label("First"),
                                            )
                                            .button(
                                                h::Button::new(el_id(format!("bgs-{sz:?}-2")))
                                                    .label("Second"),
                                            )
                                            .button(
                                                h::Button::new(el_id(format!("bgs-{sz:?}-3")))
                                                    .label("Third"),
                                            ),
                                    )
                            })
                        }))
                        .into_any_element(),
                ),
                (
                    "Orientation",
                    row(vec![
                        specimen_body(
                            "bgroup-orientation-horizontal",
                            h::ButtonGroup::new()
                                .variant(Variant::Secondary)
                                .separators(true)
                                .button(h::Button::new("bgo-l").label("Left"))
                                .button(h::Button::new("bgo-c").label("Center"))
                                .button(h::Button::new("bgo-r").label("Right"))
                                .into_any_element(),
                            cx
                        ),
                        specimen_body(
                            "bgroup-orientation-vertical",
                            h::ButtonGroup::new()
                                .variant(Variant::Secondary)
                                .orientation(Orientation::Vertical)
                                .separators(true)
                                .button(h::Button::new("bgv-top").label("Top"))
                                .button(h::Button::new("bgv-mid").label("Middle"))
                                .button(h::Button::new("bgv-bot").label("Bottom"))
                                .into_any_element(),
                            cx
                        ),
                    ]),
                ),
                (
                    "With Icons",
                    specimen_body(
                        "bgroup-icons",
                        row(vec![h::ButtonGroup::new()
                            .variant(Variant::Tertiary)
                            .separators(true)
                            .button(
                                h::Button::new("bgi-1")
                                    .aria_label("Fork")
                                    .child(icon(h::icons::COPY, cx))
                                    .child("Fork"),
                            )
                            .button(
                                h::Button::new("bgi-2")
                                    .aria_label("Star")
                                    .child(icon(h::icons::PLUS, cx))
                                    .child("Star"),
                            )
                            .button(
                                h::Button::new("bgi-3")
                                    .aria_label("More")
                                    .is_icon_only(true)
                                    .child(icon(h::icons::ELLIPSIS, cx)),
                            )
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Full Width",
                    specimen_body(
                        "bgroup-full-width",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .w_full()
                            .max_w(px(400.))
                            .child(
                                h::ButtonGroup::new()
                                    .full_width(true)
                                    .separators(true)
                                    .button(h::Button::new("bgf-1").label("First"))
                                    .button(h::Button::new("bgf-2").label("Second"))
                                    .button(h::Button::new("bgf-3").label("Third")),
                            )
                            .child({
                                let foreground = cx.colors().accent.foreground;
                                let align =
                                    |id: &'static str, name: &'static str, icon: h::IconName| {
                                        h::Button::new(id)
                                            .is_icon_only(true)
                                            .aria_label(name)
                                            .child(
                                                h::Icon::new(icon).size(px(16.)).color(foreground),
                                            )
                                    };
                                h::ButtonGroup::new()
                                    .full_width(true)
                                    .separators(true)
                                    .button(align(
                                        "bgf-left",
                                        "Align left",
                                        h::IconName::TextAlignStart,
                                    ))
                                    .button(align(
                                        "bgf-center",
                                        "Align center",
                                        h::IconName::TextAlignCenter,
                                    ))
                                    .button(align(
                                        "bgf-right",
                                        "Align right",
                                        h::IconName::TextAlignEnd,
                                    ))
                            })
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Disabled State",
                    specimen_body(
                        "bgroup-disabled",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .gap(px(24.))
                            .children(
                                [
                                    ("All buttons disabled", false),
                                    ("Group disabled, but one button overrides", true),
                                ]
                                .into_iter()
                                .map(|(label, enabled)| {
                                    let third = h::Button::new(el_id(format!("bgd-{enabled}-3")));
                                    gpui::div()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .gap(px(8.))
                                        .child(
                                            gpui::div()
                                                .text_size(px(14.))
                                                .line_height(px(20.))
                                                .text_color(cx.colors().muted)
                                                .child(label),
                                        )
                                        .child(
                                            h::ButtonGroup::new()
                                                .is_disabled(true)
                                                .separators(true)
                                                .button(
                                                    h::Button::new(el_id(format!(
                                                        "bgd-{enabled}-1"
                                                    )))
                                                    .label("First"),
                                                )
                                                .button(
                                                    h::Button::new(el_id(format!(
                                                        "bgd-{enabled}-2"
                                                    )))
                                                    .label("Second"),
                                                )
                                                .button(if enabled {
                                                    third
                                                        .is_disabled(false)
                                                        .label("Third (enabled)")
                                                } else {
                                                    third.label("Third")
                                                }),
                                        )
                                })
                            )
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Without Separator",
                    specimen_body(
                        "bgroup-without-separator",
                        h::ButtonGroup::new()
                            .button(h::Button::new("bgn-1").label("First"))
                            .button(h::Button::new("bgn-2").label("Second"))
                            .button(h::Button::new("bgn-3").label("Third"))
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Merged",
                    specimen_body(
                        "bgroup-merged",
                        row(vec![h::ButtonGroup::new()
                            .variant(Variant::Secondary)
                            .separators(true)
                            .button(h::Button::new("bg-1").label("Day"))
                            .button(h::Button::new("bg-2").label("Week"))
                            .button(h::Button::new("bg-3").label("Month"))
                            .into_any_element()]),
                        cx
                    ),
                ),
            ],
            cx,
        )
    }

    pub fn page_close_button(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let presses = self.close_button_presses;
        let accent = cx.colors().accent.color;
        component_doc_page!(
            "Close Button",
            crate::pages::Page::CloseButton.description(),
            crate::pages::Page::CloseButton.import_line(),
            vec![
                (
                    "Usage",
                    // v3's Usage is a bare default CloseButton.
                    specimen_body("close-usage", row(vec![h::CloseButton::new("cb-usage")
                        .into_any_element()]), cx),
                ),
                (
                    "Interactive",
                    specimen_body("close-interactive", col(vec![
                        h::CloseButton::new("cb-press")
                            .on_press(cx.listener(|this, _, _, cx| {
                                this.close_button_presses += 1;
                                cx.notify();
                            }))
                            .into_any_element(),
                        para(&format!("Pressed {presses} times"), cx),
                    ]), cx),
                ),
                (
                    "With Custom Icon",
                    specimen_body("close-custom-icon", row(vec![spec(
                        "Custom icon",
                        h::CloseButton::new("cb-icon-1").icon(icon(h::icons::CLOSE_CIRCLE, cx)),
                        cx,
                    )]), cx),
                ),
                (
                    "Hover Colour",
                    "`hover_bg` names the hover fill; it eases from the resting `--default` (or the `sx` background when one is set), the same contract as `Button`.",
                    specimen_body("close-hover-bg", row(vec![h::CloseButton::new("cb-hover-bg")
                        .hover_bg(accent)
                        .into_any_element()]), cx),
                ),
                (
                    "Render Function", "Hover, focus, or press the button to drive the custom icon from its live render state.",
                    specimen_body("close-render-state", {
                        let muted = cx.colors().muted;
                        let foreground = cx.colors().foreground;
                        col(vec![h::CloseButton::new("cb-render-state")
                            .content(move |state| {
                                gpui::svg()
                                    .size(px(16.))
                                    .path(if state.is_pressed {
                                        h::icons::CLOSE_CIRCLE
                                    } else {
                                        h::icons::CLOSE
                                    })
                                    .text_color(if state.is_disabled {
                                        muted
                                    } else if state.is_hovered || state.is_focused {
                                        foreground
                                    } else {
                                        muted
                                    })
                                    .into_any_element()
                            })
                            .into_any_element()])
                    }, cx)
                ),
                (
                    "Disabled",
                    specimen_body("close-disabled", row(vec![h::CloseButton::new("cb-disabled")
                        .is_disabled(true)
                        .into_any_element()]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius` sets the corners; `sx` squares the top-left corner, including while pressed.",
                    specimen_body("close-styling", row(vec![h::CloseButton::new("cb-styling")
                        .radius(px(4.))
                        .sx(|el| el.rounded_tl(px(0.)))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_toggle_button(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let liked = self.toggle_like;
        let single = self.toggle_single.clone();
        let multiple = self.toggle_multiple.clone();
        let accent = cx.colors().accent.color;
        component_doc_page!(
            "Toggle Button",
            crate::pages::Page::ToggleButton.description(),
            crate::pages::Page::ToggleButton.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body("toggle-usage", row(vec![h::ToggleButton::new("tb-usage")
                        .aria_label("Like")
                        .child(gpui::svg().path("herogpui/icons/toggle-heart.svg"))
                        .child("Like").into_any_element()]), cx),
                ),
                (
                    "Variants",
                    specimen_body("toggle-variants", row(vec![
                        h::ToggleButton::new("tb-v-default").aria_label("Default")
                            .child(gpui::svg().path("herogpui/icons/toggle-heart.svg"))
                            .child("Default").into_any_element(),
                        h::ToggleButton::new("tb-v-ghost").aria_label("Ghost").variant(h::ToggleVariant::Ghost)
                            .child(gpui::svg().path("herogpui/icons/toggle-heart.svg"))
                            .child("Ghost").into_any_element(),
                    ]), cx),
                ),
                (
                    "Icon Only",
                    specimen_body("toggle-icon-only", row(vec![
                        h::ToggleButton::new("tb-io-1").is_icon_only(true).aria_label("Like")
                            .child(gpui::svg().path("herogpui/icons/toggle-heart.svg")).into_any_element(),
                        h::ToggleButton::new("tb-io-2").is_icon_only(true).aria_label("Bookmark")
                            .variant(h::ToggleVariant::Ghost)
                            .child(gpui::svg().path("herogpui/icons/toggle-bookmark.svg")).into_any_element(),
                    ]), cx),
                ),
                (
                    "Sizes",
                    {
                        let mut labels = Vec::new();
                        let mut icons = Vec::new();
                        for (sz, label) in Size::ALL.into_iter().filter_map(|sz| {
                            let key = format!("toggle-size-{sz:?}");
                            crate::control::specimen_wanted(&key, cx).then(|| (sz, sz.label()))
                        }) {
                                labels.push(h::ToggleButton::new(el_id(format!("tb-sz-{sz:?}")))
                                    .aria_label(label).size(sz)
                                    .child(gpui::svg().path("herogpui/icons/toggle-heart.svg"))
                                    .child(label).into_any_element());
                                icons.push(h::ToggleButton::new(el_id(format!("tb-icon-sz-{sz:?}")))
                                    .aria_label("Like").is_icon_only(true).size(sz)
                                    .child(gpui::svg().path("herogpui/icons/toggle-heart.svg")).into_any_element());
                        }
                        gpui::div().flex().flex_col().items_start().gap(px(24.))
                            .child(row(labels)).child(row(icons)).into_any_element()
                    },
                ),
                (
                    "Orientation",
                    row(vec![specimen_body("toggle-orientation-horizontal", h::ToggleButtonGroup::new("toggle-orientation-horizontal")
                            .aria_label("Horizontal time scale")
                            .separators(true)
                            .child_toggle(h::ToggleButton::new("tbo-h-1").label("Day"))
                            .child_toggle(h::ToggleButton::new("tbo-h-2").label("Week"))
                            .child_toggle(h::ToggleButton::new("tbo-h-3").label("Month"))
                            .into_any_element(), cx),
                        specimen_body("toggle-orientation-vertical", h::ToggleButtonGroup::new("toggle-orientation-vertical")
                            .aria_label("Vertical time scale")
                            .orientation(Orientation::Vertical)
                            .separators(true)
                            .child_toggle(h::ToggleButton::new("tbo-v-1").label("Day"))
                            .child_toggle(h::ToggleButton::new("tbo-v-2").label("Week"))
                            .child_toggle(h::ToggleButton::new("tbo-v-3").label("Month"))
                            .into_any_element(), cx),
                    ]),
                ),
                (
                    "Full Width",
                    specimen_body("toggle-full-width", gpui::div()
                        .w_full().max_w(px(448.)).flex().flex_col().gap(px(12.))
                        .child(
                            h::ToggleButtonGroup::new("toggle-format-full-width")
                                .aria_label("Text formatting")
                                .full_width(true)
                                .selection_mode(SelectionMode::Multiple)
                                .separators(true)
                                .child_toggle(h::ToggleButton::new("tbf-bold").is_icon_only(true).aria_label("Bold").child(h::Icon::new(h::IconName::Bold)))
                                .child_toggle(h::ToggleButton::new("tbf-italic").is_icon_only(true).aria_label("Italic").child(h::Icon::new(h::IconName::Italic)))
                                .child_toggle(h::ToggleButton::new("tbf-underline").is_icon_only(true).aria_label("Underline").child(h::Icon::new(h::IconName::Underline)))
                                .child_toggle(h::ToggleButton::new("tbf-strike").is_icon_only(true).aria_label("Strikethrough").child(h::Icon::new(h::IconName::Strikethrough))),
                        )
                        .child(
                            h::ToggleButtonGroup::new("toggle-full-width")
                                .aria_label("Switch state")
                                .full_width(true)
                                .separators(true)
                                .child_toggle(h::ToggleButton::new("tbf-1").aria_label("Left").child(h::Icon::new(h::IconName::TextAlignStart)).child("Left"))
                                .child_toggle(h::ToggleButton::new("tbf-2").aria_label("Center").child(h::Icon::new(h::IconName::TextAlignCenter)).child("Center"))
                                .child_toggle(h::ToggleButton::new("tbf-3").aria_label("Right").child(h::Icon::new(h::IconName::TextAlignEnd)).child("Right")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Disabled",
                    specimen_body("toggle-disabled", row(vec![
                        h::ToggleButton::new("tb-dis-1").aria_label("Like").is_disabled(true)
                            .child(gpui::svg().path("herogpui/icons/toggle-heart.svg"))
                            .child("Like").into_any_element(),
                        h::ToggleButton::new("tb-dis-2").aria_label("Like").default_selected(true).is_disabled(true)
                            .child(gpui::svg().path("herogpui/icons/toggle-heart-fill.svg"))
                            .child("Like").into_any_element(),
                    ]), cx),
                ),
                (
                    "Without Separator",
                    specimen_body("toggle-without-separator", row(vec![h::ToggleButtonGroup::new("toggle-without-separator")
                        .aria_label("Options")
                        // v3: omit the `<ToggleButtonGroup.Separator />` child
                        // composition — the port's default draws no dividers.
                        .child_toggle(h::ToggleButton::new("tbn-1").label("One"))
                        .child_toggle(h::ToggleButton::new("tbn-2").label("Two"))
                        .child_toggle(h::ToggleButton::new("tbn-3").label("Three"))
                        .into_any_element()]), cx),
                ),
                (
                    "Detached", "`is_detached` separates the buttons with gaps instead of connecting them; the attached icon group above the detached one shows the default for contrast.",
                    specimen_body("toggle-detached", col(vec![
                        h::ToggleButtonGroup::new("toggle-attached")
                            .aria_label("Attached actions")
                            .separators(true)
                            .child_toggle(
                                h::ToggleButton::new("tbatt-1")
                                    .is_icon_only(true)
                                    .aria_label("Favorite")
                                    .child(icon(h::icons::HEART, cx)),
                            )
                            .child_toggle(
                                h::ToggleButton::new("tbatt-2")
                                    .is_icon_only(true)
                                    .aria_label("Settings")
                                    .child(icon(h::icons::GEAR, cx)),
                            )
                            .child_toggle(
                                h::ToggleButton::new("tbatt-3")
                                    .is_icon_only(true)
                                    .aria_label("Mail")
                                    .child(icon(h::icons::MAIL, cx)),
                            )
                            .into_any_element(),
                        h::ToggleButtonGroup::new("toggle-detached")
                            .aria_label("Detached actions")
                            .is_detached(true)
                            .child_toggle(
                                h::ToggleButton::new("tbd-1")
                                    .is_icon_only(true)
                                    .aria_label("Favorite")
                                    .child(icon(h::icons::HEART, cx)),
                            )
                            .child_toggle(
                                h::ToggleButton::new("tbd-2")
                                    .is_icon_only(true)
                                    .aria_label("Settings")
                                    .child(icon(h::icons::GEAR, cx)),
                            )
                            .child_toggle(
                                h::ToggleButton::new("tbd-3")
                                    .is_icon_only(true)
                                    .aria_label("Mail")
                                    .child(icon(h::icons::MAIL, cx)),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Selection Mode", "Single: exactly one member stays selected.",
                    specimen_body("toggle-selection-mode", col(vec![
                        h::ToggleButtonGroup::new("toggle-selection-single")
                            .aria_label("Single choice")
                            .selection_mode(SelectionMode::Single)
                            .separators(true)
                            .child_toggle(h::ToggleButton::new("tbsm-s-1").key("a").label("A"))
                            .child_toggle(h::ToggleButton::new("tbsm-s-2").key("b").label("B"))
                            .child_toggle(h::ToggleButton::new("tbsm-s-3").key("c").label("C"))
                            .into_any_element(),
                        para("Multiple: any number of members can be selected.", cx),
                        h::ToggleButtonGroup::new("toggle-selection-multiple")
                            .aria_label("Multiple choices")
                            .selection_mode(SelectionMode::Multiple)
                            .separators(true)
                            .child_toggle(h::ToggleButton::new("tbsm-m-1").key("a").label("A"))
                            .child_toggle(h::ToggleButton::new("tbsm-m-2").key("b").label("B"))
                            .child_toggle(h::ToggleButton::new("tbsm-m-3").key("c").label("C"))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Controlled",
                    {
                        let label = if liked { "Liked" } else { "Like" };
                        specimen_body("toggle-controlled", gpui::div().flex().flex_col().items_start().gap(px(16.))
                            .child(h::ToggleButton::new("tb-like").aria_label(label)
                                .is_selected(liked)
                                .child(gpui::svg().path(if liked { "herogpui/icons/toggle-heart-fill.svg" } else { "herogpui/icons/toggle-heart.svg" }))
                                .child(label)
                                .on_change(cx.listener(|this, v: &bool, _, cx| {
                                    this.toggle_like = *v;
                                    cx.notify();
                                })))
                            .child(gpui::div().flex().text_size(px(14.)).line_height(px(20.)).text_color(cx.colors().muted)
                                .child("Status: ")
                                .child(gpui::div().font_weight(gpui::FontWeight::MEDIUM)
                                    .child(if liked { "Selected" } else { "Not selected" })))
                            .into_any_element(), cx)
                    },
                ),
                (
                    "Hover Colour",
                    "`hover_bg` follows the Button resting-endpoint contract: the fade runs from the resting background to the named hover fill.",
                    specimen_body("toggle-hover-bg", row(vec![h::ToggleButton::new("tb-hover-bg")
                        .label("Hover")
                        .hover_bg(accent)
                        .into_any_element()]), cx),
                ),
                (
                    "Single selection",
                    specimen_body("toggle-single-selection", row(vec![h::ToggleButtonGroup::new("toggle-single")
                        .aria_label("Text alignment")
                        .selection_mode(SelectionMode::Single)
                        .separators(true)
                        .selected_keys(single.into_iter().collect::<Vec<_>>())
                        .child_toggle(h::ToggleButton::new("tb-left").key("left").label("Left"))
                        .child_toggle(
                            h::ToggleButton::new("tb-center")
                                .key("center")
                                .label("Center"),
                        )
                        .child_toggle(h::ToggleButton::new("tb-right").key("right").label("Right"))
                        .on_selection_change(cx.listener(|this, keys: &[SharedString], _, cx| {
                            this.toggle_single = keys.first().cloned();
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Multiple selection",
                    specimen_body("toggle-multiple-selection", row(vec![h::ToggleButtonGroup::new("toggle-multiple")
                        .aria_label("Text formatting")
                        .selection_mode(SelectionMode::Multiple)
                        .separators(true)
                        .selected_keys(multiple.iter().cloned().collect::<Vec<_>>())
                        .child_toggle(h::ToggleButton::new("tb-bold").key("bold").label("Bold"))
                        .child_toggle(
                            h::ToggleButton::new("tb-italic")
                                .key("italic")
                                .label("Italic"),
                        )
                        .child_toggle(
                            h::ToggleButton::new("tb-underline")
                                .key("underline")
                                .label("Underline"),
                        )
                        .on_change(cx.listener(|this, keys: &[SharedString], _, cx| {
                            this.toggle_multiple = keys.iter().cloned().collect();
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Default Selected Keys", "Uncontrolled: `defaultSelectedKeys` seeds the group's own selection, and the group keeps ownership from there — clicking a member still toggles it.",
                    specimen_body("toggle-default-selected-keys", col(vec![
                        h::ToggleButtonGroup::new("toggle-default-single")
                            .aria_label("Text alignment")
                            .selection_mode(SelectionMode::Single)
                            .separators(true)
                            .default_selected_keys(["center"])
                            .child_toggle(
                                h::ToggleButton::new("tbu-s-left").key("left").label("Left")
                            )
                            .child_toggle(
                                h::ToggleButton::new("tbu-s-center")
                                    .key("center")
                                    .label("Center"),
                            )
                            .child_toggle(
                                h::ToggleButton::new("tbu-s-right")
                                    .key("right")
                                    .label("Right"),
                            )
                            .into_any_element(),
                        para("Multiple: any number of members can be selected.", cx),
                        h::ToggleButtonGroup::new("toggle-default-multiple")
                            .aria_label("Text formatting")
                            .selection_mode(SelectionMode::Multiple)
                            .separators(true)
                            .default_selected_keys(["bold", "underline"])
                            .child_toggle(
                                h::ToggleButton::new("tbu-m-bold").key("bold").label("Bold")
                            )
                            .child_toggle(
                                h::ToggleButton::new("tbu-m-italic")
                                    .key("italic")
                                    .label("Italic"),
                            )
                            .child_toggle(
                                h::ToggleButton::new("tbu-m-underline")
                                    .key("underline")
                                    .label("Underline"),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Vertical",
                    specimen_body("toggle-vertical", row(vec![
                        h::ToggleButtonGroup::new("toggle-vertical")
                            .aria_label("Vertical position")
                            .orientation(Orientation::Vertical)
                            .separators(true)
                            .child_toggle(h::ToggleButton::new("tbv-1").label("Top"))
                            .child_toggle(h::ToggleButton::new("tbv-2").label("Bottom"))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius` sets the corners; `sx` squares the top-left corner, including while pressed.",
                    specimen_body("toggle-styling", row(vec![h::ToggleButton::new("tb-styling")
                        .radius(px(8.))
                        .sx(|el| el.rounded_tl(px(0.)))
                        .label("Bold")
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}
