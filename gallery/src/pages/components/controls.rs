//! Controls gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

impl Gallery {
    // Controls
    // -----------------------------------------------------------------------

    pub fn page_slider(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let seek_start = cx.entity().downgrade();
        let seek_end = seek_start.clone();
        let volume = self.demo_value("sl-controlled", 25.);
        let brightness = self.demo_value("sl-output", 40.);
        let value = self.slider_value;
        component_doc_page!(
            "Slider",
            crate::pages::Page::Slider.description(),
            crate::pages::Page::Slider.import_line(),
            vec![
                (
                    "Usage", "Labels and values use 14px text with a 20px line height, independent of the surrounding text style.",
                    // v3: `<Slider defaultValue={30}>` -- uncontrolled, with
                    // "Controlled Value" below for the other half.
                    col(vec![gpui::div()
                        .w(px(320.))
                        .child(
                            h::Slider::new("sl-main", 30.)
                                .default_value(30.)
                                .label("Volume")
                                .show_value(true),
                        )
                        .into_any_element()]),
                ),
                ("Steps", col(vec![fixed_demo(320., h::Slider::new("sl-indicators-0", 40.).default_value(40.).label("Volume").show_value(true).step(10.).show_steps(true))])),
                (
                    "Marks",
                    fixed_demo(320., h::Slider::new("sl-indicators-1", 40.)
                        .default_value(40.).label("Volume").show_value(true)
                        .marks([
                            h::SliderMark::new(0.).child("Off"),
                            h::SliderMark::new(20.).child("Quiet"),
                            h::SliderMark::new(60.).child("Loud"),
                            h::SliderMark::new(100.).child("Max"),
                        ])),
                ),
                (
                    "Steps and Marks",
                    fixed_demo(320., h::Slider::new("sl-indicators-2", 0.4)
                        .default_value(0.4).max_value(1.).step(0.1)
                        .label("Volume").show_value(true).show_steps(true)
                        .marks([h::SliderMark::new(0.), h::SliderMark::new(0.5), h::SliderMark::new(1.)])),
                ),
                (
                    "Range with Steps and Marks",
                    fixed_demo(320., h::Slider::new("sl-indicators-3", 0.2)
                        .default_values([0.2, 0.8]).max_value(1.).step(0.1)
                        .label("Range").show_value(true).show_steps(true)
                        .marks([h::SliderMark::new(0.), h::SliderMark::new(0.5), h::SliderMark::new(1.)])),
                ),
                (
                    "Vertical Steps and Marks",
                    h::Slider::new("sl-indicators-4", 0.4)
                        .default_value(0.4).max_value(1.).step(0.1)
                        .label("Volume").show_value(true).show_steps(true)
                        .orientation(Orientation::Vertical).vertical_track_height(px(200.))
                        .marks([h::SliderMark::new(0.), h::SliderMark::new(0.5), h::SliderMark::new(1.)])
                        .into_any_element(),
                ),
                (
                    "Disabled", "A disabled slider keeps its value readable but answers no drag, wheel, or keys.",
                    col(vec![fixed_demo(
                        320.,
                        h::Slider::new("sl-disabled", 30.)
                            .default_value(30.)
                            .label("Volume")
                            .show_value(true)
                            .is_disabled(true),
                    )]),
                ),
                (
                    "Range Slider Anatomy", "A range slider is built from its parts: a `Label`, an `Output`, and a `Track` whose `thumb` closure is handed the state so it can draw one thumb per value.",
                    col(vec![
                        fixed_demo(
                            320.,
                            h::Slider::new("sl-anatomy", 25.)
                                .default_values([25., 75.])
                                .label("Price range")
                                .show_value(true)
                                .thumb(|index, value| {
                                    gpui::div()
                                        .id(("sl-anatomy-thumb", index))
                                        .size(px(18.))
                                        .rounded_full()
                                        .border_2()
                                        .border_color(gpui::white())
                                        .bg(gpui::rgb(0x0085F5))
                                        // The closure is handed the value the slider
                                        // already computed for this thumb, so the
                                        // caller never re-derives it.
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            gpui::div()
                                                .absolute()
                                                .top(px(-20.))
                                                .text_size(px(11.))
                                                .child(format!("{value:.0}")),
                                        )
                                        .into_any_element()
                                }),
                        ),
                    ]),
                ),
                (
                    "Vertical",
                    row(vec![h::Slider::new("sl-vert", value).aria_label("Volume")
                        .orientation(Orientation::Vertical)
                        .on_change(cx.listener(|this, v: &f32, _, cx| {
                            this.slider_value = *v;
                            cx.notify();
                        }))
                        .into_any_element()]),
                ),
                (
                    "Range",
                    col(vec![fixed_demo(
                        320.,
                        h::Slider::new("sl-range", value)
                            .label("Price range")
                            // An empty controlled range falls back to one
                            // thumb; keep that fallback interactive too.
                            .default_value(value)
                            .values(self.slider_range.clone())
                            .on_change_all(cx.listener(|this, vs: &[f32], _, cx| {
                                this.slider_range = vs.to_vec();
                                cx.notify();
                            })),
                    )]),
                ),
                (
                    "Controlled Value",
                    gpui::div().flex().flex_col().gap(px(16.)).w(px(320.)).max_w_full()
                        .child(h::Slider::new("sl-controlled", volume)
                            .label("Volume").show_value(true)
                            .on_change(cx.listener(|this, v: &f32, _, cx| {
                                this.set_demo_value("sl-controlled", *v);
                                cx.notify();
                            })))
                        .child(gpui::div().text_size(px(14.)).line_height(px(20.)).text_color(cx.colors().muted)
                            .child(format!("Current value: {volume:.0}")))
                        .into_any_element(),
                ),
                (
                    "Custom Value Formatting",
                    fixed_demo(
                        320.,
                        h::Slider::new("sl-fmt-cur", 60.)
                            .default_value(60.)
                            .label("Price")
                            .show_value(true)
                            .format_options(herogpui_core::NumberFormat::currency("USD")),
                    ),
                ),
                (
                    "Format options",
                    col(vec![fixed_demo(
                        320.,
                        h::Slider::new("sl-fmt", value)
                            .label("Budget")
                            .show_value(true)
                            .format_options(h::NumberFormat::currency("EUR"))
                            .on_change(cx.listener(|this, v: &f32, _, cx| {
                                this.slider_value = *v;
                                cx.notify();
                            })),
                    )]),
                ),
                (
                    "Custom Output Display", "The output closure receives every live value and its formatted thumb label.",
                    col(vec![
                        gpui::div()
                            .w(px(320.))
                            .child(
                                h::Slider::new("sl-output", brightness)
                                    .label("Brightness")
                                    .output(|values, labels| {
                                        h::Chip::new()
                                            .variant(h::ChipVariant::Soft)
                                            .color(Color::Accent)
                                            .radius(px(4.))
                                            .text_size(px(12.))
                                            .child(h::ChipLabel::new().child(format!(
                                                "{:.0}% ({})",
                                                values[0], labels[0]
                                            )))
                                            .into_any_element()
                                    })
                                    .on_change(cx.listener(|this, v: &f32, _, cx| {
                                        this.set_demo_value("sl-output", *v);
                                        cx.notify();
                                    })),
                            )
                            .into_any_element(),
                    ]),
                ),
                (
                    "Range Slider", "An uncontrolled range specimen: two thumbs seeded at 100 and 500 over a 0-1000 span, stepping by 50 and formatted as US dollars.",
                    col(vec![fixed_demo(
                        320.,
                        h::Slider::new("sl-range-slider", 100.)
                            .default_values([100., 500.])
                            .min_value(0.)
                            .max_value(1000.)
                            .step(50.)
                            .label("Price Range")
                            .show_value(true)
                            .format_options(herogpui_core::NumberFormat::currency("USD")),
                    )]),
                ),
                (
                    "Basic Usage", "The plainest slider: one thumb, a label, and the value readout, uncontrolled.",
                    col(vec![fixed_demo(
                        320.,
                        h::Slider::new("sl-basic", 100.)
                            .min_value(0.)
                            .max_value(200.)
                            .default_value(100.)
                            .label("Storage")
                            .show_value(true),
                    )]),
                ),
                (
                    "Native Seeking", "Continuous seeking brackets pointer updates with drag hooks; arbitrary presets retain keyboard navigation.",
                    col(vec![
                        fixed_demo(320., h::Slider::new("sl-continuous", 0.5)
                            .default_value(0.5).max_value(1.).continuous(true)
                            .sx(|el| el.rounded_full()).show_value(true)
                            .label(if self.demo_flag("sl-seeking", false) { "Preview paused" } else { "Preview playing" })
                            .on_drag_start(move |_, cx| { let _ = seek_start.update(cx, |this, cx| { this.set_demo_flag("sl-seeking", true); cx.notify(); }); })
                            .on_drag_end(move |_, cx| { let _ = seek_end.update(cx, |this, cx| { this.set_demo_flag("sl-seeking", false); cx.notify(); }); })),
                        fixed_demo(320., h::Slider::new("sl-presets", 1.).aria_label("Zoom")
                            .default_value(1.).min_value(0.25).max_value(2.)
                            .steps([0.25, 0.5, 1., 1.5, 2.]).show_value(true)),
                    ]),
                ),
                (
                    "Sizes", "`size` is HeroGPUI's additive scale: `Md` is v3's 20px rail with its two-layer thumb, and `Sm` is an 8px pill with a single 14px knob inside an 18px hit box.",
                    col(vec![
                        fixed_demo(
                            320.,
                            h::Slider::new("sl-size-md", 40.)
                                .default_value(40.)
                                .label("Md")
                                .show_value(true),
                        ),
                        fixed_demo(
                            320.,
                            h::Slider::new("sl-size-sm", 40.)
                                .default_value(40.)
                                .size(h::SliderSize::Sm)
                                .label("Sm")
                                .show_value(true),
                        ),
                    ]),
                ),
                (
                    "Vertical Orientation", "The vertical specimen grows upward with its label attached.",
                    h::Slider::new("sl-vert-orientation", 30.)
                        .default_value(30.).label("Volume").show_value(true)
                        .orientation(Orientation::Vertical).vertical_track_height(px(200.))
                        .into_any_element(),
                ),
                (
                    "Disabled Thumb", "`Slider.Thumb.isDisabled` fixes one thumb — dimmed, out of the roving tab stop, answering no drag or keys — while the other thumb keeps moving: the contrast a whole-slider `isDisabled` cannot show.",
                    col(vec![
                        fixed_demo(
                            320.,
                            h::Slider::new("sl-lock", value)
                                .label("Price range")
                                .default_value(value)
                                .values(self.slider_range.clone())
                                .disabled_keys([0])
                                .on_change_all(cx.listener(|this, vs: &[f32], _, cx| {
                                    this.slider_range = vs.to_vec();
                                    cx.notify();
                                })),
                        ),
                    ]),
                ),
                (
                    "Form Example", "`Slider.Thumb.name` names each end of a range. `form_fields` hands the pair to the `Form` — it is told its fields, with no context propagation — so a submission carries one value per named thumb.",
                    col(vec![
                        fixed_demo(320., {
                            // v3 renders one `<input name=…>` per thumb; the form reads
                            // them back through `form_fields`, as DateRangePicker does.
                            let slider = h::Slider::new("sl-form", value)
                                .label("Price range")
                                .default_value(value)
                                .values(self.slider_range.clone())
                                .start_name("min")
                                .end_name("max")
                                .on_change_all(cx.listener(|this, vs: &[f32], _, cx| {
                                    this.slider_range = vs.to_vec();
                                    cx.notify();
                                }));
                            let mut form = h::Form::new();
                            for field in slider.form_fields() {
                                form = form.field(field);
                            }
                            let form =
                                form.on_submit(cx.listener(|this, data: &h::FormData, _, cx| {
                                    this.input_submitted = format!(
                                        "min={}, max={}",
                                        data.text("min").unwrap_or_default(),
                                        data.text("max").unwrap_or_default(),
                                    );
                                    cx.notify();
                                }));
                            let submit = form.submit_handler();
                            form.child(slider.into_any_element())
                                .child(
                                    h::Button::new("sl-form-submit")
                                        .label("Save")
                                        .on_press(move |_, window, cx| submit(window, cx)),
                                )
                                .into_any_element()
                        }),
                        para(
                            &if self.input_submitted.is_empty() {
                                "Nothing submitted yet".to_owned()
                            } else {
                                format!("Submitted: {}", self.input_submitted)
                            },
                            cx,
                        ),
                    ]),
                ),
                (
                    "Step & disabled",
                    col(vec![
                        fixed_demo(
                            320.,
                            h::Slider::new("sl-step", value)
                                .step(10.0)
                                .label("Step 10")
                                .show_value(true)
                                .on_change(cx.listener(|this, v: &f32, _, cx| {
                                    this.slider_value = *v;
                                    cx.notify();
                                })),
                        ),
                        fixed_demo(
                            320.,
                            h::Slider::new("sl-step-disabled", value)
                                .is_disabled(true)
                                .label("Disabled"),
                        ),
                    ]),
                ),
            ],
            cx,
        )
    }

    pub fn page_switch(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let controlled = self.demo_flag("sw-controlled", false);
        component_doc_page!(
            "Switch",
            crate::pages::Page::Switch.description(),
            crate::pages::Page::Switch.import_line(),
            vec![
                (
                    "Usage", "The control and its label share a 20px line height. The label uses 14px medium text.",
                    // v3's Usage is a single uncontrolled switch.
                    specimen_body("sw-main", col(vec![h::Switch::new("sw-a")
                        .label("Enable notifications")
                        .into_any_element()]), cx),
                ),
                (
                    "Sizes",
                    gpui::div().flex().gap(px(24.)).children([
                        (Size::Sm, "Small"), (Size::Md, "Medium"), (Size::Lg, "Large"),
                    ].into_iter().filter_map(|(size, label)| {
                        let key = format!("sw-size-{size:?}");
                        crate::control::specimen_wanted(&key, cx).then(|| {
                            h::Switch::new(el_id(format!("sw-{size:?}"))).label(label).size(size)
                        })
                    })).into_any_element(),
                ),
                (
                    "With Icons",
                    {
                        let accent = cx.colors().accent.color;
                        gpui::div().flex().gap(px(12.)).children([
                            ("sw-icon-selected", "check", "herogpui/icons/switch-power.svg", "herogpui/icons/switch-check.svg", Some(0x00c950)),
                            ("sw-icon-unselected", "darkMode", "herogpui/icons/switch-moon.svg", "herogpui/icons/switch-sun.svg", None),
                            ("sw-icon-microphone", "microphone", "herogpui/icons/switch-microphone.svg", "herogpui/icons/switch-microphone-slash.svg", Some(0xfb2c36)),
                            ("sw-icon-notification", "notification", "herogpui/icons/switch-bell-slash.svg", "herogpui/icons/switch-bell-fill.svg", Some(0xad46ff)),
                            ("sw-icon-volume", "volume", "herogpui/icons/switch-volume-fill.svg", "herogpui/icons/switch-volume-slash-fill.svg", Some(0x2b7fff)),
                        ].into_iter().filter_map(|(key, name, off, on, fill)| {
                            if !crate::control::specimen_wanted(key, cx) {
                                return None;
                            }
                            let mut switch = h::Switch::new(key)
                                .aria_label(name)
                                .size(Size::Lg)
                                .default_selected(true)
                                .thumb_icons(
                                    gpui::svg().path(off).size(px(12.)).text_color(gpui::black().alpha(0.7)),
                                    gpui::svg().path(on).size(px(12.)).text_color(accent),
                                );
                            if let Some(rgb) = fill {
                                switch = switch.selected_bg(gpui::Hsla::from(gpui::rgb(rgb)).alpha(0.8));
                            }
                            Some(switch)
                        })).into_any_element()
                    },
                ),
                (
                    "Disabled",
                    specimen_body("sw-disabled-off", h::Switch::new("sw-d-off")
                        .label("Enable notifications")
                        .is_disabled(true)
                        .into_any_element(), cx),
                ),
                (
                    "Without Label",
                    specimen_body("sw-without-label-on", h::Switch::new("sw-nolabel-1")
                        .aria_label("Enable notifications")
                        .into_any_element(), cx),
                ),
                (
                    "With Description",
                    specimen_body("sw-description", col(vec![h::Switch::new("sw-desc")
                        .label("Public profile")
                        .description("Allow others to see your profile information")
                        .into_any_element()]), cx),
                ),
                (
                    "Default Selected",
                    specimen_body("sw-default-selected", col(vec![h::Switch::new("sw-default")
                        .default_selected(true)
                        .label("Enable notifications")
                        .into_any_element()]), cx),
                ),
                (
                    "Controlled",
                    specimen_body("sw-controlled", gpui::div().flex().flex_col().items_start().gap(px(16.))
                        .child(h::Switch::new("sw-controlled")
                            .is_selected(controlled)
                            .label("Enable notifications")
                            .on_change(cx.listener(|this, v: &bool, _, cx| {
                                this.set_demo_flag("sw-controlled", *v);
                                cx.notify();
                            }))
                        )
                        .child(gpui::div().text_size(px(14.)).line_height(px(20.))
                            .text_color(cx.colors().muted)
                            .child(if controlled { "Switch is on" } else { "Switch is off" }))
                        .into_any_element(), cx),
                ),
                (
                    "Label Position",
                    specimen_body("sw-label-position", gpui::div().flex().flex_col().items_start().gap(px(16.)).children([
                        h::Switch::new("sw-lp-after")
                            .label(gpui::div().child("Label after")).aria_label("Label after")
                            .into_any_element(),
                        h::Switch::new("sw-lp-before")
                            .label_first(true)
                            .label(gpui::div().child("Label before")).aria_label("Label before")
                            .into_any_element(),
                    ]).into_any_element(), cx),
                ),
                (
                    "Group",
                    specimen_body("sw-group-vertical", h::SwitchGroup::new()
                        .orientation(Orientation::Vertical)
                        .child(h::Switch::new("sw-g-notifications").name("notifications").label("Allow Notifications"))
                        .child(h::Switch::new("sw-g-marketing").name("marketing").label("Marketing emails"))
                        .child(h::Switch::new("sw-g-social").name("social").label("Social media updates"))
                        .into_any_element(), cx),
                ),
                (
                    "Group Horizontal",
                    specimen_body("sw-group-horizontal", gpui::div().id("sw-horizontal-scroll")
                        .max_w_full().overflow_x_scroll().flex()
                        .child(h::SwitchGroup::new()
                            .orientation(Orientation::Horizontal)
                            .sx(|el| el.flex_none())
                            .child(h::Switch::new("sw-gh-1").name("notifications").label("Notifications"))
                            .child(h::Switch::new("sw-gh-2").name("marketing").label("Marketing"))
                            .child(h::Switch::new("sw-gh-3").name("social").label("Social")))
                        .into_any_element(), cx),
                ),
                (
                    "Form Integration",
                    specimen_body("sw-form", {
                        let mut group = h::SwitchGroup::new().orientation(Orientation::Vertical);
                        let mut form = h::Form::new();
                        for (name, label, selected) in [
                            ("notifications", "Enable notifications", false),
                            ("newsletter", "Subscribe to newsletter", true),
                            ("marketing", "Receive marketing updates", false),
                        ] {
                            let switch = h::Switch::new(el_id(format!("sw-form-{name}")))
                                .name(name).value("on").default_selected(selected).label(label);
                            form = form.field(switch.form_field().expect("named switch field"));
                            group = group.child(switch);
                        }
                        let form = form.on_submit(|data: &h::FormData, _, cx| {
                            let entries = data.iter().map(|(key, value)| format!("{key}: {}", value.as_text()))
                                .collect::<Vec<_>>().join("\n");
                            h::Toast::new("Form submitted with:").description(entries).push(None, cx);
                        });
                        let submit = form.submit_handler();
                        gpui::div().w(px(234.)).max_w_full()
                            .child(form.child(group)
                                .child(gpui::div().flex().pt(px(16.)).child(h::Button::new("sw-form-submit")
                                    .label("Submit").size(Size::Sm)
                                    .on_press(move |_, window, cx| submit(window, cx)))))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Render Props",
                    specimen_body("sw-render-props", col(vec![h::Switch::new("sw-render").aria_label("Notifications")
                        .is_selected(controlled)
                        .on_change(cx.listener(|this, v: &bool, _, cx| {
                            this.set_demo_flag("sw-controlled", *v);
                            cx.notify();
                        }))
                        // v3's children-as-a-function: the closure is handed
                        // `isSelected`, `isHovered`, `isPressed`, `isFocused` and
                        // `isFocusVisible` and draws the label from them.
                        .content(|state| {
                            let mut parts = Vec::new();
                            if state.is_selected {
                                parts.push("selected");
                            }
                            if state.is_hovered {
                                parts.push("hovered");
                            }
                            if state.is_pressed {
                                parts.push("pressed");
                            }
                            if state.is_focus_visible {
                                parts.push("focus-visible");
                            }
                            gpui::div()
                                .child(if parts.is_empty() {
                                    "idle".to_owned()
                                } else {
                                    parts.join(" + ")
                                })
                                .into_any_element()
                        })
                        .into_any_element()]), cx),
                ),
                (
                    "Label Size",
                    "`text_size` replaces the label's `text-sm`; a 12/14/16px size takes v3's 16/20/24 leading. The track and thumb keep their size.",
                    specimen_body(
                        "sw-label-size",
                        h::Switch::new("sw-label-size")
                            .default_selected(true)
                            .text_size(px(16.))
                            .label("Larger label")
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Styling Overrides",
                    "`control_scale` shrinks the painted control while preserving its layout and label; `hover_bg` changes the hovered background.",
                    specimen_body("sw-hover-bg", col(vec![h::Switch::new("sw-hover")
                        .control_scale(0.75)
                        .hover_bg(cx.colors().accent.soft_hover())
                        .label("Enable notifications")
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}
