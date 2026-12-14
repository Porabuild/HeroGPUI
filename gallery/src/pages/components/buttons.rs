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

fn formatting_group(id: &'static str, include_strike: bool) -> h::ToggleButtonGroup {
    let mut group = h::ToggleButtonGroup::new(id)
        .aria_label("Text formatting")
        .selection_mode(SelectionMode::Multiple)
        .separators(true);
    for (key, label, path) in [
        ("bold", "Bold", "herogpui/icons/toggle-bold.svg"),
        ("italic", "Italic", "herogpui/icons/toggle-italic.svg"),
        (
            "underline",
            "Underline",
            "herogpui/icons/toggle-underline.svg",
        ),
        (
            "strikethrough",
            "Strikethrough",
            "herogpui/icons/toggle-strikethrough.svg",
        ),
    ] {
        if include_strike || key != "strikethrough" {
            group = group.child_toggle(
                h::ToggleButton::new(el_id(format!("{id}-{key}")))
                    .key(key)
                    .is_icon_only(true)
                    .aria_label(label)
                    .child(gpui::svg().path(path)),
            );
        }
    }
    group
}

fn alignment_group(id: &'static str) -> h::ToggleButtonGroup {
    let mut group = h::ToggleButtonGroup::new(id)
        .aria_label("Text alignment")
        .selection_mode(SelectionMode::Single)
        .separators(true);
    for (key, label, path) in [
        ("left", "Left", "herogpui/icons/toggle-text-align-left.svg"),
        (
            "center",
            "Center",
            "herogpui/icons/toggle-text-align-center.svg",
        ),
        (
            "right",
            "Right",
            "herogpui/icons/toggle-text-align-right.svg",
        ),
    ] {
        group = group.child_toggle(
            h::ToggleButton::new(el_id(format!("{id}-{key}")))
                .key(key)
                .aria_label(label)
                .child(gpui::svg().path(path))
                .child(label),
        );
    }
    group
}

fn toggle_example(label: &'static str, group: h::ToggleButtonGroup, cx: &gpui::App) -> AnyElement {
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
        .child(group)
        .into_any_element()
}

fn group_icon(id: &'static str, label: &'static str, path: &'static str) -> h::Button {
    h::Button::new(id)
        .aria_label(label)
        .is_icon_only(true)
        .child(gpui::svg().path(path))
}

fn group_alignment(prefix: &'static str, justify: bool) -> h::ButtonGroup {
    let mut group = h::ButtonGroup::new().separators(true);
    for (key, label, path) in [
        (
            "left",
            "Align left",
            "herogpui/icons/toggle-text-align-left.svg",
        ),
        (
            "center",
            "Align center",
            "herogpui/icons/toggle-text-align-center.svg",
        ),
        (
            "right",
            "Align right",
            "herogpui/icons/toggle-text-align-right.svg",
        ),
        (
            "justify",
            "Justify",
            "herogpui/icons/group-text-align-justify.svg",
        ),
    ] {
        if justify || key != "justify" {
            group = group.button(
                h::Button::new(el_id(format!("{prefix}-{key}")))
                    .is_icon_only(true)
                    .aria_label(label)
                    .child(gpui::svg().path(path)),
            );
        }
    }
    group
}

fn group_caption(label: &'static str, group: h::ButtonGroup, cx: &gpui::App) -> AnyElement {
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
        .child(group)
        .into_any_element()
}

fn merge_actions() -> h::ButtonGroup {
    let more = group_icon(
        "bgu-merge-more",
        "More options",
        "herogpui/icons/accordion-chevron-down.svg",
    )
    .sx(|el| el.rounded_tl(px(0.)).rounded_bl(px(0.)));
    let menu = h::Dropdown::uncontrolled("bgu-merge-menu", more, vec![
        h::MenuItem::new("merge", "Create a merge commit")
            .description("All commits from this branch will be added to the base branch"),
        h::MenuItem::new("squash-and-merge", "Squash and merge")
            .description("The 14 commits from this branch will be combined into one commit in the base branch"),
        h::MenuItem::new("rebase-and-merge", "Rebase and merge")
            .description("The 14 commits from this branch will be rebased and added to the base branch"),
    ]).placement(h::Placement::BottomEnd).panel_max_width(px(290.));
    h::ButtonGroup::new()
        .separators(true)
        .button(h::Button::new("bgu-merge").label("Merge pull request"))
        .child(menu)
}

fn group_count(value: &'static str) -> h::Chip {
    h::Chip::new()
        .color(Color::Accent)
        .size(Size::Sm)
        .variant(h::ChipVariant::Soft)
        .child(h::ChipLabel::new().child(value))
}

fn group_actions() -> AnyElement {
    let group = || {
        h::ButtonGroup::new()
            .variant(Variant::Tertiary)
            .separators(true)
    };
    let more = "herogpui/icons/accordion-chevron-down.svg";
    gpui::div()
        .flex()
        .flex_wrap()
        .max_w_full()
        .gap_x(px(8.))
        .gap_y(px(16.))
        .child(
            group()
                .button(
                    h::Button::new("bgu-fork")
                        .aria_label("Fork 24")
                        .child(
                            gpui::svg()
                                .path("herogpui/icons/group-code-fork.svg")
                                .size(px(14.))
                                .mx(px(-2.)),
                        )
                        .child("Fork")
                        .child(group_count("24")),
                )
                .button(group_icon("bgu-fork-more", "More fork options", more)),
        )
        .child(
            group()
                .button(group_icon(
                    "bgu-qr",
                    "Show QR code",
                    "herogpui/icons/group-qr-code.svg",
                ))
                .button(h::Button::new("bgu-scan").label("Scan to pay")),
        )
        .child(
            group()
                .button(
                    h::Button::new("bgu-like")
                        .aria_label("2.4K")
                        .child(gpui::svg().path("herogpui/icons/group-thumbs-up.svg"))
                        .child(
                            gpui::div()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child("2.4K"),
                        ),
                )
                .button(group_icon(
                    "bgu-dislike",
                    "Dislike",
                    "herogpui/icons/group-thumbs-down.svg",
                )),
        )
        .child(
            group()
                .button(
                    h::Button::new("bgu-star")
                        .aria_label("Star")
                        .child(
                            gpui::svg()
                                .path("herogpui/icons/group-star.svg")
                                .size(px(14.))
                                .mx(px(-2.)),
                        )
                        .child("Star"),
                )
                .button(
                    h::Button::new("bgu-star-count")
                        .aria_label("104")
                        .padding_x(px(8.))
                        .child(group_count("104")),
                ),
        )
        .child(
            group()
                .button(
                    h::Button::new("bgu-pin")
                        .aria_label("Pinned")
                        .child(gpui::svg().path("herogpui/icons/group-pin.svg"))
                        .child("Pinned"),
                )
                .button(group_icon("bgu-pin-more", "More pin options", more)),
        )
        .into_any_element()
}

/// The multicolor mark needs an image, since GPUI's Svg is a tint mask.
#[derive(gpui::IntoElement)]
struct GoogleMark;

impl RenderOnce for GoogleMark {
    fn render(self, window: &mut gpui::Window, _: &mut gpui::App) -> impl IntoElement {
        let narrow = window.viewport_size().width < px(640.);
        gpui::img("herogpui/icons/social-google.svg")
            .size(px(if narrow { 20. } else { 16. }))
            .mx(px(-2.))
            .flex_shrink_0()
    }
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
                    specimen_body("btn-loading-state", row(vec![h::Button::new("btn-loading-state")
                        .aria_label(if self.button_upload_pending { "Uploading..." } else { "Upload File" })
                        .is_pending(self.button_upload_pending)
                        .content(move |state| {
                            if state.is_pending {
                                h::Spinner::new("btn-loading-state-spinner")
                                    .size(h::SpinnerSize::Sm)
                                    .current_color(pending_foreground)
                                    .into_any_element()
                            } else {
                                gpui::svg().path("herogpui/icons/paperclip.svg").into_any_element()
                            }
                        })
                        .child(if self.button_upload_pending { "Uploading..." } else { "Upload File" })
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
                    button_row(Variant::ALL
                        .iter()
                        .filter(|v| **v != Variant::DangerSoft)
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
                    "Social Buttons",
                    gpui::div().flex().flex_col().w_full().max_w(px(320.)).gap(px(12.))
                        .child(h::Button::new("btn-soc-1").aria_label("Sign in with Google")
                            .variant(Variant::Tertiary).full_width(true)
                            .child(GoogleMark).child("Sign in with Google"))
                        .child(h::Button::new("btn-soc-2").aria_label("Sign in with GitHub")
                            .variant(Variant::Tertiary).full_width(true)
                            .child(gpui::svg().path("herogpui/icons/social-github.svg"))
                            .child("Sign in with GitHub"))
                        .child(h::Button::new("btn-soc-3").aria_label("Sign in with Apple")
                            .variant(Variant::Tertiary).full_width(true)
                            .child(gpui::svg().path("herogpui/icons/social-logo-apple.svg"))
                            .child("Sign in with Apple"))
                        .into_any_element(),
                ),
                (
                    "Adding custom variants",
                    "A custom primary preset with semibold text, a pill radius and a dark-theme hover fill.",
                    {
                        let dark = cx.is_dark_theme();
                        let button = h::Button::new("btn-custom-primary")
                            .label("Custom Button")
                            .height(px(44.)).padding_x(px(24.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .sx(|el| el.rounded_full().text_color(gpui::white())
                                .when(dark, |el| el.bg(gpui::white().alpha(0.10)))
                                .shadow(vec![
                                    gpui::BoxShadow {
                                        color: gpui::black().alpha(0.10),
                                        offset: gpui::point(px(0.), px(4.)),
                                        blur_radius: px(6.), spread_radius: px(-1.), inset: false,
                                    },
                                    gpui::BoxShadow {
                                        color: gpui::black().alpha(0.10),
                                        offset: gpui::point(px(0.), px(2.)),
                                        blur_radius: px(4.), spread_radius: px(-2.), inset: false,
                                    },
                                ]));
                        if dark { button.hover_bg(gpui::white().alpha(0.15)) } else { button }
                            .into_any_element()
                    },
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
                    specimen_body(
                        "bgroup-usage",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .max_w_full()
                            .gap(px(24.))
                            .child(merge_actions())
                            .child(group_actions())
                            .child(
                                h::ButtonGroup::new()
                                    .variant(Variant::Tertiary)
                                    .separators(true)
                                    .button(
                                        h::Button::new("bgu-prev")
                                            .aria_label("Previous")
                                            .child(
                                                gpui::svg()
                                                    .path("herogpui/icons/group-chevron-left.svg")
                                            )
                                            .child("Previous")
                                    )
                                    .button(
                                        h::Button::new("bgu-next")
                                            .aria_label("Next")
                                            .child("Next")
                                            .child(
                                                gpui::svg()
                                                    .path("herogpui/icons/group-chevron-right.svg")
                                            )
                                    )
                            )
                            .child(
                                h::ButtonGroup::new()
                                    .variant(Variant::Tertiary)
                                    .separators(true)
                                    .button(
                                        h::Button::new("bgu-photos")
                                            .aria_label("Photos")
                                            .child(
                                                gpui::svg()
                                                    .path("herogpui/icons/group-picture.svg")
                                            )
                                            .child("Photos")
                                    )
                                    .button(
                                        h::Button::new("bgu-videos")
                                            .aria_label("Videos")
                                            .child(
                                                gpui::svg().path("herogpui/icons/group-video.svg")
                                            )
                                            .child("Videos")
                                    )
                                    .button(group_icon(
                                        "bgu-content-more",
                                        "More options",
                                        h::icons::ELLIPSIS
                                    ))
                            )
                            .child(
                                h::ButtonGroup::new()
                                    .variant(Variant::Tertiary)
                                    .separators(true)
                                    .button(h::Button::new("bgu-left").label("Left"))
                                    .button(h::Button::new("bgu-center").label("Center"))
                                    .button(h::Button::new("bgu-right").label("Right"))
                            )
                            .child(group_alignment("bgu-align", true).variant(Variant::Tertiary))
                            .into_any_element(),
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
                    gpui::div()
                        .flex()
                        .items_start()
                        .gap(px(32.))
                        .child(specimen_body(
                            "bgroup-orientation-horizontal",
                            group_caption(
                                "Horizontal",
                                group_alignment("bgo", true).variant(Variant::Tertiary),
                                cx
                            ),
                            cx
                        ))
                        .child(specimen_body(
                            "bgroup-orientation-vertical",
                            group_caption(
                                "Vertical",
                                group_alignment("bgv", true)
                                    .variant(Variant::Tertiary)
                                    .orientation(Orientation::Vertical)
                                    .sx(|el| el.self_center()),
                                cx
                            ),
                            cx
                        ))
                        .into_any_element(),
                ),
                (
                    "With Icons",
                    specimen_body(
                        "bgroup-icons",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .gap(px(24.))
                            .child(group_caption(
                                "With icons",
                                h::ButtonGroup::new()
                                    .variant(Variant::Secondary)
                                    .separators(true)
                                    .button(
                                        h::Button::new("bgi-search")
                                            .aria_label("Search")
                                            .child(gpui::svg().path(h::icons::GLOBE))
                                            .child("Search")
                                    )
                                    .button(
                                        h::Button::new("bgi-add")
                                            .aria_label("Add")
                                            .child(gpui::svg().path(h::icons::PLUS))
                                            .child("Add")
                                    )
                                    .button(
                                        h::Button::new("bgi-delete")
                                            .aria_label("Delete")
                                            .child(gpui::svg().path(h::icons::TRASH))
                                            .child("Delete")
                                    ),
                                cx
                            ))
                            .child(group_caption(
                                "Icon only buttons",
                                h::ButtonGroup::new()
                                    .variant(Variant::Tertiary)
                                    .separators(true)
                                    .button(group_icon(
                                        "bgi-search-only",
                                        "Search",
                                        h::icons::GLOBE
                                    ))
                                    .button(group_icon("bgi-add-only", "Add", h::icons::PLUS))
                                    .button(group_icon(
                                        "bgi-delete-only",
                                        "Delete",
                                        h::icons::TRASH
                                    )),
                                cx
                            ))
                            .into_any_element(),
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
                            .child(group_alignment("bgf", false).full_width(true))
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
                    gpui::div().flex().items_start().gap(px(32.))
                        .child(specimen_body("toggle-orientation-horizontal", toggle_example(
                            "Horizontal", formatting_group("toggle-orientation-horizontal", false), cx,
                        ), cx))
                        .child(specimen_body("toggle-orientation-vertical", toggle_example(
                            "Vertical", formatting_group("toggle-orientation-vertical", false)
                                .orientation(Orientation::Vertical), cx,
                        ), cx))
                        .into_any_element(),
                ),
                (
                    "Full Width",
                    specimen_body("toggle-full-width", gpui::div()
                        .w_full().max_w(px(448.)).flex().flex_col().gap(px(12.))
                        .child(formatting_group("toggle-format-full-width", true).full_width(true))
                        .child(alignment_group("toggle-full-width").full_width(true))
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
                    specimen_body("toggle-without-separator",
                        formatting_group("toggle-without-separator", true)
                            .separators(false)
                            .into_any_element(), cx),
                ),
                (
                    "Detached",
                    specimen_body("toggle-detached", gpui::div().flex().flex_col().gap(px(24.))
                        .child(toggle_example("Attached (default)", formatting_group("toggle-attached", true), cx))
                        .child(toggle_example("Detached", formatting_group("toggle-detached", true).is_detached(true), cx))
                        .into_any_element(), cx),
                ),
                (
                    "Selection Mode",
                    specimen_body("toggle-selection-mode", gpui::div().flex().flex_col().gap(px(24.))
                        .child(toggle_example("Single selection", alignment_group("toggle-selection-single")
                            .default_selected_keys(["center"]), cx))
                        .child(toggle_example("Multiple selection", formatting_group("toggle-selection-multiple", true)
                            .default_selected_keys(["bold", "underline"]), cx))
                        .into_any_element(), cx),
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
