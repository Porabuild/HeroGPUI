//! Colors gallery pages.

use super::forms::pending_submit;
use super::*;

fn color_preview(id: &'static str, value: Option<h::PickerColor>) -> h::ColorField {
    let field = h::ColorField::new(id, value);
    if value.is_some() {
        field
    } else {
        field.prefix(h::ColorSwatch::new(h::PickerColor::default().with_alpha(0.)).size(SizeXl::Xs))
    }
}

fn color_stack(width: f32) -> gpui::Div {
    gpui::div()
        .flex()
        .flex_col()
        .w(px(width))
        .max_w_full()
        .gap(px(16.))
}

fn submit_brand_color(
    gallery: &mut Gallery,
    _: &h::FormData,
    _: &mut gpui::Window,
    cx: &mut Context<'_, Gallery>,
) {
    if gallery.color_submission.is_some()
        || h::PickerColor::from_hex(gallery.demo_text["cf-form"].read(cx).value()).is_none()
    {
        return;
    }
    gallery.color_submission = Some(cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(1500))
            .await;
        let _ = this.update(cx, |gallery, cx| {
            gallery.color_submission = None;
            gallery.demo_text["cf-form"].update(cx, |field, cx| {
                field.set_value("");
                cx.notify();
            });
            cx.notify();
        });
    }));
    cx.notify();
}

fn picker_hsl(hue: f32, saturation: f32, lightness: f32) -> h::PickerColor {
    h::PickerColor::hsb(hue, 1., 1.)
        .with_hsl_saturation(saturation)
        .with_channel_in(h::ColorChannel::Lightness, h::ColorSpace::Hsl, lightness)
}

fn picker_channels(space: h::ColorSpace) -> [h::ColorChannel; 3] {
    use h::ColorChannel::{Blue, Brightness, Green, Hue, Lightness, Red, Saturation};
    match space {
        h::ColorSpace::Hsb => [Hue, Saturation, Brightness],
        h::ColorSpace::Hsl => [Hue, Saturation, Lightness],
        h::ColorSpace::Rgb => [Red, Green, Blue],
    }
}

const PICKER_INPUTS: [&str; 3] = ["cp-field-first", "cp-field-second", "cp-field-third"];

fn picker_channel_text(
    color: h::PickerColor,
    space: h::ColorSpace,
    channel: h::ColorChannel,
) -> String {
    let value = color.channel_in(channel, space);
    if channel == h::ColorChannel::Hue {
        format!("{}°", value.round())
    } else if space == h::ColorSpace::Rgb {
        value.round().to_string()
    } else {
        format!("{}%", (value * 100.).round())
    }
}

fn set_picker_example(
    gallery: &mut Gallery,
    key: &'static str,
    color: h::PickerColor,
    edited: Option<&str>,
    cx: &mut Context<'_, Gallery>,
) {
    gallery.picker_examples.insert(key, color);
    // External changes update the editable states, without overwriting
    // partially typed text in the channel that originated the edit.
    let field_space = gallery.picker_field_space;
    let mut sync = |id: &'static str, text: String| {
        if edited != Some(id) {
            gallery.demo_text(id, &text, cx).update(cx, |state, cx| {
                state.set_value(text);
                cx.notify();
            });
        }
    };
    if key == "cp-fields" {
        for (id, channel) in PICKER_INPUTS.into_iter().zip(picker_channels(field_space)) {
            sync(id, picker_channel_text(color, field_space, channel));
        }
    } else if key == "cp-controlled" {
        sync("cp-hex", color.to_hex());
    }
    cx.notify();
}

fn picker_example(
    gallery: &mut Gallery,
    key: &'static str,
    cx: &mut Context<'_, Gallery>,
) -> AnyElement {
    let controlled = key == "cp-controlled";
    let fields = key == "cp-fields";
    let sliders = key == "cp-sliders";
    let presets = key == "cp-swatches";
    let color = gallery
        .picker_examples
        .get(key)
        .copied()
        .unwrap_or_else(|| match key {
            "cp-fields" => picker_hsl(220., 0.9, 0.5).with_alpha(0.8),
            "cp-sliders" => picker_hsl(219., 0.58, 0.93),
            "cp-swatches" => h::PickerColor::from_hex("#F43F5E").unwrap_or_default(),
            "cp-controlled" => h::PickerColor::from_hex("#325578").unwrap_or_default(),
            _ => h::PickerColor::from_hex("#0485F7").unwrap_or_default(),
        });
    let space = if fields {
        gallery.picker_field_space
    } else {
        gallery.picker_slider_space
    };
    let change = move |this: &mut Gallery,
                       c: &h::PickerColor,
                       _: &mut gpui::Window,
                       cx: &mut Context<'_, Gallery>| {
        set_picker_example(this, key, *c, None, cx);
    };
    let mut panel = gpui::div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .gap(px(if fields || sliders || controlled {
            8.
        } else {
            12.
        }));
    let swatches = || {
        h::ColorSwatchPicker::new(
            el_id(format!("{key}-presets")),
            [
                "#ef4444", "#f97316", "#eab308", "#22c55e", "#06b6d4", "#3b82f6", "#8b5cf6",
                "#ec4899", "#f43f5e",
            ]
            .into_iter()
            .filter_map(h::PickerColor::from_hex)
            .collect(),
        )
        .size(SizeXl::Xs)
        .aria_label("Preset colors")
        .value(color)
        .sx(|el| el.justify_center())
        .on_change(cx.listener(change))
    };
    if controlled {
        panel = panel.child(gpui::div().pt(px(8.)).child(swatches()));
    }
    if !sliders {
        panel = panel.child(
            h::ColorArea::new(el_id(format!("{key}-plane")), color)
                .size(px(224.), px(224.))
                .on_change(cx.listener(change)),
        );
        let hue = h::ColorSlider::new(el_id(format!("{key}-hue")), color, h::ColorChannel::Hue)
            .aria_label("Hue slider")
            .show_label(!controlled)
            .length(px(if controlled { 184. } else { 224. }))
            .on_change(cx.listener(change));
        let mut row = gpui::div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(4.))
            .child(hue);
        if controlled {
            row = row.child(
                h::Button::new("cp-shuffle")
                    .aria_label("Shuffle color")
                    .is_icon_only(true)
                    .size(Size::Sm)
                    .variant(Variant::Tertiary)
                    .child(h::Icon::new(h::IconName::Shuffle).size(px(16.)))
                    .on_press(cx.listener(move |this, _, _, cx| {
                        use std::hash::{BuildHasher, RandomState};
                        let seed = RandomState::new().hash_one(color.to_hex());
                        let next = picker_hsl(
                            (seed % 360) as f32,
                            (50 + seed / 360 % 50) as f32 / 100.,
                            (40 + seed / 18000 % 30) as f32 / 100.,
                        );
                        set_picker_example(this, key, next, None, cx);
                    })),
            );
        }
        panel = panel.child(row);
    }
    if presets {
        panel = panel.child(swatches());
    }
    if controlled {
        panel = panel.child(
            h::ColorField::new("cp-hex", color)
                .state(gallery.demo_text("cp-hex", &color.to_hex(), cx))
                .aria_label("Color field")
                .variant(FieldVariant::Secondary)
                .full_width(true)
                .on_change(
                    cx.listener(move |this, next: &Option<h::PickerColor>, _, cx| {
                        if let Some(c) = next {
                            set_picker_example(this, key, *c, Some("cp-hex"), cx);
                        }
                    }),
                ),
        );
    }
    if sliders || fields {
        let spaces = h::ColorSpace::ALL;
        panel = panel.child(
            h::Select::new(
                el_id(format!("{key}-space")),
                spaces
                    .iter()
                    .map(|s| h::PickerItem::new(s.label(), s.label()))
                    .collect(),
            )
            .aria_label("Color space")
            .variant(FieldVariant::Secondary)
            .full_width(true)
            .value(Some(space.label().into()))
            .on_change(
                cx.listener(move |this, next: &Option<SharedString>, _, cx| {
                    if let Some(next) = spaces
                        .into_iter()
                        .find(|s| Some(s.label()) == next.as_deref())
                    {
                        if fields {
                            this.picker_field_space = next;
                        } else {
                            this.picker_slider_space = next;
                        }
                        set_picker_example(this, key, color, None, cx);
                    }
                }),
            ),
        );
        if fields {
            let mut row = gpui::div().flex().w_full().gap(px(8.));
            for (id, channel) in PICKER_INPUTS.into_iter().zip(picker_channels(space)) {
                let text = picker_channel_text(color, space, channel);
                row = row.child(
                    gpui::div().flex_1().min_w_0().child(
                        h::ColorField::new(id, color)
                            .state(gallery.demo_text(id, &text, cx))
                            .channel(channel)
                            .color_space(space)
                            .aria_label(channel.label())
                            .show_swatch(false)
                            .full_width(true)
                            .variant(FieldVariant::Secondary)
                            .on_change(cx.listener(
                                move |this, next: &Option<h::PickerColor>, _, cx| {
                                    if let Some(c) = next {
                                        set_picker_example(this, key, *c, Some(id), cx);
                                    }
                                },
                            )),
                    ),
                );
            }
            panel = panel.child(row);
        } else {
            for channel in picker_channels(space)
                .into_iter()
                .chain([h::ColorChannel::Alpha])
            {
                panel = panel.child(
                    gpui::div().px(px(4.)).child(
                        h::ColorSlider::new(
                            el_id(format!("{key}-{}", channel.label())),
                            color,
                            channel,
                        )
                        .aria_label(channel.label())
                        .length(px(224.))
                        .color_space(space)
                        .on_change(cx.listener(change)),
                    ),
                );
            }
        }
    }
    let picker = h::ColorPicker::new(key, color)
        .label(if presets {
            "Brand Color"
        } else {
            "Pick a color"
        })
        .popover_child(panel);
    if controlled {
        gpui::div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(16.))
            .max_w_full()
            .child(picker)
            .child(
                h::a11y::styled_text(
                    "cp-selection",
                    format!("Selected: {}", color.to_hex()),
                    cx,
                    |text| {
                        text.with_highlights([(
                            10..10 + color.to_hex().len(),
                            gpui::HighlightStyle {
                                font_weight: Some(gpui::FontWeight::MEDIUM),
                                ..Default::default()
                            },
                        )])
                    },
                )
                .w(px(240.))
                .max_w_full()
                .text_color(cx.colors().muted)
                .text_size(px(14.))
                .line_height(px(20.)),
            )
            .into_any_element()
    } else {
        picker.into_any_element()
    }
}
impl Gallery {
    pub(crate) fn hex_demo(
        &mut self,
        id: &'static str,
        seed: &'static str,
        name: &'static str,
        label: &'static str,
        cx: &mut gpui::App,
    ) -> h::ColorField {
        let initial = h::PickerColor::from_hex(seed);
        h::ColorField::new(id, initial)
            .default_value(initial)
            .state(self.demo_text(id, seed, cx))
            .name(name)
            .label(label)
            .show_swatch(false)
            .full_width(true)
    }

    pub(crate) fn channel_fields(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let value = self.channel_color;
        let mut fields = gpui::div().flex().gap(px(16.));
        for (id, name, label, channel) in [
            ("cf-ch-hue", "hue", "Hue", h::ColorChannel::Hue),
            (
                "cf-ch-sat",
                "saturation",
                "Saturation",
                h::ColorChannel::Saturation,
            ),
            (
                "cf-ch-light",
                "lightness",
                "Lightness",
                h::ColorChannel::Lightness,
            ),
        ] {
            let number = value.map_or_else(String::new, |v| {
                let n = v.channel_in(channel, h::ColorSpace::Hsl);
                if channel == h::ColorChannel::Hue {
                    format!("{}°", n.round())
                } else {
                    format!("{}%", (n * 100.).round())
                }
            });
            let field = h::ColorField::new(id, value)
                .state(self.demo_text(id, &number, cx))
                .name(name)
                .label(label)
                .show_swatch(false)
                .color_space(h::ColorSpace::Hsl)
                .channel(channel)
                .full_width(true)
                .on_change(
                    cx.listener(|gallery, next: &Option<h::PickerColor>, _, cx| {
                        gallery.channel_color = *next;
                        cx.notify();
                    }),
                );
            fields = fields.child(color_stack(100.).child(field));
        }
        let current = value.map_or_else(|| "(empty)".into(), |c| c.to_hex());
        gpui::div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(muted_para("Edit individual HSL channels:", cx))
            .child(fields)
            .child(
                gpui::div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .children(value.map(h::ColorSwatch::new))
                    .child(format!("Current: {current}")),
            )
            .into_any_element()
    }

    pub(crate) fn controlled_hex(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let state = self.demo_text("cf-ctl", "#0485F7", cx);
        let value = h::PickerColor::from_hex(state.read(cx).value());
        let current = value.map_or_else(|| "(empty)".into(), |c| c.to_hex());
        let buttons = [
            ("Set Red", "#EF4444"),
            ("Set Green", "#10B981"),
            ("Clear", ""),
        ]
        .into_iter()
        .map(|(label, hex)| {
            let state = state.clone();
            h::Button::new(format!("cf-set-{label}"))
                .label(label)
                .variant(Variant::Tertiary)
                .on_press(cx.listener(move |_, _, _, cx| {
                    state.update(cx, |input, cx| {
                        input.set_value(hex);
                        cx.notify();
                    });
                    cx.notify();
                }))
        });
        gpui::div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                color_stack(280.).child(
                    color_preview("cf-ctl", value)
                        .state(state.clone())
                        .name("color")
                        .full_width(true)
                        .label("Color")
                        .description(format!("Current value: {current}"))
                        .on_change(cx.listener(|_, _: &Option<h::PickerColor>, _, cx| cx.notify())),
                ),
            )
            .child(gpui::div().flex().gap(px(8.)).children(buttons))
            .into_any_element()
    }

    // Colors
    // -----------------------------------------------------------------------

    pub fn page_color_area(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let value = self.picker_color;
        component_doc_page!(
            "Color Area",
            crate::pages::Page::ColorArea.description(),
            crate::pages::Page::ColorArea.import_line(),
            vec![
                // v3: `<ColorArea defaultValue="rgb(116, 52, 255)" />`.
                (
                    "Usage",
                    specimen_body(
                        "ca-main",
                        col(vec![h::ColorArea::new(
                            "ca-usage",
                            h::PickerColor::from_hex("#7434FF").unwrap_or_default(),
                        )
                        .color_space(h::ColorSpace::Rgb)
                        .default_value(h::PickerColor::from_hex("#7434FF").unwrap_or_default())
                        .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "With Dots",
                    specimen_body(
                        "ca-dots",
                        col(vec![h::ColorArea::new(
                            "ca-dots",
                            h::PickerColor::hsb(200., 1., 1.)
                        )
                        .default_value(h::PickerColor::hsb(200., 1., 1.))
                        .color_space(h::ColorSpace::Hsl)
                        .x_channel(h::ColorChannel::Hue)
                        .y_channel(h::ColorChannel::Saturation)
                        .show_dots(true)
                        .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Color Space & Channels",
                    specimen_body(
                        "ca-color-channels",
                        {
                            let (space, x, y) = self.area_axes;
                            let color = self.area_color;
                            let spaces =
                                [h::ColorSpace::Rgb, h::ColorSpace::Hsl, h::ColorSpace::Hsb];
                            let channels = match space {
                                h::ColorSpace::Rgb => [
                                    h::ColorChannel::Red,
                                    h::ColorChannel::Green,
                                    h::ColorChannel::Blue,
                                ],
                                h::ColorSpace::Hsl => [
                                    h::ColorChannel::Hue,
                                    h::ColorChannel::Saturation,
                                    h::ColorChannel::Lightness,
                                ],
                                h::ColorSpace::Hsb => [
                                    h::ColorChannel::Hue,
                                    h::ColorChannel::Saturation,
                                    h::ColorChannel::Brightness,
                                ],
                            };
                            let [a, b, c] = channels.map(|ch| color.channel_in(ch, space));
                            let readout = match space {
                                h::ColorSpace::Rgb => format!("rgb({a:.0}, {b:.0}, {c:.0})"),
                                h::ColorSpace::Hsl => {
                                    format!("hsl({a:.0}, {:.0}%, {:.0}%)", b * 100., c * 100.)
                                }
                                h::ColorSpace::Hsb => {
                                    format!("hsb({a:.0}, {:.0}%, {:.0}%)", b * 100., c * 100.)
                                }
                            };
                            gpui::div().flex().flex_col().items_center().max_w_full().gap(px(24.))
                            .child(gpui::div().flex().flex_wrap().justify_center().gap(px(16.)).max_w_full()
                                .child(gpui::div().w(px(128.)).child(h::Select::new("ca-space",
                                    spaces.iter().map(|s| h::PickerItem::new(s.label(), s.label())).collect())
                                    .full_width(true).label("Color Space").value(Some(space.label().into()))
                                    .on_change(cx.listener(move |this, key: &Option<SharedString>, _, cx| {
                                        if let Some(next) = spaces.into_iter().find(|s| Some(s.label()) == key.as_deref()) {
                                            let (horizontal, vertical) = next.area_channels();
                                            // The RGB demo explicitly starts with blue on X.
                                            this.area_axes = (next, if next == h::ColorSpace::Rgb { h::ColorChannel::Blue } else { horizontal }, vertical);
                                            cx.notify();
                                        }
                                    }))))
                                .children([("ca-x", "X Axis", x, y), ("ca-y", "Y Axis", y, x)].map(|(id, label, current, other)| {
                                    let options = channels.iter().filter(|ch| **ch != other)
                                        .map(|ch| h::PickerItem::new(ch.label(), ch.label())).collect();
                                    gpui::div().w(px(144.)).child(h::Select::new(id, options)
                                        .full_width(true).label(label).value(Some(current.label().into()))
                                        .on_change(cx.listener(move |this, key: &Option<SharedString>, _, cx| {
                                            if let Some(next) = channels.into_iter().find(|ch| Some(ch.label()) == key.as_deref()) {
                                                let (active, horizontal, vertical) = &mut this.area_axes;
                                                if *active != space { return; }
                                                if id == "ca-x" && next != *vertical {
                                                    *horizontal = next;
                                                } else if id == "ca-y" && next != *horizontal {
                                                    *vertical = next;
                                                }
                                                cx.notify();
                                            }
                                        })))
                                })))
                            .child(h::ColorArea::new("ca-plane", color)
                                .color_space(space).x_channel(x).y_channel(y)
                                .on_change(cx.listener(|this, next: &h::PickerColor, _, cx| {
                                    this.area_color = *next;
                                    cx.notify();
                                })))
                            .child(gpui::div().flex().items_center().gap(px(12.))
                                .child(gpui::div().size(px(32.)).rounded(px(6.)).border_1()
                                    .border_color(cx.colors().default.color).bg(color.to_hsla()))
                                .child(gpui::div().font_family(crate::app::MONO_FONT).text_size(px(14.)).line_height(px(20.))
                                    .px(px(8.)).py(px(4.)).rounded(px(4.)).bg(cx.colors().default.color.opacity(0.5))
                                    .child(readout)))
                            .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "Disabled",
                    "The disabled gradient fades as one surface, including its neutral edge.",
                    specimen_body(
                        "ca-disabled",
                        col(vec![h::ColorArea::new(
                            "ca-disabled",
                            h::PickerColor::hsb(200., 1., 1.)
                        )
                        .default_value(h::PickerColor::hsb(200., 1., 1.))
                        .color_space(h::ColorSpace::Hsl)
                        .x_channel(h::ColorChannel::Hue)
                        .y_channel(h::ColorChannel::Saturation)
                        .is_disabled(true)
                        .into_any_element()]),
                        cx
                    ),
                ),
                ("Controlled", {
                    let color = h::PickerColor::from_hex(&self.demo_text_value("ca-controlled"))
                        .unwrap_or_else(|| h::PickerColor::from_hex("#9B80FF").unwrap_or_default());
                    specimen_body(
                        "ca-controlled",
                        gpui::div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(16.))
                            .w(px(300.))
                            .child(
                                h::ColorArea::new("ca-controlled", color)
                                    .color_space(h::ColorSpace::Rgb)
                                    .on_change(cx.listener(|this, c: &h::PickerColor, _, cx| {
                                        this.set_demo_text_value("ca-controlled", c.to_hex());
                                        cx.notify();
                                    })),
                            )
                            .child(row(vec![
                                h::ColorSwatch::new(color).into_any_element(),
                                para(&format!("Current color: {}", color.to_hex()), cx),
                            ]))
                            .into_any_element(),
                        cx,
                    )
                },),
                (
                    "Render Function",
                    specimen_body(
                        "ca-render",
                        col(vec![h::ColorArea::new(
                            "ca-render-state",
                            h::PickerColor::from_hex("#7434FF").unwrap_or_default()
                        )
                        .color_space(h::ColorSpace::Rgb)
                        .default_value(h::PickerColor::from_hex("#7434FF").unwrap_or_default())
                        .thumb(|state| {
                            gpui::div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    gpui::div()
                                        .size(px(if state.is_dragging { 6. } else { 4. }))
                                        .rounded_full()
                                        .bg(if state.is_hovered {
                                            gpui::black()
                                        } else {
                                            gpui::white()
                                        }),
                                )
                                .into_any_element()
                        })
                        .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Saturation & brightness",
                    specimen_body(
                        "ca-saturation-brightness",
                        col(vec![
                            h::ColorArea::new("ca-main", value)
                                .on_change(cx.listener(|this, c: &h::PickerColor, _, cx| {
                                    this.picker_color = *c;
                                    cx.notify();
                                }))
                                .into_any_element(),
                            para(&format!("Value: {}", value.to_hex()), cx),
                        ]),
                        cx
                    ),
                ),
            ],
            cx,
        )
    }

    pub fn page_color_field(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let value = self.picker_color;
        // v3's Usage binds `#0485F7`; the shared `picker_color` swatch stays
        // on its own seed for the other colour demos.
        let usage_value = h::PickerColor::from_hex("#0485F7").unwrap_or_default();
        component_doc_page!(
            "Color Field",
            crate::pages::Page::ColorField.description(),
            crate::pages::Page::ColorField.import_line(),
            vec![
                // v3: `w-[280px]`, `name="color"`, an xs `ColorSwatch`
                // prefix (built into the field) and `#0485F7`.
                (
                    "Usage",
                    specimen_body("cf-main", col(vec![gpui::div()
                        .w(px(280.))
                        .child(
                            h::ColorField::new("cf-usage", usage_value)
                                .state(self.demo_text("cf-usage", "#0485F7", cx))
                                .default_value(usage_value)
                                .name("color")
                                .label("Color")
                                .full_width(true)
                                .into_any_element(),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Variants",
                    specimen_body("cf-variants", color_stack(280.)
                        .child(self.hex_demo("cf-v-primary", "#0485F7", "primary-color", "Primary variant", cx))
                        .child(self.hex_demo("cf-v-secondary", "#F43F5E", "secondary-color", "Secondary variant", cx)
                            .variant(FieldVariant::Secondary)).into_any_element(), cx),
                ),
                (
                    "On Surface",
                    specimen_body("cf-surface", color_stack(320.).child(h::Surface::new()
                        .padding(px(16.))
                        .child(self.hex_demo("cf-surface", "#3B82F6", "color", "Theme Color", cx)
                            .description("Select your theme color")
                            .variant(FieldVariant::Secondary))).into_any_element(), cx),
                ),
                (
                    "With Description",
                    specimen_body("cf-description", color_stack(280.)
                        .child(self.hex_demo("cf-desc", "#3B82F6", "color", "Primary Color", cx)
                            .description("Enter your brand's primary color"))
                        .child(self.hex_demo("cf-accent", "#F59E0B", "accent-color", "Accent Color", cx)
                            .description("Used for highlights and CTAs")).into_any_element(), cx),
                ),
                (
                    "Required Field",
                    specimen_body("cf-required", color_stack(280.)
                        .child(self.hex_demo("cf-req", "", "color", "Brand Color", cx)
                            .placeholder("#000000").is_required(true))
                        .child(self.hex_demo("cf-theme", "", "theme-color", "Theme Color", cx)
                            .placeholder("#000000").is_required(true).description("Required field")).into_any_element(), cx),
                ),
                (
                    "Disabled State",
                    specimen_body("cf-disabled", color_stack(280.)
                        .child(self.hex_demo("cf-dis", "#0485F7", "color", "Color", cx)
                            .is_disabled(true).description("This color field is disabled"))
                        .child(self.hex_demo("cf-dis-empty", "", "color-empty", "Color", cx)
                            .placeholder("#000000").is_disabled(true)
                            .description("This color field is disabled")).into_any_element(), cx),
                ),
                (
                    "Full Width",
                    color_stack(400.)
                        .child(self.hex_demo("cf-full", "#10B981", "color", "Brand Color", cx))
                        .child(self.hex_demo("cf-full-display", "#8B5CF6", "color-with-suffix", "Theme Color", cx))
                        .into_any_element(),
                ),
                (
                    "Validation",
                    specimen_body("cf-validation", color_stack(280.)
                        .child(self.hex_demo("cf-invalid", "", "color", "Color", cx)
                            .placeholder("#000000").is_required(true).is_invalid(true)
                            .validation_errors(["Please enter a valid hex color"]))
                        .child(self.hex_demo("cf-invalid-bg", "not-a-color", "invalid-color", "Background Color", cx)
                            .is_invalid(true).validation_errors(["Invalid color format. Use hex (e.g., #FF5733)"]))
                        .into_any_element(), cx),
                ),
                (
                    "Channel Editing",
                    specimen_body("cf-channel-editing", self.channel_fields(cx), cx),
                ),
                (
                    "Controlled",
                    specimen_body("cf-controlled", self.controlled_hex(cx), cx),
                ),
                (
                    "Form Example",
                    specimen_body("cf-form", color_stack(280.).child({
                        let state = self.demo_text("cf-form", "", cx);
                        let parsed = h::PickerColor::from_hex(state.read(cx).value());
                        let form = h::Form::new().field(h::FormField::text(state.clone()).name("brand-color"))
                            .on_submit(cx.listener(submit_brand_color));
                        let submit = form.submit_handler();
                        form.child(color_preview("cf-form", parsed)
                            .state(state).full_width(true).label("Brand Color")
                            .name("brand-color").placeholder("#000000")
                            .description("Choose your brand's primary color")
                            .is_required(true)
                            .on_change(cx.listener(|_, _: &Option<h::PickerColor>, _, cx| cx.notify())))
                            .child(pending_submit("cf-form-submit", "Save Color", "Saving...", self.color_submission.is_some(), cx)
                                .is_disabled(parsed.is_none()).on_press(move |_, w, cx| submit(w,cx)))
                    }).into_any_element(), cx),
                ),
                (
                    "Render Function",
                    specimen_body("cf-render", color_stack(280.).child({
                        let state = self.demo_text("cf-render", "#0485F7", cx);
                        h::ColorField::new("cf-render-root", usage_value)
                            .state(state.clone())
                            .content(move |field| {
                                h::ColorField::new("cf-render-input", usage_value)
                                    .default_value(usage_value)
                                    .state(state.clone()).full_width(true).name("color").label("Color")
                                    .is_disabled(field.is_disabled)
                                    .is_invalid(field.is_invalid)
                                    .is_read_only(field.is_read_only)
                                    .is_required(field.is_required)
                                    .into_any_element()
                            })
                    }).into_any_element(), cx),
                ),
                (
                    "Empty Value",
                    "ColorField accepts an explicit null value. The empty field keeps its label and placeholder, omits the swatch, and can be filled later.",
                    specimen_body("cf-empty", field_col(vec![h::ColorField::new("cf-empty", None::<h::PickerColor>)
                        .default_value(None::<h::PickerColor>)
                        .state(self.demo_text("cf-empty", "", cx))
                        .label("Brand color")
                        .placeholder("#000000")
                        .is_required(true)
                        .into_any_element()]), cx),
                ),
                (
                    "Box Customisation",
                    "`height`, `padding_x` and `is_bare` cover both paths: the editable field here, and the static display box. The bare specimen is the editable path.",
                    specimen_body("cf-box", field_col(vec![h::ColorField::new("cf-custom-box", value)
                        .state(self.demo_text("cf-custom-box", "#0085F5", cx))
                        .label("Compact editable")
                        .height(px(28.))
                        .padding_x(px(8.))
                        .is_bare(true)
                        .font_family(crate::app::MONO_FONT)
                        .into_any_element()]), cx),
                ),
                (
                    "Root Styling",
                    "`sx` refines the field's root, the column holding the label, the box and the description, on the editable and the static path alike; the box keeps its own chrome.",
                    specimen_body("cf-root-styling", field_col(vec![
                        h::ColorField::new("cf-sx-editable", value)
                            .state(self.demo_text("cf-sx-editable", "#0085F5", cx))
                            .label("Editable")
                            .description("Padded, tinted column")
                            .sx(|s| s.p(px(8.)).rounded(px(12.)).bg(gpui::hsla(0.58, 0.9, 0.5, 0.08)))
                            .into_any_element(),
                        h::ColorField::new("cf-sx-static", value)
                            .label("Static")
                            .description("Same slot, display-only box")
                            .sx(|s| s.p(px(8.)).rounded(px(12.)).bg(gpui::hsla(0.58, 0.9, 0.5, 0.08)))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Hex value",
                    specimen_body("cf-hex", field_col(vec![h::ColorField::new("cf-hex", value)
                        .state(self.demo_text("cf-hex", "#0085F5", cx))
                        .label("Brand color")
                        .description("Type a hex value such as #0085F5.")
                        .placeholder(value.to_hex())
                        .on_change(cx.listener(|this, parsed: &Option<h::PickerColor>, _, cx| {
                            // Unparseable text reports None; the swatch
                            // holds its last good colour.
                            if let Some(c) = parsed {
                                this.picker_color = *c;
                            }
                            cx.notify();
                        },))
                        .into_any_element()]), cx),
                ),
                (
                    "Blur Behaviour",
                    "React Aria commits a colour field on blur: when focus leaves, text that does not parse to a colour restores the last committed value, valid text is left alone, and an emptied field stays empty. `on_blur` hooks the focus loss itself and fires ahead of that revert.",
                    specimen_body("cf-blur", field_col(vec![{
                        let blurs = self.demo_text("cf-blur-log", "not blurred yet", cx);
                        h::ColorField::new("cf-blur", value)
                            .state(self.demo_text("cf-blur", "#0085F5", cx))
                            .default_value(value)
                            .label("Color")
                            .on_blur(move |_, cx| {
                                blurs.update(cx, |state, cx| {
                                    state.set_value("blur: focus left the field");
                                    cx.notify();
                                });
                            })
                            .into_any_element()
                    },
                    h::Input::new(self.demo_text("cf-blur-log", "not blurred yet", cx)).aria_label("Blur log")
                        .is_read_only(true)
                        .into_any_element()]), cx),
                ),
                (
                    "Read-only display",
                    specimen_body("cf-readonly", field_col(vec![h::ColorField::new("cf-display", value)
                        .label("Current value")
                        .description("Without a text state the field is a display.")
                        .into_any_element()]), cx),
                ),
                (
                    "Single channel",
                    specimen_body("cf-single-channel", row(vec![
                        h::ColorField::new("cf-hue", value)
                            .channel(h::ColorChannel::Hue)
                            .label("Hue")
                            .into_any_element(),
                        h::ColorField::new("cf-red", value)
                            .channel(h::ColorChannel::Red)
                            .label("Red")
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius(px)` replaces the field's default corner.",
                    specimen_body("cf-styling", field_col(vec![h::ColorField::new("cf-styling", value)
                        .state(self.demo_text("cf-styling", "#0085F5", cx))
                        .default_value(value)
                        .label("Color")
                        .radius(px(4.))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_color_picker(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let value = self.picker_color;
        component_doc_page!(
            "Color Picker",
            crate::pages::Page::ColorPicker.description(),
            crate::pages::Page::ColorPicker.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body("cp-main", picker_example(self, "cp-main", cx), cx),
                ),
                (
                    "Controlled",
                    specimen_body("cp-controlled", picker_example(self, "cp-controlled", cx), cx),
                ),
                (
                    "With Swatches",
                    specimen_body("cp-swatches", picker_example(self, "cp-swatches", cx), cx),
                ),
                (
                    "With Fields",
                    specimen_body("cp-fields", picker_example(self, "cp-fields", cx), cx),
                ),
                (
                    "With Sliders",
                    specimen_body("cp-sliders", picker_example(self, "cp-sliders", cx), cx),
                ),
                (
                    "Open / Placement",
                    "A controlled-open picker exercises the initial overlay mount and placement resolver when overlays are seeded open or when the trigger is pressed.",
                    {
                        let open = self.demo_overlay("cp-open");
                        specimen_body("cp-open", col(vec![h::ColorPicker::new("cp-open", value)
                            .default_value(value)
                            .is_open(open)
                            .placement(h::Placement::BottomStart)
                            .label("Accent")
                            .font_family(crate::app::MONO_FONT)
                            .show_alpha(true)
                            .on_open_change(cx.listener(|this, next: &bool, _, cx| {
                                this.set_demo_flag("cp-open", *next);
                                cx.notify();
                            }))
                            .into_any_element()]), cx)
                    },
                ),
            ],
            cx,
        )
    }

    pub fn page_color_slider(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let value = self.picker_color;
        let channels = [
            h::ColorChannel::Hue,
            h::ColorChannel::Saturation,
            h::ColorChannel::Brightness,
            h::ColorChannel::Alpha,
        ];
        component_doc_page!(
            "Color Slider",
            crate::pages::Page::ColorSlider.description(),
            crate::pages::Page::ColorSlider.import_line(),
            vec![
                // v3's Usage is uncontrolled `defaultValue="hsl(0, 100%,
                // 50%)"` — pure red — with the Hue label and output;
                // "Controlled" is its own example further down.
                (
                    "Usage",
                    // v3's `w-full max-w-xs` resolves to the 320px cap here.
                    specimen_body(
                        "cs-main",
                        col(vec![h::ColorSlider::new(
                            "cs-usage",
                            h::PickerColor::from_hex("#FF0000").unwrap_or_default(),
                            h::ColorChannel::Hue,
                        )
                        .default_value(h::PickerColor::from_hex("#FF0000").unwrap_or_default())
                        .length(px(320.))
                        .into_any_element()]),
                        cx
                    ),
                ),
                (
                    "Disabled",
                    specimen_body(
                        "cs-disabled",
                        {
                            let color = h::PickerColor::hsb(200., 1., 1.);
                            h::ColorSlider::new("cs-disabled", color, h::ColorChannel::Hue)
                                .default_value(color)
                                .length(px(320.))
                                .is_disabled(true)
                                .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "Vertical",
                    specimen_body(
                        "cs-vertical",
                        {
                            let red = h::PickerColor::hsb(0., 1., 1.);
                            gpui::div()
                                .flex()
                                .gap(px(16.))
                                .children(
                                    [
                                        h::ColorChannel::Hue,
                                        h::ColorChannel::Saturation,
                                        h::ColorChannel::Lightness,
                                    ]
                                    .into_iter()
                                    .map(|channel| {
                                        h::ColorSlider::new(
                                            el_id(format!("cs-vertical-{channel:?}")),
                                            red,
                                            channel,
                                        )
                                        .default_value(red)
                                        .color_space(h::ColorSpace::Hsl)
                                        .orientation(Orientation::Vertical)
                                        .show_label(false)
                                        .aria_label(channel.localized_label(cx))
                                        .length(px(192.))
                                    }),
                                )
                                .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "Controlled",
                    specimen_body(
                        "cs-controlled",
                        {
                            let color = self.slider_hue;
                            let space = h::ColorSpace::Hsl;
                            let channels = [
                                h::ColorChannel::Hue,
                                h::ColorChannel::Saturation,
                                h::ColorChannel::Lightness,
                            ];
                            let [a, b, c] = channels.map(|ch| color.channel_in(ch, space));
                            let readout =
                                format!("hsl({a:.0}, {:.0}%, {:.0}%)", b * 100., c * 100.);
                            gpui::div()
                                .w(px(320.))
                                .max_w_full()
                                .flex()
                                .flex_col()
                                .gap(px(16.))
                                .child(
                                    h::ColorSlider::new(
                                        "cs-controlled",
                                        color,
                                        h::ColorChannel::Hue,
                                    )
                                    .length(px(320.))
                                    .color_space(space)
                                    .on_change(cx.listener(
                                        |this, next: &h::PickerColor, _, cx| {
                                            this.slider_hue = *next;
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    gpui::div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(h::ColorSwatch::new(color).size(SizeXl::Sm))
                                        .child(
                                            gpui::div()
                                                .flex()
                                                .flex_wrap()
                                                .text_color(cx.colors().muted)
                                                .text_size(px(14.))
                                                .line_height(px(20.))
                                                .child("Current color: ")
                                                .child(
                                                    gpui::div()
                                                        .font_family(crate::app::MONO_FONT)
                                                        .child(readout),
                                                ),
                                        ),
                                )
                                .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "HSL Channels",
                    specimen_body(
                        "cs-hsl",
                        {
                            let color = self.slider_hsl;
                            let space = h::ColorSpace::Hsl;
                            let channels = [
                                h::ColorChannel::Hue,
                                h::ColorChannel::Saturation,
                                h::ColorChannel::Lightness,
                            ];
                            let [a, b, c] = channels.map(|ch| color.channel_in(ch, space));
                            let readout =
                                format!("hsl({a:.0}, {:.0}%, {:.0}%)", b * 100., c * 100.);
                            gpui::div()
                                .w(px(320.))
                                .max_w_full()
                                .flex()
                                .flex_col()
                                .gap(px(16.))
                                .children(channels.into_iter().map(|ch| {
                                    h::ColorSlider::new(el_id(format!("cs-hsl-{ch:?}")), color, ch)
                                        .length(px(320.))
                                        .color_space(space)
                                        .show_label(true)
                                        .on_change(cx.listener(
                                            |this, next: &h::PickerColor, _, cx| {
                                                this.slider_hsl = *next;
                                                cx.notify();
                                            },
                                        ))
                                }))
                                .child(
                                    gpui::div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(h::ColorSwatch::new(color).size(SizeXl::Sm))
                                        .child(
                                            gpui::div()
                                                .flex()
                                                .flex_wrap()
                                                .text_color(cx.colors().muted)
                                                .text_size(px(14.))
                                                .line_height(px(20.))
                                                .child("Current color: ")
                                                .child(
                                                    gpui::div()
                                                        .font_family(crate::app::MONO_FONT)
                                                        .child(readout),
                                                ),
                                        ),
                                )
                                .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "Alpha Channel",
                    specimen_body(
                        "cs-alpha",
                        {
                            let color = h::PickerColor::hsb(0., 1., 1.).with_alpha(0.5);
                            h::ColorSlider::new("cs-alpha", color, h::ColorChannel::Alpha)
                                .default_value(color)
                                .show_label(true)
                                .length(px(320.))
                                .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "RGB Channels",
                    specimen_body(
                        "cs-rgb",
                        {
                            let color = self.slider_rgb;
                            let space = h::ColorSpace::Rgb;
                            let channels = [
                                h::ColorChannel::Red,
                                h::ColorChannel::Green,
                                h::ColorChannel::Blue,
                            ];
                            let [a, b, c] = channels.map(|ch| color.channel_in(ch, space));
                            let readout = format!("rgb({a:.0}, {b:.0}, {c:.0})");
                            gpui::div()
                                .w(px(320.))
                                .max_w_full()
                                .flex()
                                .flex_col()
                                .gap(px(16.))
                                .children(channels.into_iter().map(|ch| {
                                    h::ColorSlider::new(el_id(format!("cs-rgb-{ch:?}")), color, ch)
                                        .length(px(320.))
                                        .color_space(space)
                                        .show_label(true)
                                        .on_change(cx.listener(
                                            |this, next: &h::PickerColor, _, cx| {
                                                this.slider_rgb = *next;
                                                cx.notify();
                                            },
                                        ))
                                }))
                                .child(
                                    gpui::div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(h::ColorSwatch::new(color).size(SizeXl::Sm))
                                        .child(
                                            gpui::div()
                                                .flex()
                                                .flex_wrap()
                                                .text_color(cx.colors().muted)
                                                .text_size(px(14.))
                                                .line_height(px(20.))
                                                .child("Current color: ")
                                                .child(
                                                    gpui::div()
                                                        .font_family(crate::app::MONO_FONT)
                                                        .child(readout),
                                                ),
                                        ),
                                )
                                .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "Render Function",
                    specimen_body(
                        "cs-render",
                        {
                            let red = h::PickerColor::hsb(0., 1., 1.);
                            h::ColorSlider::new("cs-render-state", red, h::ColorChannel::Hue)
                                .default_value(red)
                                .length(px(320.))
                                .thumb(|state| {
                                    gpui::div()
                                        .flex()
                                        .size_full()
                                        .items_center()
                                        .justify_center()
                                        .when(state.is_dragging, |thumb| {
                                            thumb.child(
                                                gpui::div()
                                                    .size(px(6.))
                                                    .rounded_full()
                                                    .bg(gpui::white()),
                                            )
                                        })
                                        .into_any_element()
                                })
                                .into_any_element()
                        },
                        cx
                    ),
                ),
                (
                    "Channels",
                    specimen_body(
                        "cs-channels",
                        col(channels
                            .iter()
                            .map(|ch| {
                                h::ColorSlider::new(el_id(format!("cs-{ch:?}")), value, *ch)
                                .on_change(cx.listener(
                                    |this, c: &h::PickerColor, _, cx| {
                                        this.picker_color = *c;
                                        cx.notify();
                                    },
                                ))
                                // `ColorSlider.Output`'s render function is
                                // handed the colour: a swatch beside the value.
                                .output(|color, text| {
                                    gpui::div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .child(
                                            gpui::div()
                                                .size(px(10.))
                                                .rounded_full()
                                                .bg(color.to_hsla()),
                                        )
                                        .child(text.to_owned())
                                        .into_any_element()
                                })
                            })
                            .els()),
                        cx
                    ),
                ),
            ],
            cx,
        )
    }

    pub fn page_color_swatch(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Color Swatch",
            crate::pages::Page::ColorSwatch.description(),
            crate::pages::Page::ColorSwatch.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body(
                        "csw-main",
                        row([
                            ("#0485F7", "Blue"),
                            ("#EF4444", "Red"),
                            ("#F59E0B", "Amber"),
                            ("#10B981", "Green"),
                            ("#D946EF", "Fuchsia")
                        ]
                        .into_iter()
                        .map(|(hex, name)| h::ColorSwatch::new(
                            h::PickerColor::from_hex(hex).unwrap_or_default()
                        )
                        .id(el_id(format!("csw-{name}")))
                        .aria_label(name)
                        .into_any_element())
                        .collect()),
                        cx
                    ),
                ),
                (
                    "Sizes",
                    specimen_body(
                        "csw-sizes",
                        row(SizeXl::ALL
                            .into_iter()
                            .zip(["#0485F7", "#EF4444", "#F59E0B", "#10B981", "#D946EF"])
                            .map(|(size, hex)| h::ColorSwatch::new(
                                h::PickerColor::from_hex(hex).unwrap_or_default()
                            )
                            .id(el_id(format!("csw-size-{}", size.label())))
                            .size(size)
                            .into_any_element())
                            .collect()),
                        cx
                    ),
                ),
                (
                    "Shapes",
                    specimen_body(
                        "csw-shapes",
                        row(h::SwatchShape::ALL
                            .into_iter()
                            .map(|shape| h::ColorSwatch::new(
                                h::PickerColor::from_hex("#0485F7").unwrap_or_default()
                            )
                            .id(el_id(format!("csw-shape-{}", shape.label())))
                            .shape(shape)
                            .into_any_element())
                            .collect()),
                        cx
                    ),
                ),
                (
                    "Transparency",
                    specimen_body(
                        "csw-transparency",
                        row([100_u8, 75, 50, 25, 0]
                            .into_iter()
                            .map(|opacity| h::ColorSwatch::new(
                                h::PickerColor::from_hex("#0485F7")
                                    .unwrap_or_default()
                                    .with_alpha(f32::from(opacity) / 100.)
                            )
                            .id(el_id(format!("csw-opacity-{opacity}")))
                            .aria_label(format!("{opacity}% opacity"))
                            .into_any_element())
                            .collect()),
                        cx
                    ),
                ),
                (
                    "Accessibility",
                    specimen_body(
                        "csw-accessibility",
                        row([
                            ("#0485F7", "Ocean Blue", "Primary brand color"),
                            ("#EF4444", "Coral Red", "Error state color"),
                            ("#F59E0B", "Sunset Orange", "Warning color"),
                        ]
                        .into_iter()
                        .map(|(hex, name, purpose)| h::ColorSwatch::new(
                            h::PickerColor::from_hex(hex).unwrap_or_default()
                        )
                        .id(el_id(format!("csw-accessible-{hex}")))
                        .color_name(name)
                        .aria_label(purpose)
                        .into_any_element())
                        .collect()),
                        cx
                    ),
                ),
                (
                    "Palette",
                    specimen_body(
                        "csw-palette",
                        row(palette()
                            .into_iter()
                            .map(|c| h::ColorSwatch::new(c).size(SizeXl::Lg))
                            .els()),
                        cx
                    ),
                ),
                (
                    "Alpha",
                    specimen_body(
                        "csw-alpha",
                        row(vec![
                            h::ColorSwatch::new(self.picker_color.with_alpha(1.0))
                                .size(SizeXl::Lg)
                                .into_any_element(),
                            h::ColorSwatch::new(self.picker_color.with_alpha(0.5))
                                .size(SizeXl::Lg)
                                .into_any_element(),
                            h::ColorSwatch::new(self.picker_color.with_alpha(0.15))
                                .size(SizeXl::Lg)
                                .into_any_element(),
                        ]),
                        cx
                    ),
                ),
            ],
            cx,
        )
    }

    pub fn page_color_swatch_picker(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let selected = self.swatch_selected;
        let controlled = h::PickerColor::from_hex(&self.demo_text_value("csp-controlled"))
            .unwrap_or_else(|| h::PickerColor::from_hex("#F43F5E").unwrap_or_default());
        let swatches = || {
            [
                "#F43F5E", "#D946EF", "#8B5CF6", "#3B82F6", "#06B6D4", "#10B981", "#84CC16",
            ]
            .into_iter()
            .filter_map(h::PickerColor::from_hex)
            .collect::<Vec<_>>()
        };
        let muted = cx.colors().muted;
        component_doc_page!(
            "Color Swatch Picker",
            crate::pages::Page::ColorSwatchPicker.description(),
            crate::pages::Page::ColorSwatchPicker.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body("csp-main", col(vec![
                        h::ColorSwatchPicker::new("csp-main", swatches()).aria_label("Colors").into_any_element(),
                    ]), cx),
                ),
                (
                    "Variants",
                    specimen_body("csp-variants", gpui::div().flex().flex_col().max_w_full().gap(px(24.))
                        .children([
                            ("csp-circle", "Circle (default)", h::SwatchShape::Circle),
                            ("csp-sq", "Square", h::SwatchShape::Square),
                        ].map(|(id, title, shape)| gpui::div().flex().flex_col().gap(px(8.))
                            .child(gpui::div().text_size(px(14.)).line_height(px(20.)).text_color(muted).child(title))
                            .child(h::ColorSwatchPicker::new(id, swatches()).aria_label(title).shape(shape))))
                        .into_any_element(), cx),
                ),
                (
                    "Sizes",
                    specimen_body("csp-sizes", gpui::div().flex().flex_col().max_w_full().gap(px(24.))
                        .children(SizeXl::ALL.map(|sz| {
                            let name = sz.label().to_ascii_lowercase();
                            gpui::div().flex().items_center().gap(px(16.))
                                .child(gpui::div().w(px(32.)).flex_none().text_size(px(14.)).line_height(px(20.))
                                    .text_color(muted).child(name))
                                .child(h::ColorSwatchPicker::new(el_id(format!("csp-{sz:?}")), swatches()).aria_label(format!("{} colors", sz.label())).size(sz))
                        })).into_any_element(), cx),
                ),
                (
                    "Disabled",
                    specimen_body("csp-disabled", col(vec![h::ColorSwatchPicker::new("csp-disabled", swatches())
                        .aria_label("Colors")
                        .is_disabled(true)
                        .into_any_element()]), cx),
                ),
                (
                    "Stack Layout",
                    specimen_body("csp-stack", col(vec![h::ColorSwatchPicker::new("csp-stack", swatches())
                        .aria_label("Colors")
                        .layout(h::SwatchLayout::Stack)
                        .into_any_element()]), cx),
                ),
                (
                    "Default Value",
                    specimen_body("csp-default", col(vec![h::ColorSwatchPicker::new("csp-default", swatches())
                        .aria_label("Colors")
                        .default_value(swatches()[2])
                        .into_any_element()]), cx),
                ),
                (
                    "Controlled",
                    specimen_body("csp-controlled", gpui::div().flex().flex_col().gap(px(16.)).max_w_full()
                        .child(h::ColorSwatchPicker::new("csp-controlled", swatches())
                            .aria_label("Colors")
                            .value(controlled)
                            .on_change(cx.listener(|this, c: &h::PickerColor, _, cx| {
                                this.set_demo_text_value("csp-controlled", c.to_hex());
                                cx.notify();
                            })))
                        .child(gpui::div().flex().text_size(px(14.)).line_height(px(20.)).text_color(muted)
                            .child("Selected: ")
                            .child(gpui::div().font_weight(gpui::FontWeight::MEDIUM).child(controlled.to_hex())))
                        .into_any_element(), cx),
                ),
                (
                    "Custom Indicator", "Select a swatch to reveal a heart in place of the default checkmark.",
                    specimen_body("csp-indicator", col(vec![
                        h::ColorSwatchPicker::new("csp-indicator", swatches())
                            .aria_label("Colors")
                            .indicator(|_, _| gpui::svg().size(px(16.)).path(h::icons::HEART_FILL)
                                .text_color(gpui::white()).into_any_element())
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Disabled Item", "`ColorSwatchPicker.Item.isDisabled` dims one swatch — unclickable and out of the tab order — while the rest stay pickable: the difference from the whole-picker `isDisabled` above.",
                    specimen_body("csp-disabled-item", col(vec![
                        h::ColorSwatchPicker::new("csp-disabled-item", palette())
                            .aria_label("Colors")
                            .value(selected)
                            .disabled_keys([2])
                            .on_change(cx.listener(|this, c: &h::PickerColor, _, cx| {
                                this.swatch_selected = *c;
                                cx.notify();
                            }))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Item Render State", "`item_content` receives each item's color plus selected, hovered, pressed, focused, focus-visible, and disabled state. These custom tiles use that state while the picker keeps navigation and selection.",
                    specimen_body("csp-item-render", col(vec![
                        h::ColorSwatchPicker::new("csp-item-content", palette())
                            .aria_label("Colors")
                            .value(selected)
                            .size(SizeXl::Xl)
                            .on_change(cx.listener(|this, c: &h::PickerColor, _, cx| {
                                this.swatch_selected = *c;
                                cx.notify();
                            }))
                            .item_content(|_, state| {
                                gpui::div()
                                    .size_full()
                                    .rounded(px(8.))
                                    .bg(state.color.to_hsla())
                                    .when(state.is_pressed, |tile| tile.opacity(0.65))
                                    .when(state.is_selected, |tile| {
                                        tile.child(
                                            gpui::svg()
                                                .size(px(12.))
                                                .path(h::icons::HEART_FILL)
                                                .text_color(gpui::white()),
                                        )
                                    })
                                    .into_any_element()
                            })
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Single-row Palette",
                    "Group styling adjusts spacing and wrapping while the picker retains selection and keyboard navigation.",
                    specimen_body("csp-single-row", col(vec![
                        h::ColorSwatchPicker::new("csp-single-row", palette())
                            .aria_label("Colors")
                            .size(SizeXl::Xs)
                            .shape(h::SwatchShape::Square)
                            .value(selected)
                            .sx(|el| el.w(px(230.)).gap(px(4.)).flex_nowrap().justify_between())
                            .on_change(cx.listener(|this, value: &h::PickerColor, _, cx| {
                                this.swatch_selected = *value;
                                cx.notify();
                            }))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Square, stacked",
                    col(vec![h::ColorSwatchPicker::new("csp-square", palette())
                        .aria_label("Colors")
                        .value(selected)
                        .shape(h::SwatchShape::Square)
                        .layout(h::SwatchLayout::Stack)
                        .on_change(cx.listener(|this, c: &h::PickerColor, _, cx| {
                            this.swatch_selected = *c;
                            cx.notify();
                        }))
                        .into_any_element()]),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}
