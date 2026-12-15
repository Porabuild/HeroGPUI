//! Progress bar output, observed through the text style a value slot inherits
//! instead of the bar's source text.

use crate::harness;

use gpui::{prelude::*, TestAppContext};
use harness::{open_host, seen_style, style_probe, style_sink};
use herogpui_components::ProgressBar;

#[gpui::test]
fn the_value_output_uses_tabular_numbers(cx: &mut TestAppContext) {
    let sink = style_sink();
    let for_view = sink.clone();
    let _ = open_host(cx, move || {
        let probe = for_view.clone();
        ProgressBar::new("tabular")
            .aria_label("Loading")
            .value(40.)
            .show_value_label(true)
            .value_content(move |_, _, _| style_probe(&probe))
            .into_any_element()
    });
    let style = seen_style(&sink, "value output");
    assert!(
        style
            .font_features
            .tag_value_list()
            .iter()
            .any(|(tag, value)| tag == "tnum" && *value == 1),
        "the value slot carries `tnum`, got {:?}",
        style.font_features
    );
}
