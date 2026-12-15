//! Feedback gallery pages.

use super::*;

/// Keep the same editors mounted when crossing the md breakpoint.
#[derive(gpui::IntoElement)]
struct ProgressScale {
    bar: h::ProgressBar,
    options: gpui::Div,
}

impl RenderOnce for ProgressScale {
    fn render(self, window: &mut gpui::Window, _cx: &mut gpui::App) -> impl IntoElement {
        let wide = window.viewport_size().width >= px(768.);
        gpui::div()
            .w_full()
            .flex()
            .map(|el| {
                if wide {
                    el.items_center().gap(px(40.))
                } else {
                    el.flex_col().gap(px(24.))
                }
            })
            .child(
                gpui::div()
                    .flex()
                    .justify_center()
                    .max_w(px(448.))
                    .map(|el| if wide { el.flex_1() } else { el.w_full() })
                    .child(gpui::div().w_full().max_w(px(208.)).child(self.bar)),
            )
            .child(if wide {
                h::Separator::new()
                    .orientation(Orientation::Vertical)
                    .sx(|el| el.h_auto().self_stretch())
            } else {
                h::Separator::new()
            })
            .child(self.options)
    }
}

// Keep the draft intact during ordinary edits. Only a bound crossing the
// current value should rewrite the displayed number.
fn sync_progress_bounds(
    state: &gpui::Entity<h::NumberState>,
    min: f64,
    max: f64,
    cx: &mut gpui::App,
) {
    state.update(cx, |number, cx| {
        number.set_range(min, max);
        let value = number.value();
        if value < min || value > max {
            number.set_value(value, cx);
        }
        cx.notify();
    });
}

#[derive(gpui::IntoElement)]
struct SkeletonAnimationGrid(Vec<AnyElement>);

fn skeleton_columns(width: gpui::Pixels) -> u16 {
    if width >= px(1024.) {
        3
    } else if width >= px(640.) {
        2
    } else {
        1
    }
}

impl RenderOnce for SkeletonAnimationGrid {
    fn render(self, window: &mut gpui::Window, _cx: &mut gpui::App) -> impl IntoElement {
        gpui::div()
            .w_full()
            .max_w(px(576.))
            .grid()
            .grid_cols(skeleton_columns(window.viewport_size().width))
            .gap(px(24.))
            .children(self.0)
    }
}

/// The tagged example places its action under the description below
/// Tailwind's sm breakpoint. Keep one button and one focus stop per alert.
#[derive(gpui::IntoElement)]
struct AlertWithAction {
    alert: h::Alert,
    details: Option<AnyElement>,
    action: h::Button,
}

impl AlertWithAction {
    fn stacked(width: gpui::Pixels) -> bool {
        width < px(640.)
    }
}

impl RenderOnce for AlertWithAction {
    fn render(self, window: &mut gpui::Window, _cx: &mut gpui::App) -> impl IntoElement {
        let Self {
            mut alert,
            details,
            action,
        } = self;
        if Self::stacked(window.viewport_size().width) {
            alert.description_content(
                gpui::div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .children(details)
                    .child(gpui::div().mt(px(8.)).child(action)),
            )
        } else {
            if let Some(details) = details {
                alert = alert.description_content(details);
            }
            alert.child(action)
        }
    }
}

impl Gallery {
    // Feedback
    // -----------------------------------------------------------------------

    pub fn page_alert(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Alert",
            crate::pages::Page::Alert.description(),
            crate::pages::Page::Alert.import_line(),
            vec![
                (
                    "Usage",
                    // v3's alert wall: default, accent with an action, danger
                    // with steps, a title-only success with a close button, a
                    // custom spinner indicator and a warning.
                    specimen_body("alert-main", gpui::div()
                        .id("alert-usage-scroll")
                        .w_full().max_w(px(576.)).max_h_full().overflow_y_scroll()
                        .child(wide_col(vec![
                            h::Alert::new("New features available")
                                .description(ALERT_USAGE_DESCRIPTION)
                                .into_any_element(),
                            AlertWithAction {
                                alert: h::Alert::new("Update available")
                                    .status(Color::Accent)
                                    .description(
                                        "A new version of the application is available. Please \
                                         refresh to get the latest features and bug fixes.",
                                    ),
                                details: None,
                                action: h::Button::new("alert-refresh")
                                    .label("Refresh")
                                    .size(Size::Sm)
                                    .variant(Variant::Primary),
                            }.into_any_element(),
                            AlertWithAction {
                                alert: h::Alert::new("Unable to connect to server")
                                    .status(Color::Danger)
                                    .description(
                                        "We're experiencing connection issues. Please try the \
                                         following:",
                                    ),
                                // v3's `<ul class="mt-2 list-inside list-disc
                                // space-y-1 text-sm">` inside `Alert.Description`;
                                // gpui has no list-style, so each row draws its
                                // own disc.
                                details: Some({
                                    let muted = cx.colors().muted;
                                    let item = |text: &'static str| {
                                        gpui::div()
                                            .flex()
                                            .flex_row()
                                            .child(gpui::div().flex_shrink_0().w(px(20.)).h(px(20.))
                                                .flex().items_center()
                                                .child(gpui::div().size(px(4.)).rounded_full().bg(muted)))
                                            .child(gpui::div().child(text))
                                            .into_any_element()
                                    };
                                    gpui::div()
                                        .mt(px(8.))
                                        .flex()
                                        .flex_col()
                                        .gap(px(4.))
                                        .text_size(px(14.))
                                        .line_height(px(20.))
                                        .text_color(muted)
                                        .child(item("Check your internet connection"))
                                        .child(item("Refresh the page"))
                                        .child(item("Clear your browser cache"))
                                        .into_any_element()
                                }),
                                action: h::Button::new("alert-retry")
                                    .label("Retry")
                                    .size(Size::Sm)
                                    .variant(Variant::Danger),
                            }.into_any_element(),
                            h::Alert::new("Profile updated successfully")
                                .status(Color::Success)
                                .child(h::CloseButton::new("alert-success-close"))
                                .into_any_element(),
                            h::Alert::new("Processing your request")
                                .status(Color::Accent)
                                .description(
                                    "Please wait while we sync your data. This may take a few \
                                     moments.",
                                )
                                .indicator(h::Spinner::new("alert-spinner").size(h::SpinnerSize::Sm))
                                .into_any_element(),
                            h::Alert::new("Scheduled maintenance")
                                .status(Color::Warning)
                                .description(
                                    "Our services will be unavailable on Sunday, March 15th \
                                     from 2:00 AM to 6:00 AM UTC for scheduled maintenance.",
                                )
                                .into_any_element(),
                        ])).into_any_element(), cx),
                ),
                (
                    "Colors",
                    wide_col(Color::ALL
                        .iter()
                        .map(|c| {
                            let key = format!("alert-color-{c:?}");
                            specimen_body(&key, h::Alert::new(format!("{} alert", c.label()))
                                .description("Something worth reading happened.")
                                .status(*c)
                                .into_any_element(), cx)
                        })
                        .els()),
                ),
                (
                    "Custom Indicator",
                    specimen_body(
                        "alert-custom-indicator",
                        wide_col(vec![h::Alert::new("Review required")
                            .description("A caller-owned warning mark stays inside the pinned indicator box.")
                            .status(Color::Warning)
                            .indicator(icon(h::icons::INFO_CIRCLE, cx))
                            .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Closable", "There is no built-in close prop: a close affordance is an ordinary child, composed here as a `CloseButton`.",
                    specimen_body("alert-closable", wide_col(vec![
                        if self.alert_visible {
                            h::Alert::new("Saved")
                                .description("Your changes are live.")
                                .status(Color::Success)
                                .child(h::CloseButton::new("alert-closable-close").on_press(
                                    cx.listener(|this, _, _, cx| {
                                        this.alert_visible = false;
                                        cx.notify();
                                    }),
                                ))
                                .into_any_element()
                        } else {
                            h::Button::new("alert-restore")
                                .label("Bring it back")
                                .variant(Variant::Tertiary)
                                .size(Size::Sm)
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.alert_visible = true;
                                    cx.notify();
                                }))
                                .into_any_element()
                        },
                    ]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius(px)` replaces the alert's default corner.",
                    specimen_body("alert-styling", wide_col(vec![h::Alert::new("New features available")
                        .description(ALERT_USAGE_DESCRIPTION)
                        .radius(px(8.))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_meter(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Meter",
            crate::pages::Page::Meter.description(),
            crate::pages::Page::Meter.import_line(),
            vec![
                (
                    "Usage", "Labels and values use 14px text with a 20px line height, independent of the surrounding text style.",
                    specimen_body("meter-main", col(vec![gpui::div()
                        .w(px(256.))
                        .child(
                            h::Meter::new("meter-usage", 60.)
                                .label("Storage")
                                .show_value(true),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Sizes",
                    gpui::div().flex().flex_col().gap(px(24.)).children(
                        [
                            (Size::Sm, "Small", 40., Color::Success),
                            (Size::Md, "Medium", 60., Color::Accent),
                            (Size::Lg, "Large", 80., Color::Warning),
                        ].into_iter().enumerate().map(|(index, (size, label, amount, color))| {
                            let key = format!("meter-size-{size:?}");
                            specimen_body(&key, fixed_demo(256., h::Meter::new(("meter-size", index), amount)
                                .size(size).label(label).show_value(true).color(color)), cx)
                        })
                    ).into_any_element(),
                ),
                (
                    "Colors",
                    gpui::div().flex().flex_col().gap(px(24.)).children(
                        Color::ALL.iter().enumerate().map(|(index, c)| {
                            let key = format!("meter-color-{c:?}");
                            specimen_body(&key, fixed_demo(256., h::Meter::new(("meter-color", index), 50.)
                                .color(*c).label(c.label()).show_value(true)), cx)
                        })
                    ).into_any_element(),
                ),
                (
                    "Without Label",
                    specimen_body("meter-no-label", col(vec![fixed_demo(
                        256.,
                        h::Meter::new("meter-no-label", 45.).aria_label("Storage usage")
                    )]), cx),
                ),
                (
                    "Custom Value Scale",
                    specimen_body("meter-custom-scale", col(vec![fixed_demo(
                        256.,
                        h::Meter::new("meter-custom-scale", 750.)
                            .min_value(0.)
                            .max_value(1000.)
                            .label("Revenue")
                            .show_value(true)
                            .format_options(herogpui_core::NumberFormat::currency("USD")),
                    )]), cx),
                ),
                (
                    "Styling Overrides",
                    "Round both ends of the track and use a warning fill with a muted value.",
                    specimen_body("meter-styling", {
                        let muted = cx.colors().muted;
                        fixed_demo(256., h::Meter::new("meter-override", self.meter_value)
                            .aria_label("Storage used")
                            .label("Storage used")
                            .color(Color::Warning)
                            .radius(px(4.))
                            .show_value(true)
                            .value_content(move |_, text| gpui::div().text_color(muted)
                                .child(text.to_owned()).into_any_element()))
                    }, cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_progress_bar(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Progress Bar",
            crate::pages::Page::ProgressBar.description(),
            crate::pages::Page::ProgressBar.import_line(),
            vec![
                (
                    "Usage", "Labels and values use 14px text with a 20px line height, independent of the surrounding text style.",
                    specimen_body("progress-main", col(vec![gpui::div()
                        .w(px(256.))
                        .child(
                            h::ProgressBar::new("progress-usage")
                                .value(60.0)
                                .label("Loading")
                                .show_value_label(true),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Sizes",
                    gpui::div().flex().flex_col().gap(px(24.)).children([
                        specimen_body("progress-size-Sm", fixed_demo(
                            256.,
                            h::ProgressBar::new("progress-size-sm")
                                .value(40.0)
                                .size(Size::Sm).label("Small").show_value_label(true),
                        ), cx),
                        specimen_body("progress-size-Md", fixed_demo(
                            256.,
                            h::ProgressBar::new("progress-size-md")
                                .value(60.0)
                                .size(Size::Md).label("Medium").show_value_label(true),
                        ), cx),
                        specimen_body("progress-size-Lg", fixed_demo(
                            256.,
                            h::ProgressBar::new("progress-size-lg")
                                .value(80.0)
                                .size(Size::Lg).label("Large").show_value_label(true),
                        ), cx),
                    ]).into_any_element(),
                ),
                (
                    "Colors",
                    gpui::div().flex().flex_col().gap(px(24.)).children(
                        Color::ALL.iter().enumerate().map(|(index, c)| {
                            let key = format!("progress-color-{c:?}");
                            specimen_body(&key, fixed_demo(
                                256.,
                                h::ProgressBar::new(("progress-color", index))
                                    .value(50.).color(*c).label(c.label()).show_value_label(true),
                            ), cx)
                        })
                    ).into_any_element(),
                ),
                (
                    "Without Label",
                    specimen_body("progress-no-label", col(vec![fixed_demo(
                        256.,
                        h::ProgressBar::new("progress-no-label").value(45.).aria_label("Loading progress"),
                    )]), cx),
                ),
                (
                    "Indeterminate",
                    specimen_body("progress-indeterminate", col(vec![fixed_demo(
                        256.,
                        h::ProgressBar::new("progress-indeterminate")
                            .is_indeterminate(true)
                            .label("Loading..."),
                    )]), cx),
                ),
                (
                    "Custom Value Scale",
                    specimen_body("progress-custom-scale", {
                        let value = self.demo_number("progress-value", 750., 0., 1000., 1., cx);
                        let minimum = self.demo_number("progress-min", 0., 0., 999., 1., cx);
                        let maximum = self.demo_number("progress-max", 1000., 1., 2000., 1., cx);
                        // Empty numerical drafts are NaN. Keep the last valid
                        // limits until the user supplies another finite bound.
                        let (min, max) = value.read(cx).range();
                        let current = value.read(cx).value().max(min).min(max);
                        let choice = self.demo_text_value("progress-format");
                        let (selected, format) = match choice.as_str() {
                            "currency" => ("currency", h::NumberFormat::currency("USD")),
                            "decimal" => ("decimal", h::NumberFormat::decimal()),
                            "unit" => ("unit", h::NumberFormat::unit("mile")),
                            _ => ("percent", h::NumberFormat::percent()),
                        };
                        let bar = h::ProgressBar::new("progress-custom-scale")
                            .aria_label("Revenue").label("Progress")
                            .value(current as f32).min_value(min as f32).max_value(max as f32)
                            .show_value_label(true).format_options(format);
                        let lower_target = value.clone();
                        let upper_target = value.clone();
                        let options = gpui::div().flex().flex_col().gap(px(12.)).w(px(208.)).max_w_full()
                            .child(gpui::div().text_size(px(12.)).line_height(px(16.))
                                .font_weight(gpui::FontWeight::MEDIUM).text_color(cx.colors().muted).child("Options"))
                            .child(h::NumberField::new(value).label("Value")
                                .variant(FieldVariant::Secondary).full_width(true)
                                .on_change(cx.listener(|_, _: &f64, _, cx| cx.notify())))
                            .child(h::NumberField::new(minimum).label("Min Value").max_value(max - 1.)
                                .variant(FieldVariant::Secondary).full_width(true)
                                .on_change(cx.listener(move |_, next: &f64, _, cx| {
                                    if next.is_finite() {
                                        let (_, upper) = lower_target.read(cx).range();
                                        sync_progress_bounds(&lower_target, *next, upper, cx);
                                        cx.notify();
                                    }
                                })))
                            .child(h::NumberField::new(maximum).label("Max Value").min_value(min + 1.)
                                .variant(FieldVariant::Secondary).full_width(true)
                                .on_change(cx.listener(move |_, next: &f64, _, cx| {
                                    if next.is_finite() {
                                        let (lower, _) = upper_target.read(cx).range();
                                        sync_progress_bounds(&upper_target, lower, *next, cx);
                                        cx.notify();
                                    }
                                })))
                            .child(h::Select::new("progress-format", [
                                ("currency", "Currency"), ("percent", "Percent"),
                                ("decimal", "Decimal"), ("unit", "Unit"),
                            ].into_iter().map(|(key, label)| h::PickerItem::new(key, label)).collect())
                                .label("Format").variant(FieldVariant::Secondary).full_width(true)
                                .value(Some(selected.into()))
                                .on_change(cx.listener(|this, key: &Option<SharedString>, _, cx| {
                                    if let Some(key) = key {
                                        this.set_demo_text_value("progress-format", key.to_string());
                                        cx.notify();
                                    }
                                })));
                        ProgressScale { bar, options }.into_any_element()
                    }, cx),
                ),
                (
                    "Styling Overrides",
                    "Round the track and display the upload percentage in smaller muted text.",
                    specimen_body("progress-styling", {
                        let muted = cx.colors().muted;
                        fixed_demo(256., h::ProgressBar::new("progress-override")
                            .value(45.)
                            .aria_label("Upload progress").label("Uploading resume.pdf")
                            .color(Color::Accent)
                            .radius(px(4.))
                            .show_value_label(true)
                            .value_content(move |_, text, _| gpui::div().text_size(px(12.)).line_height(px(16.))
                                .text_color(muted).child(text.to_owned()).into_any_element()))
                    }, cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_progress_circle(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let circle_transition = self.demo_flag("progress-circle-transition", false);
        let circle_value = if circle_transition { 85.0 } else { 25.0 };
        component_doc_page!(
            "Progress Circle",
            crate::pages::Page::ProgressCircle.description(),
            crate::pages::Page::ProgressCircle.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body("progress-circle-main", row(vec![h::ProgressCircle::new().id("progress-circle-main").aria_label("Loading").value(60.).into_any_element()]), cx),
                ),
                (
                    "Sizes",
                    gpui::div().flex().items_center().gap(px(24.)).children(
                        [(Size::Sm, 40.), (Size::Md, 60.), (Size::Lg, 80.)]
                            .map(|(size, value)| {
                                let id = herogpui_core::element_id::scoped(
                                    &gpui::ElementId::from("progress-circle-size"),
                                    format!("{size:?}"),
                                );
                                specimen_body(&id.to_string(), h::ProgressCircle::new()
                                    .id(id)
                                    .aria_label("Loading")
                                    .value(value)
                                    .size(size)
                                    .into_any_element(), cx)
                            })
                    ).into_any_element(),
                ),
                (
                    "Colors",
                    gpui::div().flex().items_center().gap(px(24.)).children(
                        Color::ALL.iter().map(|c| {
                            let id = herogpui_core::element_id::scoped(
                                &gpui::ElementId::from("progress-circle-color"),
                                format!("{c:?}"),
                            );
                            specimen_body(&id.to_string(), h::ProgressCircle::new()
                                .id(id)
                                .aria_label(c.label())
                                .value(60.)
                                .color(*c)
                                .into_any_element(), cx)
                        })
                    ).into_any_element(),
                ),
                (
                    "Indeterminate",
                    specimen_body("progress-circle-indeterminate", row(vec![h::ProgressCircle::new()
                        .id("progress-circle-indeterminate").aria_label("Loading")
                        .is_indeterminate(true)
                        .into_any_element()]), cx),
                ),
                (
                    "With Label",
                    specimen_body("progress-circle-label", row(vec![gpui::div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(h::ProgressCircle::new().id("progress-circle-label").aria_label("Loading").value(75.))
                        .child(gpui::div().text_size(px(14.)).child("75% Complete"))
                        .into_any_element()]), cx),
                ),
                (
                    "Custom SVG Props", "The track and fill share a stroke width in the 36-unit view box. The outer diameter stays fixed.",
                    gpui::div().flex().items_end().gap(px(24.)).children(
                        [(Size::Sm, "Thin circle", 2.), (Size::Md, "Default circle", 4.), (Size::Lg, "Thick circle", 6.)]
                            .map(|(key, label, width)| {
                                let ring = h::ProgressCircle::new()
                                    .id(herogpui_core::element_id::scoped(
                                        &gpui::ElementId::from("progress-svg"),
                                        format!("{key:?}"),
                                    ))
                                    .aria_label(label)
                                    .value(60.)
                                    .stroke_width(width);
                                specimen_body(&format!("progress-circle-size-{key:?}"), ring.into_any_element(), cx)
                            })
                    ).into_any_element(),
                ),
                (
                    "Value Transition",
                    "Determinate value changes interpolate the retained arc over HeroUI's 300ms ease-out stroke transition; reduced motion settles directly.",
                    specimen_body("progress-circle-transition", row(vec![
                        h::ProgressCircle::new()
                            .id("progress-circle-transition-ring").aria_label("Loading")
                            .value(circle_value)
                            .into_any_element(),
                        h::Button::new("progress-circle-transition-toggle")
                            .label(if circle_transition { "Show 25%" } else { "Show 85%" })
                            .size(Size::Sm)
                            .variant(Variant::Secondary)
                            .on_press(cx.listener(move |this, _, _, cx| {
                                this.set_demo_flag("progress-circle-transition", !circle_transition);
                                cx.notify();
                            }))
                            .into_any_element(),
                    ]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_skeleton(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Skeleton",
            crate::pages::Page::Skeleton.description(),
            crate::pages::Page::Skeleton.import_line(),
            vec![
                (
                    "Usage",
                    // The pinned stylesheet has no shadow-panel utility. A transparent frame
                    // holding an `h-32` block and three `h-3` bars at 3/5, 4/5
                    // and 2/5 of the 218px content width.
                    specimen_body(
                        "skeleton-main",
                        col(vec![gpui::div()
                            .w(px(250.))
                            .p(px(16.))
                            .flex()
                            .flex_col()
                            .gap(px(20.))
                            .rounded(px(8.))
                            .child(
                                h::Skeleton::new()
                                    .id("skeleton-cover")
                                    .w(px(218.))
                                    .h(px(128.))
                                    .radius(px(8.))
                            )
                            .child(
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(12.))
                                    .child(
                                        h::Skeleton::new()
                                            .id("skeleton-line-0")
                                            .w(px(218. * 0.6))
                                            .h(px(12.))
                                            .radius(px(8.))
                                    )
                                    .child(
                                        h::Skeleton::new()
                                            .id("skeleton-line-1")
                                            .w(px(218. * 0.8))
                                            .h(px(12.))
                                            .radius(px(8.))
                                    )
                                    .child(
                                        h::Skeleton::new()
                                            .id("skeleton-line-2")
                                            .w(px(218. * 0.4))
                                            .h(px(12.))
                                            .radius(px(8.))
                                    ),
                            )
                            .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Text Content",
                    specimen_body(
                        "skeleton-text",
                        gpui::div()
                            .w_full()
                            .max_w(px(448.))
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .children([6, 5, 4, 6, 3].into_iter().enumerate().map(|(i, sixths)| {
                                h::Skeleton::new()
                                    .id(("text-line", i))
                                    .h(px(16.))
                                    .radius(px(4.))
                                    .sx(|el| el.w(gpui::relative(sixths as f32 / 6.)))
                            }),)
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "User Profile",
                    specimen_body(
                        "skeleton-profile",
                        col(vec![gpui::div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        // v3 rounds this one with `rounded-full`. A clipping
                        // wrapper does not round it on vanilla GPUI (the clip
                        // is rectangular), so the skeleton carries the radius
                        // itself: half its size is `rounded-full`.
                        .child(
                            gpui::div()
                                .flex_shrink_0()
                                .child(h::Skeleton::new().id("skeleton-profile-40").w(px(40.)).h(px(40.)).radius(px(20.))),
                        )
                        .child(
                            gpui::div()
                                .flex()
                                .flex_col()
                                .gap(px(8.))
                                .child(h::Skeleton::new().id("skeleton-profile-144").w(px(144.)).h(px(12.)).radius(px(8.)))
                                .child(h::Skeleton::new().id("skeleton-profile-96").w(px(96.)).h(px(12.)).radius(px(8.))),
                        )
                        .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "List Items",
                    specimen_body(
                        "skeleton-list",
                        gpui::div()
                            .w_full()
                            .max_w(px(384.))
                            .flex()
                            .flex_col()
                            .gap(px(16.))
                            .children((0..3_usize).map(|i| {
                                gpui::div()
                                    .flex()
                                    .items_center()
                                    .gap(px(12.))
                                    .child(
                                        h::Skeleton::new()
                                            .id(("list-avatar", i))
                                            .w(px(40.))
                                            .h(px(40.))
                                            .radius(px(8.)),
                                    )
                                    .child(
                                        gpui::div()
                                            .flex()
                                            .flex_col()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(8.))
                                            .child(
                                                h::Skeleton::new()
                                                    .id(("list-title", i))
                                                    .h(px(12.))
                                                    .radius(px(4.)),
                                            )
                                            .child(
                                                h::Skeleton::new()
                                                    .id(("list-detail", i))
                                                    .h(px(12.))
                                                    .radius(px(4.))
                                                    .sx(|el| el.w(gpui::relative(0.8))),
                                            ),
                                    )
                            }))
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Grid",
                    specimen_body(
                        "skeleton-grid",
                        gpui::div()
                            .w_full()
                            .max_w(px(576.))
                            .grid()
                            .grid_cols(3)
                            .gap(px(16.))
                            .children((0..3_usize).map(|i| {
                                h::Skeleton::new()
                                    .id(("grid-cell", i))
                                    .h(px(96.))
                                    .radius(px(12.))
                            }))
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Single Shimmer",
                    "One shimmer sweeps from edge to edge across the group. The individual placeholders stay still.",
                    specimen_body(
                        "skeleton-single-shimmer",
                        h::Skeleton::new()
                            .id("shared-shimmer")
                            .h(px(96.))
                            .radius(px(12.))
                            .sx(|el| el.w_full().max_w(px(576.)).bg(gpui::transparent_black()))
                            .animation_type(herogpui_theme::SkeletonAnimation::Shimmer)
                            .child(gpui::div().grid().grid_cols(3).gap(px(16.)).children(
                                (0..3_usize).map(|i| {
                                    h::Skeleton::new()
                                        .id(("shared-cell", i))
                                        .h(px(96.))
                                        .radius(px(12.))
                                        .animation_type(herogpui_theme::SkeletonAnimation::None)
                                })
                            ))
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Animation Types",
                    SkeletonAnimationGrid(
                        [
                            (
                                "skeleton-animation-Shimmer",
                                "Shimmer",
                                herogpui_theme::SkeletonAnimation::Shimmer
                            ),
                            (
                                "skeleton-animation-Pulse",
                                "Pulse",
                                herogpui_theme::SkeletonAnimation::Pulse
                            ),
                            (
                                "skeleton-animation-None",
                                "None",
                                herogpui_theme::SkeletonAnimation::None
                            ),
                        ]
                        .into_iter()
                        .map(|(key, title, motion)| {
                            specimen_body(
                                key,
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.))
                                    .child(
                                        h::a11y::static_text(key, title, cx)
                                            .text_size(px(12.))
                                            .line_height(px(16.))
                                            .text_color(cx.colors().muted),
                                    )
                                    .child(
                                        gpui::div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(12.))
                                            .p(px(16.))
                                            .children(
                                                [(1., 80.), (0.6, 12.), (0.8, 12.)]
                                                    .into_iter()
                                                    .enumerate()
                                                    .map(|(i, (width, height))| {
                                                        h::Skeleton::new()
                                                            .id((key, i))
                                                            .h(px(height))
                                                            .radius(px(8.))
                                                            .animation_type(motion)
                                                            .sx(|el| el.w(gpui::relative(width)))
                                                    }),
                                            ),
                                    )
                                    .into_any_element(),
                                cx,
                            )
                        })
                        .collect()
                    )
                    .into_any_element(),
                ),
                (
                    "Loading",
                    specimen_body(
                        "skeleton-loading",
                        col(vec![
                            h::Skeleton::new()
                                .id("skeleton-loading-320")
                                .w(px(320.))
                                .h(px(16.))
                                .into_any_element(),
                            h::Skeleton::new()
                                .id("skeleton-loading-260")
                                .w(px(260.))
                                .h(px(16.))
                                .into_any_element(),
                            h::Skeleton::new()
                                .id("skeleton-loading-180")
                                .w(px(180.))
                                .h(px(16.))
                                .into_any_element(),
                        ]),
                        cx
                    ),
                ),
            ],
            cx,
        )
    }

    pub fn page_spinner(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Spinner",
            crate::pages::Page::Spinner.description(),
            crate::pages::Page::Spinner.import_line(),
            vec![
                (
                    "Usage",
                    "The indicator keeps its diameter in flex layouts. Turn Motion off to stop rotation.",
                    specimen_body("spinner-main", row(vec![h::Spinner::new("sp-usage").into_any_element()]), cx),
                ),
                (
                    "Colors",
                    row(Color::ALL
                        .iter()
                        .map(|c| {
                            {
                                let key = format!("spinner-color-{c:?}");
                                specimen_body(&key, spec(
                                c.label(),
                                h::Spinner::new(el_id(format!("sp-{c:?}"))).color(*c),
                                cx,
                                ), cx)
                            }
                        })
                        .collect()),
                ),
                (
                    "Sizes",
                    row(h::SpinnerSize::ALL
                        .iter()
                        .map(|s| {
                            {
                                let key = format!("spinner-size-{s:?}");
                                specimen_body(&key, spec(
                                s.label(),
                                h::Spinner::new(el_id(format!("sp-sz-{s:?}"))).size(*s),
                                cx,
                                ), cx)
                            }
                        })
                        .collect()),
                ),
                (
                    "Speed",
                    row(vec![
                        specimen_body("spinner-speed-Slow", spec("Slow", h::Spinner::new("sp-slow").duration_ms(1500), cx), cx),
                        specimen_body("spinner-speed-Default", spec("Default", h::Spinner::new("sp-default"), cx), cx),
                        specimen_body("spinner-speed-Fast", spec("Fast", h::Spinner::new("sp-fast").duration_ms(500), cx), cx),
                    ]),
                ),
                (
                    "Pixel Sizes",
                    "For the in-between diameters the size steps do not cover.",
                    row(vec![
                        specimen_body("spinner-px-12", spec("12px", h::Spinner::new("sp-px-12").size_px(px(12.)), cx), cx),
                        specimen_body("spinner-px-14", spec("14px", h::Spinner::new("sp-px-14").size_px(px(14.)), cx), cx),
                        specimen_body("spinner-px-20", spec("20px", h::Spinner::new("sp-px-20").size_px(px(20.)), cx), cx),
                    ]),
                ),
                (
                    "Custom Glyph",
                    "A caller element replaces the arc; the spinner keeps the box, the resolved color, the rotation and the loading status.",
                    row(vec![
                        specimen_body("spinner-glyph-loader", spec(
                        "Loader2",
                        h::Spinner::new("sp-glyph-loader")
                            .size_px(px(20.))
                            .glyph(gpui::svg().size(px(16.)).path(h::icons::LOADER_2)),
                        cx,
                        ), cx),
                        specimen_body("spinner-glyph-lg", spec(
                        "Lg + Loader2",
                        h::Spinner::new("sp-glyph-lg")
                            .size(h::SpinnerSize::Lg)
                            .glyph(gpui::svg().size(px(24.)).path(h::icons::LOADER_2)),
                        cx,
                        ), cx),
                    ]),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn progress_scale_updates_display_and_clamps_both_ends(cx: &mut gpui::TestAppContext) {
        let value = cx.new(|cx| h::NumberState::new(cx, 750.));
        cx.update(|cx| {
            for (min, max, expected) in [
                (0., 1000., 750.),
                (800., 1000., 800.),
                (0., 700., 700.),
                (0., 2000., 700.),
            ] {
                sync_progress_bounds(&value, min, max, cx);
                let number = value.read(cx);
                assert_eq!(number.range(), (min, max));
                assert_eq!(number.value(), expected);
                assert_eq!(number.display_text(), expected.to_string());
            }
        });
    }

    #[test]
    fn alert_actions_stack_only_below_sm() {
        for width in [360., 639.] {
            assert!(AlertWithAction::stacked(px(width)));
        }
        for width in [640., 1024.] {
            assert!(!AlertWithAction::stacked(px(width)));
        }
    }

    #[test]
    fn skeleton_grid_follows_the_tagged_breakpoints() {
        for (width, expected) in [(360., 1), (639., 1), (640., 2), (1023., 2), (1024., 3)] {
            assert_eq!(skeleton_columns(px(width)), expected);
        }
    }
}
