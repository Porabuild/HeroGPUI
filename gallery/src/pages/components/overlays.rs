//! Overlays gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

// The custom cards are operable triggers even though they have no standard
// button label. Keep their title and description together for assistive input.
fn dialog_trigger_card(
    id: &'static str,
    title: &'static str,
    detail: &'static str,
    icon: &'static str,
    tone: Color,
    cx: &gpui::App,
) -> h::Button {
    let colors = cx.colors();
    let role = colors.role(tone);
    h::Button::new(id)
        .aria_label(format!("{title} {detail}"))
        .variant(Variant::Ghost)
        .height(px(80.))
        .padding_x(px(16.))
        .radius(px(16.))
        .sx(|el| {
            el.bg(colors.surface.background)
                .text_color(colors.foreground)
                .shadow(vec![gpui::BoxShadow {
                    color: gpui::black().alpha(0.05),
                    offset: gpui::point(px(0.), px(1.)),
                    blur_radius: px(2.),
                    spread_radius: px(0.),
                    inset: false,
                }])
        })
        .hover_bg(colors.surface_secondary)
        .child(
            gpui::div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    gpui::div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .size(px(48.))
                        .rounded(px(12.))
                        .bg(role.soft())
                        .child(
                            gpui::svg()
                                .path(icon)
                                .size(px(24.))
                                .text_color(role.soft_foreground(colors.foreground)),
                        ),
                )
                .child(
                    gpui::div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            gpui::div()
                                .text_size(px(14.))
                                .line_height(px(20.))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(
                            gpui::div()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .font_weight(gpui::FontWeight::NORMAL)
                                .text_color(colors.muted)
                                .child(detail),
                        ),
                ),
        )
}

/// Keep code in the paragraph's own shaping and wrapping pass. Splitting
/// text into flex items would also split the accessible sentence.
fn overlay_help(text: String, cx: &gpui::App) -> impl IntoElement {
    let colors = cx.colors();
    let mut spans = [
        "useState",
        "useOverlayState",
        "open()",
        "close()",
        "toggle()",
    ]
    .into_iter()
    .filter_map(|word| text.find(word).map(|start| start..start + word.len()))
    .collect::<Vec<_>>();
    spans.sort_by_key(|span| span.start);
    h::a11y::styled_text("method-help", text, cx, |caption| {
        caption
            .with_highlights(spans.iter().enumerate().map(|(index, span)| {
                (
                    span.clone(),
                    gpui::HighlightStyle {
                        color: Some(if index == 0 {
                            colors.foreground
                        } else {
                            colors.muted
                        }),
                        ..Default::default()
                    },
                )
            }))
            .with_font_family_overrides(
                spans
                    .into_iter()
                    .map(|span| (span, crate::app::MONO_FONT.into())),
            )
    })
    .text_color(colors.muted)
    .text_size(px(14.))
    .line_height(px(22.75))
    .whitespace_normal()
}

/// Keep both tagged compositions in a section. An isolated capture can
/// address either one, and an unfiltered open preview opens only the first.
fn controlled_examples(
    gallery: &Gallery,
    keys: [&'static str; 2],
    kind: &'static str,
    cx: &mut Context<'_, Gallery>,
) -> AnyElement {
    let noun = match kind {
        "Drawer" => "drawer",
        "Dialog" => "alert dialog",
        _ => "modal",
    };
    let mut stack = gpui::div()
        .id(el_id(format!("{}-examples", keys[0])))
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(448.))
        .max_h_full()
        .overflow_y_scroll()
        .gap(px(32.));
    let mut first_visible = true;
    for (index, key) in keys.into_iter().enumerate() {
        if !crate::control::specimen_wanted(key, cx) {
            continue;
        }
        let second = index == 1;
        let open = gallery.demo_flag(key, first_visible && gallery.overlays_open);
        first_visible = false;
        let (heading, help, title, body) = if second {
            (
                "With useOverlayState()",
                "Use the useOverlayState hook for a cleaner API with convenient methods like open(), close(), and toggle().".to_owned(),
                "Controlled with useOverlayState()",
                "The useOverlayState hook provides dedicated methods for common operations. No need to manually create callbacks—just use state.open(), state.close(), or state.toggle().".to_owned(),
            )
        } else {
            let extra = if kind == "Drawer" {
                ""
            } else {
                " Perfect for basic use cases."
            };
            let panel = if kind == "Dialog" { "dialog" } else { noun };
            (
                "With React.useState()",
                format!("Control the {noun} using React's useState hook for simple state management.{extra}"),
                "Controlled with useState()",
                format!("This {noun} is controlled by React's useState hook. Pass isOpen and onOpenChange props to manage the {panel} state externally."),
            )
        };
        let change = cx.listener(move |this, next: &bool, _, cx| {
            this.set_demo_flag(key, *next);
            cx.notify();
        });
        let close = |label: &'static str, variant: Variant| {
            h::Button::new(el_id(format!("{key}-{label}")))
                .label(label)
                .variant(variant)
                .on_press(cx.listener(move |this, _, _, cx| {
                    this.set_demo_flag(key, false);
                    cx.notify();
                }))
        };
        let tone = if second {
            Color::Success
        } else {
            Color::Accent
        };
        let panel = match kind {
            "Drawer" => h::Drawer::new()
                .id(key)
                .title(title)
                .is_open(open)
                .placement(h::DrawerPlacement::Right)
                .is_dismissible(true)
                .child(h::DrawerCloseTrigger::new())
                .child(h::a11y::static_text("drawer-copy", body, cx).whitespace_normal())
                .footer_child(close("Close", Variant::Primary))
                .on_open_change(change)
                .into_any_element(),
            "Dialog" => h::AlertDialog::new(title)
                .id(key)
                .is_open(open)
                .status(tone)
                .description(body)
                .child(h::AlertDialogCloseTrigger::new())
                .footer_child(close("Cancel", Variant::Tertiary))
                .footer_child(close("Confirm", Variant::Primary))
                .on_open_change(change)
                .into_any_element(),
            _ => h::Modal::new()
                .id(key)
                .title(title)
                .is_open(open)
                .is_dismissible(true)
                .panel_width(px(360.))
                .icon(h::icons::CHECK_CIRCLE)
                .icon_color(tone)
                .child(h::ModalCloseTrigger::new())
                .child(h::a11y::static_text("modal-copy", body, cx).whitespace_normal())
                .footer_child(close("Cancel", Variant::Secondary))
                .footer_child(close("Confirm", Variant::Primary))
                .on_open_change(change)
                .into_any_element(),
        };
        let action = |toggle: bool| {
            let label = if toggle {
                "Toggle".to_owned()
            } else {
                format!("Open {kind}")
            };
            let suffix = if toggle { "toggle" } else { "open" };
            h::Button::new(el_id(format!("{key}-{suffix}")))
                .label(label)
                .size(Size::Sm)
                .variant(if toggle {
                    Variant::Tertiary
                } else {
                    Variant::Secondary
                })
                .on_press(cx.listener(move |this, _, _, cx| {
                    this.set_demo_flag(key, !toggle || !open);
                    cx.notify();
                }))
        };
        let surface = h::Surface::new()
            .padding(px(16.))
            .gap(px(12.))
            .sx(|el| el.w_full().rounded(px(16.)).shadow_sm())
            .child(overlay_status(key, open, cx))
            .child(
                gpui::div()
                    .flex()
                    .gap(px(8.))
                    .child(action(false))
                    .child(action(true)),
            );
        stack = stack.child(
            gpui::div()
                .id(el_id(format!("{key}-example")))
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    h::a11y::static_text("method", heading, cx)
                        .text_size(px(18.))
                        .line_height(px(28.))
                        .font_weight(gpui::FontWeight::SEMIBOLD),
                )
                .child(overlay_help(help, cx))
                .child(surface)
                .child(gpui::div().absolute().child(panel)),
        );
    }
    stack.into_any_element()
}

fn dialog_example(
    key: &'static str,
    heading: &'static str,
    text: &str,
    trigger: &'static str,
    panel: AnyElement,
    cx: &mut Context<'_, Gallery>,
) -> gpui::Stateful<gpui::Div> {
    // Keep the inline code in the same paragraph and the panel out of
    // the layout flow, so opening a dialog cannot move its own trigger.
    let mut spans = ["false", "true", "slot=\"close\"", "close"]
        .into_iter()
        .filter(|word| *word != "close" || text.starts_with("Access the"))
        .filter_map(|word| {
            text.find(word)
                .map(|start| (start..start + word.len(), crate::app::MONO_FONT.into()))
        })
        .collect::<Vec<_>>();
    spans.sort_by_key(|(range, _)| range.start);
    gpui::div()
        .id(el_id(format!("{key}-example")))
        .flex()
        .flex_col()
        .w_full()
        .gap(px(8.))
        .child(
            h::a11y::static_text("method", heading, cx)
                .text_size(px(18.))
                .line_height(px(28.))
                .font_weight(gpui::FontWeight::SEMIBOLD),
        )
        .child(
            h::a11y::styled_text("help", text.to_owned(), cx, |caption| {
                // GPUI 0.3 applies family overrides only to complete runs.
                // Split at each code boundary, keeping the inherited color.
                caption
                    .with_highlights(
                        spans
                            .iter()
                            .map(|(range, _)| (range.clone(), gpui::HighlightStyle::default())),
                    )
                    .with_font_family_overrides(spans)
            })
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(cx.colors().muted),
        )
        .child(
            gpui::div().flex().child(
                h::Button::new(el_id(format!("{key}-open")))
                    .label(trigger)
                    .variant(Variant::Secondary)
                    .on_press(cx.listener(move |this, _, _, cx| {
                        this.set_demo_flag(key, true);
                        cx.notify();
                    })),
            ),
        )
        .child(gpui::div().absolute().child(panel))
}

fn close_examples(gallery: &Gallery, alert: bool, cx: &mut Context<'_, Gallery>) -> AnyElement {
    let (noun, trigger, keys) = if alert {
        ("dialog", "Open Dialog", ["ad-close", "ad-render-close"])
    } else {
        ("modal", "Open Modal", ["md-close", "md-render-close"])
    };
    let mut column = gpui::div()
        .flex()
        .flex_col()
        .gap(px(32.))
        .w(px(672.))
        .max_w_full();
    let mut first_visible = true;
    for (index, key) in keys.into_iter().enumerate() {
        if !crate::control::specimen_wanted(key, cx) {
            continue;
        }
        let slot = index == 0;
        let (heading, help, body, tone) = if slot {
            ("Using slot=\"close\"",
             format!("The simplest way to close a {noun}. Add slot=\"close\" to any Button component within the {noun}. When clicked, it will automatically close the {noun}."),
             format!("Click either button below - both have slot=\"close\" and will close the {noun} automatically."),
             Color::Accent)
        } else {
            ("Using Dialog render props",
             format!("Access the close method from the Dialog's render props. This gives you full control over when and how to close the {noun}, allowing you to add custom logic before closing."),
             "The buttons below use the close method from render props. You can add validation or other logic before calling renderProps.close().".to_owned(),
             Color::Success)
        };
        let change = cx.listener(move |this, open: &bool, _, cx| {
            this.set_demo_flag(key, *open);
            cx.notify();
        });
        let button = |label: &'static str, variant| {
            let button = h::Button::new(el_id(format!("{key}-{label}")))
                .label(label)
                .variant(variant);
            if slot {
                button
            } else {
                button.on_press(cx.listener(move |this, _, _, cx| {
                    this.set_demo_flag(key, false);
                    cx.notify();
                }))
            }
        };
        let cancel = button(
            "Cancel",
            if alert {
                Variant::Tertiary
            } else {
                Variant::Secondary
            },
        );
        let confirm = button("Confirm", Variant::Primary);
        let open = gallery.demo_flag(key, first_visible && gallery.overlays_open);
        first_visible = false;
        let panel = if alert {
            let dialog = h::AlertDialog::new(heading)
                .id(key)
                .is_open(open)
                .panel_width(px(400.))
                .status(tone)
                .description(body)
                .on_open_change(change);
            if slot {
                dialog.close_child(cancel).close_child(confirm)
            } else {
                dialog.footer_child(cancel).footer_child(confirm)
            }
            .into_any_element()
        } else {
            let modal = h::Modal::new()
                .id(key)
                .is_open(open)
                .panel_width(px(360.))
                .title(heading)
                .icon(if slot {
                    h::icons::INFO_CIRCLE
                } else {
                    h::icons::CHECK_CIRCLE
                })
                .icon_color(tone)
                .child(
                    h::a11y::static_text(el_id(format!("{key}-copy")), body, cx)
                        .whitespace_normal(),
                )
                .on_open_change(change);
            if slot {
                modal.close_child(cancel).close_child(confirm)
            } else {
                modal.footer_child(cancel).footer_child(confirm)
            }
            .into_any_element()
        };
        column = column.child(dialog_example(key, heading, &help, trigger, panel, cx));
    }
    column.into_any_element()
}

fn size_description(label: &str, alert: bool) -> String {
    let kind = if alert { "alert dialog" } else { "modal" };
    let size = label.to_ascii_lowercase();
    let details = match size.as_str() {
        "cover" => {
            let purpose = if alert { "critical confirmations that need" } else { "cover-style content that needs" };
            return format!("This {kind} uses the cover size variant. It spans the full screen with margins: 16px on mobile and 40px on desktop. Maintains rounded corners and standard padding. Perfect for {purpose} maximum width while preserving {kind} aesthetics.");
        }
        "full" => "It occupies the entire viewport without any margins, rounded corners, or shadows, creating a true fullscreen experience. Ideal for immersive content or full-page interactions.",
        _ => "On mobile devices, all sizes adapt to near full-width for optimal viewing. On desktop, each size provides a different maximum width to suit various content needs.",
    };
    format!("This {kind} uses the {size} size variant. {details}")
}

fn placement_examples(gallery: &Gallery, alert: bool, cx: &mut Context<'_, Gallery>) -> AnyElement {
    use h::ModalPlacement::{Auto, Bottom, Center, Top};
    let keys = if alert {
        ["ad-pl-auto", "ad-pl-top", "ad-pl-center", "ad-pl-bottom"]
    } else {
        [
            "md-place-auto",
            "md-place-top",
            "md-place-center",
            "md-place-bottom",
        ]
    };
    let placements = [
        ("Auto", Auto),
        ("Top", Top),
        ("Center", Center),
        ("Bottom", Bottom),
    ];
    let mut first_visible = true;
    overlay_row(keys.into_iter().zip(placements).filter_map(|(key, (label, placement))| {
        if !crate::control::specimen_wanted(key, cx) {
            return None;
        }
        let open = gallery.demo_flag(key, first_visible && gallery.overlays_open);
        first_visible = false;
        let change = cx.listener(move |this, v: &bool, _, cx| {
            this.set_demo_flag(key, *v);
            cx.notify();
        });
        let name = label.to_ascii_lowercase();
        let panel = if alert {
            let (heading, body) = if placement == Auto {
                ("Auto Placement".to_owned(), "Automatically positions at the bottom on mobile and center on desktop for optimal user experience.".to_owned())
            } else {
                (format!("{label} Position"), format!("This dialog is positioned at the {name} of the viewport. Critical confirmations are typically centered for maximum attention."))
            };
            h::AlertDialog::new(heading).id(key).is_open(open).placement(placement).panel_width(px(400.))
                .status(Color::Accent).description(body).child(h::AlertDialogCloseTrigger::new())
                .on_open_change(change).into_any_element()
        } else {
            h::Modal::new().id(key).is_open(open).placement(placement).panel_width(px(360.))
                .title(format!("Placement: {label}")).icon(h::IconName::Rocket.path()).icon_color(Color::Default)
                .child(h::ModalCloseTrigger::new())
                .child(h::a11y::static_text(el_id(format!("{key}-copy")), format!("This modal uses the {name} placement option. Try different placements to see how the modal positions itself on the screen."), cx).whitespace_normal())
                .close_child(h::Button::new(el_id(format!("{key}-continue"))).label("Continue").full_width(true))
                .on_open_change(change).into_any_element()
        };
        Some(overlay_frame(key, label, panel, false, cx))
    }))
}

// Keep the backdrop and keyboard examples independent. AlertDialog
// already disables both by default, whereas Modal enables both.
fn dismissal_examples(gallery: &Gallery, alert: bool, cx: &mut Context<'_, Gallery>) -> AnyElement {
    let examples = if alert {
        [
            ("ad-dismiss", "Controls whether the alert dialog can be dismissed by clicking the overlay backdrop. Alert dialogs typically require explicit action, so this defaults to false. Set to true for less critical confirmations."),
            ("ad-keyboard", "Controls whether the ESC key can dismiss the alert dialog. Alert dialogs typically require explicit action, so this defaults to true. When set to false, the ESC key will be enabled."),
        ]
    } else {
        [
            ("md-no-dismiss", "Controls whether the modal can be dismissed by clicking the overlay backdrop. Defaults to true. Set to false to require explicit close action."),
            ("md-keyboard", "Controls whether the ESC key can dismiss the modal. When set to true, the ESC key will be disabled and users must use explicit close actions."),
        ]
    };
    let mut column = gpui::div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .w(px(384.))
        .max_w_full();
    let mut first_visible = true;
    for (index, (key, text)) in examples.into_iter().enumerate() {
        if !crate::control::specimen_wanted(key, cx) {
            continue;
        }
        let keyboard = index == 1;
        let (name, title) = if keyboard {
            (
                "isKeyboardDismissDisabled",
                "isKeyboardDismissDisabled = true",
            )
        } else {
            ("isDismissable", "isDismissable = false")
        };
        let open = gallery.demo_flag(key, first_visible && gallery.overlays_open);
        first_visible = false;
        let change = cx.listener(move |this, v: &bool, _, cx| {
            this.set_demo_flag(key, *v);
            cx.notify();
        });
        let panel = if alert {
            h::AlertDialog::new(title).id(key).panel_width(px(400.))
                .description(if keyboard {
                    "Press ESC - nothing happens. You must use the action buttons to dismiss this alert dialog."
                } else {
                    "Try clicking outside this alert dialog on the overlay - it won't close. You must use the action buttons to dismiss it."
                })
                .is_open(open).is_dismissible(false).is_keyboard_dismiss_disabled(true)
                .child(h::AlertDialogCloseTrigger::new())
                .on_open_change(change).into_any_element()
        } else {
            h::Modal::new().id(key).title(title).panel_width(px(360.))
                .is_open(open).is_dismissible(keyboard).is_keyboard_dismiss_disabled(keyboard)
                .child(h::ModalCloseTrigger::new())
                .child(gpui::div().child(if keyboard {
                    "Press ESC - nothing happens. You must use the close button or click the overlay backdrop to dismiss this modal."
                } else {
                    "Try clicking outside this modal on the overlay - it won't close. You must use the close button or press ESC to dismiss it."
                }))
                .footer_child(h::Button::new(el_id(format!("{key}-close"))).label("Close").full_width(true)
                    .on_press(cx.listener(move |this, _, _, cx| {
                        this.set_demo_flag(key, false);
                        cx.notify();
                    })))
                .on_open_change(change).into_any_element()
        };
        column = column.child(dialog_example(
            key,
            name,
            text,
            if alert {
                "Open Alert Dialog"
            } else {
                "Open Modal"
            },
            panel,
            cx,
        ));
    }
    column.into_any_element()
}

impl Gallery {
    // Overlays
    // -----------------------------------------------------------------------

    pub fn page_alert_dialog(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let is_open = self.alert_dialog_open;
        component_doc_page!(
            "Alert Dialog",
            crate::pages::Page::AlertDialog.description(),
            crate::pages::Page::AlertDialog.import_line(),
            vec![
                (
                    "Usage",
                    // v3's Usage: a danger trigger, a danger-icon heading,
                    // a body that bolds the project name, and Cancel /
                    // "Delete Project" footer buttons.
                    stretch_col(vec![{
                        gpui::div()
                            .relative()
                            .flex()
                            .flex_col()
                            .items_center()
                            .w_full()
                            .child(
                            h::Button::new("ad-open")
                                .label("Delete Project")
                                .variant(Variant::Danger)
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.alert_dialog_open = true;
                                    cx.notify();
                                })),
                        )
                        .child(
                            h::AlertDialog::new("Delete project permanently?").id("ad-usage")
                                .status(Color::Danger)
                                .size(h::AlertDialogSize::Sm)
                                .is_open(is_open)
                                .child(h::AlertDialogCloseTrigger::new())
                                // v3 bolds the project name mid-sentence; gpui
                                // text has no inline span, so the paragraph
                                // flows as wrapped flex items instead.
                                .child(
                                    gpui::div()
                                        .flex()
                                        .flex_wrap()
                                        .child("This will permanently delete ")
                                        .child(
                                            gpui::div()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .child("My Awesome Project"),
                                        )
                                        .child(
                                            " and all of its data. This action cannot be undone.",
                                        ),
                                )
                                .footer_child(
                                    h::Button::new("ad-usage-cancel")
                                        .label("Cancel")
                                        .variant(Variant::Tertiary)
                                        .on_press(cx.listener(|this, _, _, cx| {
                                            this.alert_dialog_open = false;
                                            cx.notify();
                                        })),
                                )
                                .footer_child(
                                    h::Button::new("ad-usage-confirm")
                                        .label("Delete Project")
                                        .variant(Variant::Danger)
                                        .on_press(cx.listener(|this, _, _, cx| {
                                            this.alert_dialog_open = false;
                                            cx.notify();
                                        })),
                                )
                                .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                    this.alert_dialog_open = *v;
                                    cx.notify();
                                })),
                        )
                        .into_any_element()
                    }]),
                ),
                (
                    "Statuses",
                    gpui::div().flex().flex_wrap().gap(px(16.)).children([
                        ("ad-st-accent", Color::Accent, "Sign Out", "Sign out of your account?", "You'll need to sign in again to access your account. Any unsaved changes will be lost.", "Stay Signed In", "Sign Out"),
                        ("ad-st-success", Color::Success, "Complete Task", "Complete this task?", "This will mark the task as complete and notify all team members. The task will be moved to your completed list.", "Not Yet", "Mark Complete"),
                        ("ad-st-warning", Color::Warning, "Discard Changes", "Discard unsaved changes?", "You have unsaved changes that will be permanently lost. Are you sure you want to discard them?", "Keep Editing", "Discard"),
                        ("ad-st-danger", Color::Danger, "Delete Account", "Delete your account?", "This will permanently delete your account and remove all your data from our servers. This action is irreversible.", "Cancel", "Delete Account"),
                    ]
                    .into_iter()
                    .filter_map(|(key, status, trigger, heading, body, cancel, confirm)| {
                        if !crate::control::specimen_wanted(key, cx) {
                            return None;
                        }
                        let colors = cx.colors();
                        let role = colors.role(status);
                        let background = role.soft();
                        let foreground = role.soft_foreground(colors.foreground);
                        let hover = role.soft_hover();
                        let button = h::Button::new(el_id(format!("{key}-open")))
                            .label(trigger)
                            .sx(|el| el.bg(background).text_color(foreground))
                            .hover_bg(hover)
                            .on_press(cx.listener(move |this, _, _, cx| {
                                this.set_demo_flag(key, true);
                                cx.notify();
                            }));
                        let panel = h::AlertDialog::new(heading).id(key)
                            .panel_width(px(400.))
                            .description(body)
                            .is_open(self.demo_overlay(key))
                            .status(status)
                            .child(h::AlertDialogCloseTrigger::new())
                            .close_child(h::Button::new(el_id(format!("{key}-cancel")))
                                .label(cancel).variant(Variant::Tertiary))
                            .close_child(h::Button::new(el_id(format!("{key}-confirm")))
                                .label(confirm).variant(if status == Color::Danger {
                                    Variant::Danger
                                } else {
                                    Variant::Primary
                                }))
                            .on_open_change(cx.listener(move |this, v: &bool, _, cx| {
                                this.set_demo_flag(key, *v);
                                cx.notify();
                            }));
                        Some(gpui::div().relative().flex().child(button).child(panel))
                    })).into_any_element(),
                ),
                (
                    "Placements",
                    placement_examples(self, true, cx),
                ),
                (
                    "Sizes",
                    {
                        let mut first_visible = true;
                        overlay_row([
                            ("ad-size-xs", "Xs", h::AlertDialogSize::Xs),
                            ("ad-size-sm", "Sm", h::AlertDialogSize::Sm),
                            ("ad-size-md", "Md", h::AlertDialogSize::Md),
                            ("ad-size-lg", "Lg", h::AlertDialogSize::Lg),
                            ("ad-size-cover", "Cover", h::AlertDialogSize::Cover),
                        ]
                        .into_iter()
                        .filter_map(|(key, label, size)| {
                            if !crate::control::specimen_wanted(key, cx) {
                                return None;
                            }
                            let open = self.demo_flag(key, first_visible && self.overlays_open);
                            first_visible = false;
                            Some(overlay_frame(
                                key,
                                label,
                                h::AlertDialog::new(format!("Size: {label}")).id(key)
                                    .header_child(gpui::div().flex().flex_col().gap(px(12.))
                                        .child(gpui::div().flex().items_center().justify_center()
                                            .size(px(40.)).rounded(cx.layout().capped(cx.layout().radius_3xl()))
                                            .bg(cx.colors().default.color)
                                            .child(h::Icon::new(h::IconName::Rocket).size(px(20.)).color(cx.colors().foreground)))
                                        .child(gpui::div().text_size(px(16.)).line_height(px(24.))
                                            .font_weight(gpui::FontWeight::MEDIUM).child(format!("Size: {label}"))))
                                    .description(size_description(label, true))
                                    .is_open(open)
                                    .size(size)
                                    .child(h::AlertDialogCloseTrigger::new())
                                    .close_child(h::Button::new(el_id(format!("{key}-cancel")))
                                        .label("Cancel").variant(Variant::Tertiary))
                                    .close_child(h::Button::new(el_id(format!("{key}-confirm"))).label("Confirm"))
                                    .on_open_change(cx.listener(
                                        move |this, v: &bool, _, cx| {
                                            this.set_demo_flag(key, *v);
                                            cx.notify();
                                        },
                                    ))
                                    .into_any_element(),
                                false,
                                cx,
                            ))
                        }))
                    },
                ),
                (
                    "Controlled State",
                    "The two HeroUI examples use independent open flags in GPUI. Opening or closing either panel updates its status.",
                    controlled_examples(self, ["ad-controlled", "ad-overlay-state"], "Dialog", cx),
                ),
                (
                    "Custom Icon",
                    stretch_col(vec![overlay_demo(
                        "ad-icon",
                        "Open with a status icon",
                        h::AlertDialog::new("Heads up").id("ad-icon")
                            .description("The status picks the icon, so a warning dialog shows the warning glyph.")
                            .is_open(self.demo_overlay("ad-icon"))
                            .status(Color::Warning)
                            .child(h::AlertDialogCloseTrigger::new())
                            .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("ad-icon", *v);
                                cx.notify();
                            }))
                            .into_any_element(),
                        cx,
                    )]),
                ),
                (
                    "Custom Trigger",
                    stretch_col(vec![{
                        let open = self.demo_overlay("ad-custom");
                        gpui::div()
                            .relative()
                            .flex()
                            .flex_col()
                            .items_center()
                            .w_full()
                            .child(
                            dialog_trigger_card(
                                "ad-custom-trigger", "Delete Item", "Permanently remove this item",
                                h::icons::TRASH, Color::Danger, cx,
                            )
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.set_demo_flag("ad-custom", true);
                                    cx.notify();
                                })),
                        )
                        .child(
                            h::AlertDialog::new("Delete this item?").id("ad-custom")
                                .status(Color::Danger)
                                .description("Use AlertDialog.Trigger to create custom trigger elements beyond standard buttons. This example shows a card-style trigger with icons and descriptive text.")
                                .is_open(open)
                                .child(h::AlertDialogCloseTrigger::new())
                                .footer_child(
                                    h::Button::new("ad-custom-cancel")
                                        .label("Cancel")
                                        .variant(Variant::Tertiary)
                                        .on_press(cx.listener(|this, _, _, cx| {
                                            this.set_demo_flag("ad-custom", false);
                                            cx.notify();
                                        })),
                                )
                                .footer_child(
                                    h::Button::new("ad-custom-confirm")
                                        .label("Delete Item")
                                        .variant(Variant::Danger)
                                        .on_press(cx.listener(|this, _, _, cx| {
                                            this.set_demo_flag("ad-custom", false);
                                            cx.notify();
                                        })),
                                )
                                .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                    this.set_demo_flag("ad-custom", *v);
                                    cx.notify();
                                }))
                        )
                        .into_any_element()
                    }]),
                ),
                (
                    "Backdrop Variants",
                    overlay_row(herogpui_core::Backdrop::ALL
                        .iter()
                        .map(|backdrop| {
                            let key: &'static str = match backdrop {
                                herogpui_core::Backdrop::Opaque => "ad-bd-opaque",
                                herogpui_core::Backdrop::Blur => "ad-bd-blur",
                                herogpui_core::Backdrop::Transparent => "ad-bd-transparent",
                            };
                            let open = self.demo_overlay(key);
                            overlay_frame(
                                key,
                                backdrop.label(),
                                h::AlertDialog::new(format!("Backdrop: {}", backdrop.label())).id(key).panel_width(px(400.))
                                    .status(Color::Accent)
                                    .description(match backdrop {
                                        h::Backdrop::Opaque => "An opaque dark backdrop that completely obscures the background, providing maximum focus on the dialog.",
                                        h::Backdrop::Blur => "A blurred backdrop that softly obscures the background while maintaining visual context.",
                                        h::Backdrop::Transparent => "A transparent backdrop that keeps the background fully visible, useful for less critical confirmations.",
                                    })
                                    .is_open(open)
                                    .backdrop(*backdrop)
                                    .child(h::AlertDialogCloseTrigger::new())
                                    .on_open_change(cx.listener(
                                        move |this, v: &bool, _, cx| {
                                            this.set_demo_flag(key, *v);
                                            cx.notify();
                                        },
                                    ))
                                    .into_any_element(),
                                false,
                                cx,
                            )
                        })
                        ),
                ),
                (
                    "Custom Backdrop",
                    {
                        let key = "ad-custom-bd";
                        let colors = cx.colors();
                        let danger = colors.danger.soft();
                        let ink = colors.danger.soft_foreground(colors.foreground);
                        let (mid, bottom) = if cx.is_dark_theme() { (0.60, 0.95) } else { (0.50, 0.90) };
                        let red = gpui::Hsla::from(gpui::rgb(0x460809));
                        let title = "Permanently delete your account?";
                        specimen_body(key,
                            gpui::div().relative().flex()
                                .child(h::Button::new("ad-custom-bd-open")
                                    .label("Delete Account").variant(Variant::Danger)
                                    .on_press(cx.listener(move |this, _, _, cx| {
                                        this.set_demo_flag(key, true);
                                        cx.notify();
                                    })))
                                .child(h::AlertDialog::new(title).id(key)
                                    .panel_width(px(420.))
                                    .status(Color::Danger)
                                    .description("This action cannot be undone. All your data, settings, and content will be permanently removed from our servers. The dramatic red backdrop emphasizes the severity and irreversibility of this decision.")
                                    .is_open(self.demo_overlay(key))
                                    .backdrop_child(gpui::div().size_full().bg(colors.backdrop).flex().flex_col()
                                        .children([(0., mid), (mid, bottom)].into_iter().map(|(from, to)| {
                                            gpui::div().w_full().flex_1().bg(gpui::linear_gradient(180.,
                                                gpui::linear_color_stop(red.alpha(from), 0.),
                                                gpui::linear_color_stop(red.alpha(to), 1.)))
                                        })))
                                    .header_child(gpui::div().flex().flex_col().items_center().gap(px(12.))
                                        .child(gpui::div().flex().items_center().justify_center()
                                            .size(px(40.)).rounded(px(24.)).bg(danger)
                                            .child(gpui::svg().size(px(20.)).path(h::icons::WARNING_TRIANGLE).text_color(ink)))
                                        .child(gpui::div().text_center().text_size(px(16.)).line_height(px(24.))
                                            .font_weight(gpui::FontWeight::MEDIUM).child(title)))
                                    .child(h::AlertDialogCloseTrigger::new())
                                    .footer_child(gpui::div().flex().flex_col().w_full().gap(px(8.))
                                        .children([("ad-bd-delete", "Delete Forever", Variant::Danger),
                                            ("ad-bd-keep", "Keep Account", Variant::Primary)]
                                            .into_iter().map(|(id, label, variant)| {
                                                h::Button::new(id).label(label).variant(variant).full_width(true)
                                                    .on_press(cx.listener(move |this, _, _, cx| {
                                                        this.set_demo_flag(key, false);
                                                        cx.notify();
                                                    }))
                                            })))
                                    .on_open_change(cx.listener(move |this, v: &bool, _, cx| {
                                        this.set_demo_flag(key, *v);
                                        cx.notify();
                                    })))
                                .into_any_element(), cx)
                    },
                ),
                (
                    "Dismiss Behavior",
                    dismissal_examples(self, true, cx),
                ),
                (
                    "Close Methods",
                    "Use close_child for automatic dismissal or footer_child for caller-controlled actions.",
                    close_examples(self, true, cx),
                ),
                (
                    "Custom Animations",
                    stretch_col(vec![overlay_demo(
                        "ad-anim",
                        "Open and watch the panel",
                        h::AlertDialog::new("Animated").id("ad-anim")
                            .description("The panel shrinks in from 105% over 250ms and leaves at 95% over 100ms.")
                            .is_open(self.demo_overlay("ad-anim"))
                            .child(h::AlertDialogCloseTrigger::new())
                            .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("ad-anim", *v);
                                cx.notify();
                            }))
                            .into_any_element(),
                        cx,
                    )]),
                ),
                (
                    "Styling Overrides",
                    "`radius(px)` replaces the panel's default corner; the entry zoom interpolates the same value the panel paints.",
                    stretch_col(vec![overlay_demo(
                        "ad-styling",
                        "Open and watch the panel",
                        h::AlertDialog::new("Styled").id("ad-styling")
                            .description("A squared corner radius.")
                            .is_open(self.demo_overlay("ad-styling"))
                            .radius(px(12.))
                            .child(h::AlertDialogCloseTrigger::new())
                            .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("ad-styling", *v);
                                cx.notify();
                            }))
                            .into_any_element(),
                        cx,
                    )]),
                ),
            ],
            cx,
        )
    }

    pub fn page_drawer(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let is_open = self.drawer_open;
        component_doc_page!(
            "Drawer",
            crate::pages::Page::Drawer.description(),
            crate::pages::Page::Drawer.import_line(),
            vec![
                (
                    "Usage",
                    stretch_col(vec![gpui::div()
                        .relative()
                        .flex()
                        .flex_col()
                        .items_center()
                        .w_full()
                        .child(
                            h::Button::new("dr-open")
                                .label("Open Drawer")
                                .variant(Variant::Secondary)
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.drawer_open = true;
                                    cx.notify();
                                })),
                        )
                        .child(
                            h::Drawer::new()
                                .id("dr-usage")
                                .is_open(is_open)
                                .title("Drawer Title")
                                .placement(h::DrawerPlacement::Right)
                                .child(gpui::div().child(
                                    "This is a bottom drawer built with React Aria's Modal \
                                     component. It slides up from the bottom of the screen \
                                     with a smooth CSS transition.",
                                ))
                                .footer_child(
                                    h::Button::new("dr-cancel")
                                        .label("Cancel")
                                        .variant(Variant::Secondary)
                                        .on_press(cx.listener(|this, _, _, cx| {
                                            this.drawer_open = false;
                                            cx.notify();
                                        })),
                                )
                                .footer_child(
                                    h::Button::new("dr-confirm").label("Confirm").on_press(
                                        cx.listener(|this, _, _, cx| {
                                            this.drawer_open = false;
                                            cx.notify();
                                        }),
                                    )
                                )
                                .on_close(cx.listener(|this, _, _, cx| {
                                    this.drawer_open = false;
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),]),
                ),
                (
                    "Placement",
                    {
                        let mut first_visible = true;
                        overlay_row(
                            [
                                ("dr-bottom", "Bottom", h::DrawerPlacement::Bottom),
                                ("dr-top", "Top", h::DrawerPlacement::Top),
                                ("dr-left", "Left", h::DrawerPlacement::Left),
                                ("dr-right", "Right", h::DrawerPlacement::Right),
                            ]
                            .into_iter()
                            .filter_map(|(key, label, placement)| {
                                if !crate::control::specimen_wanted(key, cx) {
                                    return None;
                                }
                                let open = self.demo_flag(key, first_visible && self.overlays_open);
                                first_visible = false;
                                let drawer = h::Drawer::new()
                                    .id(key)
                                    .is_open(open)
                                    .placement(placement)
                                    .title(format!("{label} Drawer"))
                                    .is_dismissible(true)
                                    .child(h::DrawerCloseTrigger::new())
                                    .child(h::a11y::static_text(el_id(format!("{key}-copy")),
                                        format!("This drawer slides in from the {} edge of the screen.", label.to_lowercase()), cx).whitespace_normal())
                                    .footer_child(h::Button::new(el_id(format!("{key}-cancel"))).label("Cancel")
                                        .variant(Variant::Secondary).on_press(cx.listener(move |this, _, _, cx| {
                                            this.set_demo_flag(key, false);
                                            cx.notify();
                                        })))
                                    .footer_child(h::Button::new(el_id(format!("{key}-done"))).label("Done")
                                        .on_press(cx.listener(move |this, _, _, cx| {
                                            this.set_demo_flag(key, false);
                                            cx.notify();
                                        })));
                                // v3 composes the drag handle only on the vertical
                                // sheets: Bottom before the header, Top after the
                                // footer at the moving edge.
                                let drawer = if matches!(
                                    placement,
                                    h::DrawerPlacement::Bottom | h::DrawerPlacement::Top
                                ) {
                                    drawer.child(h::DrawerHandle::new())
                                } else {
                                    drawer
                                };
                                Some(overlay_frame(
                                    key,
                                    label,
                                    drawer
                                        .on_open_change(cx.listener(move |this, v: &bool, _, cx| {
                                            this.set_demo_flag(key, *v);
                                            cx.notify();
                                        }))
                                        .into_any_element(),
                                    false,
                                    cx,
                                ))
                            })
                        )
                    },
                ),
                (
                    "Non-Dismissable",
                    stretch_col(vec![overlay_demo(
                        "dr-no-dismiss",
                        "Open a non-dismissable drawer",
                        h::Drawer::new()
                            .id("dr-no-dismiss")
                            .is_open(self.demo_overlay("dr-no-dismiss"))
                            .title("Finish first")
                            .is_dismissible(false)
                            .is_keyboard_dismiss_disabled(true)
                            .child(gpui::div().child("The backdrop and Escape are both inert."))
                            .footer_child(
                                h::Button::new("dr-no-dismiss-ok").label("Done").on_press(
                                    cx.listener(|this, _, _, cx| {
                                        this.set_demo_flag("dr-no-dismiss", false);
                                        cx.notify();
                                    }),
                                ),
                            )
                            .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("dr-no-dismiss", *v);
                                cx.notify();
                            }))
                            .into_any_element(),
                        cx,
                    )]),
                ),
                (
                    "Scrollable Content",
                    stretch_col(vec![overlay_demo(
                        "dr-scroll",
                        "Open a long drawer",
                        h::Drawer::new()
                            .id("dr-scroll")
                            .is_open(self.demo_overlay("dr-scroll"))
                            .title("Release notes")
                            .is_dismissible(true)
                            .child(h::DrawerHandle::new())
                            .child(h::DrawerCloseTrigger::new())
                            .child(gpui::div().flex().flex_col().gap(px(8.)).children(
                                (1..=20).map(|n| {
                                    gpui::div().child(format!("Change {n} of twenty."))
                                }),
                            ),)
                            .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("dr-scroll", *v);
                                cx.notify();
                            }))
                            .into_any_element(),
                        cx,
                    )]),
                ),
                (
                    "Controlled State",
                    "The two HeroUI examples use independent open flags in GPUI. Opening or closing either panel updates its status.",
                    controlled_examples(self, ["dr-controlled", "dr-overlay-state"], "Drawer", cx),
                ),
                (
                    "With Form",
                    stretch_col(vec![overlay_demo(
                        "dr-form",
                        "Open a form drawer",
                        h::Drawer::new()
                            .id("dr-form")
                            .is_open(self.demo_overlay("dr-form"))
                            .title("New issue")
                            .is_dismissible(true)
                            .child(h::DrawerCloseTrigger::new())
                            .child(
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(12.))
                                    .child(
                                        h::TextField::new(self.demo_text("dr-form-title", "", cx))
                                            .label("Title"),
                                    )
                                    .child(
                                        h::TextArea::new(self.demo_text("dr-form-body", "", cx))
                                            .label("Description")
                                            .rows(3),
                                    ),
                            )
                            .footer_child(h::Button::new("dr-form-save").label("Create").on_press(
                                cx.listener(|this, _, _, cx| {
                                    this.set_demo_flag("dr-form", false);
                                    cx.notify();
                                }),
                            ))
                            .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("dr-form", *v);
                                cx.notify();
                            }))
                            .into_any_element(),
                        cx,
                    )]),
                ),
                (
                    "Navigation Drawer",
                    stretch_col(vec![overlay_demo(
                        "dr-nav",
                        "Open the navigation",
                        h::Drawer::new()
                            .id("dr-nav")
                            .is_open(self.demo_overlay("dr-nav"))
                            .placement(h::DrawerPlacement::Left)
                            .title("Menu")
                            .is_dismissible(true)
                            .child(h::DrawerCloseTrigger::new())
                            .child(h::ListBox::new(
                                "dr-nav-list",
                                vec![
                                    h::ListBoxItem::new("home", "Home"),
                                    h::ListBoxItem::new("projects", "Projects"),
                                    h::ListBoxItem::new("settings", "Settings"),
                                    h::ListBoxItem::separator(),
                                    h::ListBoxItem::new("logout", "Log out").danger(),
                                ],
                            ))
                            .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("dr-nav", *v);
                                cx.notify();
                            }))
                            .into_any_element(),
                        cx,
                    )]),
                ),
                (
                    "Backdrop Variants",
                    overlay_row(
                        herogpui_core::Backdrop::ALL
                            .iter()
                            .map(|backdrop| {
                                let key: &'static str = match backdrop {
                                    herogpui_core::Backdrop::Opaque => "dr-bd-opaque",
                                    herogpui_core::Backdrop::Blur => "dr-bd-blur",
                                    herogpui_core::Backdrop::Transparent => "dr-bd-transparent",
                                };
                                let open = self.demo_overlay(key);
                                overlay_frame(
                                    key,
                                    backdrop.label(),
                                    h::Drawer::new()
                                        .id(key)
                                        .is_open(open)
                                        .backdrop(*backdrop)
                                        .title(format!("Backdrop: {}", backdrop.label()))
                                        .is_dismissible(true)
                                        .child(h::DrawerHandle::new())
                                        .child(h::DrawerCloseTrigger::new())
                                        .child(h::a11y::static_text(el_id(format!("{key}-copy")), format!("This drawer uses the {} backdrop variant.", backdrop.label().to_ascii_lowercase()), cx).whitespace_normal())
                                        .footer_child(h::Button::new(el_id(format!("{key}-close"))).label("Close").full_width(true)
                                            .on_press(cx.listener(move |this, _, _, cx| {
                                                this.set_demo_flag(key, false);
                                                cx.notify();
                                            })))
                                        .on_open_change(cx.listener(
                                            move |this, v: &bool, _, cx| {
                                                this.set_demo_flag(key, *v);
                                                cx.notify();
                                            },
                                        ))
                                        .into_any_element(),
                                    false,
                                    cx,
                                )
                            })
                    ),
                ),
            ],
            cx,
        )
    }

    pub fn page_modal(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let is_open = self.modal_open;
        let md_form = self.demo_overlay("md-form");
        let md_custom = self.demo_overlay("md-custom");
        let md_bd_custom = self.demo_overlay("md-bd-custom");
        let md_anim = self.demo_overlay("md-anim");
        component_doc_page!(
            "Modal",
            crate::pages::Page::Modal.description(),
            crate::pages::Page::Modal.import_line(),
            vec![
                // v3's Usage: secondary "Open Modal" trigger, a rocket
                // icon over the "Welcome to HeroUI" heading, the library
                // description, and a full-width Continue that closes.
                (
                    "Usage",
                    specimen_body("md-usage", stretch_col(vec![
                        gpui::div()
                            .relative()
                            .flex()
                            .flex_col()
                            .items_center()
                            .w_full()
                            .child(
                            h::Button::new("md-open")
                                .label("Open Modal")
                                .variant(Variant::Secondary)
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.modal_open = true;
                                    cx.notify();
                                })),
                        )
                        .child(
                            h::Modal::new()
                                .id("md-usage")
                                .is_open(is_open)
                                // `Modal.Icon` sits above the heading.
                                .icon(h::IconName::Rocket.path())
                                .title("Welcome to HeroUI")
                                .is_dismissible(true)
                                .child(h::ModalCloseTrigger::new())
                                .child(gpui::div().child(
                                    "A beautiful, fast, and modern React UI library for building \
                                     accessible and customizable web applications with ease.",
                                ))
                                .footer_child(h::Button::new("md-ok")
                                    .label("Continue")
                                    .full_width(true)
                                    .on_press(cx.listener(|this, _, _, cx| {
                                        this.modal_open = false;
                                        cx.notify();
                                    })),
                                )
                                .on_close(cx.listener(|this, _, _, cx| {
                                    this.modal_open = false;
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                    ]), cx),
                ),
                (
                    "Sizes",
                    {
                        let mut first_visible = true;
                        overlay_row([
                            ("md-size-xs", "Xs", h::ModalSize::Xs),
                            ("md-size-sm", "Sm", h::ModalSize::Sm),
                            ("md-size-md", "Md", h::ModalSize::Md),
                            ("md-size-lg", "Lg", h::ModalSize::Lg),
                            ("md-size-cover", "Cover", h::ModalSize::Cover),
                            ("md-size-full", "Full", h::ModalSize::Full),
                        ]
                        .into_iter()
                        .filter_map(|(key, label, size)| {
                            if !crate::control::specimen_wanted(key, cx) {
                                return None;
                            }
                            let open = self.demo_flag(key, first_visible && self.overlays_open);
                            first_visible = false;
                            Some(overlay_frame(
                                key,
                                label,
                                h::Modal::new()
                                    .id(key)
                                    .is_open(open)
                                    .size(size)
                                    .title(format!("Size: {label}"))
                                    .is_dismissible(true)
                                    .child(h::ModalCloseTrigger::new())
                                    .icon(h::IconName::Rocket.path())
                                    .child(h::a11y::static_text(el_id(format!("{key}-copy")),
                                        size_description(label, false), cx).whitespace_normal())
                                    .close_child(h::Button::new(el_id(format!("{key}-cancel")))
                                        .label("Cancel").variant(Variant::Secondary))
                                    .close_child(h::Button::new(el_id(format!("{key}-confirm"))).label("Confirm"))
                                    .on_open_change(cx.listener(
                                        move |this, v: &bool, _, cx| {
                                            this.set_demo_flag(key, *v);
                                            cx.notify();
                                        },
                                    ))
                                    .into_any_element(),
                                false,
                                cx,
                            ))
                        }))
                    },
                ),
                (
                    "Placement",
                    placement_examples(self, false, cx),
                ),
                (
                    "Scroll Behavior",
                    {
                        let inside = crate::control::specimen_wanted("md-scroll-inside", cx);
                        let outside = crate::control::specimen_wanted("md-scroll-outside", cx);
                        let use_outside = outside && (!inside || self.demo_flag("md-scroll-mode", false));
                        let (key, label, scroll) = if use_outside {
                            ("md-scroll-outside", "Outside", h::ModalScroll::Outside)
                        } else {
                            ("md-scroll-inside", "Inside", h::ModalScroll::Inside)
                        };
                        gpui::div().flex().flex_col().gap(px(16.))
                            .when(inside && outside, |column| column.child(
                                h::RadioGroup::new("md-scroll-mode", vec![
                                    h::RadioOption::new("Inside").value("inside"),
                                    h::RadioOption::new("Outside").value("outside"),
                                ]).aria_label("Scroll behavior").orientation(Orientation::Horizontal)
                                    .value(if use_outside { "outside" } else { "inside" })
                                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                        this.set_demo_flag("md-scroll-mode", value.as_ref() == "outside");
                                        cx.notify();
                                    }))
                            ))
                            .child(overlay_demo(key, &format!("Open Modal ({label})"),
                                h::Modal::new().id(key).is_open(self.demo_overlay(key))
                                    .scroll(scroll).panel_width(px(360.)).title(format!("Scroll: {label}"))
                                    // v3 puts the explanation inside Modal.Header
                                    // (pinned with the heading); in the body it
                                    // would scroll away under `Inside`.
                                    .header_child(gpui::div().text_size(px(14.)).line_height(px(20.))
                                        .text_color(cx.colors().muted)
                                        .child("Compare scroll behaviors - inside keeps content scrollable within the modal, outside allows page scrolling"))
                                    .child(h::ModalCloseTrigger::new())
                                    .child(gpui::div().flex().flex_col().gap(px(12.))
                                        .children((1..=30).map(|n| gpui::div().flex_shrink_0()
                                            .child(format!("Paragraph {n}: Lorem ipsum dolor sit amet, consectetur adipiscing elit. Nullam pulvinar risus non risus hendrerit venenatis. Pellentesque sit amet hendrerit risus, sed porttitor quam.")))))
                                    .close_child(h::Button::new("md-scroll-cancel").label("Cancel").variant(Variant::Secondary))
                                    .close_child(h::Button::new("md-scroll-confirm").label("Confirm"))
                                    .on_open_change(cx.listener(move |this, v: &bool, _, cx| {
                                        this.set_demo_flag(key, *v);
                                        cx.notify();
                                    })).into_any_element(), cx))
                            .into_any_element()
                    },
                ),
                (
                    "Controlled State",
                    "The two HeroUI examples use independent open flags in GPUI. Opening or closing either panel updates its status.",
                    controlled_examples(self, ["md-controlled", "md-overlay-state"], "Modal", cx),
                ),
                (
                    "With Form",
                    stretch_col(vec![overlay_demo(
                        "md-form",
                        "Open form modal",
                        h::Modal::new()
                            .id("md-form")
                            .is_open(md_form)
                            .title("Invite a teammate")
                            .is_dismissible(true)
                            .child(h::ModalCloseTrigger::new())
                            .child(
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(12.))
                                    .child(
                                        h::TextField::new(self.demo_text("md-form-name", "", cx))
                                            .label("Name"),
                                    )
                                    .child(
                                        h::TextField::new(self.demo_text("md-form-email", "", cx))
                                            .label("Email")
                                            .input_type(h::InputType::Email),
                                    ),
                            )
                            .footer_child(
                                h::Button::new("md-form-send")
                                    .label("Send invite")
                                    .on_press(cx.listener(|this, _, _, cx| {
                                        this.set_demo_flag("md-form", false);
                                        cx.notify();
                                    })),
                            )
                            .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("md-form", *v);
                                cx.notify();
                            }))
                            .into_any_element(),
                        cx,
                    )]),
                ),
                (
                    "Custom Trigger",
                    stretch_col(vec![gpui::div()
                        .relative()
                        .flex()
                        .flex_col()
                        .items_center()
                        .w_full()
                        .child(
                            dialog_trigger_card(
                                "md-custom-trigger", "Settings", "Manage your preferences",
                                h::icons::GEAR, Color::Accent, cx,
                            )
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.set_demo_flag("md-custom", true);
                                    cx.notify();
                                })),
                        )
                        .child(
                            h::Modal::new()
                                .id("md-custom")
                                .panel_width(px(360.))
                                .is_open(md_custom)
                                .icon(h::icons::GEAR)
                                .icon_color(Color::Accent)
                                .title("Settings")
                                .is_dismissible(true)
                                .child(h::ModalCloseTrigger::new())
                                .child(gpui::div().child("Use Modal.Trigger to create custom trigger elements beyond standard buttons. This example shows a card-style trigger with icons and descriptive text."))
                                .footer_child(h::Button::new("md-custom-cancel")
                                    .label("Cancel")
                                    .variant(Variant::Secondary)
                                    .on_press(cx.listener(|this, _, _, cx| {
                                        this.set_demo_flag("md-custom", false);
                                        cx.notify();
                                    })))
                                .footer_child(h::Button::new("md-custom-save")
                                    .label("Save")
                                    .on_press(cx.listener(|this, _, _, cx| {
                                        this.set_demo_flag("md-custom", false);
                                        cx.notify();
                                    })))
                                .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                    this.set_demo_flag("md-custom", *v);
                                    cx.notify();
                                })),
                        )
                        .into_any_element()]),
                ),
                (
                    "Backdrop Variants",
                    overlay_row(herogpui_core::Backdrop::ALL
                        .iter()
                        .map(|backdrop| {
                            let key: &'static str = match backdrop {
                                herogpui_core::Backdrop::Opaque => "md-bd-opaque",
                                herogpui_core::Backdrop::Blur => "md-bd-blur",
                                herogpui_core::Backdrop::Transparent => "md-bd-transparent",
                            };
                            let open = self.demo_overlay(key);
                            overlay_frame(
                                key,
                                backdrop.label(),
                                h::Modal::new()
                                    .id(key)
                                    .is_open(open)
                                    .backdrop(*backdrop)
                                    .title(format!("Backdrop: {}", backdrop.label()))
                                    .is_dismissible(true)
                                    .panel_width(px(360.))
                                    .icon(h::IconName::Rocket.path())
                                    .icon_color(Color::Default)
                                    .child(h::ModalCloseTrigger::new())
                                    .child(h::a11y::static_text(el_id(format!("{key}-copy")), format!("This modal uses the {} backdrop variant. Compare the different visual effects: opaque provides full opacity, blur adds a backdrop filter, and transparent removes the background.", backdrop.label().to_ascii_lowercase()), cx).whitespace_normal())
                                    .close_child(h::Button::new(el_id(format!("{key}-close"))).label("Continue").full_width(true))
                                    .on_open_change(cx.listener(
                                        move |this, v: &bool, _, cx| {
                                            this.set_demo_flag(key, *v);
                                            cx.notify();
                                        },
                                    ))
                                    .into_any_element(),
                                false,
                                cx,
                            )
                        })
                        ),
                ),
                (
                    "Custom Backdrop", "`Backdrop::Blur` is the strongest variant the token set has; anything past it is the caller's own scrim.",
                    stretch_col(vec![
                        overlay_demo(
                            "md-bd-custom",
                            "Open with a blurred backdrop",
                            h::Modal::new()
                                .id("md-bd-custom")
                                .is_open(md_bd_custom)
                                .backdrop(h::Backdrop::Blur)
                                .title("Blurred")
                                .is_dismissible(true)
                                .child(h::ModalCloseTrigger::new())
                                .child(gpui::div().child("The page behind is blurred."))
                                .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                    this.set_demo_flag("md-bd-custom", *v);
                                    cx.notify();
                                }))
                                .into_any_element(),
                            cx,
                        ),
                    ]),
                ),
                (
                    "Dismiss Behavior",
                    dismissal_examples(self, false, cx),
                ),
                (
                    "Close Methods",
                    "Use close_child for automatic dismissal or footer_child for caller-controlled actions.",
                    close_examples(self, false, cx),
                ),
                (
                    "Custom Animations", "The motion is the one the theme declares: the panel shrinks in from 105% over 250ms on `ease-out-quad` and leaves at 95% over 100ms. `Motion on` in the navbar switches it off, which is the `prefers-reduced-motion` path.",
                    stretch_col(vec![
                        overlay_demo(
                            "md-anim",
                            "Open and watch the panel",
                            h::Modal::new()
                                .id("md-anim")
                                .is_open(md_anim)
                                .title("Animated")
                                .is_dismissible(true)
                                .child(h::ModalCloseTrigger::new())
                                .child(gpui::div().child("Close and reopen to see it again."))
                                .on_open_change(cx.listener(|this, v: &bool, _, cx| {
                                    this.set_demo_flag("md-anim", *v);
                                    cx.notify();
                                }))
                                .into_any_element(),
                            cx,
                        ),
                    ]),
                ),
                (
                    "Command Palette", "HeroGPUI extension, not a HeroUI v3 example: `CommandPalette` is a modal command search on the same overlay stack as `Modal`. Press Cmd-K (Ctrl-K off macOS) anywhere in the gallery, or the button below: type to filter every page and two appearance commands (each query word must match a label, keyword or group), Up and Down move the highlight, Enter runs it and Escape closes. The shell binds the shortcut in a root `on_key_down` with `is_command_palette_shortcut`.",
                    specimen_body("md-command-palette", col(vec![
                        h::Button::new("md-command-palette-open")
                            .label("Open command palette")
                            .variant(Variant::Secondary)
                            .child(
                                gpui::div()
                                    .flex()
                                    .gap(px(2.))
                                    .child(h::Kbd::new().child(if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" }))
                                    .child(h::Kbd::new().child("K")),
                            )
                            .on_press(cx.listener(|this, _, _, cx| {
                                this.command_palette_open = true;
                                cx.notify();
                            }))
                            .into_any_element(),
                        para(&format!("Last command: {}", self.command_palette_last), cx),
                    ]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_popover(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let is_open = self.popover_open;
        let po_following = self.demo_flag("po-following", false);
        let po_arrow_open = self.demo_overlay("po-arrow");
        let po_arrow_custom_open = self.demo_overlay("po-arrow-custom");
        let po_interactive_open = self.demo_overlay("po-interactive");
        let po_render_open = self.demo_overlay("po-render-function");
        let po_custom_styles_open = self.demo_overlay("po-custom-styles");
        let colors = cx.colors().clone();
        let custom_border = colors.border.alpha(0.8);
        let custom_surface = colors.surface.background.alpha(0.9);
        let custom_tint = colors
            .default
            .color
            .alpha(if cx.is_dark_theme() { 0.08 } else { 0.06 });
        let custom_shadow = cx.layout().overlay_shadow.clone();
        let usage_slot = gpui::div().relative().flex().flex_col().items_start();
        component_doc_page!(
            "Popover",
            crate::pages::Page::Popover.description(),
            crate::pages::Page::Popover.import_line(),
            vec![
                (
                    "Usage",
                    "Panel text and headings use a 20px line height independently of surrounding text.",
                    col(vec![usage_slot
                        .child(
                            // RAC's PopoverTrigger keeps the trigger
                            // data-pressed while open (accent-hover fill).
                            h::Popover::new(h::Button::new("po-trigger").label("Click me").is_pressed(is_open))
                            .is_open(is_open)
                            .panel_width(px(256.))
                            .title("Popover Title")
                            .placement(h::PopoverPlacement::Bottom)
                            .child(
                                gpui::div()
                                    .max_w(px(256.))
                                    .text_color(colors.muted)
                                    .child(
                                        "This is the popover content. You can put any content here.",
                                    ),
                            )
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                set_popover_open(
                                    &mut this.popover_open,
                                    &mut this.demo_flags,
                                    "po-usage",
                                    *open,
                                );
                                cx.notify();
                            })),
                        )
                        .into_any_element()]),
                ),
                (
                    "With Arrow", "Both panels point to their trigger. The second uses a 10px offset.",
                    col(vec![
                        gpui::div()
                            .relative()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .gap(px(16.))
                            .child(
                                gpui::div()
                                        .relative()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                .child(
                                h::Popover::new(
                                    h::Button::new("po-arrow-trigger")
                                        .label("With Arrow")
                                        .variant(Variant::Secondary),
                                )
                                .id("po-arrow")
                                .is_open(po_arrow_open)
                                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                    set_popover_open(
                                        &mut this.popover_open,
                                        &mut this.demo_flags,
                                        "po-arrow",
                                        *open,
                                    );
                                    cx.notify();
                                }))
                                .panel_width(px(256.))
                                .title("Popover with Arrow")
                                .child(
                                    gpui::div()
                                        .text_size(px(14.))
                                        .text_color(colors.muted)
                                        .child("The arrow shows which element triggered the popover."),
                                )
                                .child(h::PopoverArrow::new()),
                            )
                            )
                            .child(
                                gpui::div()
                                        .relative()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                .child(
                                    h::Popover::new(
                                        h::Button::new("po-arrow-custom-trigger")
                                            .aria_label("More options")
                                            .is_icon_only(true)
                                            .variant(Variant::Tertiary)
                                            .child(gpui::svg().size(px(16.)).path(h::icons::ELLIPSIS).text_color(colors.foreground)),
                                    )
                                    .id("po-arrow-custom")
                                    .is_open(po_arrow_custom_open)
                                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                        set_popover_open(
                                            &mut this.popover_open,
                                            &mut this.demo_flags,
                                            "po-arrow-custom",
                                            *open,
                                        );
                                        cx.notify();
                                    }))
                                    .offset(px(10.))
                                    .panel_width(px(256.))
                                    .title("Popover with Arrow")
                                    .child(
                                        gpui::div()
                                            .text_size(px(14.))
                                            .text_color(colors.muted)
                                            .child("The arrow shows which element triggered the popover."),
                                    )
                                    .child(h::PopoverArrow::new()),
                                )
                            )
                            .into_any_element(),
                    ]),
                ),
                (
                    "Interactive Content",
                    col(vec![{
                        let interactive_slot = gpui::div()
                            .relative()
                            .flex()
                            .flex_col()
                            .items_start();
                        interactive_slot
                        .child(
                            h::Popover::new(
                                h::Button::new("po-profile-trigger")
                                    .aria_label("User profile")
                                    .variant(Variant::Ghost)
                                    .padding_x(px(0.))
                                    .height(px(36.))
                                    .sx(|el| el.bg(gpui::transparent_black()))
                                    .child(gpui::div().flex().items_center().gap(px(8.))
                                        .child(h::Avatar::new("po-avatar").name("Sarah Johnson").size(Size::Sm))
                                        .child(gpui::div().flex().flex_col()
                                            .child(gpui::div().text_size(px(14.)).line_height(px(20.)).child("Sarah Johnson"))
                                            .child(gpui::div().text_size(px(12.)).line_height(px(16.))
                                                .font_weight(gpui::FontWeight::NORMAL).text_color(colors.muted).child("@sarahj")))),
                            )
                            .panel_width(px(320.))
                            .id("po-interactive")
                            .aria_label("Sarah Johnson")
                            .is_open(po_interactive_open)
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                set_popover_open(
                                    &mut this.popover_open,
                                    &mut this.demo_flags,
                                    "po-interactive",
                                    *open,
                                );
                                cx.notify();
                            }))
                            .child(gpui::div().flex().flex_col().gap(px(12.))
                                .child(gpui::div().flex().items_center().justify_between()
                                    .child(gpui::div().flex().items_center().gap(px(12.))
                                        .child(h::Avatar::new("po-profile-avatar").name("Sarah Johnson"))
                                        .child(gpui::div().flex().flex_col()
                                            .child(gpui::div().font_weight(gpui::FontWeight::SEMIBOLD).child("Sarah Johnson"))
                                            .child(gpui::div().text_size(px(14.)).text_color(colors.muted).child("@sarahj"))))
                                    .child(h::Button::new("po-follow")
                                        .label(if po_following { "Following" } else { "Follow" })
                                        .size(Size::Sm)
                                        .variant(if po_following { Variant::Tertiary } else { Variant::Primary })
                                        .on_press(cx.listener(move |this, _, _, cx| {
                                            this.set_demo_flag("po-following", !po_following);
                                            cx.notify();
                                        }))))
                                .child(gpui::div().text_size(px(14.)).line_height(px(20.)).text_color(colors.muted)
                                    .child("Product designer and creative director. Building beautiful experiences that matter."))
                                .child(gpui::div().flex().gap(px(16.)).children(
                                    [("892", "Following"), ("12.5K", "Followers")].map(|(count, label)| {
                                        gpui::div().flex().items_center().gap(px(4.))
                                            .child(gpui::div().font_weight(gpui::FontWeight::SEMIBOLD).child(count))
                                            .child(gpui::div().text_size(px(14.)).text_color(colors.muted).child(label))
                                    })
                                ))),
                        )
                        .into_any_element()
                    }]),
                ),
                (
                    "Placement",
                    col(vec![gpui::div()
                            .relative()
                            .grid()
                            .grid_cols(3)
                            .gap(px(16.))
                            .child(
                                gpui::div()
                                    .col_start(2)
                                    .row_start(2)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(14.))
                                    .line_height(px(20.))
                                    .text_color(colors.muted)
                                    .child("Click buttons"),
                            )
                        .children(
                            [
                                // v3 sizes these panels to the 14px label plus two 16px insets.
                                ("po-pl-top", "Top", h::PopoverPlacement::Top, 130.),
                                ("po-pl-left", "Left", h::PopoverPlacement::Left, 131.),
                                ("po-pl-right", "Right", h::PopoverPlacement::Right, 139.),
                                ("po-pl-bottom", "Bottom", h::PopoverPlacement::Bottom, 153.),
                            ]
                            .into_iter()
                            .zip([(2, 1), (1, 2), (3, 2), (2, 3)])
                            .map(|((id, label, placement, width), (column, row))| {
                                let open = self.demo_overlay(id);
                                // The panel is a deferred overlay like v3's
                                // portal: it must not pad the slot open or the
                                // trigger jumps when the popover opens.
                                let placement_slot = gpui::div()
                                    .col_start(column)
                                    .row_start(row)
                                    .relative()
                                    .flex()
                                    .flex_col()
                                    .items_start();
                                specimen_body(
                                    id,
                                    placement_slot
                                        .child(
                                            h::Popover::new(
                                                h::Button::new(el_id(format!("{id}-trigger")))
                                                    .label(label)
                                                    .variant(Variant::Tertiary)
                                                    // Width of the center label in the three equal columns.
                                                    .width(px(87.)),
                                            )
                                            .id(id)
                                            .is_open(open)
                                            .on_open_change(cx.listener(
                                                move |this, open: &bool, _, cx| {
                                                    set_popover_open(
                                                        &mut this.popover_open,
                                                        &mut this.demo_flags,
                                                        id,
                                                        *open,
                                                    );
                                                    cx.notify();
                                                },
                                            ))
                                            .placement(placement)
                                            .panel_width(px(width))
                                            .aria_label(label)
                                            .child(h::PopoverArrow::new())
                                            .child(gpui::div().text_size(px(14.)).whitespace_nowrap().child(format!("{label} placement"))),
                                        )
                                        .into_any_element(),
                                    cx,
                                )
                            }),
                        )
                        .into_any_element()]),
                ),
                (
                    "Render Function", "The pinned Render Function replaces the Popover content's DOM element with a callback. This GPUI Popover has no content or state render callback, so the controlled panel records that limitation instead of faking an API.",
                    col(vec![
                        gpui::div()
                                .relative()
                                .flex()
                                .flex_col()
                                .items_start()
                        .child(
                            h::Popover::new(
                                h::Button::new("po-render-function-trigger").label("Click me"),
                            )
                            .id("po-render-function")
                            .panel_width(px(256.))
                            .is_open(po_render_open)
                            .on_open_change(cx.listener(
                                |this, open: &bool, _, cx| {
                                    set_popover_open(
                                        &mut this.popover_open,
                                        &mut this.demo_flags,
                                        "po-render-function",
                                        *open,
                                    );
                                    cx.notify();
                                },
                            ))
                            .child(
                                gpui::div()
                                    .child(
                                        gpui::div()
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .child("Popover Title"),
                                    )
                                    .child(
                                        gpui::div()
                                            .mt(px(8.))
                                            .text_size(px(14.))
                                            .text_color(colors.muted)
                                            .child(
                                                "This is the popover content. You can put any content here.",
                                            ),
                                    ),
                            ),
                        )
                        .into_any_element(),
                    ]),
                ),
                (
                    "Custom Styles", "The panel uses a 224px width, a 12px corner radius and a themed border. Its tinted header approximates the gradient in the tagged example. It omits the backdrop blur.",
                    col(vec![
                        gpui::div()
                                .relative()
                                .flex()
                                .flex_col()
                                .items_start()
                        .child(
                            h::Popover::new(
                                h::Button::new("po-custom-styles-trigger").label("Details").variant(Variant::Secondary),
                            )
                            .id("po-custom-styles")
                            // Heading width plus two 16px insets and the border, below max-w-56.
                            .panel_width(px(166.))
                            .radius(px(12.))
                            .padding(px(0.))
                            .aria_label("Details")
                            .is_open(po_custom_styles_open)
                            .on_open_change(cx.listener(
                                |this, open: &bool, _, cx| {
                                    set_popover_open(
                                        &mut this.popover_open,
                                        &mut this.demo_flags,
                                        "po-custom-styles",
                                        *open,
                                    );
                                    cx.notify();
                                },
                            ))
                            .child(
                                gpui::div()
                                    .relative()
                                    .w_full()
                                    .overflow_hidden()
                                    .rounded(px(12.))
                                    .border_1()
                                    .border_color(custom_border)
                                    .bg(custom_surface)
                                    .shadow(custom_shadow)
                                    .p(px(16.))
                                    .child(
                                        gpui::div()
                                            .absolute()
                                            .top_0()
                                            .left_0()
                                            .right_0()
                                            .h(px(48.))
                                            .bg(custom_tint),
                                    )
                                    .child(
                                        gpui::div()
                                            .relative()
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(colors.foreground)
                                            .child("Keyboard shortcuts"),
                                    )
                                    .child(
                                        gpui::div()
                                            .relative()
                                            .mt(px(12.))
                                            .flex()
                                            .flex_col()
                                            .gap(px(8.))
                                            .text_size(px(14.))
                                            .child(
                                                gpui::div()
                                                    .flex()
                                                    .justify_between()
                                                    .gap(px(16.))
                                                    .child(
                                                        gpui::div()
                                                            .text_color(colors.muted)
                                                            .child("Save"),
                                                    )
                                                    .child(
                                                        gpui::div()
                                                            .font_family(crate::app::MONO_FONT)
                                                            .text_color(colors.foreground)
                                                            .child("⌘ S"),
                                                    ),
                                            )
                                            .child(
                                                gpui::div()
                                                    .flex()
                                                    .justify_between()
                                                    .gap(px(16.))
                                                    .child(
                                                        gpui::div()
                                                            .text_color(colors.muted)
                                                            .child("Search"),
                                                    )
                                                    .child(
                                                        gpui::div()
                                                            .font_family(crate::app::MONO_FONT)
                                                            .text_color(colors.foreground)
                                                            .child("⌘ K"),
                                                    ),
                                            ),
                                    ),
                            ),
                        )
                        .into_any_element(),
                    ]),
                ),
            ],
            cx,
        )
    }

    pub fn page_toast(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let colors = cx.colors().clone();
        let toast_buttons = || {
            gpui::div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap(px(16.))
        };
        let toast_group = |width, gap| {
            gpui::div()
                .w(px(width))
                .max_w_full()
                .flex()
                .flex_col()
                .gap(px(gap))
        };
        let loading_section = |title: &'static str, detail: &'static str| {
            gpui::div().w_full().flex().flex_col().gap(px(12.)).child(
                gpui::div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .text_center()
                    .child(
                        gpui::div()
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(title),
                    )
                    .child(h::Description::new(detail)),
            )
        };
        let history = crate::app::toast_history(cx).to_vec();
        let count = crate::app::toasts_closed(cx);
        let reduce_motion = cx.reduce_motion();
        component_doc_page!(
            "Toast",
            crate::pages::Page::Toast.description(),
            crate::pages::Page::Toast.import_line(),
            vec![
                // v3's Usage: a small secondary "Show toast" button that
                // pushes the invitation toast with a users indicator and
                // a tertiary Dismiss action that closes it.
                (
                    "Usage",
                    // v3's `flex h-full max-w-xl flex-col items-center
                    // justify-center` frame around the button.
                    gpui::div()
                        .w_full()
                        .max_w(px(576.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .child(h::Button::new("toast-usage")
                            .label("Show toast")
                            .variant(Variant::Secondary)
                            .size(Size::Sm)
                            .on_press(|_, _, cx| {
                                let slot = std::rc::Rc::new(RefCell::new(None));
                                let action_slot = slot.clone();
                                let id = h::Toast::new("You have been invited to join a team")
                                    .description(
                                        "Bob sent you an invitation to join HeroUI team",
                                    )
                                    .indicator(Some(h::IconName::Users.path().into()))
                                    .action("Dismiss", move |cx| {
                                        if let Some(id) = *action_slot.borrow() {
                                            h::dismiss_toast(id, cx);
                                        }
                                    })
                                    .push(Some(std::time::Duration::from_secs(4)), cx);
                                *slot.borrow_mut() = Some(id);
                            })
                            .into_any_element())
                        .into_any_element(),
                ),
                (
                    "Variants",
                    toast_group(576., 0.).child(toast_buttons().children([
                        (Color::Default, Variant::Tertiary, "You have been invited to join a team", "Bob sent you an invitation to join HeroUI team", "Dismiss"),
                        (Color::Accent, Variant::Secondary, "You have 2 credits left", "Get a paid plan for more credits", "Upgrade"),
                        (Color::Success, Variant::Tertiary, "You have upgraded your plan", "You can continue using HeroUI Chat", "Billing"),
                        (Color::Warning, Variant::Tertiary, "You have no credits left", "Upgrade to a paid plan to continue", "Upgrade"),
                        (Color::Danger, Variant::DangerSoft, "Storage is full", "Remove files to release space. Adding more text to demonstrate longer content display", "Remove"),
                    ].into_iter().map(|(color, variant, title, detail, action)| {
                        let button = h::Button::new(el_id(format!("toast-v-{color:?}")))
                            .label(format!("{} toast", color.label())).variant(variant).size(Size::Sm);
                        let button = if matches!(color, Color::Success | Color::Warning) {
                            button.sx(|el| el.text_color(colors.role(color).soft_foreground(colors.foreground)))
                        } else { button };
                        button.on_press(move |_, _, cx| {
                            let slot = std::rc::Rc::new(std::cell::Cell::new(None));
                            let close = slot.clone();
                            let toast = h::Toast::new(title).description(detail).variant(color)
                                .action(action, move |cx| {
                                    if let Some(id) = close.get() { h::dismiss_toast(id, cx); }
                                });
                            let toast = match color {
                                Color::Default => toast.indicator(Some(h::IconName::Users.path().into())),
                                Color::Danger => toast.indicator(Some(h::IconName::HardDrive.path().into())),
                                _ => toast,
                            };
                            slot.set(Some(toast.push(None, cx)));
                        })
                    }))).into_any_element(),
                ),
                (
                    "Placements", "Each placement owns an independent queue with up to three visible notifications.",
                    toast_buttons().max_w(px(320.)).gap(px(8.)).children([
                        ("top start", h::ToastPlacement::TopStart),
                        ("top", h::ToastPlacement::Top),
                        ("top end", h::ToastPlacement::TopEnd),
                        ("bottom start", h::ToastPlacement::BottomStart),
                        ("bottom", h::ToastPlacement::Bottom),
                        ("bottom end", h::ToastPlacement::BottomEnd),
                    ].into_iter().map(|(label, placement)| {
                        h::Button::new(el_id(format!("toast-pl-{label}")))
                            .label(label).variant(Variant::Secondary).size(Size::Sm)
                            .on_press(cx.listener(move |this, _, _, cx| {
                                let queue = this.demo_toast_queue(label, placement, 3, false, cx);
                                h::Toast::new("Event created").description("Event has been created")
                                    .push_to(&queue, Some(std::time::Duration::ZERO), cx);
                            }))
                    })).into_any_element(),
                ),
                (
                    "Expanded Stack", "The bottom queue stays expanded as notifications arrive 400ms apart.",
                    specimen_body("toast-expanded-stack",
                        h::Button::new("toast-stack-push")
                            .label("Show 3 toasts").variant(Variant::Secondary).size(Size::Sm)
                            .on_press(cx.listener(|this, _, _, cx| {
                                let queue = this.demo_toast_queue("expanded", h::ToastPlacement::Bottom, 3, true, cx);
                                h::Toast::new("Simple message").push_to(&queue, Some(std::time::Duration::ZERO), cx);
                                let task = cx.spawn(async move |_, cx| {
                                    for (title, color) in [("Operation completed", Color::Success), ("New update available", Color::Accent)] {
                                        cx.background_executor().timer(std::time::Duration::from_millis(400)).await;
                                        cx.update(|cx| {
                                            h::Toast::new(title).variant(color).push_to(&queue, Some(std::time::Duration::ZERO), cx);
                                        });
                                    }
                                });
                                this.track_toast_promise(task);
                            })).into_any_element(), cx),
                ),
                (
                    "Simple Toasts",
                    toast_buttons().max_w(px(576.)).children([
                        ("Default", Color::Default, "Simple message"),
                        ("Success", Color::Success, "Operation completed"),
                        ("Info", Color::Accent, "New update available"),
                        ("Warning", Color::Warning, "Please check your settings"),
                        ("Error", Color::Danger, "Something went wrong"),
                    ].into_iter().map(|(label, color, title)| {
                        h::Button::new(el_id(format!("toast-simple-{label}")))
                            .label(label).variant(Variant::Secondary).size(Size::Sm)
                            .on_press(move |_, _, cx| { h::Toast::new(title).variant(color).push(None, cx); })
                    })).into_any_element(),
                ),
                (
                    "Custom Indicators", "Pass a custom asset to `indicator` to replace the variant glyph.",
                    h::Button::new("toast-ind-custom")
                        .label("Custom indicator").variant(Variant::Secondary).size(Size::Sm)
                        .on_press(|_, _, cx| {
                            h::Toast::new("Custom icon indicator")
                                .indicator(SharedString::from("herogpui/icons/group-star.svg"))
                                .push(None, cx);
                        }).into_any_element(),
                ),
                (
                    "Custom Toast Rendering", "A toast is a title, a description and a status. Anything richer is the caller's own panel: this example renders its own body inside the queue's slot.",
                    col(vec![
                        row(vec![h::Button::new("toast-custom")
                            .label("Push a two-line toast")
                            .variant(Variant::Secondary)
                            .size(Size::Sm)
                            .on_press(|_, _, cx| {
                                h::Toast::new("Jane invited you")
                                    .description("Acme workspace \u{2014} Owner")
                                    .variant(Color::Accent)
                                    .closable(true)
                                    .push(Some(std::time::Duration::from_secs(5)), cx);
                            })
                            .into_any_element()]),
                    ]),
                ),
                (
                    "Promise & Loading", "`toast.promise` shows a loading toast while the work runs, then updates it in place. Ok is success, Err is danger, and the default dismiss clock starts at settle. `promise_task` lets the gallery own the pending work and cancel it when resetting the demo.",
                    toast_group(672., 32.)
                        .child(loading_section("Using toast.promise()", "Automatically handles loading, success, and error states")
                            .child(toast_buttons().children([
                                ("toast-promise", "Upload file", "Uploading file...", Ok("File document.pdf uploaded (1024KB)")),
                                ("toast-promise-error", "Create event (error)", "Creating event...", Err("Network error. Please try again.")),
                                ("toast-promise-save", "Save data (random)", "Saving changes...", Ok("Saved 42 items")),
                                ("toast-promise-fetch", "Fetch user", "Loading user...", Ok("Welcome back, John Doe!")),
                            ].into_iter().map(|(id, label, loading, result)| {
                                h::Button::new(id).label(label).variant(Variant::Secondary).size(Size::Sm)
                                    .on_press(cx.listener(move |this, _, _, cx| {
                                        let executor = cx.background_executor().clone();
                                        let (_, task) = h::Toast::promise_task(async move {
                                            executor.timer(std::time::Duration::from_secs(2)).await;
                                            use std::hash::{BuildHasher as _, RandomState};
                                            if id == "toast-promise-save" && RandomState::new().hash_one(id) & 1 == 0 {
                                                return Err("Failed to save data".into());
                                            }
                                            result.map(SharedString::from).map_err(SharedString::from)
                                        }, loading, cx);
                                        this.track_toast_promise(task);
                                    }))
                            }))))
                        .child(loading_section("Manual Loading State", "Manually control loading state with isLoading prop")
                            .child(toast_buttons().children([
                                ("Upload with loading", "Uploading file...", Some("Please wait while we upload your file"), 3000, "File uploaded", "Your file has been uploaded successfully", Color::Success),
                                ("Payment processing", "Processing payment...", None, 2500, "Payment processed", "Your payment has been processed successfully", Color::Success),
                                ("Loading to error", "Saving changes...", None, 2000, "Failed to save", "Please try again", Color::Danger),
                            ].into_iter().map(|(label, loading, hint, delay, title, detail, color)| {
                                h::Button::new(el_id(format!("toast-manual-{label}"))).label(label).variant(Variant::Secondary).size(Size::Sm)
                                    .on_press(cx.listener(move |this, _, _, cx| {
                                        let toast = h::Toast::loading(loading);
                                        let toast = if let Some(hint) = hint { toast.description(hint) } else { toast };
                                        let id = toast.push(None, cx);
                                        let task = cx.spawn(async move |_, cx| {
                                            cx.background_executor().timer(std::time::Duration::from_millis(delay)).await;
                                            cx.update(|cx| { h::Toast::new(title).description(detail).variant(color).update(id, cx); });
                                        });
                                        this.track_toast_promise(task);
                                    }))
                            }))))
                        .into_any_element(),
                ),
                (
                    "Callbacks", "Close a notification or let its timer expire. The history keeps the five most recent closures.",
                    toast_group(672., 24.)
                        .child(toast_buttons().children([
                            ("Custom timeout (3s)", "File saved", Some(3), "File saved (closed after 3 seconds)"),
                            ("Custom timeout (10s)", "Changes saved", Some(10), "Changes saved (closed after 10 seconds)"),
                            ("With onClose callback", "Event created", None, "Event created (closed after default timeout)"),
                            ("Persistent toast", "Important notification", Some(0), "Important notification (manually closed)"),
                        ].into_iter().map(|(label, title, seconds, message)| {
                            h::Button::new(el_id(format!("toast-callback-{label}"))).label(label)
                                .variant(Variant::Secondary).size(Size::Sm)
                                .on_press(move |_, _, cx| {
                                    let toast = match seconds {
                                        None => h::Toast::success(title),
                                        Some(0) => h::Toast::new(title).description("This toast will stay until dismissed"),
                                        _ => h::Toast::new(title),
                                    };
                                    toast.on_close(move |cx| crate::app::record_toast_closed(message, cx))
                                        .push(seconds.map(std::time::Duration::from_secs), cx);
                                })
                        })))
                        .child(gpui::div().flex().flex_col().gap(px(8.)).text_size(px(14.)).line_height(px(20.))
                            .child(gpui::div().flex().items_center().justify_between()
                                .child(gpui::div().font_weight(gpui::FontWeight::MEDIUM).child("Closed History"))
                                .when(!history.is_empty(), |row| row.child(h::Button::new("toast-clear").label("Clear")
                                    .size(Size::Sm).variant(Variant::Tertiary).sx(|el| el.h(px(24.)).text_size(px(12.)))
                                    .on_press(|_, _, cx| { crate::app::reset_toast_closed(cx); cx.refresh_windows(); }))))
                            .child(gpui::div().flex().flex_col().gap(px(8.)).min_h(px(120.)).rounded(px(8.))
                                .border_1().border_color(colors.border).bg(colors.surface.background).p(px(16.))
                                .when(history.is_empty(), |el| el.child(muted_para("No toasts closed yet. Try closing one above!", cx)))
                                .children(history.into_iter().enumerate().map(|(index, (message, time))| {
                                    let entry = gpui::div().relative().flex().items_start().gap(px(12.)).rounded(px(6.))
                                        .border_1().border_color(colors.border).bg(colors.default.color).px(px(12.)).py(px(8.))
                                        .child(gpui::div().flex_1().flex().flex_wrap().gap_x(px(8.))
                                            .child(gpui::div().font_weight(gpui::FontWeight::MEDIUM).child(message))
                                            .child(gpui::div().text_size(px(12.)).text_color(colors.muted).child(format!("({time})"))))
                                        .child(gpui::div().size(px(20.)).flex_none().flex().items_center().justify_center().rounded_full()
                                            .bg(colors.success.color.opacity(0.1))
                                            .child(h::Icon::new(h::IconName::Check).size(px(12.)).color(colors.success.soft_foreground(colors.foreground))));
                                    if reduce_motion { return entry.into_any_element(); }
                                    use gpui::AnimationExt as _;
                                    let delay = index as u64 * 50;
                                    entry.with_animation(el_id(format!("toast-history-{count}-{index}")),
                                        gpui::Animation::new(std::time::Duration::from_millis(200 + delay)),
                                        move |el, progress| {
                                            let t = ((progress * (200 + delay) as f32 - delay as f32) / 200.).clamp(0., 1.);
                                            el.opacity(t).top(px(-8. * (1. - t)))
                                        }).into_any_element()
                                }))))
                        .into_any_element(),
                ),
                (
                    "Custom Queues", "The notification, error and success queues have independent visibility limits.",
                    gpui::div().id("toast-queues-scroll").max_w_full().overflow_x_scroll().flex()
                        .child(gpui::div().flex().flex_none().gap(px(16.)).children([
                        ("Add notification (max 2)", h::ToastPlacement::Bottom, 2, Color::Default, "New notification"),
                        ("Add error (max 3)", h::ToastPlacement::BottomStart, 3, Color::Danger, "Error occurred"),
                        ("Add success (max 1)", h::ToastPlacement::BottomEnd, 1, Color::Success, "Success!"),
                    ].into_iter().map(|(label, placement, limit, color, title)| {
                        let variant = if color == Color::Danger { Variant::DangerSoft } else { Variant::Secondary };
                        let mut trigger = h::Button::new(el_id(format!("toast-queue-{limit}")))
                            .label(label).variant(variant).size(Size::Sm);
                        if color == Color::Success {
                            trigger = trigger.sx(|el| el.text_color(colors.success.soft_foreground(colors.foreground)));
                        }
                        trigger.on_press(cx.listener(move |this, _, _, cx| {
                            let queue = this.demo_toast_queue(label, placement, limit, false, cx);
                            let detail = match color {
                                Color::Danger => "Failed to save changes".to_owned(),
                                Color::Success => format!("Operation {}", jiff::Timestamp::now().as_millisecond()),
                                _ => "You have a new message".to_owned(),
                            };
                            h::Toast::new(title).variant(color).description(detail)
                                .push_to(&queue, Some(std::time::Duration::ZERO), cx);
                        }))
                    }))).into_any_element(),
                ),
                (
                    "Setup", "A toast needs a viewport somewhere in the tree. This gallery mounts one in its shell, which is why every page can push.",
                    col(vec![
                        crate::pages::code_block(TOAST_SETUP, cx),
                    ]),
                ),
                (
                    "With Action", "The action follows the text below 640px and sits beside it in larger windows. Undo replaces the notification with a visible result.",
                    row(vec![h::Button::new("toast-action-demo")
                        .label("Show actionable toast")
                        .variant(Variant::Secondary)
                        .on_press(|_, _, cx| {
                            h::Toast::new("Item archived")
                                .description("Undo restores the item.")
                                .timeout(std::time::Duration::ZERO)
                                .action("Undo", |cx| {
                                    h::Toast::success("Restored")
                                        .description("The action ran.")
                                        .timeout(std::time::Duration::ZERO)
                                        .push(None, cx);
                                })
                                .push(None, cx);
                        })
                        .into_any_element()]),
                ),
                (
                    "Long Title & Card Geometry",
                    "Toast titles remain readable when they need more than one line. The close affordance is positioned outside the content flow, so wrapping does not steal width from the message.",
                    specimen_body(
                        "toast-long-title",
                        row(vec![h::Button::new("toast-long-title-push")
                            .label("Push a long title")
                            .variant(Variant::Secondary)
                            .size(Size::Sm)
                            .on_press(|_, _, cx| {
                                h::Toast::new(
                                    "A notification title that intentionally spans multiple lines so the Toast card keeps all content readable",
                                )
                                .description("The close button stays anchored to the card corner.")
                                .push(Some(std::time::Duration::from_secs(8)), cx);
                            })
                            .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Close Reveal",
                    "The close affordance stays out of the message flow, fades in when the frontmost card is hovered or keyboard-focused, and ignores pointer activation while hidden.",
                    specimen_body(
                        "toast-close-reveal",
                        row(vec![h::Button::new("toast-close-reveal-push")
                            .label("Push persistent toast")
                            .variant(Variant::Secondary)
                            .size(Size::Sm)
                            .on_press(|_, _, cx| {
                                h::Toast::new("Hover or tab to reveal close")
                                    .description("The close control fades in at the card corner.")
                                    .closable(true)
                                    .timeout(std::time::Duration::ZERO)
                                    .push(None, cx);
                            })
                            .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Push a toast",
                    row(Color::ALL
                        .iter()
                        .map(|c| {
                            let color = *c;
                            h::Button::new(el_id(format!("toast-{c:?}")))
                                .label(c.label())
                                .variant(Variant::Secondary)
                                .size(Size::Sm)
                                .on_press(move |_, _, cx| {
                                    h::Toast::new(format!("{} toast", color.label()))
                                        .description("Pushed from the gallery.")
                                        .variant(color)
                                        .closable(true)
                                        .push(Some(std::time::Duration::from_secs(4)), cx);
                                })
                        })
                        .els()),
                ),
            ],
            cx,
        )
    }

    pub fn page_tooltip(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Tooltip",
            crate::pages::Page::Tooltip.description(),
            crate::pages::Page::Tooltip.import_line(),
            vec![
                // v3's Usage: two `delay={0}` tooltips — a secondary
                // "Hover me" button and an icon-only tertiary info button.
                (
                    "Usage",
                    // v3's `flex items-center gap-4` wrapper.
                    gpui::div()
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .children(vec![
                        h::Tooltip::new("This is a tooltip")
                            .delay(0)
                            .child(
                                h::Button::new("tt-hover")
                                    .label("Hover me")
                                    .variant(Variant::Secondary),
                            )
                            .into_any_element(),
                        h::Tooltip::new("More information")
                            .delay(0)
                            .child(
                                h::Button::new("tt-info")
                                    .is_icon_only(true)
                                    .label("More information")
                                    .variant(Variant::Tertiary)
                                    .content(|_| {
                                        h::Icon::new(h::IconName::Info).into_any_element()
                                    }),
                            )
                            .into_any_element(),
                    ])
                        .into_any_element(),
                ),
                (
                    "Placement",
                    specimen_body(
                        "tt-placement",
                        gpui::div()
                            .grid()
                            .grid_cols(3)
                            .gap(px(16.))
                            .child(
                                gpui::div()
                                    .col_start(2)
                                    .row_start(2)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(14.))
                                    .line_height(px(20.))
                                    .text_color(cx.colors().muted)
                                    .child("Hover buttons"),
                            )
                            .children([
                                ("Top", h::TooltipPlacement::Top, 2, 1),
                                ("Left", h::TooltipPlacement::Left, 1, 2),
                                ("Right", h::TooltipPlacement::Right, 3, 2),
                                ("Bottom", h::TooltipPlacement::Bottom, 2, 3),
                            ].into_iter().map(|(label, placement, column, row)| {
                                gpui::div()
                                    .col_start(column)
                                    .row_start(row)
                                    .child(
                                        h::Tooltip::new(format!("{label} placement"))
                                            .delay(0)
                                            .placement(placement)
                                            .show_arrow(true)
                                            .child(
                                                h::Button::new(el_id(format!("tip-{}", placement.label())))
                                                    .label(label)
                                                    .variant(Variant::Tertiary)
                                                    // Equal grid tracks follow the center label's width.
                                                    .width(px(93.5)),
                                            ),
                                    )
                            }))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "With Arrow",
                    gpui::div()
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::Tooltip::new("Tooltip with arrow indicator")
                                .delay(0)
                                .show_arrow(true)
                                .child(
                                    h::Button::new("tt-arrow-on")
                                        .label("With Arrow")
                                        .variant(Variant::Secondary),
                                ),
                        )
                        .child(
                            h::Tooltip::new("Custom offset from trigger")
                                .delay(0)
                                .show_arrow(true)
                                .offset(px(12.))
                                .child(
                                    h::Button::new("tt-arrow-offset")
                                        .label("Custom Offset")
                                        .variant(Variant::Primary),
                                ),
                        )
                        .into_any_element(),
                ),
                (
                    "Without Animation",
                    "`should_skip_animation(true)` removes both transitions. Hover to show the tip and move away to hide it immediately.",
                    row(vec![h::Tooltip::new("No transition")
                        .delay(0)
                        .close_delay(0)
                        .should_skip_animation(true)
                        .child(h::Button::new("tt-instant").label("Instant").variant(Variant::Secondary))
                        .into_any_element()]),
                ),
                (
                    "Custom Triggers",
                    row(vec![
                        h::Tooltip::new("Jane Doe")
                            .delay(0)
                            .show_arrow(true)
                            .child(h::Avatar::new("tt-avatar").name("Jane Doe").size(Size::Sm))
                            .into_any_element(),
                        h::Tooltip::new("Verified account")
                            .delay(0)
                            .child(
                                h::Chip::new()
                                    .color(Color::Success)
                                    .variant(h::ChipVariant::Soft)
                                    .child(h::ChipLabel::new().child("Verified")),
                            )
                            .into_any_element(),
                        h::Tooltip::new("What is this?")
                            .delay(0)
                            .child(icon(h::icons::SEARCH, cx))
                            .into_any_element(),
                        h::Tooltip::new("Tab to me")
                            .delay(0)
                            // `trigger="focus"`: the pointer does nothing and
                            // keyboard focus is what opens it.
                            .trigger(h::TooltipTrigger::Focus)
                            .child(
                                h::Button::new("tt-focus-only")
                                    .label("Focus only")
                                    .variant(Variant::Secondary),
                            )
                            .into_any_element(),
                    ]),
                ),
                (
                    "Rich Content", "`body` draws the tip yourself, in place of the measured single line. The string handed to `Tooltip::new` is still required: it stays the tip's accessible name, so a rich tip cannot ship unnamed.",
                    row(vec![
                        h::Tooltip::new("name is the identifier, kind is the token class, scope is where it resolves")
                            .delay(0)
                            .body(|_, cx| {
                                let muted = cx.colors().muted;
                                let row = |name: &str, meaning: &str| {
                                    gpui::div()
                                        .flex()
                                        .gap(px(8.))
                                        .child(gpui::div().w(px(44.)).child(name.to_owned()))
                                        .child(
                                            gpui::div()
                                                .text_color(muted)
                                                .child(meaning.to_owned()),
                                        )
                                };
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(row("name", "the identifier"))
                                    .child(row("kind", "the token class"))
                                    .child(row("scope", "where it resolves"))
                                    .into_any_element()
                            })
                            .child(
                                h::Button::new("tt-rich")
                                    .label("Naming tokens")
                                    .variant(Variant::Secondary),
                            )
                            .into_any_element(),
                    ]),
                ),
                (
                    "Long Content",
                    specimen_body(
                        "tt-long-content",
                        h::Tooltip::new(
                            "https://example.com/a-really-long-unbroken-token-that-must-wrap-inside-the-tooltip",
                        )
                        .delay(0)
                        .show_arrow(true)
                        .child(
                            h::Button::new("tt-long-content-trigger")
                                .label("Long token")
                                .variant(Variant::Secondary),
                        )
                        .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Delay",
                    row(vec![
                        h::Tooltip::new("Opens at once")
                            .delay(0)
                            .child(
                                h::Button::new("tip-instant")
                                    .label("No delay")
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        h::Tooltip::new("Waits half a second")
                            .delay(500)
                            .close_delay(0)
                            .child(h::Button::new("tip-slow").label("500ms").into_any_element())
                            .into_any_element(),
                    ]),
                ),
                (
                    "Hover Card", "HeroGPUI extension, not a HeroUI v3 example: `HoverCard` previews rich content while its trigger is hovered (after `open_delay`, 700ms by default) or focused from the keyboard (at once). Moving the pointer onto the card keeps it open so its content can be read and pressed; leaving both starts `close_delay`, and Escape or a press outside closes it. The card is a labelled group, not a tooltip.",
                    specimen_body("tt-hover-card", row(vec![
                        h::HoverCard::new("tt-hover-card-profile")
                            .label("Jane Doe's profile")
                            .content(|_, cx| {
                                let muted = cx.colors().muted;
                                gpui::div()
                                    .flex()
                                    .gap(px(12.))
                                    .child(h::Avatar::new("tt-hover-card-avatar").name("Jane Doe"))
                                    .child(
                                        gpui::div()
                                            .flex()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .flex_col()
                                            .gap(px(4.))
                                            .child(
                                                gpui::div()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .child("Jane Doe"),
                                            )
                                            .child(
                                                gpui::div()
                                                    .text_color(muted)
                                                    .child("Design engineer. Builds the component library and its docs."),
                                            )
                                            .child(
                                                h::Link::new("tt-hover-card-link")
                                                    .label("View profile"),
                                            ),
                                    )
                                    .into_any_element()
                            })
                            .child(
                                h::Button::new("tt-hover-card-trigger")
                                    .label("@jane")
                                    .variant(Variant::Tertiary),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Presenter Boundary",
                    "HeroGPUI extension, not a HeroUI v3 example: `presenter_mode(TooltipPresenterMode::SeparateWindow)` routes the tooltip into a non-activating secondary GPUI popup window for compact hosts, while `.presenter(Arc<dyn TooltipPresenter>)` attaches a custom native presenter; `exclude_from_capture` is advisory metadata ignored by the built-in GPUI popup.",
                    specimen_body("tt-presenter-boundary", row(vec![
                        h::Tooltip::new("Shown in a separate non-focusing GPUI popup window")
                            .id("tip-separate-window")
                            .presenter_mode(h::TooltipPresenterMode::SeparateWindow)
                            .exclude_from_capture(true)
                            .child(
                                h::Button::new("tip-sep-btn")
                                    .label("Separate window")
                                    .variant(Variant::Secondary),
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
