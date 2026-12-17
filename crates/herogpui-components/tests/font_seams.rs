//! Segmented fields inherit the parent family. Code and color readouts
//! keep their mono default. Explicit family overrides take precedence.
//!
//! Observed through the inherited text style: a style probe placed in a slot
//! the component renders *inside* the part that owns the family (a field's
//! `prefix`, an input's `start_content`, a picker row's indicator, the
//! typography run's children) reads the family text there is drawn with. The
//! headless `NoopTextSystem` resolves every family to one font, so glyph
//! metrics cannot tell families apart; the inherited style can.
//!
//! The composed fields (`Select`, `Autocomplete`, `ComboBox`, `SearchField`,
//! `NumberField`, `ColorField`) forward their family to the part that draws
//! the text; their probes sit in a trigger's `value_content`, a suffix or
//! search icon inside the composed `Input`, or a stepper icon in the group.
//!
//! One seam stays a scoped source check: `ColorPicker`'s hex readout is a
//! bare text child with no caller slot beside it, so nothing a test composes
//! inherits its style.

use crate::harness;

use gpui::{prelude::*, AnyElement, TestAppContext};
use harness::{open_host, seen_style, settle, still, style_probe, style_sink, StyleSink};
use herogpui_components::{
    Autocomplete, ComboBox, DateField, Input, InputGroup, InputState, PickerItem, Select,
    TimeField, TimeState, Typography,
};

/// `util::MONO_FONT` on a native target.
const MONO: &str = if cfg!(all(target_os = "macos", feature = "gallery-source")) {
    "JetBrains Mono"
} else {
    "Consolas"
};
const CUSTOM: &str = "Custom Family";

fn family(cx: &mut TestAppContext, build: impl Fn(StyleSink) -> AnyElement + 'static) -> String {
    still();
    let sink = style_sink();
    let seen = sink.clone();
    let vcx = open_host(cx, move || build(sink.clone()));
    settle(vcx);
    seen_style(&seen, "font seam").font_family.to_string()
}

fn items() -> Vec<PickerItem> {
    vec![PickerItem::new("a", "Alpha"), PickerItem::new("b", "Beta")]
}

#[gpui::test]
fn time_and_date_fields_inherit_and_accept_a_family_override(cx: &mut TestAppContext) {
    const PARENT: &str = "Parent Family";
    for custom in [None, Some(CUSTOM)] {
        let state = cx.new(|cx| TimeState::new(cx));
        let seen = family(cx, move |sink| {
            let field = TimeField::new(state.clone()).prefix(style_probe(&sink));
            let field = match custom {
                Some(f) => field.font_family(f),
                None => field,
            };
            gpui::div()
                .font_family(PARENT)
                .child(field)
                .into_any_element()
        });
        assert_eq!(seen, custom.unwrap_or(PARENT), "TimeField segment group");

        let state = cx.new(|cx| InputState::new(cx));
        let seen = family(cx, move |sink| {
            let field = DateField::new(state.clone()).prefix(style_probe(&sink));
            let field = match custom {
                Some(f) => field.font_family(f),
                None => field,
            };
            gpui::div()
                .font_family(PARENT)
                .child(field)
                .into_any_element()
        });
        assert_eq!(seen, custom.unwrap_or(PARENT), "DateField segment group");
    }
}

#[gpui::test]
fn typography_code_keeps_mono_and_any_kind_accepts_a_family(cx: &mut TestAppContext) {
    let code = family(cx, |sink| {
        Typography::code("let x")
            .child(style_probe(&sink))
            .into_any_element()
    });
    assert_eq!(code, MONO, "the `Code` run is mono by default");

    let overridden = family(cx, |sink| {
        Typography::code("let x")
            .font_family(CUSTOM)
            .child(style_probe(&sink))
            .into_any_element()
    });
    assert_eq!(
        overridden, CUSTOM,
        "`font_family` refines after the mono run"
    );

    let body = family(cx, |sink| {
        Typography::new("Hello")
            .font_family(CUSTOM)
            .child(style_probe(&sink))
            .into_any_element()
    });
    assert_eq!(body, CUSTOM, "a non-mono kind takes the family too");
}

#[gpui::test]
fn input_group_forwards_its_family_to_the_held_input(cx: &mut TestAppContext) {
    let plain = cx.new(|cx| InputState::new(cx));
    let stock = family(cx, move |sink| {
        InputGroup::new()
            .input(Input::new(plain.clone()).start_content(style_probe(&sink)))
            .into_any_element()
    });
    assert_ne!(stock, CUSTOM, "no family is forced without the override");

    let state = cx.new(|cx| InputState::new(cx));
    let seen = family(cx, move |sink| {
        InputGroup::new()
            .font_family(CUSTOM)
            .input(Input::new(state.clone()).start_content(style_probe(&sink)))
            .into_any_element()
    });
    assert_eq!(
        seen, CUSTOM,
        "the group's family must reach the inner field"
    );
}

#[gpui::test]
fn picker_rows_consume_row_font_family(cx: &mut TestAppContext) {
    for custom in [None, Some(CUSTOM)] {
        let seen = family(cx, move |sink| {
            let select = Select::new("sel", items())
                .default_open(true)
                .indicator(move |_| style_probe(&sink));
            match custom {
                Some(f) => select.row_font_family(f),
                None => select,
            }
            .into_any_element()
        });
        assert_eq!(seen == CUSTOM, custom.is_some(), "Select rows: {seen}");

        let state = cx.new(|cx| InputState::new(cx));
        let seen = family(cx, move |sink| {
            let combo = ComboBox::new(state.clone(), items())
                .default_open(true)
                .indicator(move |_| style_probe(&sink));
            match custom {
                Some(f) => combo.row_font_family(f),
                None => combo,
            }
            .into_any_element()
        });
        assert_eq!(seen == CUSTOM, custom.is_some(), "ComboBox rows: {seen}");

        let state = cx.new(|cx| InputState::new(cx));
        let seen = family(cx, move |sink| {
            let auto = Autocomplete::new(state.clone(), items())
                .default_open(true)
                .item_indicator(move |_| style_probe(&sink));
            match custom {
                Some(f) => auto.row_font_family(f),
                None => auto,
            }
            .into_any_element()
        });
        assert_eq!(
            seen == CUSTOM,
            custom.is_some(),
            "Autocomplete rows: {seen}"
        );
    }
}

/// `ColorPicker` renders its open panel with the hex readout and accepts an
/// explicit `font_family`, publishing the formatted hex color in accessibility
/// metadata.
#[gpui::test]
fn color_picker_readout_keeps_mono_and_accepts_a_family(cx: &mut TestAppContext) {
    use herogpui_components::{ColorPicker, PickerColor};

    let hex = PickerColor::from_hex("#336699").expect("hex");
    still();
    let vcx = open_host(cx, move || {
        gpui::div()
            .flex()
            .gap(gpui::px(16.))
            .child(
                ColorPicker::new("cp-mono", hex)
                    .label("Default Mono")
                    .is_open(true),
            )
            .child(
                ColorPicker::new("cp-custom", hex)
                    .label("Custom Family")
                    .font_family(CUSTOM)
                    .is_open(true),
            )
            .into_any_element()
    });
    settle(vcx);

    for sel in ["cp-mono-panel", "cp-custom-panel"] {
        let bounds = vcx
            .debug_bounds(sel)
            .unwrap_or_else(|| panic!("{sel} must mount open panel"));
        assert!(
            f32::from(bounds.size.width) >= 248. && f32::from(bounds.size.height) > 200.,
            "{sel}: open ColorPicker panel must lay out readout below sliders: {bounds:?}"
        );
    }

    vcx.simulate_accessibility_activation();
    let tree = vcx
        .update(|window, cx| {
            window.draw(cx).clear(cx);
            window.debug_a11y_tree_json()
        })
        .expect("active tree");
    assert!(
        tree.contains("#336699"),
        "ColorPicker must publish hex readout in accessibility tree: {tree}"
    );
}

/// The fields that compose an `Input` or draw a trigger forward
/// `font_family` to the part that draws their text. Each probe sits in a slot
/// rendered inside that part: a trigger's `value_content`, a field's suffix
/// or search icon (inside the composed `Input`'s box), a stepper icon (inside
/// the group that holds the field).
#[gpui::test]
fn field_family_builders_reach_the_text_part(cx: &mut TestAppContext) {
    use herogpui_components::{ColorField, NumberField, NumberState, PickerColor, SearchField};
    type Build = Box<
        dyn Fn(Option<&'static str>, &mut TestAppContext) -> Box<dyn Fn(StyleSink) -> AnyElement>,
    >;
    let cases: Vec<(&str, Build)> = vec![
        (
            "Select trigger",
            Box::new(|family, _| {
                Box::new(move |sink: StyleSink| {
                    let select = Select::new("fam-select", items())
                        .default_value(Some("a".into()))
                        .value_content(move |_| style_probe(&sink));
                    match family {
                        Some(f) => select.font_family(f),
                        None => select,
                    }
                    .into_any_element()
                })
            }),
        ),
        (
            "Autocomplete trigger",
            Box::new(|family, cx| {
                let state = cx.new(|cx| InputState::new(cx));
                Box::new(move |sink: StyleSink| {
                    let ac = Autocomplete::new(state.clone(), items())
                        .default_value(["a"])
                        .value_content(move |_| style_probe(&sink));
                    match family {
                        Some(f) => ac.font_family(f),
                        None => ac,
                    }
                    .into_any_element()
                })
            }),
        ),
        (
            "SearchField",
            Box::new(|family, cx| {
                let state = cx.new(|cx| InputState::new(cx));
                Box::new(move |sink: StyleSink| {
                    let field = SearchField::new(state.clone()).search_icon(style_probe(&sink));
                    match family {
                        Some(f) => field.font_family(f),
                        None => field,
                    }
                    .into_any_element()
                })
            }),
        ),
        (
            "NumberField",
            Box::new(|family, cx| {
                let state = cx.new(|cx| NumberState::new(cx, 1.));
                Box::new(move |sink: StyleSink| {
                    let field = NumberField::new(state.clone()).increment_icon(style_probe(&sink));
                    match family {
                        Some(f) => field.font_family(f),
                        None => field,
                    }
                    .into_any_element()
                })
            }),
        ),
        (
            "ColorField editable",
            Box::new(|family, cx| {
                let state = cx.new(|cx| InputState::new(cx));
                Box::new(move |sink: StyleSink| {
                    let field = ColorField::new("fam-color-edit", PickerColor::hsb(10., 0.5, 0.5))
                        .state(state.clone())
                        .suffix(style_probe(&sink));
                    match family {
                        Some(f) => field.font_family(f),
                        None => field,
                    }
                    .into_any_element()
                })
            }),
        ),
        (
            "ColorField static",
            Box::new(|family, _| {
                Box::new(move |sink: StyleSink| {
                    let field =
                        ColorField::new("fam-color-static", PickerColor::hsb(10., 0.5, 0.5))
                            .suffix(style_probe(&sink));
                    match family {
                        Some(f) => field.font_family(f),
                        None => field,
                    }
                    .into_any_element()
                })
            }),
        ),
    ];
    for (name, build) in cases {
        let stock = build(None, cx);
        let seen = family(cx, stock);
        assert_ne!(
            seen, CUSTOM,
            "{name}: no family is forced without the override"
        );
        let custom = build(Some(CUSTOM), cx);
        let seen = family(cx, custom);
        assert_eq!(
            seen, CUSTOM,
            "{name}: the override must reach the text part"
        );
    }
}

/// ComboBox's trigger is an `Input` whose end slot holds the chevron; its
/// `value_content` is a render closure over the selection, so the family is
/// observed there when a value is shown.
#[gpui::test]
fn combo_box_family_reaches_the_trigger_field(cx: &mut TestAppContext) {
    for custom in [None, Some(CUSTOM)] {
        let state = cx.new(|cx| InputState::new(cx));
        let seen = family(cx, move |sink| {
            let combo = ComboBox::new(state.clone(), items())
                .default_value(["a"])
                .value_content(move |_| style_probe(&sink));
            match custom {
                Some(f) => combo.font_family(f),
                None => combo,
            }
            .into_any_element()
        });
        match custom {
            Some(f) => assert_eq!(seen, f, "the override must reach the trigger"),
            None => assert_ne!(seen, CUSTOM),
        }
    }
}
