//! Forms gallery pages.

use super::*;

/// A 280px editor between two 28px icon slots. The clear slot remains
/// reserved when the query is empty.
fn search_stack() -> gpui::Div {
    gpui::div()
        .flex()
        .flex_col()
        .w(px(336.))
        .max_w_full()
        .gap(px(16.))
}

fn submit_search(
    gallery: &mut Gallery,
    data: &h::FormData,
    _: &mut gpui::Window,
    cx: &mut Context<'_, Gallery>,
) {
    if gallery.search_submission.is_some()
        || data
            .text("search")
            .unwrap_or_default()
            .encode_utf16()
            .count()
            < 3
    {
        return;
    }
    gallery.search_submission = Some(cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(1500))
            .await;
        let _ = this.update(cx, |gallery, cx| {
            gallery.search_submission = None;
            gallery.demo_text["sf-form"].update(cx, |field, cx| {
                field.set_value("");
                cx.notify();
            });
            cx.notify();
        });
    }));
    cx.notify();
}

pub(super) fn pending_submit(
    id: &'static str,
    label: &'static str,
    busy: &'static str,
    pending: bool,
    cx: &gpui::App,
) -> h::Button {
    let foreground = cx.colors().accent.foreground;
    h::Button::new(id)
        .full_width(true)
        .aria_label(if pending { busy } else { label })
        .is_pending(pending)
        .content(move |state| {
            gpui::div()
                .flex()
                .items_center()
                .gap(px(8.))
                .when(state.is_pending, |row| {
                    row.child(
                        h::Spinner::new(format!("{id}-spinner"))
                            .size(Size::Sm)
                            .current_color(foreground),
                    )
                })
                .child(if state.is_pending { busy } else { label })
                .into_any_element()
        })
}

fn submit_order(
    gallery: &mut Gallery,
    data: &h::FormData,
    _: &mut gpui::Window,
    cx: &mut Context<'_, Gallery>,
) {
    let valid = data
        .text("quantity")
        .and_then(|s| s.parse::<f64>().ok())
        .is_some_and(|n| (1.0..=3.0).contains(&n));
    if gallery.order_submission.is_some() || !valid {
        return;
    }
    gallery.order_submission = Some(cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(1500))
            .await;
        let _ = this.update(cx, |gallery, cx| {
            gallery.order_submission = None;
            if let Some(field) = gallery.demo_number.get("nf-form") {
                field.update(cx, |state, cx| {
                    state.set_value(f64::NAN, cx);
                    cx.notify();
                });
            }
            cx.notify();
        });
    }));
    cx.notify();
}

fn number_stack() -> gpui::Div {
    gpui::div()
        .flex()
        .flex_col()
        .w(px(256.))
        .max_w_full()
        .gap(px(16.))
}

fn number_pair(
    gallery: &mut Gallery,
    width: &'static str,
    percentage: &'static str,
    disabled: bool,
    variant: FieldVariant,
    cx: &mut gpui::App,
) -> gpui::Div {
    gpui::div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .w_full()
        .child(
            h::NumberField::new(gallery.demo_number(width, 1024., 0., f64::MAX, 1., cx))
                .name("width")
                .label("Width")
                .full_width(true)
                .variant(variant)
                .is_disabled(disabled)
                .description("Enter the width in pixels"),
        )
        .child(
            h::NumberField::new(gallery.demo_number(percentage, 0.5, 0., 1., 0.1, cx))
                .name("percentage")
                .label("Percentage")
                .full_width(true)
                .variant(variant)
                .is_disabled(disabled)
                .format_options(h::NumberFormat::percent())
                .description("Value must be between 0 and 100"),
        )
}

fn prompt_group(gallery: &mut Gallery, cx: &mut Context<'_, Gallery>) -> PromptGroup {
    let state = gallery.demo_text("ig-area", "", cx);
    let empty = state.read(cx).value().trim().is_empty();
    let pending = gallery.prompt_submission.is_some();
    let owner = cx.entity().downgrade();
    let send = h::Button::new("ig-send")
        .aria_label("Send prompt")
        .is_icon_only(true)
        .is_disabled(empty)
        .is_pending(pending)
        .when(pending, |button| {
            button.child(
                h::Spinner::new("ig-send-spinner")
                    .size(Size::Sm)
                    .current_color(cx.colors().accent.foreground),
            )
        })
        .when(!pending, |button| {
            button.child(gpui::svg().path("herogpui/icons/prompt-arrow-up.svg"))
        })
        .on_press(cx.listener(|this, _, _, cx| {
            if this.prompt_submission.is_some()
                || this.demo_text["ig-area"].read(cx).value().trim().is_empty()
            {
                return;
            }
            this.prompt_submission = Some(cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(1))
                    .await;
                let _ = this.update(cx, |gallery, cx| {
                    gallery.prompt_submission = None;
                    gallery.demo_text["ig-area"].update(cx, |editor, cx| {
                        editor.set_value("");
                        cx.notify();
                    });
                    cx.notify();
                });
            }));
            cx.notify();
        }));
    let muted = cx.colors().muted;
    let tool =
        |id: &'static str, label: &'static str, tip: &'static str, path: &'static str, variant| {
            h::Tooltip::new(tip).delay(0).child(
                h::Button::new(id)
                    .aria_label(label)
                    .is_icon_only(true)
                    .size(Size::Sm)
                    .variant(variant)
                    .when(variant == Variant::Tertiary, |b| {
                        b.sx(|el| el.text_color(muted))
                    })
                    .child(gpui::svg().path(path)),
            )
        };
    let actions = gpui::div()
        .flex()
        .w_full()
        .items_center()
        .gap(px(6.))
        .child(tool(
            "ig-attach",
            "Attach file",
            "Add a files and more",
            "herogpui/icons/plus.svg",
            Variant::Tertiary,
        ))
        .child(tool(
            "ig-connect",
            "Connect Apps",
            "Connect apps",
            "herogpui/icons/prompt-plug-connection.svg",
            Variant::Tertiary,
        ))
        .child(
            gpui::div()
                .ml_auto()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(tool(
                    "ig-voice",
                    "Voice input",
                    "Voice input",
                    "herogpui/icons/prompt-microphone.svg",
                    Variant::Ghost,
                ))
                .child(
                    gpui::div().debug_selector(|| "prompt-send".into()).child(
                        h::Tooltip::new("Send")
                            .delay(0)
                            .body(|_, _| {
                                gpui::div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .text_size(px(12.))
                                    .child("Send")
                                    .child(
                                        h::Kbd::new()
                                            .radius(px(4.))
                                            .sx(|el| el.h(px(16.)).px(px(4.)))
                                            .child(h::KbdAbbr::new(h::KbdKey::Enter)),
                                    )
                                    .into_any_element()
                            })
                            .child(send),
                    ),
                ),
        );
    PromptGroup {
        editor: h::TextArea::new(state)
            .name("prompt")
            .aria_label("Prompt input")
            .placeholder("Assign tasks or ask anything...")
            .resizable(false)
            .on_change(move |_, _, cx| {
                let _ = owner.update(cx, |_, cx| cx.notify());
            }),
        actions,
    }
}

#[derive(gpui::IntoElement)]
struct PromptGroup {
    editor: h::TextArea,
    actions: gpui::Div,
}

impl RenderOnce for PromptGroup {
    fn render(self, window: &mut gpui::Window, _: &mut gpui::App) -> impl IntoElement {
        let narrow = window.viewport_size().width < px(640.);
        let (width, line, small, medium) = if narrow {
            (384., 24., 36., 40.)
        } else {
            (512., 20., 32., 36.)
        };
        // Five rows size the outer box. In the tagged flex column the two
        // h-full slots split the remaining space around a 38px editor.
        let minimum = 38.;
        let toolbar = px((5. * line + small + medium - minimum) / 2.);
        gpui::div()
            .w(px(width))
            .max_w_full()
            .debug_selector(|| "prompt-editor".into())
            .child(
                h::InputGroup::new()
                    .full_width(true)
                    .stacked(true)
                    .radius(px(24.))
                    .padding_x(px(14.))
                    .prefix(
                        gpui::div().min_h(toolbar).child(
                            h::Button::new("ig-context")
                                .aria_label("Add context")
                                .size(Size::Sm)
                                .variant(Variant::Outline)
                                .child(gpui::svg().path("herogpui/icons/prompt-at.svg"))
                                .child("Add Context"),
                        ),
                    )
                    // The editor's two 8px insets supply the gaps between slots.
                    .text_area(self.editor.height(px(minimum + 16.)))
                    .suffix(self.actions.min_h(toolbar)),
            )
    }
}

fn addon_icon(path: &'static str, cx: &gpui::App) -> gpui::Svg {
    gpui::svg()
        .size(px(16.))
        .path(path)
        .text_color(cx.colors().muted)
}

/// Intrinsic input widths follow the editor font at the sm breakpoint.
#[derive(gpui::IntoElement)]
struct IntrinsicGroup {
    body: gpui::Div,
    surface: bool,
}

impl RenderOnce for IntrinsicGroup {
    fn render(self, window: &mut gpui::Window, _: &mut gpui::App) -> impl IntoElement {
        let narrow = window.viewport_size().width < px(640.);
        let width = match (self.surface, narrow) {
            // Round the surface to whole pixels so the helper still fits
            // after GPUI rounds its intrinsic text width up.
            (true, true) => 280.,
            (true, false) => 268.,
            // The price field sets the intrinsic width of the shared column.
            (false, true) => 266.9922,
            (false, false) => 245.49219,
        };
        self.body.w(px(width))
    }
}

fn addon_stack() -> gpui::Div {
    gpui::div()
        .flex()
        .flex_col()
        .w(px(280.))
        .max_w_full()
        .gap(px(16.))
}

fn email_group(
    state: gpui::Entity<h::InputState>,
    name: &'static str,
    cx: &gpui::App,
) -> h::InputGroup {
    h::InputGroup::new()
        .full_width(true)
        .label("Email address")
        .prefix(addon_icon(h::icons::MAIL, cx))
        .input(
            h::Input::new(state)
                .name(name)
                .placeholder("name@email.com"),
        )
}

fn price_group(state: gpui::Entity<h::InputState>) -> h::InputGroup {
    h::InputGroup::new()
        .full_width(true)
        .label("Set a price")
        .prefix(h::InputAddon::new("$"))
        .input(
            h::Input::new(state)
                .name("price")
                .input_type(h::InputType::Number)
                .placeholder("0"),
        )
        .suffix(h::InputAddon::new("USD"))
}

fn website_copy(
    state: gpui::Entity<h::InputState>,
    id: &'static str,
    cx: &gpui::App,
) -> h::InputGroup {
    h::InputGroup::new()
        .full_width(true)
        .label("Website")
        .input(
            h::Input::new(state.clone())
                .name("website")
                .aria_label("Website"),
        )
        .suffix(
            gpui::div().mr(-px(12.)).child(
                h::Button::new(id)
                    .is_icon_only(true)
                    .aria_label("Copy")
                    .variant(Variant::Ghost)
                    .size(Size::Sm)
                    .child(icon("herogpui/icons/input-copy.svg", cx))
                    .on_press(move |_, _, cx| {
                        let text = state.read(cx).value().to_owned();
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                    }),
            ),
        )
}

/// Both grids retain a single radio group and a single tab stop at every width.
#[derive(gpui::IntoElement)]
struct CheckoutChoices;

impl RenderOnce for CheckoutChoices {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let wide = window.viewport_size().width >= px(768.);
        let accent = gpui::Hsla::from(gpui::rgb(0x006fee));
        let surface = cx.colors().surface.background;
        let card = move |selected: bool, control: AnyElement| {
            gpui::div()
                .relative()
                .flex()
                .w_full()
                .px(px(20.))
                .py(px(16.))
                .rounded(px(12.))
                .border_1()
                .border_color(if selected {
                    accent
                } else {
                    gpui::transparent_black()
                })
                .bg(if selected { accent.alpha(0.1) } else { surface })
                .child(
                    gpui::div()
                        .absolute()
                        .right(px(16.))
                        .top(px(12.))
                        .child(control),
                )
        };
        let details = |title: &'static str, text: &'static str| {
            gpui::div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(title)
                .child(h::Description::new(text))
        };
        gpui::div()
            .id("checkout-choices")
            .w_full()
            .max_w(px(512.))
            .max_h_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(40.))
            .child(
                h::RadioGroup::new(
                    "rg-delivery",
                    vec![
                        h::RadioOption::new("Standard").value("standard"),
                        h::RadioOption::new("Express").value("express"),
                        h::RadioOption::new("Super Fast").value("super-fast"),
                    ],
                )
                .name("delivery")
                .label("Delivery method")
                .default_value("express")
                .variant(FieldVariant::Secondary)
                .control_size(px(20.))
                .sx(|el| el.flex_none())
                .options_sx(|el| el.grid().grid_cols(if wide { 3 } else { 1 }))
                .option_layout(move |key, state, control| {
                    let (title, days, price) = match key.as_ref() {
                        "standard" => ("Standard", "4-10 business days", "$5.00"),
                        "express" => ("Express", "2-5 business days", "$16.00"),
                        _ => ("Super Fast", "1 business day", "$25.00"),
                    };
                    card(state.is_selected, control)
                        .flex_col()
                        .items_center()
                        .gap(px(24.))
                        .child(details(title, days))
                        .child(
                            gpui::div()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(price),
                        )
                        .into_any_element()
                }),
            )
            .child(
                h::RadioGroup::new(
                    "rg-payment",
                    vec![
                        h::RadioOption::new("**** 8304").value("mastercard"),
                        h::RadioOption::new("**** 0123").value("visa"),
                        h::RadioOption::new("PayPal").value("paypal"),
                    ],
                )
                .name("payment")
                .label("Payment method")
                .default_value("visa")
                .variant(FieldVariant::Secondary)
                .control_size(px(20.))
                .sx(|el| el.flex_none())
                .options_sx(|el| el.grid().grid_cols(if wide { 2 } else { 1 }))
                .option_layout(move |key, state, control| {
                    let (title, text) = match key.as_ref() {
                        "mastercard" => ("**** 8304", "Exp. on 01/2026"),
                        "visa" => ("**** 0123", "Exp. on 01/2026"),
                        _ => ("PayPal", "Pay with PayPal"),
                    };
                    card(state.is_selected, control)
                        .items_start()
                        .gap(px(16.))
                        // The tagged Iconify fallback still allocates an inline gap.
                        .child(gpui::div())
                        .child(details(title, text))
                        .into_any_element()
                }),
            )
    }
}

impl Gallery {
    // Forms
    // -----------------------------------------------------------------------

    pub fn page_checkbox(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let cb_controlled = self.demo_flag("cb-controlled", true);
        let terms_accepted = self.demo_flag("cb-render-terms", false);
        component_doc_page!(
            "Checkbox",
            crate::pages::Page::Checkbox.description(),
            crate::pages::Page::Checkbox.import_line(),
            vec![
                // v3's Usage is a single uncontrolled checkbox.
                (
                    "Usage", "Label content uses 14px medium text with 20px lines, independent of surrounding line height. Toggling animates: the accent fill scales and fades in while the check stroke draws, and unselecting undraws it; reduced motion snaps.",
                    specimen_body("cb-main", col(vec![
                        h::Checkbox::new("cb-usage")
                            .name("basic-terms")
                            .label(gpui::div().child("Accept terms and conditions")).aria_label("Accept terms and conditions")
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Variants",
                    gpui::div().flex().flex_col().gap(px(16.)).children([
                        ("cb-variant-Primary", "primary", FieldVariant::Primary, "Primary variant", "Primary checkbox", "Standard styling with default background"),
                        ("cb-variant-Secondary", "secondary", FieldVariant::Secondary, "Secondary variant", "Secondary checkbox", "Lower emphasis variant for use in surfaces"),
                    ].into_iter().filter_map(|(key, name, variant, caption, label, description)| {
                        if !crate::control::specimen_wanted(key, cx) {
                            return None;
                        }
                        Some({
                            gpui::div().flex().flex_col().gap(px(8.))
                                .child(gpui::div().text_size(px(14.)).line_height(px(20.))
                                    .font_weight(gpui::FontWeight::MEDIUM).text_color(cx.colors().muted).child(caption))
                                .child(h::Checkbox::new(key).name(name).variant(variant)
                                    .label(label).description(description))
                        })
                    })).into_any_element(),
                ),
                (
                    "Full Rounded",
                    gpui::div().flex().flex_col().items_start().gap(px(24.)).children([
                        ("cb-rounded-selected", "small-rounded", "Small size", 12., 8.),
                        ("cb-rounded-unselected", "default-rounded", "Default size", 16., 10.),
                        ("cb-rounded-large", "large-rounded", "Large size", 20., 10.),
                        ("cb-rounded-xl", "xl-rounded", "Extra large size", 24., 16.),
                    ].into_iter().filter_map(|(key, name, label, edge, mark)| {
                        if !crate::control::specimen_wanted(key, cx) {
                            return None;
                        }
                        Some({
                            gpui::div().flex().flex_col().items_start().gap(px(12.))
                                .when(name == "small-rounded", |row| row.child(gpui::div()
                                    .text_size(px(14.)).line_height(px(20.)).font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(cx.colors().muted).child("Rounded checkboxes")))
                                .child(h::Checkbox::new(key).name(name).is_round(true)
                                    .control_size(px(edge)).checkmark_size(px(mark)).label(label))
                        })
                    })).into_any_element(),
                ),
                (
                    "Disabled", "A disabled checkbox keeps its value visible but rejects presses and leaves the tab order.",
                    specimen_body("cb-disabled", row(vec![h::Checkbox::new("cb-disabled-feature")
                        .label("Premium Feature")
                        .description("This feature is coming soon")
                        .is_disabled(true)
                        .into_any_element()]), cx),
                ),
                (
                    "External Label",
                    specimen_body("cb-external-label", h::Checkbox::new("cb-external")
                        .aria_label("Send me marketing emails")
                        .label(h::Label::new("Send me marketing emails"))
                        .into_any_element(), cx),
                ),
                (
                    "With Description",
                    specimen_body("cb-description", h::Checkbox::new("cb-desc")
                        .name("description-notifications").label("Email notifications")
                        .description("Get notified when someone mentions you in a comment")
                        .into_any_element(), cx),
                ),
                (
                    "Default Selected",
                    specimen_body("cb-default-selected", h::Checkbox::new("cb-default")
                        .default_selected(true).label("Enable email notifications")
                        .into_any_element(), cx),
                ),
                (
                    "Invalid",
                    specimen_body("cb-invalid", h::Checkbox::new("cb-invalid")
                        .name("agreement").is_required(true).is_invalid(true)
                        .validation_errors(["You must accept the terms to continue"])
                        .label("I agree to the terms")
                        .into_any_element(), cx),
                ),
                (
                    "Controlled",
                    specimen_body("cb-controlled", col(vec![
                        h::Checkbox::new("cb-controlled")
                            .is_selected(cb_controlled)
                            .label("Email notifications")
                            .on_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("cb-controlled", *v);
                                cx.notify();
                            })).into_any_element(),
                        gpui::div().flex().text_size(px(14.)).line_height(px(20.))
                            .text_color(cx.colors().muted).child("Status: ")
                            .child(gpui::div().font_weight(gpui::FontWeight::MEDIUM)
                                .child(if cb_controlled { "Enabled" } else { "Disabled" }))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Indeterminate", "A \"select all\" checkbox: it starts indeterminate, and the first change clears the dash and follows the press.",
                    specimen_body("cb-indeterminate", col(vec![
                        h::Checkbox::new("cb-indeterminate-select-all")
                            .label("Select all")
                            .description("Shows indeterminate state (dash icon)")
                            .is_selected(self.cb_select_all_selected)
                            .is_indeterminate(self.cb_select_all_indeterminate)
                            .on_change(cx.listener(
                                |this, selected: &bool, _, cx| {
                                    this.cb_select_all_selected = *selected;
                                    this.cb_select_all_indeterminate = false;
                                    cx.notify();
                                },
                            ))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Form Integration",
                    specimen_body("cb-form", {
                        let mut form = h::Form::new();
                        let mut choices = gpui::div().flex().flex_col().items_start().gap(px(12.));
                        for (name, label, selected) in [
                            ("notifications", "Enable notifications", false),
                            ("newsletter", "Subscribe to newsletter", true),
                            ("marketing", "Receive marketing updates", false),
                        ] {
                            let option = h::Checkbox::new(el_id(format!("cb-form-{name}")))
                                .name(name).value("on").label(label).default_selected(selected);
                            form = form.field(option.form_field().expect("named preference"));
                            choices = choices.child(option);
                        }
                        let form = form.on_submit(cx.listener(|_, data: &h::FormData, _, cx| {
                            let entries = data.iter().map(|(key, value)| format!("{key}: {}", value.as_text()))
                                .collect::<Vec<_>>().join("\n");
                            h::Toast::new(format!("Form submitted with:\n{entries}"))
                                .push(Some(std::time::Duration::from_secs(4)), cx);
                        }));
                        let submit = form.submit_handler();
                        gpui::div().child(form.child(choices).child(
                            gpui::div().flex().mt(px(16.)).child(h::Button::new("cb-form-submit")
                                .size(Size::Sm).label("Submit").on_press(move |_, w, cx| submit(w, cx)))
                        )).into_any_element()
                    }, cx),
                ),
                (
                    "Render Props",
                    specimen_body("cb-render-props", h::Checkbox::new("cb-render")
                        .aria_label(if terms_accepted { "Terms accepted" } else { "Accept terms" })
                        .is_selected(terms_accepted)
                        .on_change(cx.listener(|this, v: &bool, _, cx| {
                            this.set_demo_flag("cb-render-terms", *v);
                            cx.notify();
                        }))
                        .content(|state| {
                            gpui::div().child(if state.is_selected { "Terms accepted" } else { "Accept terms" })
                                .into_any_element()
                        })
                        .description(if terms_accepted { "Thank you for accepting" } else { "Please read and accept the terms" })
                        .into_any_element(), cx),
                ),
                (
                    "Custom Indicator",
                    gpui::div().flex().gap(px(16.)).children(vec![
                        specimen_body("cb-indicator-heart", h::Checkbox::new("cb-ind-heart").name("heart")
                            .default_selected(true)
                            .indicator(move |state| {
                                if state.is_selected {
                                    gpui::svg()
                                        .size(px(12.))
                                        .path("herogpui/icons/checkbox-heart.svg")
                                        .text_color(gpui::white())
                                        .into_any_element()
                                } else {
                                    gpui::div().into_any_element()
                                }
                            })
                            .label(gpui::div().child("Heart")).aria_label("Heart")
                            .into_any_element(), cx),
                        specimen_body("cb-indicator-plus", h::Checkbox::new("cb-ind-plus").name("plus")
                            .default_selected(true)
                            .indicator(move |state| {
                                if state.is_selected {
                                    gpui::svg()
                                        .size(px(12.))
                                        .path("herogpui/icons/checkbox-plus.svg")
                                        .text_color(gpui::white())
                                        .into_any_element()
                                } else {
                                    gpui::div().into_any_element()
                                }
                            })
                            .label(gpui::div().child("Plus")).aria_label("Plus")
                            .into_any_element(), cx),
                        specimen_body("cb-indicator-indeterminate", h::Checkbox::new("cb-ind-minus").name("indeterminate")
                            .is_indeterminate(true)
                            .indicator(move |state| {
                                if state.is_indeterminate {
                                    gpui::div()
                                        .w(px(9.))
                                        .h(px(1.5))
                                        .bg(gpui::white())
                                        .into_any_element()
                                } else {
                                    gpui::div().into_any_element()
                                }
                            })
                            .label(gpui::div().child("Indeterminate")).aria_label("Indeterminate")
                            .into_any_element(), cx),
                    ]).into_any_element(),
                ),
                (
                    "Label Size",
                    "`text_size` replaces the label's `text-sm`; a 12/14/16px size takes v3's 16/20/24 leading. The control keeps its size step.",
                    specimen_body("cb-label-size", h::Checkbox::new("cb-label-size")
                        .text_size(px(16.))
                        .label(gpui::div().child("Larger label")).aria_label("Larger label")
                        .description("The 16px control is unchanged")
                        .into_any_element(), cx),
                ),
                (
                    "Sizes",
                    "`size` is additive, not a v3 prop: `Md` is the pinned 16px control; `Sm` is a 14px control with a 10px indicator and 12px label text.",
                    col(vec![
                        specimen_body("cb-size-Sm", h::Checkbox::new("cb-sz-sm")
                            .size(h::CheckboxSize::Sm)
                            .label(gpui::div().child("Small")).aria_label("Small")
                            .description("Supporting text aligns with this label")
                            .into_any_element(), cx),
                        specimen_body("cb-size-Md", h::Checkbox::new("cb-sz-md")
                            .size(h::CheckboxSize::Md)
                            .label(gpui::div().child("Medium")).aria_label("Medium")
                            .description("Supporting text aligns with this label")
                            .into_any_element(), cx),
                    ]),
                ),
                (
                    "Styling Overrides",
                    "`hover_bg` replaces the row's hover fill.",
                    specimen_body("cb-styling", col(vec![h::Checkbox::new("cb-styling")
                        .label(gpui::div().child("Accept the terms")).aria_label("Accept the terms")
                        .hover_bg(cx.colors().accent.soft_hover())
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_checkbox_group(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let skills = || {
            vec![
                h::CheckboxOption::new("coding", "Coding"),
                h::CheckboxOption::new("design", "Design"),
                h::CheckboxOption::new("writing", "Writing"),
            ]
        };
        let partial = self
            .demo_selections
            .entry("cbg-ind")
            .or_insert_with(|| vec!["coding".into()])
            .clone();
        let controlled = self
            .demo_selections
            .entry("cbg-controlled")
            .or_insert_with(|| vec!["coding".into(), "design".into()])
            .clone();
        let caption = if controlled.is_empty() {
            "None".to_owned()
        } else {
            controlled
                .iter()
                .map(|k| k.as_ref())
                .collect::<Vec<&str>>()
                .join(", ")
        };
        let selected = self.checkbox_group.clone();
        let group_options = || {
            vec![
                h::CheckboxOption::new("email", "Email").description("Product news and offers"),
                h::CheckboxOption::new("sms", "SMS"),
                h::CheckboxOption::new("push", "Push").is_disabled(true),
            ]
        };
        component_doc_page!(
            "Checkbox Group",
            crate::pages::Page::CheckboxGroup.description(),
            crate::pages::Page::CheckboxGroup.import_line(),
            vec![
                // v3's Usage: name="interests", a group label and
                // description, then three options each with its own
                // description.
                (
                    "Usage", "Option labels use 14px/20px medium text; descriptions use 12px/16px regular text.",
                    specimen_body("cbg-main", col(vec![h::CheckboxGroup::new("cbg-usage", vec![
                        h::CheckboxOption::new("coding", "Coding")
                            .description("Love building software"),
                        h::CheckboxOption::new("design", "Design")
                            .description("Enjoy creating beautiful interfaces"),
                        h::CheckboxOption::new("writing", "Writing")
                            .description("Passionate about content creation"),
                    ])
                    .name("interests")
                    .label("Select your interests")
                    .description("Choose all that apply")
                    .into_any_element()]), cx),
                ),
                (
                    "In Surface",
                    specimen_body("cbg-surface", h::Surface::new()
                        .padding(px(24.)).sx(|el| el.w_full().rounded(px(24.)))
                        .child(h::CheckboxGroup::new("cbg-surface", vec![
                            h::CheckboxOption::new("coding", "Coding").description("Love building software"),
                            h::CheckboxOption::new("design", "Design").description("Enjoy creating beautiful interfaces"),
                            h::CheckboxOption::new("writing", "Writing").description("Passionate about content creation"),
                        ])
                        .name("interests")
                        .label("Select your interests")
                        .description("Choose all that apply")
                        .variant(FieldVariant::Secondary))
                        .into_any_element(), cx),
                ),
                (
                    "Disabled",
                    specimen_body("cbg-disabled", h::CheckboxGroup::new("cbg-disabled", vec![
                        h::CheckboxOption::new("feature1", "Feature 1").description("This feature is coming soon"),
                        h::CheckboxOption::new("feature2", "Feature 2").description("This feature is coming soon"),
                    ])
                    .name("disabled-features")
                    .label("Features")
                    .description("Feature selection is temporarily disabled")
                    .is_disabled(true)
                    .into_any_element(), cx),
                ),
                (
                    "Indeterminate", "A \"select all\" checkbox pairs with the group: it is indeterminate while only some children are selected.",
                    specimen_body("cbg-indeterminate", gpui::div().flex().flex_col()
                        .child(h::Checkbox::new("cbg-all").name("select-all").label("Select all")
                            .is_selected(partial.len() == 3)
                            .is_indeterminate(!partial.is_empty() && partial.len() < 3)
                            .on_change(cx.listener(|this, all: &bool, _, cx| {
                                this.set_demo_selection("cbg-ind", if *all {
                                    vec!["coding".into(), "design".into(), "writing".into()]
                                } else { Vec::new() });
                                cx.notify();
                            })))
                        .child(h::CheckboxGroup::new("cbg-ind", skills()).sx(|el| el.ml(px(24.)))
                            .value(partial)
                            .on_change(cx.listener(|this, keys: &HashSet<SharedString>, _, cx| {
                                this.set_demo_selection("cbg-ind", keys.iter().cloned().collect());
                                cx.notify();
                            })))
                        .into_any_element(), cx),
                ),
                (
                    "Controlled", "The selected set lives in the caller and is fed back through `value`; the caption prints the live set.",
                    specimen_body("cbg-controlled", gpui::div().flex().flex_col().min_w(px(320.))
                        .child(h::CheckboxGroup::new("cbg-controlled", skills())
                            .name("skills").label("Your skills")
                            .value(controlled)
                            .on_change(cx.listener(|this, keys: &HashSet<SharedString>, _, cx| {
                                let mut ordered = this.demo_selection("cbg-controlled");
                                ordered.retain(|key| keys.contains(key));
                                for key in keys {
                                    if !ordered.contains(key) {
                                        ordered.push(key.clone());
                                    }
                                }
                                this.set_demo_selection("cbg-controlled", ordered);
                                cx.notify();
                            })))
                        .child(h::a11y::static_text("cbg-selected", format!("Selected: {caption}"), cx)
                            .my(px(16.)).text_size(px(14.)).line_height(px(20.))
                            .font_weight(gpui::FontWeight::MEDIUM).text_color(cx.colors().muted))
                        .into_any_element(), cx),
                ),
                (
                    "Validation",
                    specimen_body("cbg-validation", {
                        let mut preferences = h::CheckboxGroup::new("cbg-validate", vec![
                            h::CheckboxOption::new("email", "Email notifications"),
                            h::CheckboxOption::new("sms", "SMS notifications"),
                            h::CheckboxOption::new("push", "Push notifications"),
                        ]).name("preferences").label("Preferences").is_required(true)
                            .on_change(cx.listener(|this, keys: &HashSet<SharedString>, _, cx| {
                                if !keys.is_empty() {
                                    this.set_demo_flag("cbg-invalid", false);
                                    cx.notify();
                                }
                            }));
                        if self.demo_flag("cbg-invalid", false) {
                            preferences = preferences.error_message("Please select at least one notification method.");
                        }
                        let form = h::Form::new().field(preferences.form_field().expect("named group"))
                            .on_invalid(cx.listener(|this, _: &h::FormData, _, cx| {
                                this.set_demo_flag("cbg-invalid", true);
                                cx.notify();
                            }))
                            .on_submit(cx.listener(|_, data: &h::FormData, _, cx| {
                                let values = data.get_all("preferences");
                                let caption = values.iter().map(|k| k.as_ref()).collect::<Vec<&str>>().join(", ");
                                h::Toast::new(format!("Selected preferences: {caption}"))
                                    .push(Some(std::time::Duration::from_secs(4)), cx);
                            }));
                        let submit = form.submit_handler();
                        gpui::div().px(px(16.)).child(form.child(preferences)
                            .child(h::Button::new("cbg-submit").label("Submit")
                                .on_press(move |_, w, cx| submit(w, cx))))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Features and Add-ons Example",
                    specimen_body("cbg-addons", {
                        let colors = cx.colors().clone();
                        gpui::div().w_full().px(px(16.)).py(px(32.)).child(
                            h::CheckboxGroup::new("cbg-addons", vec![
                                h::CheckboxOption::new("email", "Email Notifications"),
                                h::CheckboxOption::new("sms", "SMS Alerts"),
                                h::CheckboxOption::new("push", "Push Notifications"),
                            ])
                            .name("notification-preferences")
                            .label("Notification preferences")
                            .description("Choose how you want to receive updates")
                            .variant(FieldVariant::Secondary).control_size(px(20.)).is_round(true)
                            .options_sx(|el| el.gap(px(24.)))
                            .option_layout(move |key, state, control| {
                                let (path, title, text) = match key.as_ref() {
                                    "email" => (h::IconName::Mail, "Email Notifications", "Receive updates via email"),
                                    "sms" => (h::IconName::MessageCircle, "SMS Alerts", "Get instant SMS notifications"),
                                    _ => (h::IconName::Bell, "Push Notifications", "Browser and mobile push alerts"),
                                };
                                gpui::div().relative().flex().items_start().w_full().gap(px(16.))
                                    .px(px(20.)).py(px(16.)).rounded(px(24.))
                                    .bg(if state.is_selected { colors.accent.color.alpha(0.1) } else { colors.surface.background })
                                    .child(gpui::div().absolute().right(px(16.)).top(px(12.)).child(control))
                                    .child(gpui::svg().size(px(20.)).path(path.path())
                                        .text_color(colors.accent.soft_foreground(colors.foreground)))
                                    .child(gpui::div().flex().flex_col().gap(px(4.)).child(title)
                                        .child(h::Description::new(text)))
                                    .into_any_element()
                            })
                        ).into_any_element()
                    }, cx),
                ),
                (
                    "With Custom Indicator", "Both options draw a cross when selected.",
                    specimen_body("cbg-custom-indicator", {
                        let ink = cx.colors().accent.foreground;
                        h::CheckboxGroup::new("cbg-features", vec![
                            h::CheckboxOption::new("notifications", "Email notifications").description("Receive updates via email"),
                            h::CheckboxOption::new("newsletter", "Newsletter").description("Get weekly newsletters"),
                        ]).name("features").label("Features").description("Select the features you want")
                            .indicator(move |_, state| {
                                gpui::div().when(state.is_selected, |el| el.child(
                                    gpui::svg().size(px(12.)).path(h::icons::CLOSE).text_color(ink)
                                )).into_any_element()
                            }).into_any_element()
                    }, cx),
                ),
                (
                    "Vertical",
                    specimen_body("cbg-vertical", col(vec![h::CheckboxGroup::new("cbg-v", group_options())
                        .label("Notifications")
                        .description("Pick how we reach you.")
                        .value(selected.iter().cloned())
                        .on_change(cx.listener(|this, keys: &HashSet<SharedString>, _, cx| {
                            this.checkbox_group = keys.clone();
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Horizontal & invalid",
                    specimen_body("cbg-horizontal-invalid", col(vec![h::CheckboxGroup::new("cbg-h", group_options())
                        .label("Channels")
                        .orientation(Orientation::Horizontal)
                        .error_message("Choose at least two channels.")
                        .value(selected.iter().cloned())
                        .on_change(cx.listener(|this, keys: &HashSet<SharedString>, _, cx| {
                            this.checkbox_group = keys.clone();
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Uncontrolled",
                    specimen_body("cbg-uncontrolled", col(vec![h::CheckboxGroup::new("cbg-unc", group_options())
                        .label("Channels")
                        .default_value(vec![SharedString::from("email")])
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_fieldset(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let mut profile = |surface: bool, cx: &mut Context<'_, Self>| {
            let variant = if surface {
                FieldVariant::Secondary
            } else {
                FieldVariant::Primary
            };
            let name = self.demo_text(if surface { "fset-name" } else { "fs-name" }, "", cx);
            let email = self.demo_text(if surface { "fset-email" } else { "fs-email" }, "", cx);
            let bio = self.demo_text(if surface { "fset-bio" } else { "fs-bio" }, "", cx);
            let form = h::Form::new()
                .field(
                    h::FormField::text(name.clone())
                        .default_text(name.clone(), "")
                        .is_required(true),
                )
                .field(
                    h::FormField::text(email.clone())
                        .default_text(email.clone(), "")
                        .is_required(true),
                )
                .field(
                    h::FormField::text_area(bio.clone())
                        .default_text(bio.clone(), "")
                        .is_required(true),
                )
                // v3's `onSubmit` alerts; the toast is the
                // gallery's transient stand-in for it.
                .on_submit(cx.listener(|_, _: &h::FormData, _, cx| {
                    h::Toast::new("Form submitted successfully!")
                        .push(Some(std::time::Duration::from_secs(4)), cx);
                }))
                .on_invalid(cx.listener(|_, _: &h::FormData, _, cx| {
                    h::Toast::new("Validation failed — see the field messages")
                        .push(Some(std::time::Duration::from_secs(4)), cx);
                }));
            let submit = form.submit_handler();
            let reset = form.reset_handler();
            form.child(
                h::Fieldset::new()
                    .id(if surface {
                        "fset-profile"
                    } else {
                        "fs-profile"
                    })
                    // A native HTML legend precedes the flex container. Keep
                    // it adjacent to the description inside the GPUI stack.
                    .child(
                        gpui::div()
                            .flex()
                            .flex_col()
                            .child(h::FieldsetLegend::new("Profile Settings"))
                            .child(h::Description::new("Update your profile information.")),
                    )
                    .child(
                        h::FieldGroup::new()
                            .child(
                                h::TextField::new(name)
                                    .name("name")
                                    .is_required(true)
                                    .label("Name")
                                    .placeholder("John Doe")
                                    .variant(variant)
                                    .full_width()
                                    .validate(|value| {
                                        if value.encode_utf16().count() < 3 {
                                            return Some(
                                                "Name must be at least 3 characters".into(),
                                            );
                                        }
                                        None
                                    }),
                            )
                            .child(
                                h::TextField::new(email)
                                    .name("email")
                                    .input_type(h::InputType::Email)
                                    .is_required(true)
                                    .label("Email")
                                    .placeholder("john@example.com")
                                    .variant(variant)
                                    .full_width(),
                            )
                            .child(
                                h::TextArea::new(bio)
                                    .name("bio")
                                    .is_required(true)
                                    .label("Bio")
                                    .placeholder("Tell us about yourself...")
                                    .variant(variant)
                                    .full_width()
                                    .description("Minimum 10 characters")
                                    .validate(|value| {
                                        if value.encode_utf16().count() < 10 {
                                            return Some(
                                                "Bio must be at least 10 characters".into(),
                                            );
                                        }
                                        None
                                    }),
                            ),
                    )
                    .child(
                        h::FieldsetActions::new()
                            .child(
                                h::Button::new(if surface { "fset-submit" } else { "fs-submit" })
                                    .aria_label("Save changes")
                                    .child(
                                        gpui::svg()
                                            .size(px(16.))
                                            .path(h::IconName::Save.path())
                                            .text_color(cx.colors().accent.foreground),
                                    )
                                    .child("Save changes")
                                    .on_press(move |_, w, cx| submit(w, cx)),
                            )
                            .child(
                                h::Button::new(if surface { "fset-cancel" } else { "fs-cancel" })
                                    .label("Cancel")
                                    .variant(if surface {
                                        Variant::Tertiary
                                    } else {
                                        Variant::Secondary
                                    })
                                    .on_press(move |_, w, cx| reset(w, cx)),
                            ),
                    ),
            )
            .into_any_element()
        };
        component_doc_page!(
            "Fieldset",
            crate::pages::Page::Fieldset.description(),
            crate::pages::Page::Fieldset.import_line(),
            vec![
                (
                    "Usage",
                    "Each field reports its own validation message. Cancel resets the form.",
                    gpui::div()
                        .w(px(384.))
                        .max_w_full()
                        .child(profile(false, cx))
                        .into_any_element(),
                ),
                (
                    "In Surface",
                    h::Surface::new()
                        .padding(px(24.))
                        .sx(|el| el.w(px(428.)).max_w_full().rounded(px(24.)))
                        .child(profile(true, cx))
                        .into_any_element(),
                ),
            ],
            cx,
        )
    }

    pub fn page_field_slots(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Label & Messages",
            crate::pages::Page::FieldSlots.description(),
            crate::pages::Page::FieldSlots.import_line(),
            vec![
                (
                    "Usage",
                    // v3's Basic demo: a Label over a w-64 Input.
                    gpui::div().flex().flex_col().gap(px(4.)).child(
                        h::Label::new("Name").into_any_element(),
                    ).child(
                        gpui::div().w(px(256.)).child(
                            h::Input::new(self.demo_text("fs-usage", "", cx))
                                .aria_label("Name")
                                .placeholder("Enter your name")
                                .into_any_element(),
                        ),
                    ).into_any_element(),
                ),
                (
                    "With Form Fields",
                    field_col(vec![h::TextField::new(self.demo_text(
                        "fs-with-field",
                        "",
                        cx,
                    ))
                    .label("Email")
                    .placeholder("Enter your email")
                    .input_type(h::InputType::Email)
                    .description("We will never share your email")
                    .into_any_element()]),
                ),
                (
                    "Integration with TextField", "A `TextField` composes all three parts itself: the label above, the input, and the description or the error message below.",
                    col(vec![
                        demo_field(
                            h::TextField::new(self.demo_text("fs-integration", "", cx))
                                .label("Email")
                                .placeholder("Enter your email")
                                .description("We will never share your email"),
                        ),
                    ]),
                ),
                (
                    "With Required Indicator",
                    col(vec![h::Label::new("Email")
                        .is_required(true)
                        .into_any_element()]),
                ),
                (
                    "With Disabled State",
                    col(vec![h::Label::new("Email")
                        .is_disabled(true)
                        .into_any_element()]),
                ),
                (
                    "With Invalid State",
                    col(vec![h::Label::new("Email")
                        .is_invalid(true)
                        .into_any_element()]),
                ),
                (
                    "Basic Validation",
                    field_col(vec![h::TextField::new(self.demo_text(
                        "fs-validate",
                        "",
                        cx,
                    ))
                    .label("Password")
                    .placeholder("••••••••")
                    .input_type(h::InputType::Password)
                    .is_required(true)
                    .validate(|value| {
                        (value.chars().count() < 8).then(|| "Use at least 8 characters".into())
                    })
                    .into_any_element()]),
                ),
                (
                    "With Dynamic Messages", "`FieldError` takes a render closure and joins the validation error list. `validationErrors` here is a list, and the field shows them in order.",
                    col(vec![
                        h::TextField::new(self.demo_text("fs-dynamic", "abc", cx))
                            .label("Password")
                            .is_invalid(true)
                            .validation_errors(["Use at least 8 characters", "Include a digit"])
                            .into_any_element(),
                    ]),
                ),
                (
                    "Custom Validation Logic",
                    col(vec![h::TextField::new(self.demo_text("fs-custom", "", cx))
                        .label("Username")
                        .description("Letters, digits and dashes only")
                        .validate(|value| {
                            (!value.is_empty()
                                && !value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
                            .then(|| "Letters, digits and dashes only".into())
                        })
                        .into_any_element()]),
                ),
                (
                    "Multiple Error Messages",
                    col(vec![h::TextField::new(self.demo_text("fs-multi", "", cx))
                        .label("Password")
                        .is_invalid(true)
                        .validation_errors([
                            "Use at least 8 characters",
                            "Include an uppercase letter",
                            "Include a digit",
                        ])
                        .into_any_element()]),
                ),
                (
                    "Label",
                    col(vec![
                        h::Label::new("Email").into_any_element(),
                        h::Label::new("Email").is_required(true).into_any_element(),
                        h::Label::new("Email").is_invalid(true).into_any_element(),
                        h::Label::new("Email").is_disabled(true).into_any_element(),
                    ]),
                ),
                (
                    "Description & error",
                    col(vec![
                        h::Description::new("We will never share your address.").into_any_element(),
                        h::ErrorMessage::new("Enter a valid email address.").into_any_element(),
                    ]),
                ),
                (
                    "FieldError", "A FieldError with no message renders nothing.",
                    col(vec![
                        h::FieldError::new()
                            .id("field-error-demo")
                            .message("This field is required.")
                            .into_any_element(),
                        h::FieldError::new().into_any_element(),
                    ]),
                ),
            ],
            cx,
        )
    }

    pub fn page_form(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Form",
            crate::pages::Page::Form.description(),
            crate::pages::Page::Form.import_line(),
            vec![
                // v3's Usage: a 384px form with a required email and
                // password, per-field validators, and Submit/Reset.
                (
                    "Usage", "The wired Submit button and Enter in a focused field run the same submission: each field's validator reports its message on the field, a failing field blocks submission, and Reset clears the form.",
                    gpui::div()
                        .w(px(384.)).max_w_full()
                        .child({
                            // The Usage fields own their state; the
                            // shared `input_*` entities belong to the
                            // Input/Fieldset page demos.
                            let email = self.demo_text("form-email", "", cx);
                            let password = self.demo_text("form-password", "", cx);
                            let form = h::Form::new()
                                .field(h::FormField::text(email.clone()).default_text(email.clone(), "").is_required(true))
                                .field(
                                    h::FormField::text(password.clone()).default_text(password.clone(), "").is_required(true),
                                )
                                // v3's `onSubmit` alerts; the toast is the
                                // gallery's transient stand-in for it.
                                .on_submit(cx.listener(|_, _: &h::FormData, _, cx| {
                                    h::Toast::new("Form submitted successfully!")
                                        .push(
                                            Some(std::time::Duration::from_secs(4)),
                                            cx,
                                        );
                                }));
                            let submit = form.submit_handler();
                            let reset = form.reset_handler();
                            form.child(
                                h::TextField::new(email)
                                    .name("email")
                                    .input_type(h::InputType::Email)
                                    .is_required(true)
                                    .label("Email")
                                    .placeholder("john@example.com")
                                    .full_width()
                                    .validate(|value| {
                                        // v3's /^[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}$/i.
                                        let mut parts = value.split('@');
                                        let local = parts.next().unwrap_or("");
                                        let domain = parts.next();
                                        let valid = parts.next().is_none()
                                            && !local.is_empty()
                                            && local.chars().all(|c| {
                                                c.is_ascii_alphanumeric()
                                                    || "._%+-".contains(c)
                                            })
                                            && domain.is_some_and(|d| {
                                                d.rsplit_once('.').is_some_and(
                                                    |(host, tld)| {
                                                        !host.is_empty()
                                                            && host.chars().all(|c| {
                                                                c.is_ascii_alphanumeric()
                                                                    || "-.".contains(c)
                                                            })
                                                            && tld.len() >= 2
                                                            && tld
                                                                .chars()
                                                                .all(|c| {
                                                                    c.is_ascii_alphabetic()
                                                                })
                                                    },
                                                )
                                            });
                                        if valid {
                                            None
                                        } else {
                                            Some(
                                                "Please enter a valid email address".into(),
                                            )
                                        }
                                    }),
                            )
                            .child(
                                h::TextField::new(password)
                                    .name("password")
                                    .input_type(h::InputType::Password)
                                    .is_required(true)
                                    .label("Password")
                                    .placeholder("Enter your password")
                                    .full_width()
                                    .description(
                                        "Must be at least 8 characters with 1 uppercase and 1 number",
                                    )
                                    .validate(|value| {
                                        if value.encode_utf16().count() < 8 {
                                            return Some(
                                                "Password must be at least 8 characters"
                                                    .into(),
                                            );
                                        }
                                        if !value.chars().any(|c| c.is_ascii_uppercase()) {
                                            return Some(
                                                "Password must contain at least one uppercase letter"
                                                    .into(),
                                            );
                                        }
                                        if !value.chars().any(|c| c.is_ascii_digit()) {
                                            return Some(
                                                "Password must contain at least one number"
                                                    .into(),
                                            );
                                        }
                                        None
                                    }),
                            )
                            .child(
                                gpui::div()
                                    .flex()
                                    .gap(px(8.))
                                    .child(
                                        h::Button::new("form-submit").aria_label("Submit")
                                            .child(gpui::svg().path("herogpui/icons/form-check.svg"))
                                            .child("Submit")
                                            .on_press(move |_, w, cx| submit(w, cx)),
                                    )
                                    .child(
                                        h::Button::new("form-reset")
                                            .label("Reset")
                                            .variant(Variant::Secondary)
                                            .on_press(move |_, w, cx| reset(w, cx)),
                                    ),
                            )
                            .into_any_element()
                        })
                        .into_any_element(),
                ),
                ("Server Errors", "`ValidationErrors` is a record of server errors keyed by field name. The Form routes each name into that field's own error slot: editing a field clears only its message while its sibling keeps theirs, Reset hides them all, and a re-render that passes the same record re-arms nothing. New response supplies a genuinely new record — identical content, fresh identity — so both messages re-arm.", {
                    let email = self.demo_text("form-srv-email", "ada@example.com", cx);
                    let name = self.demo_text("form-srv-name", "Ada", cx);
                    let report = self.demo_text_value("form-srv-report");
                    FORM_SERVER_RECORD.with_borrow_mut(|slot| {
                        slot.get_or_insert_with(|| {
                            h::ValidationErrors::new()
                                .set("email", "Already registered")
                                .set("name", "That name is taken")
                        });
                    });
                    // A clone per frame keeps the record's identity, so the
                    // page's own re-renders never re-arm a field the user has
                    // edited; only the New response button mints a record.
                    let record = FORM_SERVER_RECORD
                        .with_borrow(|slot| slot.as_ref().expect("seeded below").clone());
                    let form = h::Form::new()
                        .validation_errors(record)
                        .field(h::FormField::text(email.clone()).default_text(email.clone(), "ada@example.com"))
                        .field(h::FormField::text(name.clone()).default_text(name.clone(), "Ada"))
                        .on_submit(cx.listener(|this, data: &h::FormData, _, cx| {
                            let body = data
                                .iter()
                                .map(|(n, v)| format!("{n}={}", v.as_text()))
                                .collect::<Vec<_>>()
                                .join(", ");
                            this.set_demo_text_value("form-srv-report", body);
                            cx.notify();
                        }))
                        .on_invalid(cx.listener(|this, _: &h::FormData, _, cx| {
                            this.set_demo_text_value(
                                "form-srv-report",
                                "onInvalid: a routed server error is still blocking".to_owned(),
                            );
                            cx.notify();
                        }));
                    let submit = form.submit_handler();
                    let reset = form.reset_handler();
                    col(vec![
                        form.child(
                            h::TextField::new(email)
                                .name("email")
                                .label("Email")
                                .description("Edit this and only its server message clears."),
                        )
                        .child(h::TextField::new(name).name("name").label("Name"))
                        .child(
                            gpui::div()
                                .flex()
                                .gap(px(8.))
                                .child(
                                    h::Button::new("form-srv-submit")
                                        .label("Submit")
                                        .on_press(move |_, w, cx| submit(w, cx)),
                                )
                                .child(
                                    h::Button::new("form-srv-reset")
                                        .label("Reset")
                                        .variant(Variant::Tertiary)
                                        .on_press(move |_, w, cx| reset(w, cx)),
                                )
                                .child(
                                    h::Button::new("form-srv-rearm")
                                        .label("New response")
                                        .on_press(|_, window, _| {
                                            FORM_SERVER_RECORD.with_borrow_mut(|slot| {
                                                // Same content, fresh record: a
                                                // new response re-arms every
                                                // named field.
                                                *slot = Some(
                                                    h::ValidationErrors::new()
                                                        .set("email", "Already registered")
                                                        .set("name", "That name is taken"),
                                                );
                                            });
                                            window.refresh();
                                        }),
                                ),
                        )
                        .into_any_element(),
                        para(
                            &if report.is_empty() {
                                "Submit while a message is showing and onInvalid runs.".to_owned()
                            } else {
                                report
                            },
                            cx,
                        ),
                    ])
                },),
            ],
            cx,
        )
    }

    pub fn page_input(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let input_controlled = self
            .demo_text("in-controlled", "heroui.com", cx)
            .read(cx)
            .value()
            .to_owned();
        component_doc_page!(
            "Input",
            crate::pages::Page::Input.description(),
            crate::pages::Page::Input.import_line(),
            vec![
                (
                    "Usage",
                    "Text adornments inherit the field’s type size and line height. The defaults are 16px/24px below 640px and 14px/20px at larger widths. Platform text replacement, composition updates, and paste use the same editable state as keyboard input.",
                    specimen_body("in-main", field_col(vec![h::Input::new(self.demo_text("in-usage", "", cx))
                        .aria_label("Name")
                        .placeholder("Enter your name")
                        .into_any_element()]), cx),
                ),
                (
                    "Variants",
                    gpui::div().flex().flex_col().w(px(240.)).gap(px(8.)).children(vec![
                        specimen_body(
                            "in-variant-Primary",
                            h::Input::new(self.demo_text("in-variant-primary", "", cx))
                                .full_width()
                                .placeholder("Primary input")
                                .variant(FieldVariant::Primary)
                                .into_any_element(),
                            cx,
                        ),
                        specimen_body(
                            "in-variant-Secondary",
                            h::Input::new(self.demo_text("in-variant-secondary", "", cx))
                                .full_width()
                                .placeholder("Secondary input")
                                .variant(FieldVariant::Secondary)
                                .into_any_element(),
                            cx,
                        ),
                    ]).into_any_element(),
                ),
                (
                    "In Surface",
                    specimen_body("in-in-surface", h::Surface::new()
                        .padding(px(16.))
                        .sx(|el| el.w(px(280.)).h(px(180.)).rounded(px(24.)).justify_center())
                        .child(
                            h::Input::new(self.demo_text("in-surface", "", cx))
                                .aria_label("Name")
                                .placeholder("Your name")
                                .full_width()
                                .variant(FieldVariant::Secondary),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Full Width",
                    specimen_body("in-full-width", gpui::div()
                        .w(px(400.)).max_w_full()
                        .child(h::Input::new(self.demo_text("in-full", "", cx))
                            .aria_label("Name")
                            .placeholder("Full width input")
                            .full_width())
                        .into_any_element(), cx),
                ),
                (
                    "Input Types",
                    specimen_body("in-input-types", gpui::div()
                        .flex().flex_col().w(px(320.)).max_w_full().gap(px(16.))
                        .child(h::Input::new(self.demo_text("in-email", "", cx))
                            .label("Email")
                            .input_type(h::InputType::Email)
                            .placeholder("jane@example.com"))
                        .child(h::Input::new(self.demo_text("in-num", "", cx))
                            .label("Age")
                            .input_type(h::InputType::Number)
                            .min(0.)
                            .placeholder("30"))
                        .child(h::Input::new(self.demo_text("in-pw", "", cx))
                            .label("Password")
                            .input_type(h::InputType::Password)
                            .placeholder("••••••••"))
                        .into_any_element(), cx),
                ),
                (
                    "Controlled",
                    specimen_body("in-controlled", gpui::div()
                        .flex().flex_col().w(px(320.)).max_w_full().gap(px(8.))
                        .child(h::Input::new(self.demo_text("in-controlled", "heroui.com", cx))
                            .aria_label("Domain")
                            .placeholder("domain")
                            .on_change(|_, window, _| window.refresh()))
                        .child(gpui::div().px(px(4.)).text_size(px(14.)).line_height(px(20.))
                            .text_color(cx.colors().muted)
                            .child(format!("https://{}", if input_controlled.is_empty() {
                                "your-domain"
                            } else {
                                input_controlled.as_str()
                            })))
                        .into_any_element(), cx),
                ),
                (
                    "States",
                    "Labels use 14px text with 20px lines; descriptions and errors use 12px text with 16px lines, independent of surrounding leading.",
                    specimen_body("in-states", field_col(vec![
                        h::Input::new(self.demo_text("in-required", "", cx))
                            .label("Required")
                            .placeholder("Enter a value")
                            .is_required(true)
                            .into_any_element(),
                        h::Input::new(self.demo_text("in-invalid", "", cx))
                            .label("Invalid")
                            .placeholder("Taken name")
                            .is_invalid(true)
                            .error_message("That name is taken.")
                            .into_any_element(),
                        h::Input::new(self.demo_text("in-disabled", "", cx))
                            .label("Disabled")
                            .placeholder("Unavailable")
                            .is_disabled(true)
                            .into_any_element(),
                        h::Input::new(self.demo_text("in-clearable", "Ada", cx))
                            .label("Clearable")
                            .placeholder("Ada Lovelace")
                            .is_clearable(true)
                            .clear_hover_bg(cx.colors().accent.soft())
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Focus Ring",
                    "`focus_ring(false)` keeps the input focusable and editable while suppressing only the visual focus ring. Invalid feedback and the field's normal chrome remain available.",
                    specimen_body("in-focus-ring", field_col(vec![
                        h::Input::new(self.demo_text("in-focus-ring-default", "", cx))
                            .label("Default focus ring")
                            .placeholder("Focus me")
                            .into_any_element(),
                        h::Input::new(self.demo_text("in-focus-ring-hidden", "", cx))
                            .label("Focus ring hidden")
                            .placeholder("Still editable")
                            .focus_ring(false)
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Compact Box",
                    "`height`, `padding_x` and `is_bare` are the box knobs: a 28px chromeless field with a leading icon, for a toolbar or a table cell the caller paints itself. Only the row height changes -- the text keeps its 14px size and 20px line.",
                    specimen_body("in-compact-box", field_col(vec![h::TextField::new(self.demo_text("in-compact", "", cx))
                        .placeholder("Filter rows")
                        .height(px(28.))
                        .padding_x(px(8.))
                        .is_bare(true)
                        .start_content(icon(h::icons::SEARCH, cx))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_input_group(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let ig_reveal = self.demo_flag("ig-reveal", false);
        component_doc_page!(
            "Input Group",
            crate::pages::Page::InputGroup.description(),
            crate::pages::Page::InputGroup.import_line(),
            vec![
                // v3's Usage: a 280px group labelled "Email address" with
                // a muted envelope prefix and no default value.
                (
                    "Usage",
                    "Prefix and suffix text uses 14px text with 20px lines alongside the input.",
                    specimen_body("ig-main", addon_stack()
                        .child(email_group(self.demo_text("ig-usage", "", cx), "email", cx))
                        .into_any_element(), cx),
                ),
                (
                    "Variants",
                    addon_stack()
                        .child(specimen_body("ig-variant-Primary", email_group(self.demo_text("ig-v-primary","",cx),"primary",cx).label("Primary variant").into_any_element(),cx))
                        .child(specimen_body("ig-variant-Secondary", email_group(self.demo_text("ig-v-secondary","",cx),"secondary",cx).label("Secondary variant").variant(FieldVariant::Secondary).into_any_element(),cx))
                        .into_any_element(),
                ),
                (
                    "In Surface",
                    specimen_body("ig-in-surface", IntrinsicGroup {surface:true,body:addon_stack().child(h::Surface::new().padding(px(24.)).sx(|el| el.rounded(px(16.)))
                        .child(email_group(self.demo_text("ig-surface","",cx),"email",cx).variant(FieldVariant::Secondary)
                            .description("We'll never share this with anyone else")))}.into_any_element(), cx),
                ),
                (
                    "Loading State",
                    specimen_body("ig-loading", addon_stack().child(h::InputGroup::new().full_width(true)
                        .input(h::Input::new(self.demo_text("ig-loading","Sending...",cx)).name("status").aria_label("Status"))
                        .suffix(h::Spinner::new("ig-spinner").size(h::SpinnerSize::Sm))).into_any_element(), cx),
                ),
                (
                    "Required Field",
                    specimen_body("ig-required", IntrinsicGroup {surface:false,body:addon_stack()
                        .child(email_group(self.demo_text("ig-required","",cx),"email",cx).is_required(true))
                        .child(price_group(self.demo_text("ig-required-price","",cx)).is_required(true).description("What customers would pay"))}.into_any_element(), cx),
                ),
                (
                    "Disabled State",
                    specimen_body("ig-disabled", IntrinsicGroup {surface:false,body:addon_stack()
                        .child(email_group(self.demo_text("ig-disabled","name@email.com",cx),"email",cx).is_disabled(true))
                        .child(price_group(self.demo_text("ig-disabled-price","10",cx)).is_disabled(true))}.into_any_element(), cx),
                ),
                (
                    "Full Width",
                    specimen_body("ig-full-width", addon_stack().w(px(400.))
                        .child(email_group(self.demo_text("ig-full","",cx),"email",cx))
                        .child(h::InputGroup::new().label("Password").full_width(true)
                            .input(h::Input::new(self.demo_text("ig-full-password","",cx)).name("password").input_type(h::InputType::Password).placeholder("Enter password"))
                            .suffix(addon_icon("herogpui/icons/input-eye.svg",cx))).into_any_element(), cx),
                ),
                (
                    "Text Prefix",
                    specimen_body("ig-text-prefix", addon_stack().child(h::InputGroup::new().label("Website").full_width(true)
                        .input(h::Input::new(self.demo_text("ig-text-prefix","heroui.com",cx)).name("website"))
                        .prefix(h::InputAddon::new("https://"))).into_any_element(), cx),
                ),
                (
                    "Text Suffix",
                    specimen_body("ig-text-suffix", addon_stack().child(h::InputGroup::new().label("Website").full_width(true)
                        .input(h::Input::new(self.demo_text("ig-text-suffix","heroui",cx)).name("website"))
                        .suffix(h::InputAddon::new(".com"))).into_any_element(), cx),
                ),
                (
                    "Icon Prefix and Text Suffix",
                    specimen_body("ig-icon-prefix-text-suffix", addon_stack().child(h::InputGroup::new().label("Website").full_width(true)
                        .input(h::Input::new(self.demo_text("ig-icon-prefix-text-suffix","heroui",cx)).name("website"))
                        .prefix(addon_icon(h::icons::GLOBE,cx)).suffix(h::InputAddon::new(".com"))).into_any_element(), cx),
                ),
                (
                    "Copy Button Suffix",
                    specimen_body("ig-copy-suffix", addon_stack().child(website_copy(self.demo_text("ig-copy","heroui.com",cx),"ig-copy-btn",cx)).into_any_element(), cx),
                ),
                (
                    "Icon Prefix and Copy Button",
                    specimen_body("ig-icon-copy", addon_stack().child(website_copy(self.demo_text("ig-key","heroui.com",cx),"ig-key-copy",cx).prefix(addon_icon(h::icons::GLOBE,cx))).into_any_element(), cx),
                ),
                (
                    "Password Toggle",
                    {
                        // The reference controls both strings independently. Its
                        // eight mask marks do not disclose the sample's length.
                        let password = self.demo_text("ig-pw", "••••••••", cx);
                        specimen_body("ig-password-toggle", addon_stack()
                            .child(h::InputGroup::new().label("Password").full_width(true)
                                .input(h::Input::new(password.clone()).name("password")
                                    .aria_label("Password").is_read_only(true)
                                    .input_type(if ig_reveal { h::InputType::Text } else { h::InputType::Password }))
                                .suffix(gpui::div().mr(-px(12.)).child(
                                    h::Button::new("ig-pw-toggle").is_icon_only(true)
                                        .aria_label(if ig_reveal { "Hide password" } else { "Show password" })
                                        .variant(Variant::Ghost).size(Size::Sm)
                                        .child(icon(if ig_reveal {
                                            "herogpui/icons/input-eye.svg"
                                        } else {
                                            "herogpui/icons/input-eye-slash.svg"
                                        }, cx))
                                        .on_press(cx.listener(move |this, _, _, cx| {
                                            password.update(cx, |state, cx| {
                                                state.set_value(if ig_reveal { "••••••••" } else { "87$2h.3diua" });
                                                cx.notify();
                                            });
                                            this.set_demo_flag("ig-reveal", !ig_reveal);
                                            cx.notify();
                                        })))))
                            .into_any_element(), cx)
                    },
                ),
                (
                    "Keyboard Shortcut",
                    specimen_body("ig-keyboard-shortcut", addon_stack().child(h::InputGroup::new().full_width(true)
                        .input(h::Input::new(self.demo_text("ig-kbd","",cx)).name("command").aria_label("Command").placeholder("Command"))
                        .suffix(gpui::div().mr(-px(4.)).child(h::Kbd::new().child(h::KbdAbbr::new(h::KbdKey::Command)).child("K")))).into_any_element(), cx),
                ),
                (
                    "Badge Suffix",
                    specimen_body("ig-badge-suffix", addon_stack().child(h::InputGroup::new().full_width(true)
                        .input(h::Input::new(self.demo_text("ig-badge","",cx)).name("email").aria_label("Email address").placeholder("Email address"))
                        .suffix(gpui::div().mr(-px(4.)).child(h::Chip::new().size(Size::Md).variant(h::ChipVariant::Soft)
                            .color(Color::Accent).child(h::ChipLabel::new().child("Pro"))))).into_any_element(), cx),
                ),
                (
                    "Validation",
                    specimen_body("ig-validation", IntrinsicGroup {surface:false,body:addon_stack()
                        .child(email_group(self.demo_text("ig-validation","",cx),"email",cx).is_required(true).is_invalid(true).error_message("Please enter a valid email address"))
                        .child(price_group(self.demo_text("ig-validation-price","",cx)).is_required(true).is_invalid(true).error_message("Price must be greater than 0"))}.into_any_element(), cx),
                ),
                (
                    "With Prefix Icon",
                    specimen_body("ig-prefix-icon", addon_stack().child(email_group(self.demo_text("ig-prefix-icon","",cx),"email",cx).description("We'll never share this with anyone else")).into_any_element(), cx),
                ),
                (
                    "With Suffix Icon",
                    specimen_body("ig-suffix-icon", addon_stack().child(h::InputGroup::new().full_width(true).label("Email address")
                        .input(h::Input::new(self.demo_text("ig-suffix-icon","",cx)).name("email").placeholder("name@email.com"))
                        .suffix(addon_icon(h::icons::MAIL,cx)).description("We don't send spam")).into_any_element(), cx),
                ),
                (
                    "With Prefix and Suffix",
                    specimen_body("ig-prefix-suffix", addon_stack().child(price_group(self.demo_text("ig-both","10",cx)).description("What customers would pay")).into_any_element(), cx),
                ),
                (
                    "With TextArea",
                    specimen_body("ig-text-area", prompt_group(self, cx).into_any_element(), cx),
                ),
                (
                    "Usage Example",
                    specimen_body("ig-usage-example", field_col(vec![h::InputGroup::new()
                        .label("Amount")
                        .description("Billed in US dollars.")
                        .prefix(h::InputAddon::new("$"))
                        .input(
                            h::Input::new(self.demo_text("ig-example", "", cx)).placeholder("0.00"),
                        )
                        .suffix(h::InputAddon::new("USD"))
                        .into_any_element()]), cx),
                ),
                (
                    "TextArea Usage Example",
                    specimen_body("ig-text-area-example", field_col(vec![h::InputGroup::new()
                        .label("Changelog")
                        .description("Markdown is supported.")
                        .text_area(
                            h::TextArea::new(self.demo_text("ig-area-2", "", cx))
                                .placeholder("Share a quick project update...")
                                .rows(4),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Box Customisation",
                    "`padding_x` overrides the held field's exposed edges only -- a side with an addon keeps the addon's inset -- `height` resizes the single-line group, and `is_bare` drops the group's chrome.",
                    specimen_body("ig-box-customisation", field_col(vec![h::InputGroup::new()
                        .label("Compact")
                        .height(px(28.))
                        .padding_x(px(8.))
                        .is_bare(true)
                        .font_family(crate::app::MONO_FONT)
                        .prefix(h::InputAddon::new("$"))
                        .input(
                            h::Input::new(self.demo_text("ig-custom-box", "", cx))
                                .placeholder("0.00"),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Hover Colour",
                    "`group_hover_bg` names the fill the hovered group box fades to, in place of `--field-hover`; a focused, invalid or disabled group keeps its own chrome.",
                    specimen_body("ig-hover-colour", field_col(vec![h::InputGroup::new()
                        .label("Website")
                        .group_hover_bg(cx.colors().accent.soft())
                        .prefix(h::InputAddon::new("https://"))
                        .input(
                            h::Input::new(self.demo_text("ig-hover-colour", "", cx))
                                .placeholder("example.com"),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Addons",
                    specimen_body("ig-addons", field_col(vec![h::InputGroup::new()
                        .label("Amount")
                        .description("Charged monthly.")
                        .prefix(h::InputAddon::new("$"))
                        .input(h::Input::new(self.group_amount.clone()).placeholder("0.00"))
                        .suffix(h::InputAddon::new("USD"))
                        .into_any_element()]), cx),
                ),
                (
                    "With a trailing action",
                    specimen_body("ig-trailing-action", field_col(vec![h::InputGroup::new()
                        .variant(FieldVariant::Secondary)
                        .input(h::Input::new(self.input_email.clone()).placeholder("Email"))
                        .suffix(
                            gpui::div()
                                .pl(px(8.))
                                .pr(px(4.))
                                .child(h::Button::new("ig-send").label("Send").size(Size::Sm)),
                        )
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub(crate) fn otp_account(
        &mut self,
        key: &'static str,
        variant: FieldVariant,
        cx: &mut Context<'_, Self>,
    ) -> gpui::Div {
        gpui::div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                gpui::div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(h::Label::new("Verify account").into_any_element())
                    .child(muted_para("We've sent a code to a****@gmail.com", cx)),
            )
            .child(
                h::InputOTP::new(self.demo_otp(key, 6, cx))
                    .aria_label("Verify account")
                    .variant(variant)
                    .separator()
                    .into_any_element(),
            )
            .child(
                gpui::div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(4.))
                    .pt(px(4.))
                    .child(muted_para("Didn't receive a code?", cx))
                    .child(
                        h::Link::new(el_id(format!("{key}-resend")))
                            .label("Resend")
                            .href("#")
                            .sx(|el| {
                                el.text_color(cx.colors().foreground)
                                    .underline()
                                    .font_family(crate::app::FONT_FAMILY)
                                    .text_size(px(16.))
                                    .line_height(px(24.))
                            }),
                    )
                    .into_any_element(),
            )
    }

    pub fn page_input_otp(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let otp_typed = self.otp_typed.clone();
        let stack = || gpui::div().flex().flex_col().gap(px(8.));
        let column = || stack().w(px(280.)).max_w_full();
        component_doc_page!(
            "Input OTP",
            crate::pages::Page::InputOtp.description(),
            crate::pages::Page::InputOtp.import_line(),
            vec![
                (
                    "Usage", "Type or insert the six digits as one code. The separator does not take a slot.",
                    specimen_body("otp-main", self.otp_account("otp-usage", FieldVariant::Primary, cx)
                        .w(px(280.)).max_w_full().into_any_element(), cx),
                ),
                (
                    "Variants",
                    stack().gap(px(24.))
                        .child(specimen_body("otp-variant-Primary", stack()
                            .child(h::Label::new("Primary variant"))
                            .child(h::InputOTP::new(self.demo_otp("otp-primary", 6, cx))
                                .aria_label("Primary variant").separator()).into_any_element(), cx))
                        .child(specimen_body("otp-variant-Secondary", stack()
                            .child(h::Label::new("Secondary variant"))
                            .child(h::InputOTP::new(self.demo_otp("otp-secondary", 6, cx))
                                .aria_label("Secondary variant").variant(FieldVariant::Secondary).separator())
                            .into_any_element(), cx))
                        .into_any_element(),
                ),
                (
                    "In Surface",
                    specimen_body("otp-in-surface", h::Surface::new()
                        .padding(px(24.))
                        .sx(|el| el.w_full().rounded(px(24.)))
                        .child(self.otp_account("otp-surface", FieldVariant::Secondary, cx))
                        .into_any_element(), cx),
                ),
                (
                    "Disabled State",
                    specimen_body("otp-disabled", column()
                        .child(h::Label::new("Verify account").is_disabled(true))
                        .child(h::Description::new("Code verification is currently disabled"))
                        .child(h::InputOTP::new(self.demo_otp("otp-disabled", 6, cx))
                            .aria_label("Verify account").separator().is_disabled(true))
                        .into_any_element(), cx),
                ),
                (
                    "Four Digits",
                    specimen_body("otp-four-digits", column()
                        .child(h::Label::new("Enter PIN"))
                        .child(h::InputOTP::new(self.demo_otp("otp-four", 4, cx)).aria_label("Enter PIN"))
                        .into_any_element(), cx),
                ),
                (
                    "Controlled",
                    specimen_body("otp-controlled", column()
                        .child(h::Label::new("Verify account"))
                        .child(h::InputOTP::new(self.demo_otp("otp-controlled", 6, cx))
                            .aria_label("Verify account").separator().value(otp_typed.as_str())
                            .on_change(cx.listener(|this, code: &str, _, cx| {
                                this.otp_typed = code.to_owned();
                                cx.notify();
                            })))
                        .child(if otp_typed.is_empty() {
                            h::Description::new("Enter a 6-digit code").into_any_element()
                        } else {
                            gpui::div().flex().items_center().gap(px(4.))
                                .child(h::Description::new(format!("Value: {otp_typed} ({}/6) •", otp_typed.len())))
                                .child(h::Link::new("otp-clear").label("Clear")
                                    .sx(|el| el.underline().text_size(px(14.)).text_color(cx.colors().foreground))
                                    .on_press(cx.listener(|this, _, _, cx| {
                                        this.otp_typed.clear();
                                        this.demo_otp["otp-controlled"].update(cx, |s, cx| { s.clear(); cx.notify(); });
                                        cx.notify();
                                    })))
                                .into_any_element()
                        }).into_any_element(), cx),
                ),
                (
                    "On Complete",
                    specimen_body("otp-on-complete", {
                        let state = self.demo_otp("otp-complete", 6, cx);
                        let form = h::Form::new().field(h::FormField::code("code", state.clone()))
                            .on_submit(cx.listener(|this, _: &h::FormData, _, cx| {
                                if !this.otp_complete || this.otp_completion_task.is_some() { return; }
                                this.otp_completion_task = Some(cx.spawn(async move |this, cx| {
                                    cx.background_executor().timer(std::time::Duration::from_secs(2)).await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.otp_completion_task = None;
                                        this.otp_complete = false;
                                        this.demo_otp["otp-complete"].update(cx, |s, cx| { s.clear(); cx.notify(); });
                                        cx.notify();
                                    });
                                }));
                                cx.notify();
                            }));
                        let submit = form.submit_handler();
                        column().child(form.child(stack()
                            .child(h::Label::new("Verify account"))
                            .child(h::InputOTP::new(state).name("code").aria_label("Verify account").separator()
                                .on_change(cx.listener(|this, _: &str, _, cx| { this.otp_complete = false; cx.notify(); }))
                                .on_complete(cx.listener(|this, _: &str, _, cx| { this.otp_complete = true; cx.notify(); }))))
                            .child(pending_submit("otp-complete-submit", "Verify Code", "Verifying...", self.otp_completion_task.is_some(), cx)
                                .is_disabled(!self.otp_complete).on_press(move |_, w, cx| submit(w, cx))))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Form Example",
                    specimen_body("otp-form-example", {
                        let state = self.demo_otp("otp-form", 6, cx);
                        let complete = state.read(cx).is_complete();
                        let form = h::Form::new().field(h::FormField::code("code", state.clone()))
                            .on_submit(cx.listener(|this, data: &h::FormData, _, cx| {
                                let code = data.text("code").unwrap_or_default();
                                if code.len() != 6 || this.otp_form_task.is_some() { return; }
                                this.otp_form_invalid = false;
                                this.otp_form_task = Some(cx.spawn(async move |this, cx| {
                                    cx.background_executor().timer(std::time::Duration::from_millis(1500)).await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.otp_form_task = None;
                                        let state = &this.demo_otp["otp-form"];
                                        // A late reply belongs only to the submitted code.
                                        if state.read(cx).code() == code.as_ref() {
                                            this.otp_form_invalid = code.as_ref() != "123456";
                                            if !this.otp_form_invalid {
                                                state.update(cx, |s, cx| { s.clear(); cx.notify(); });
                                            }
                                        }
                                        cx.notify();
                                    });
                                }));
                                cx.notify();
                            }));
                        let submit = form.submit_handler();
                        column().child(form.child(stack()
                            .child(h::Label::new("Two-factor authentication"))
                            .child(h::Description::new("Enter the 6-digit code from your authenticator app"))
                            .child(h::InputOTP::new(state).name("code").aria_label("Two-factor authentication")
                                .separator().is_invalid(self.otp_form_invalid)
                                .on_change(cx.listener(|this, _: &str, _, cx| { this.otp_form_invalid = false; cx.notify(); })))
                            .child(h::FieldError::new().id("otp-form-error").message("Invalid code. Please try again.")
                                .is_invalid(self.otp_form_invalid)))
                            .child(pending_submit("otp-form-submit", "Verify", "Verifying...", self.otp_form_task.is_some(), cx)
                                .is_disabled(!complete).on_press(move |_, w, cx| submit(w, cx)))
                            .child(gpui::div().flex().items_center().justify_center().gap(px(4.))
                                .child(muted_para("Having trouble?", cx))
                                .child(h::Link::new("otp-backup").label("Use backup code").href("#")
                                    .sx(|el| el.text_color(cx.colors().foreground).underline()
                                        .font_family(crate::app::FONT_FAMILY).text_size(px(14.)).line_height(px(20.))))))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "With Pattern",
                    specimen_body("otp-pattern", column()
                        .child(h::Label::new("Enter code (letters only)"))
                        .child(h::Description::new("Only alphabetic characters are allowed"))
                        .child(h::InputOTP::new(self.demo_otp("otp-pat-letters", 6, cx))
                            .aria_label("Enter code (letters only)").separator().pattern_filter(|ch| ch.is_ascii_alphabetic()))
                        .into_any_element(), cx),
                ),
                (
                    "With Validation",
                    specimen_body("otp-validation", {
                        let state = self.demo_otp("otp-validate", 6, cx);
                        let complete = state.read(cx).is_complete();
                        let form = h::Form::new().field(h::FormField::code("code", state.clone()))
                            .on_submit(cx.listener(|this, data: &h::FormData, _, cx| {
                                let code = data.text("code").unwrap_or_default();
                                if code.len() != 6 { return; }
                                this.otp_validation_invalid = code.as_ref() != "123456";
                                if !this.otp_validation_invalid {
                                    this.demo_otp["otp-validate"].update(cx, |s, cx| { s.clear(); cx.notify(); });
                                    h::Toast::new("Code verified successfully!").push(Some(std::time::Duration::from_secs(4)), cx);
                                }
                                cx.notify();
                            }));
                        let submit = form.submit_handler();
                        column().child(form.child(stack()
                            .child(h::Label::new("Verify account"))
                            .child(h::Description::new("Hint: The code is 123456"))
                            .child(h::InputOTP::new(state).name("code").aria_label("Verify account")
                                .separator().is_invalid(self.otp_validation_invalid)
                                .on_change(cx.listener(|this, _: &str, _, cx| { this.otp_validation_invalid = false; cx.notify(); })))
                            .child(h::FieldError::new().id("otp-validation-error").message("Invalid code. Please try again.")
                                .is_invalid(self.otp_validation_invalid))
                            .child(gpui::div().flex().child(h::Button::new("otp-validate-submit").label("Submit")
                                .is_disabled(!complete).on_press(move |_, w, cx| submit(w, cx))))))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Filled & Active",
                    "Filled slots use the focus background and the active cursor slot keeps its caret and keyboard-visible ring.",
                    specimen_body(
                        "otp-filled-active",
                        h::InputOTP::new(self.demo_otp("otp-filled-active", 6, cx)).aria_label("Verification code")
                            .value("123")
                            .auto_focus(true)
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Custom Slots",
                    "The GPUI `slot` extension receives each slot's live index and character.",
                    specimen_body("otp-custom-slots", col(vec![h::InputOTP::new(self.demo_otp(
                        "otp-custom-slots",
                        4,
                        cx
                    )).aria_label("Verification code")
                    .slot(|index, value| {
                        gpui::div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .text_size(px(11.))
                            .child(value.unwrap_or('·').to_string())
                            .child(format!("#{index}"))
                            .into_any_element()
                    })
                    .into_any_element(),]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_number_field(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let width_state = self.demo_number("nf-ctl", 1024., 0., f64::MAX, 1., cx);
        let nf_controlled = width_state.read(cx).value();
        component_doc_page!(
            "Number Field",
            crate::pages::Page::NumberField.description(),
            crate::pages::Page::NumberField.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body("nf-main", field_col(vec![h::NumberField::new(self.demo_number(
                        "nf-usage",
                        1024.,
                        0.,
                        f64::MAX,
                        1.,
                        cx,
                    ))
                    // Width starts at 1,024 with the default decimal grouping.
                    .default_value(1024.)
                    .min_value(0.)
                    .name("width")
                    .full_width(true)
                    .label("Width")
                    .into_any_element()]), cx),
                ),
                (
                    "Variants",
                    number_stack().w(px(200.))
                        .child(specimen_body("nf-variant-Primary", h::NumberField::new(self.demo_number("nf-primary",100.,0.,f64::MAX,1.,cx)).name("primary-width").label("Primary variant").full_width(true).into_any_element(),cx))
                        .child(specimen_body("nf-variant-Secondary", h::NumberField::new(self.demo_number("nf-secondary",100.,0.,f64::MAX,1.,cx)).name("secondary-width").label("Secondary variant").full_width(true).variant(FieldVariant::Secondary).into_any_element(),cx))
                        .into_any_element(),
                ),
                (
                    "In Surface",
                    specimen_body("nf-in-surface", number_stack().w(px(280.)).child(h::Surface::new().padding(px(24.)).sx(|el| el.rounded(px(24.)))
                        .child(number_pair(self,"nf-surface","nf-surface-percent",false,FieldVariant::Secondary,cx))).into_any_element(), cx),
                ),
                (
                    "With Description",
                    specimen_body("nf-description", number_stack().child(number_pair(self,"nf-desc","nf-desc-percent",false,FieldVariant::Primary,cx)).into_any_element(), cx),
                ),
                (
                    "Required Field",
                    specimen_body("nf-required", number_stack()
                        .child(h::NumberField::new(self.demo_number("nf-req",f64::NAN,0.,f64::MAX,1.,cx)).name("quantity").label("Quantity").full_width(true).is_required(true))
                        .child(h::NumberField::new(self.demo_number("nf-rating",1.,1.,10.,1.,cx)).name("rating").label("Rating").description("Rate from 1 to 10").full_width(true).is_required(true)).into_any_element(), cx),
                ),
                (
                    "Disabled State",
                    specimen_body("nf-disabled", number_stack().child(number_pair(self,"nf-dis","nf-dis-percent",true,FieldVariant::Primary,cx)).into_any_element(), cx),
                ),
                (
                    "Full Width",
                    specimen_body("nf-full-width", number_stack().w(px(400.)).pb(px(16.)).child(h::NumberField::new(self.demo_number("nf-full",1024.,0.,f64::MAX,1.,cx)).name("width").label("Width").full_width(true)).into_any_element(), cx),
                ),
                (
                    "Validation",
                    specimen_body("nf-validation", number_stack()
                        .child(h::NumberField::new(self.demo_number("nf-invalid",-5.,0.,f64::MAX,1.,cx)).default_value(-5.)
                            .name("quantity").label("Quantity").full_width(true).is_required(true).is_invalid(true)
                            .validation_errors(["Quantity must be greater than or equal to 0"]))
                        .child(h::NumberField::new(self.demo_number("nf-invalid-percent",1.5,0.,1.,0.1,cx)).default_value(1.5).max_value(1.)
                            .name("percentage").label("Percentage").full_width(true).format_options(h::NumberFormat::percent()).is_invalid(true)
                            .validation_errors(["Percentage must be between 0 and 100"])).into_any_element(), cx),
                ),
                (
                    "Controlled",
                    specimen_body("nf-controlled", number_stack()
                        .child(h::NumberField::new(width_state.clone()).name("width").label("Width").full_width(true)
                            .description(format!("Current value: {nf_controlled}"))
                            .on_change(cx.listener(|_, _v: &f64, _, cx| cx.notify())))
                        .child(gpui::div().flex().gap(px(8.)).children([
                            ("nf-reset","Reset to 0",0.),("nf-set","Set to 2048",2048.)
                        ].map(|(id,label,value)| {
                            let field=width_state.clone();
                            h::Button::new(id).label(label).variant(Variant::Tertiary)
                                .on_press(cx.listener(move |_,_,_,cx| {
                                    field.update(cx, |state,cx| { state.set_value(value,cx); cx.notify(); });
                                    cx.notify();
                                }))
                        }))).into_any_element(), cx),
                ),
                (
                    "Step Values",
                    specimen_body("nf-step-values", number_stack().children([("step1",1.),("step5",5.),("step10",10.)].map(|(name,step)|
                        h::NumberField::new(self.demo_number(name,0.,0.,100.,step,cx)).name(name)
                            .label(format!("Step: {step}")).description(format!("Increments by {step}")).full_width(true))).into_any_element(), cx),
                ),
                (
                    "Format Options",
                    specimen_body("nf-format-options", number_stack().children([
                        ("currency-eur",99.,"Currency (EUR - Accounting)","Accounting format with EUR currency",h::NumberFormat::currency("EUR").currency_sign(h::CurrencySign::Accounting)),
                        ("currency-usd",99.99,"Currency (USD)","Standard USD currency format",h::NumberFormat::currency("USD")),
                        ("percentage",0.5,"Percentage","Percentage format (0-1, where 0.5 = 50%)",h::NumberFormat::percent()),
                        ("decimal",1234.56,"Decimal (2 decimal places)","Decimal format with 2 decimal places",h::NumberFormat::decimal().minimum_fraction_digits(2).maximum_fraction_digits(2)),
                        ("unit",1000.,"Unit (Kilograms)","Unit format with kilograms",h::NumberFormat::unit("kilogram")),
                    ].map(|(name,value,label,description,format)| {
                        let (max,step)=if name=="percentage" { (1.,0.1) } else { (f64::MAX,1.) };
                        h::NumberField::new(self.demo_number(name,value,0.,max,step,cx))
                            .name(name).label(label).description(description).format_options(format).full_width(true)
                    })).into_any_element(), cx),
                ),
                (
                    "Form Example",
                    specimen_body("nf-form-example", {
                        let quantity = self.demo_number("nf-form",f64::NAN,1.,5.,1.,cx);
                        let value = quantity.read(cx).value();
                        let form = h::Form::new().field(h::FormField::number(quantity.clone()).is_required(true))
                            .on_submit(cx.listener(submit_order));
                        let submit = form.submit_handler();
                        number_stack().w(px(280.)).child(form
                            .child(h::NumberField::new(quantity).name("quantity").label("Order quantity").full_width(true)
                                .is_required(true).description("Only 3 items available")
                                .when(value > 3., |field| field.is_invalid(true).validation_errors(["Only 3 items left in stock"]))
                                .on_change(cx.listener(|_,_:&f64,_,cx|cx.notify())))
                            .child(pending_submit("nf-form-submit","Place Order","Processing...",self.order_submission.is_some(),cx)
                                .is_disabled(!(1.0..=3.0).contains(&value))
                                .on_press(move |_,w,cx| submit(w,cx))))
                    }.into_any_element(), cx),
                ),
                (
                    "With Validation",
                    specimen_body("nf-with-validation", number_stack().child(h::NumberField::new(self.demo_number("nf-validate",f64::NAN,0.,1.,0.1,cx))
                        .name("percentage").label("Percentage").full_width(true).is_required(true)
                        .format_options(h::NumberFormat::percent()).description("Enter a value between 0 and 100")
                        .validate(|value| (!value.is_nan() && !(0.0..=1.0).contains(value)).then(|| "Percentage must be between 0 and 100".into()))).into_any_element(), cx),
                ),
                (
                    "Custom Icons",
                    specimen_body("nf-custom-icons", number_stack().child(h::NumberField::new(
                        self.demo_number("nf-icons", 1024., 0., 4096., 1., cx,)
                    )
                    .name("width").full_width(true).label("Width (Custom Icons)")
                    .description("Custom icon children")
                    .decrement_icon(icon(h::icons::CHEVRON_LEFT, cx))
                    .increment_icon(icon(h::icons::CHEVRON_RIGHT, cx))
                    ).into_any_element(), cx),
                ),
                (
                    "With Chevrons",
                    specimen_body("nf-with-chevrons", number_stack().child(h::NumberField::new(
                        self.demo_number("nf-chev", 99., 0., 999., 1., cx),
                    )
                    .name("amount").full_width(true).label("Number field with chevrons")
                    .format_options(h::NumberFormat::currency("EUR").currency_sign(h::CurrencySign::Accounting))
                    .vertical_steppers(true)
                    .increment_icon(
                        gpui::svg()
                            .size(px(11.))
                            .path(h::icons::CHEVRON_UP)
                            .text_color(cx.colors().foreground),
                    )
                    .decrement_icon(
                        gpui::svg()
                            .size(px(11.))
                            .path(h::icons::CHEVRON_DOWN)
                            .text_color(cx.colors().foreground),
                    )
                    ).into_any_element(), cx),
                ),
                (
                    "Box Customisation",
                    "`height` resizes the group and the inner field together; `padding_x` moves the input's inset without touching the steppers; `is_bare` drops the group's paint.",
                    specimen_body("nf-box-customisation", field_col(vec![h::NumberField::new(
                        self.demo_number("nf-custom-box", 5., 0., 20., 1., cx),
                    )
                    .label("Compact")
                    .height(px(28.))
                    .padding_x(px(8.))
                    .is_bare(true)
                    .font_family(crate::app::MONO_FONT)
                    .into_any_element()]), cx),
                ),
                (
                    "Hover Colour",
                    "`group_hover_bg` names the fill the hovered group fades to, in place of `--field-hover`; a focused, invalid or disabled group keeps its own chrome.",
                    specimen_body("nf-hover-colour", field_col(vec![h::NumberField::new(
                        self.demo_number("nf-hover-colour", 5., 0., 20., 1., cx),
                    )
                    .label("Quantity")
                    .group_hover_bg(cx.colors().accent.soft())
                    .into_any_element()]), cx),
                ),
                (
                    "Without steppers",
                    specimen_body("nf-without-steppers", col(vec![h::NumberField::new(self.number.clone())
                        .label("Quantity")
                        .hide_steppers(true)
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_radio_group(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let subscriptions = || {
            vec![
                h::RadioOption::new("Starter")
                    .value("starter")
                    .description("For side projects and small teams"),
                h::RadioOption::new("Pro")
                    .value("pro")
                    .description("Advanced reporting and analytics"),
                h::RadioOption::new("Teams")
                    .value("teams")
                    .description("Share access with up to 10 teammates"),
            ]
        };
        let muted = cx.colors().muted;
        let last = self
            .demo_strings
            .get("rg-unc")
            .map_or("pro", String::as_str)
            .to_owned();
        let message = self.demo_text_value("rg-message");
        let selected = self.radio_sel;
        let indicator_color = cx.role(Color::Accent).foreground;
        let selected_value = SharedString::from(match selected {
            Some(0) => "Free",
            Some(1) => "Pro",
            Some(2) => "Enterprise",
            _ => "",
        });
        let plans =
            || -> Vec<h::RadioOption> { vec!["Free".into(), "Pro".into(), "Enterprise".into()] };
        // v3's Usage options: Basic/Premium/Business plans with per-option
        // descriptions and `defaultValue="premium"`.
        let v3_plans = || -> Vec<h::RadioOption> {
            vec![
                h::RadioOption::new("Basic Plan")
                    .value("basic")
                    .description("Includes 100 messages per month"),
                h::RadioOption::new("Premium Plan")
                    .value("premium")
                    .description("Includes 200 messages per month"),
                h::RadioOption::new("Business Plan")
                    .value("business")
                    .description("Unlimited messages"),
            ]
        };
        component_doc_page!(
            "Radio Group",
            crate::pages::Page::RadioGroup.description(),
            crate::pages::Page::RadioGroup.import_line(),
            vec![
                (
                    "Usage", "Option content uses 14px medium text with 20px lines, independent of surrounding line height.",
                    specimen_body("rg-main", col(vec![h::RadioGroup::new("rg-usage", v3_plans())
                        .name("plan")
                        .default_value("premium")
                        // v3's own example opens with the group's `<Label>` and
                        // `<Description>`, then a `<Description>` per `<Radio>`.
                        .label("Plan selection")
                        .description("Choose the plan that suits you best")
                        .into_any_element()]), cx),
                ),
                (
                    "Horizontal Orientation",
                    specimen_body("rg-horizontal", gpui::div().flex().flex_col().gap(px(16.)).max_w_full()
                        .child(h::Label::new("Subscription plan"))
                        .child(h::RadioGroup::new("rg-h", vec![
                            h::RadioOption::new("Starter").value("starter").description("For side projects"),
                            h::RadioOption::new("Pro").value("pro").description("Advanced reporting"),
                            h::RadioOption::new("Teams").value("teams").description("Up to 10 teammates"),
                        ]).aria_label("Subscription plan").name("plan-orientation")
                        .default_value("pro").orientation(Orientation::Horizontal))
                        .into_any_element(), cx),
                ),
                (
                    "Variants",
                    gpui::div().flex().flex_col().gap(px(32.))
                        .child(specimen_body("rg-variant-Primary", gpui::div().flex().flex_col().gap(px(8.))
                            .child(h::a11y::static_text("rg-primary-title", "Primary variant", cx)
                                .text_color(muted).text_size(px(14.)).line_height(px(20.)).font_weight(gpui::FontWeight::MEDIUM))
                            .child(h::RadioGroup::new("rg-v-primary", vec![
                                h::RadioOption::new("Option 1").value("option1").description("Standard styling with default background"),
                                h::RadioOption::new("Option 2").value("option2").description("Another option with primary styling"),
                            ]).name("primary-plan").aria_label("Primary variant")
                                .default_value("option1").variant(FieldVariant::Primary))
                            .into_any_element(), cx))
                        .child(specimen_body("rg-variant-Secondary", gpui::div().flex().flex_col().gap(px(8.))
                            .child(h::a11y::static_text("rg-secondary-title", "Secondary variant", cx)
                                .text_color(muted).text_size(px(14.)).line_height(px(20.)).font_weight(gpui::FontWeight::MEDIUM))
                            .child(h::RadioGroup::new("rg-v-secondary", vec![
                                h::RadioOption::new("Option 1").value("option1").description("Lower emphasis variant for use in surfaces"),
                                h::RadioOption::new("Option 2").value("option2").description("Another option with secondary styling"),
                            ]).name("secondary-plan").aria_label("Secondary variant")
                                .default_value("option1").variant(FieldVariant::Secondary))
                            .into_any_element(), cx))
                        .into_any_element(),
                ),
                (
                    "In Surface",
                    specimen_body("rg-surface", h::Surface::new()
                        .padding(px(24.)).sx(|el| el.w_full().rounded(px(24.)))
                        .child(h::RadioGroup::new("rg-surface", v3_plans())
                            .name("plan-on-surface").label("Plan selection")
                            .description("Choose the plan that suits you best")
                            .default_value("premium").variant(FieldVariant::Secondary))
                        .into_any_element(), cx),
                ),
                (
                    "Disabled",
                    specimen_body("rg-disabled", h::RadioGroup::new("rg-d", subscriptions())
                        .name("plan-disabled").label("Subscription plan")
                        .description("Plan changes are temporarily paused while we roll out updates.")
                        .default_value("pro").is_disabled(true)
                        .into_any_element(), cx),
                ),
                (
                    "Controlled", "The selected plan lives in the caller: the group reads `value` and the caption prints the selected plan.",
                    specimen_body("rg-controlled", gpui::div().flex().flex_col().gap(px(16.))
                        .child(h::RadioGroup::new("rg-controlled", subscriptions())
                            .name("plan-controlled").label("Subscription plan")
                            .value(self.radio_plan.clone())
                            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                this.radio_plan = value.clone();
                                cx.notify();
                            })))
                        .child(h::a11y::static_text("rg-caption", format!("Selected plan: {}", self.radio_plan), cx)
                            .text_size(px(14.)).line_height(px(20.)).text_color(muted))
                        .into_any_element(), cx),
                ),
                (
                    "Uncontrolled",
                    specimen_body("rg-uncontrolled", gpui::div().flex().flex_col().gap(px(16.))
                        .child(h::RadioGroup::new("rg-unc", subscriptions())
                            .name("plan-uncontrolled").label("Subscription plan").default_value("pro")
                            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                this.set_demo_text_value("rg-unc", value.to_string());
                                cx.notify();
                            })))
                        .child(h::a11y::static_text("rg-last", format!("Last chosen plan: {last}"), cx)
                            .text_size(px(14.)).line_height(px(20.)).text_color(muted))
                        .into_any_element(), cx),
                ),
                (
                    "Validation",
                    specimen_body("rg-validation", {
                        let mut plan = h::RadioGroup::new("rg-validate", subscriptions())
                            .name("plan-validation").label("Subscription plan").is_required(true)
                            .on_change(cx.listener(|this, _: &SharedString, _, cx| {
                                this.set_demo_flag("rg-invalid", false);
                                cx.notify();
                            }));
                        if self.demo_flag("rg-invalid", false) {
                            plan = plan.error_message("Choose a subscription before continuing.");
                        }
                        let form = h::Form::new().field(plan.form_field().expect("named group"))
                            .on_invalid(cx.listener(|this, _: &h::FormData, _, cx| {
                                this.set_demo_flag("rg-invalid", true);
                                cx.notify();
                            }))
                            .on_submit(cx.listener(|this, data: &h::FormData, _, cx| {
                                let value = data.text("plan-validation").unwrap_or_default();
                                this.set_demo_text_value("rg-message", format!("Your chosen plan is: {value}"));
                                cx.notify();
                            }));
                        let submit = form.submit_handler();
                        gpui::div().child(form.child(plan)
                            .child(gpui::div().flex().mt(px(8.)).child(h::Button::new("rg-submit")
                                .label("Submit").on_press(move |_, w, cx| submit(w, cx))))
                            .when(!message.is_empty(), |el| el.child(h::a11y::static_text("rg-result", message, cx)
                                .text_size(px(14.)).line_height(px(20.)).text_color(muted))))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Delivery & Payment",
                    specimen_body("rg-delivery-payment", CheckoutChoices.into_any_element(), cx),
                ),
                (
                    "Custom Indicator", "The checkmark replaces `Radio.Indicator` while the control, selection and focus behavior stay owned by the radio.",
                    specimen_body("rg-custom-indicator", col(vec![
                        h::RadioGroup::new("rg-indicator", v3_plans())
                            .name("plan-custom-indicator").label("Plan selection")
                            .description("Choose the plan that suits you best")
                            .default_value("premium")
                            .indicator(move |_, state| {
                                if state.is_selected {
                                    gpui::svg()
                                        .size(px(12.))
                                        .path(h::icons::CHECK)
                                        .text_color(indicator_color)
                                        .into_any_element()
                                } else {
                                    gpui::div().into_any_element()
                                }
                            })
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Label Size",
                    "`text_size` replaces the option labels' `text-sm`; a 12/14/16px size takes v3's 16/20/24 leading. The circles, gap and descriptions keep their size step.",
                    specimen_body("rg-label-size", h::RadioGroup::new("rg-label-size", plans())
                        .aria_label("Plan selection")
                        .text_size(px(16.))
                        .default_value("Free")
                        .into_any_element(), cx),
                ),
                (
                    "Sizes",
                    "`size` is additive, not a v3 prop: `Md` is the pinned 16px control; `Sm` is a 14px control with a 5px dot, 12px label text and a 10px row gap.",
                    col(vec![
                        specimen_body("rg-size-Sm", h::RadioGroup::new("rg-sz-sm", plans())
                            .aria_label("Small plan options")
                            .size(h::RadioSize::Sm)
                            .descriptions([Some("100 messages"), Some("200 messages"), None])
                            .default_value("Free")
                            .into_any_element(), cx),
                        specimen_body("rg-size-Md", h::RadioGroup::new("rg-sz-md", plans())
                            .aria_label("Medium plan options")
                            .size(h::RadioSize::Md)
                            .descriptions([Some("100 messages"), Some("200 messages"), None])
                            .default_value("Free")
                            .into_any_element(), cx),
                    ]),
                ),
                (
                    "Vertical",
                    specimen_body("rg-vertical", col(vec![h::RadioGroup::new("rg-v", plans())
                        .aria_label("Subscription plan")
                        .value(selected_value)
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.radio_sel = match value.as_ref() {
                                "Free" => Some(0),
                                "Pro" => Some(1),
                                "Enterprise" => Some(2),
                                _ => None,
                            };
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_search_field(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        // Each demo owns its state, the way v3's examples do.
        let surface = self.demo_text("sf-surface", "", cx);
        let described = self.demo_text("sf-desc", "", cx);
        let required = self.demo_text("sf-required", "", cx);
        let disabled = self.demo_text("sf-disabled", "Disabled search", cx);
        let full = self.demo_text("sf-full", "", cx);
        let invalid = self.demo_text("sf-invalid", "ab", cx);
        let controlled = self.demo_text("sf-controlled", "", cx);
        let validated = self.demo_text("sf-validated", "", cx);
        let form_field = self.demo_text("sf-form", "", cx);
        let icons = self.demo_text("sf-icons", "", cx);
        let shortcut = self.demo_text("sf-shortcut", "", cx);
        let render_props = self.demo_text("sf-render-props", "hero", cx);
        let controlled_text = controlled.read(cx).value().to_owned();
        let query = form_field.read(cx).value().to_owned();
        let too_short = query.encode_utf16().count() < 3;
        let pending = self.search_submission.is_some();

        component_doc_page!(
            "Search Field",
            crate::pages::Page::SearchField.description(),
            crate::pages::Page::SearchField.import_line(),
            vec![
                // The pinned 280px input sits between two 28px slots,
                // including the space reserved for the hidden clear button.
                (
                    "Usage",
                    specimen_body("sf-main",
                        gpui::div()
                            .w(px(336.))
                            .max_w_full()
                            .child(
                                h::SearchField::new(self.search_state.clone())
                                    .name("search")
                                    .label("Search")
                                    .placeholder("Search...")
                                    .full_width(),
                            )
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Variants",
                    search_stack()
                        .child(specimen_body("sf-variant-Primary", h::SearchField::new(self.demo_text("sf-v-primary", "", cx)).name("search").label("Primary variant").placeholder("Search...").full_width().into_any_element(), cx))
                        .child(specimen_body("sf-variant-Secondary", h::SearchField::new(self.demo_text("sf-v-secondary", "", cx)).name("search-2").label("Secondary variant").placeholder("Search...").variant(FieldVariant::Secondary).full_width().into_any_element(), cx))
                        .into_any_element(),
                ),
                (
                    "In Surface",
                    specimen_body("sf-in-surface", gpui::div().w(px(384.)).max_w_full().child(h::Surface::new()
                        .padding(px(24.)).gap(px(16.)).sx(|el| el.rounded(px(24.)))
                        .child(h::SearchField::new(surface).full_width().name("search").label("Search")
                            .placeholder("Search...").variant(FieldVariant::Secondary).description("Enter keywords to search"))
                        .child(h::SearchField::new(self.demo_text("sf-advanced","",cx)).full_width().name("search-2").label("Advanced search")
                            .placeholder("Advanced search...").variant(FieldVariant::Secondary).description("Use filters to refine your search"))
                        ).into_any_element(),cx),
                ),
                (
                    "With Description",
                    specimen_body("sf-description", search_stack()
                        .child(h::SearchField::new(described).name("search").label("Search products").placeholder("Search products...").description("Enter keywords to search for products").full_width())
                        .child(h::SearchField::new(self.demo_text("sf-users","",cx)).name("search-users").label("Search users").placeholder("Search users...").description("Search by name, email, or username").full_width())
                        .into_any_element(),cx),
                ),
                (
                    "Required Field",
                    specimen_body("sf-required", search_stack()
                        .child(h::SearchField::new(required).name("search").label("Search").placeholder("Search...").is_required(true).full_width())
                        .child(h::SearchField::new(self.demo_text("sf-query","",cx)).name("search-query").label("Search query").placeholder("Enter search query...").is_required(true).description("Minimum 3 characters required").full_width())
                        .into_any_element(),cx),
                ),
                (
                    "Disabled State",
                    specimen_body("sf-disabled", search_stack()
                        .child(h::SearchField::new(disabled).name("search").label("Search").placeholder("Search...").is_disabled(true).description("This search field is disabled").full_width())
                        .child(h::SearchField::new(self.demo_text("sf-disabled-empty","",cx)).name("search-empty").label("Search").placeholder("Search...").is_disabled(true).description("This search field is disabled").full_width())
                        .into_any_element(),cx),
                ),
                (
                    "Full Width",
                    specimen_body("sf-full-width", col(vec![fixed_demo(
                        400.,
                        h::SearchField::new(full)
                            .label("Search")
                            .placeholder("Search...")
                            .full_width(),
                    )]), cx),
                ),
                (
                    "Validation",
                    specimen_body("sf-validation", search_stack()
                        .child(h::SearchField::new(invalid).name("search").label("Search").placeholder("Search...").is_required(true).is_invalid(true).validation_errors(["Search query must be at least 3 characters"]).full_width())
                        .child(h::SearchField::new(self.demo_text("sf-invalid-symbol","invalid@query",cx)).name("search-invalid").label("Search").placeholder("Search...").is_invalid(true).validation_errors(["Invalid characters in search query"]).full_width())
                        .into_any_element(),cx),
                ),
                (
                    "Controlled",
                    specimen_body("sf-controlled", search_stack()
                        .child(h::SearchField::new(controlled).name("search").full_width()
                            .label("Search").placeholder("Search...")
                            .description(format!("Current value: {}", if controlled_text.is_empty() { "(empty)" } else { &controlled_text }))
                            .value(controlled_text)
                            .on_change(cx.listener(|_,_:&str,_,cx| { cx.notify(); })))
                        .child(gpui::div().flex().gap(px(8.))
                            .child(h::Button::new("sf-reset").label("Clear").variant(Variant::Tertiary)
                                .on_press(cx.listener(|this,_,_,cx| {
                                    this.demo_text["sf-controlled"].update(cx,|field,cx| {field.set_value("");cx.notify();});
                                    cx.notify();
                                })))
                            .child(h::Button::new("sf-set").label("Set example").variant(Variant::Tertiary)
                                .on_press(cx.listener(|this,_,_,cx| {
                                    this.demo_text["sf-controlled"].update(cx,|field,cx| {field.set_value("example query");cx.notify();});
                                    cx.notify();
                                }))))
                        .into_any_element(),cx),
                ),
                (
                    "Form Example",
                    specimen_body("sf-form-example", fixed_demo(280., {
                        let form = h::Form::new().field(h::FormField::text(form_field.clone())).on_submit(cx.listener(submit_search));
                        let submit = form.submit_handler();
                        form.child(h::SearchField::new(form_field).name("search").full_width()
                            .label("Search products").placeholder("Search products...")
                            .is_required(true).description("Enter at least 3 characters to search")
                            .when(too_short && !query.is_empty(), |field| field.is_invalid(true)
                                .validation_errors(["Search query must be at least 3 characters"]))
                            .value(query)
                            .on_change(cx.listener(|_,_:&str,_,cx| { cx.notify(); })))
                            .child(pending_submit("sf-form-submit","Search","Searching...",pending,cx)
                                .is_disabled(too_short)
                                .on_press(move |_,w,cx| submit(w,cx)))
                    }),cx),
                ),
                (
                    "With Validation", "`validate` is run by the component: it returns the message, and the field shows it. Type one or two characters.",
                    specimen_body("sf-with-validation", col(vec![
                        search_stack().child(
                            h::SearchField::new(validated).name("search").full_width()
                                .label("Search")
                                .placeholder("Search...")
                                .is_required(true)
                                .description("Enter at least 3 characters to search")
                                .validate(|value| {
                                    (!value.is_empty() && value.chars().count() < 3).then(|| {
                                        "Search query must be at least 3 characters".into()
                                    })
                                }),
                        ).into_any_element(),
                    ]), cx),
                ),
                (
                    "Custom Icons",
                    specimen_body("sf-custom-icons",search_stack().child(h::SearchField::new(icons)
                        .name("search-custom").full_width().label("Search (Custom Icons)")
                        .placeholder("Search...").description("Custom icon children")
                        .search_icon(gpui::svg().path("herogpui/icons/search-database.svg").size(px(16.)).text_color(cx.colors().muted))
                        .clear_icon(gpui::svg().path("herogpui/icons/search-clear.svg").size(px(16.)).text_color(cx.colors().muted))).into_any_element(),cx),
                ),
                (
                    "With Keyboard Shortcut",
                    specimen_body("sf-keyboard-shortcut",search_stack()
                        .child(h::SearchField::new(shortcut).name("search").label("Search").placeholder("Search...")
                            .full_width().description("Use keyboard shortcut to quickly focus this field"))
                        .child(gpui::div().flex().items_center().gap(px(8.)).text_size(px(14.)).line_height(px(20.))
                            .child("Press")
                            .child(h::Kbd::new().child(h::KbdAbbr::new(h::KbdKey::Shift)).child("S"))
                            .child("to focus the search field"))
                        .into_any_element(),cx),
                ),
                (
                    "Box Customisation",
                    "`height`, `padding_x` and `is_bare` reach the inner field; a 28px bare search box.",
                    specimen_body("sf-box-customisation", field_col(vec![h::SearchField::new(self.demo_text("sf-custom-box", "", cx))
                        .label("Compact")
                        .placeholder("Search...")
                        .height(px(28.))
                        .padding_x(px(8.))
                        .is_bare(true)
                        .font_family(crate::app::MONO_FONT)
                        .into_any_element()]), cx),
                ),
                (
                    "Render Props",
                    specimen_body("sf-render-props", field_col(vec![{
                        let parts = render_props.clone();
                        h::SearchField::new(render_props)
                            .content(move |state| {
                                h::SearchField::new(parts.clone())
                                    .label(format!(
                                        "{} · {} · {}",
                                        if state.is_empty { "empty" } else { "has value" },
                                        if state.is_focus_within {
                                            "focused"
                                        } else {
                                            "unfocused"
                                        },
                                        state.value
                                    ))
                                    .placeholder("Search")
                                    .into_any_element()
                            })
                            .into_any_element()
                    }]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_text_area(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        use gpui::Focusable;

        let feedback = self.demo_text("ta-feedback", "", cx);
        let notes = self.demo_text("ta-rows-resizing", "", cx);
        let ta_controlled = self
            .demo_text("ta-controlled", "", cx)
            .read(cx)
            .value()
            .to_owned();
        component_doc_page!(
            "Text Area",
            crate::pages::Page::TextArea.description(),
            crate::pages::Page::TextArea.import_line(),
            vec![
                (
                    "Usage",
                    "Platform edits support composed text and paste. Enter confirms active composition before inserting a newline.",
                    // v3's `h-32 w-96`: a fixed 384×128 box.
                    specimen_body("ta-main", col(vec![fixed_demo(
                        384.,
                        h::TextArea::new(self.demo_text("ta-usage", "", cx))
                            .aria_label("Quick project update")
                            .placeholder("Share a quick project update...")
                            .full_width()
                            .height(px(128.)),
                    )]), cx),
                ),
                (
                    "Variants",
                    gpui::div().flex().flex_col().gap(px(8.)).w(px(280.)).max_w_full()
                        .child(specimen_body(
                            "ta-variant-Primary",
                            h::TextArea::new(self.demo_text("ta-primary", "", cx))
                                .aria_label("Primary textarea")
                                .placeholder("Primary textarea")
                                .full_width()
                                .into_any_element(),
                            cx,
                        ))
                        .child(specimen_body(
                            "ta-variant-Secondary",
                            h::TextArea::new(self.demo_text("ta-secondary", "", cx))
                                .aria_label("Secondary textarea")
                                .placeholder("Secondary textarea")
                                .variant(FieldVariant::Secondary)
                                .full_width()
                                .into_any_element(),
                            cx,
                        ))
                        .into_any_element(),
                ),
                (
                    "In Surface",
                    specimen_body("ta-in-surface", h::Surface::new()
                        .padding(px(24.))
                        .sx(|el| el.w_full().rounded(px(24.)))
                        .child(
                            h::TextArea::new(self.demo_text("ta-surface", "", cx))
                                .aria_label("Describe your product")
                                .placeholder("Describe your product")
                                .variant(FieldVariant::Secondary)
                                .full_width(),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Full Width",
                    specimen_body("ta-full-width", gpui::div().w(px(400.)).max_w_full()
                        .child(h::TextArea::new(self.demo_text("ta-full", "", cx))
                            .aria_label("Full width textarea")
                            .placeholder("Full width textarea")
                            .full_width())
                        .into_any_element(), cx),
                ),
                (
                    "Controlled",
                    specimen_body("ta-controlled", gpui::div()
                        .flex().flex_col().w(px(384.)).max_w_full().gap(px(8.))
                        .child(h::TextArea::new(self.demo_text("ta-controlled", "", cx))
                            .aria_label("Announcement")
                            .placeholder("Compose an announcement...")
                            .full_width()
                            .on_change(cx.listener(|_, _: &str, _, cx| cx.notify())))
                        .child(h::Description::new(format!(
                            "Characters: {} / 280",
                            ta_controlled.encode_utf16().count()
                        )))
                        .into_any_element(), cx),
                ),
                (
                    "Rows and Resizing",
                    gpui::div().flex().flex_col().w(px(384.)).max_w_full().gap(px(16.))
                        .child(specimen_body(
                            "ta-feedback",
                            gpui::div().flex().flex_col().gap(px(8.))
                                .child(h::Label::new("Short feedback")
                                    .label_for("ta-feedback-label", feedback.read(cx).focus_handle(cx)))
                                .child(h::TextArea::new(feedback.clone())
                                    .aria_label("Short feedback")
                                    .placeholder("This week's highlights...")
                                    .rows(3)
                                    .full_width())
                                .into_any_element(),
                            cx,
                        ))
                        .child(specimen_body(
                            "ta-rows-resizing",
                            gpui::div().flex().flex_col().gap(px(8.))
                                .child(h::Label::new("Detailed notes")
                                    .label_for("ta-notes-label", notes.read(cx).focus_handle(cx)))
                                .child(h::TextArea::new(notes.clone())
                                    .aria_label("Detailed notes")
                                    .placeholder("Write out the full meeting notes...")
                                    .rows(6)
                                    .full_width())
                                .into_any_element(),
                            cx,
                        ))
                        .into_any_element(),
                ),
            ],
            cx,
        )
    }

    pub fn page_text_field(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let tf_controlled = self.demo_text("tf-controlled", "", cx);
        let tf_bio = self.demo_text("tf-controlled-bio", "", cx);
        let tf_username = self.demo_text("tf-validate", "", cx);
        let tf_validate_bio = self.demo_text("tf-validate-bio", "", cx);
        let tf_render_props = self.demo_text("tf-render-props", "Ada", cx);
        component_doc_page!(
            "Text Field",
            crate::pages::Page::TextField.description(),
            crate::pages::Page::TextField.import_line(),
            vec![
                // v3's Usage: `name="email" type="email"`, label "Email",
                // placeholder "Enter your email", `max-w-64`.
                (
                    "Usage",
                    specimen_body(
                        "tf-main",
                        field_col(vec![h::TextField::new(self.demo_text("tf-usage", "", cx))
                            .name("email")
                            .input_type(h::InputType::Email)
                            .label("Email")
                            .placeholder("Enter your email")
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "In Surface",
                    specimen_body(
                        "tf-in-surface",
                        h::Surface::new()
                            .padding(px(24.))
                            .gap(px(16.))
                            .sx(|el| el.w_full().rounded(px(24.)))
                            .child(
                                h::TextField::new(self.demo_text("tf-surface", "", cx))
                                    .name("name")
                                    .label("Your name")
                                    .placeholder("John")
                                    .variant(FieldVariant::Secondary)
                                    .description("We'll never share this with anyone else")
                                    .full_width()
                            )
                            .child(
                                h::TextField::new(self.demo_text("tf-surface-email", "", cx))
                                    .name("email")
                                    .input_type(h::InputType::Email)
                                    .label("Email")
                                    .placeholder("john@example.com")
                                    .variant(FieldVariant::Secondary)
                                    .full_width()
                            )
                            .child(
                                h::TextArea::new(self.demo_text("tf-surface-bio", "", cx))
                                    .name("bio")
                                    .label("Bio")
                                    .placeholder("Tell us about yourself...")
                                    .rows(4)
                                    .variant(FieldVariant::Secondary)
                                    .description("Minimum 4 rows")
                                    .full_width()
                            )
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "With Description",
                    specimen_body(
                        "tf-description",
                        field_col(vec![h::TextField::new(self.demo_text("tf-desc", "", cx))
                            .name("username")
                            .label("Username")
                            .placeholder("Enter username")
                            .description("Choose a unique username for your account")
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Required Field",
                    specimen_body(
                        "tf-required",
                        field_col(vec![h::TextField::new(self.demo_text("tf-req", "", cx))
                            .name("fullName")
                            .label("Full Name")
                            .placeholder("John Doe")
                            .is_required(true)
                            .description("This field is required")
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Disabled State",
                    specimen_body(
                        "tf-disabled",
                        field_col(vec![h::TextField::new(self.demo_text(
                            "tf-dis",
                            "USR-12345",
                            cx
                        ))
                        .name("accountId")
                        .label("Account ID")
                        .placeholder("Auto-generated")
                        .is_disabled(true)
                        .description("This field cannot be edited")
                        .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Full Width",
                    specimen_body(
                        "tf-full-width",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .w(px(400.))
                            .max_w_full()
                            .gap(px(16.))
                            .child(
                                h::TextField::new(self.demo_text("tf-full", "", cx))
                                    .name("name")
                                    .label("Your name")
                                    .placeholder("John")
                                    .full_width()
                            )
                            .child(
                                h::TextField::new(self.demo_text("tf-full-password", "", cx))
                                    .name("password")
                                    .input_type(h::InputType::Password)
                                    .label("Password")
                                    .is_required(true)
                                    .is_invalid(true)
                                    .error_message("Password must be longer than 8 characters")
                                    .full_width()
                            )
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Validation",
                    specimen_body(
                        "tf-validation",
                        {
                            let username_len = tf_username.read(cx).value().encode_utf16().count();
                            let bio_len = tf_validate_bio.read(cx).value().encode_utf16().count();
                            let username = h::TextField::new(&tf_username)
                                .name("username")
                                .label("Username")
                                .placeholder("jane_doe")
                                .is_required(true)
                                .on_change(cx.listener(|_, _: &str, _, cx| cx.notify()));
                            let bio = h::TextArea::new(&tf_validate_bio)
                                .full_width()
                                .name("bio")
                                .label("Bio")
                                .placeholder("Tell us about yourself...")
                                .is_required(true)
                                .on_change(cx.listener(|_, _: &str, _, cx| cx.notify()));
                            gpui::div()
                                .flex()
                                .flex_col()
                                .w_full()
                                .max_w(px(256.))
                                .gap(px(16.))
                                .child(if (1..3).contains(&username_len) {
                                    username
                                        .is_invalid(true)
                                        .error_message("Username must be at least 3 characters.")
                                } else {
                                    username
                                        .description("Choose a unique username for your profile.")
                                })
                                .child(if (1..20).contains(&bio_len) {
                                    bio.is_invalid(true)
                                        .error_message("Bio must contain at least 20 characters.")
                                } else {
                                    bio.description(format!(
                                        "Minimum 20 characters ({bio_len}/20)."
                                    ))
                                })
                                .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "Controlled",
                    specimen_body(
                        "tf-controlled",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .w_full()
                            .max_w(px(256.))
                            .gap(px(16.))
                            .child(
                                h::TextField::new(&tf_controlled)
                                    .name("name")
                                    .label("Display name")
                                    .placeholder("Jane")
                                    .description(format!(
                                        "Characters: {}",
                                        tf_controlled.read(cx).value().encode_utf16().count()
                                    ))
                                    .on_change(cx.listener(|_, _: &str, _, cx| cx.notify()))
                            )
                            .child(
                                h::TextArea::new(&tf_bio)
                                    .full_width()
                                    .name("bio")
                                    .label("Bio")
                                    .placeholder("Tell us about yourself...")
                                    .description(format!(
                                        "Characters: {} / 200",
                                        tf_bio.read(cx).value().encode_utf16().count()
                                    ))
                                    .on_change(cx.listener(|_, _: &str, _, cx| cx.notify()))
                            )
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Error Message",
                    specimen_body(
                        "tf-error-message",
                        field_col(vec![h::TextField::new(self.demo_text("tf-error", "", cx))
                            .name("email")
                            .input_type(h::InputType::Email)
                            .label("Email")
                            .placeholder("user@example.com")
                            .is_invalid(true)
                            .error_message("Please enter a valid email address")
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "TextArea",
                    specimen_body(
                        "tf-text-area",
                        field_col(vec![h::TextArea::new(self.demo_text("tf-area", "", cx))
                            .full_width()
                            .name("message")
                            .label("Message")
                            .placeholder("Write your message here...")
                            .rows(4)
                            .description("Maximum 500 characters")
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Input Types",
                    specimen_body(
                        "tf-input-types",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .w_full()
                            .max_w(px(256.))
                            .gap(px(16.))
                            .child(
                                h::TextField::new(self.demo_text("tf-pw", "", cx))
                                    .name("password")
                                    .label("Password")
                                    .placeholder("••••••••")
                                    .input_type(h::InputType::Password)
                            )
                            .child(
                                h::Input::new(self.demo_text("tf-age", "", cx))
                                    .name("age")
                                    .label("Age")
                                    .placeholder("21")
                                    .input_type(h::InputType::Number)
                                    .min(0.)
                                    .max(150.)
                            )
                            .child(
                                h::TextField::new(self.demo_text("tf-email", "", cx))
                                    .name("email")
                                    .label("Email")
                                    .placeholder("user@example.com")
                                    .input_type(h::InputType::Email)
                            )
                            .child(
                                h::TextField::new(self.demo_text("tf-website", "", cx))
                                    .name("website")
                                    .label("Website")
                                    .placeholder("https://example.com")
                                    .input_type(h::InputType::Url)
                            )
                            .child(
                                h::TextField::new(self.demo_text("tf-phone", "", cx))
                                    .name("phone")
                                    .label("Phone")
                                    .placeholder("+1 (555) 000-0000")
                                    .input_type(h::InputType::Tel)
                            )
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Render Props",
                    specimen_body(
                        "tf-render-props",
                        field_col(vec![{
                            let field = tf_render_props.clone();
                            h::TextField::new(tf_render_props)
                                .content(move |state| {
                                    h::TextField::new(field.clone())
                                        .label(format!(
                                            "{} · {} · {}",
                                            if state.is_required {
                                                "required"
                                            } else {
                                                "optional"
                                            },
                                            if state.is_invalid { "invalid" } else { "valid" },
                                            if state.is_focus_within {
                                                "focused"
                                            } else {
                                                "unfocused"
                                            },
                                        ))
                                        .placeholder("Enter your email")
                                        .is_required(true)
                                        .into_any_element()
                                })
                                .is_required(true)
                                .into_any_element()
                        }]),
                        cx
                    ),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}
