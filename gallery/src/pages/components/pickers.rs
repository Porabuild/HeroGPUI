//! Pickers gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

/// v3.2.7's "Custom Value" currencies: `(id, code, name, symbol)`.
const CURRENCIES: [(&str, &str, &str, &str); 5] = [
    ("usd", "USD", "US Dollar", "$"),
    ("eur", "EUR", "Euro", "€"),
    ("gbp", "GBP", "British Pound", "£"),
    ("jpy", "JPY", "Japanese Yen", "¥"),
    ("chf", "CHF", "Swiss Franc", "₣"),
];

fn options(names: &[&'static str]) -> Vec<h::PickerItem> {
    names
        .iter()
        .map(|&name| {
            let key = match name {
                "United States" => "usa".to_owned(),
                "United Kingdom" => "uk".to_owned(),
                _ => name.to_lowercase().replace(' ', "-"),
            };
            h::PickerItem::new(key, name)
        })
        .collect()
}

// Deterministic local pages let the gallery exercise pending, replacement
// and cancellation without depending on the demo APIs being reachable.
fn request_picker_page(
    gallery: &mut Gallery,
    key: &'static str,
    query: &str,
    cx: &mut Context<'_, Gallery>,
) {
    let query = query.to_lowercase();
    let task = cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(350))
            .await;
        let _ = this.update(cx, |gallery, cx| {
            gallery.set_demo_text_value(key, query);
            gallery.set_demo_flag(key, true);
            gallery.picker_loads.remove(key);
            cx.notify();
        });
    });
    // Dropping the old task cancels a superseded response.
    gallery.picker_loads.insert(key, task);
    cx.notify();
}

fn picker_open(
    gallery: &mut Gallery,
    key: &'static str,
    open: bool,
    cx: &mut Context<'_, Gallery>,
) {
    if !open {
        gallery.picker_loads.remove(key);
        gallery.set_demo_text_value(key, String::new());
        cx.notify();
    } else if !gallery.demo_flag(key, false) && !gallery.picker_loads.contains_key(key) {
        request_picker_page(gallery, key, "", cx);
    }
}

fn character_page(loaded: bool) -> Vec<h::PickerItem> {
    let mut items = options(&[
        "Luke Skywalker",
        "C-3PO",
        "R2-D2",
        "Darth Vader",
        "Leia Organa",
        "Owen Lars",
        "Beru Whitesun lars",
        "R5-D4",
        "Biggs Darklighter",
        "Obi-Wan Kenobi",
    ]);
    if loaded {
        items.extend(options(&[
            "Anakin Skywalker",
            "Wilhuff Tarkin",
            "Chewbacca",
            "Han Solo",
            "Greedo",
            "Jabba Desilijic Tiure",
            "Wedge Antilles",
            "Jek Tono Porkins",
            "Yoda",
            "Palpatine",
        ]));
    }
    items
}

fn pokemon_page(loaded: bool) -> Vec<h::PickerItem> {
    let mut items = options(&[
        "bulbasaur",
        "ivysaur",
        "venusaur",
        "charmander",
        "charmeleon",
        "charizard",
        "squirtle",
        "wartortle",
        "blastoise",
        "caterpie",
    ]);
    if loaded {
        items.extend(options(&[
            "metapod",
            "butterfree",
            "weedle",
            "kakuna",
            "beedrill",
            "pidgey",
            "pidgeotto",
            "pidgeot",
            "rattata",
            "raticate",
        ]));
    }
    items
}

fn controlled_states() -> Vec<h::PickerItem> {
    options(&[
        "California",
        "Texas",
        "Florida",
        "New York",
        "Illinois",
        "Pennsylvania",
    ])
}

fn countries() -> Vec<h::PickerItem> {
    options(&[
        "United States",
        "Canada",
        "Mexico",
        "United Kingdom",
        "France",
        "Germany",
        "Spain",
        "Italy",
        "Japan",
        "China",
        "India",
        "South Korea",
    ])
}

fn destinations() -> Vec<h::PickerItem> {
    options(&[
        "Argentina",
        "Venezuela",
        "Japan",
        "France",
        "Italy",
        "Spain",
        "Thailand",
        "New Zealand",
        "Iceland",
    ])
}

fn pets() -> Vec<h::PickerItem> {
    options(&["Cat", "Dog", "Bird", "Fish", "Hamster"])
}

fn picker_users() -> Vec<h::PickerItem> {
    ["Bob", "Fred", "Martha", "John", "Jane"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| h::PickerItem::new((index + 1).to_string(), name))
        .collect()
}

fn numbered_options(count: usize) -> Vec<h::PickerItem> {
    (1..=count)
        .map(|i| h::PickerItem::new(format!("option{i}"), format!("Option {i}")))
        .collect()
}

fn picker_stack(gap: f32) -> gpui::Div {
    gpui::div()
        .flex()
        .flex_col()
        .w(px(DEMO_FIELD_W))
        .gap(px(gap))
}

fn picker_surface(width: f32, child: impl IntoElement) -> AnyElement {
    gpui::div()
        .w(px(width))
        .max_w_full()
        .child(
            h::Surface::new()
                .padding(px(24.))
                .sx(|el| el.rounded(px(24.)))
                .child(child),
        )
        .into_any_element()
}

fn picker_caption(
    id: &'static str,
    text: impl Into<SharedString>,
    cx: &gpui::App,
) -> gpui::Stateful<gpui::Div> {
    h::a11y::static_text(id, text, cx)
        .text_size(px(14.))
        .line_height(px(20.))
        .text_color(cx.colors().muted)
}

fn selected_label(items: &[h::PickerItem], key: &str) -> String {
    let label = items
        .iter()
        .find(|i| i.key().as_ref() == key)
        .map_or("None", |i| i.label().as_ref());
    format!("Selected: {label}")
}

fn selected_keys_caption(keys: &[SharedString]) -> String {
    let value = if keys.is_empty() {
        "None".to_owned()
    } else {
        keys.iter()
            .map(|k| k.as_ref())
            .collect::<Vec<&str>>()
            .join(", ")
    };
    format!("Selected: {value}")
}

fn picker_form(form: h::Form, id: &'static str) -> h::Form {
    let submit = form.submit_handler();
    form.child(
        gpui::div().flex().child(
            h::Button::new(id)
                .label("Submit")
                .on_press(move |_, w, cx| submit(w, cx)),
        ),
    )
}

fn picker_success(
    _: &mut Gallery,
    data: &h::FormData,
    _: &mut gpui::Window,
    cx: &mut Context<'_, Gallery>,
) {
    let values = ["animal", "state", "country"]
        .into_iter()
        .filter_map(|name| data.text(name))
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    h::Toast::new(format!("Submitted: {values}")).push(Some(std::time::Duration::from_secs(4)), cx);
}

fn required_combo(
    gallery: &mut Gallery,
    id: &'static str,
    variant: FieldVariant,
    custom: bool,
    cx: &mut Context<'_, Gallery>,
) -> h::Form {
    let mut field = h::ComboBox::new(gallery.demo_text(id, "", cx), animal_items())
        .label("Favorite Animal")
        .placeholder("Search animals...")
        .name("animal")
        .is_required(true)
        .variant(variant)
        .full_width(true);
    if custom {
        field = field.validate(|value| match value {
            "" => Some("Please select an animal".into()),
            "Snake" | "snake" => Some("Snakes are not allowed".into()),
            _ => None,
        });
    }
    let form = h::Form::new()
        .field(field.form_field().expect("named animal"))
        .on_submit(cx.listener(picker_success))
        .child(field);
    picker_form(form, id)
}

fn required_states(gallery: &mut Gallery, surface: bool, cx: &mut Context<'_, Gallery>) -> h::Form {
    let (state_id, country_id, submit_id, variant) = if surface {
        (
            "sel-surface-state",
            "sel-surface-country",
            "sel-surface-submit",
            FieldVariant::Secondary,
        )
    } else {
        (
            "sel-required-state",
            "sel-required-country",
            "sel-required-submit",
            FieldVariant::Primary,
        )
    };
    let state = h::Select::new(state_id, state_items())
        .label("State")
        .placeholder("Select one");
    let country = h::Select::new(country_id, countries().into_iter().take(6).collect())
        .label("Country")
        .placeholder("Select a country");
    let mut form = h::Form::new()
        .on_submit(cx.listener(picker_success))
        .on_invalid(cx.listener(move |this, data: &h::FormData, _, cx| {
            for (id, name) in [(state_id, "state"), (country_id, "country")] {
                this.set_demo_flag(id, data.text(name).is_none_or(|value| value.is_empty()));
            }
            cx.notify();
        }));
    for (field, id, name) in [(state, state_id, "state"), (country, country_id, "country")] {
        let invalid = gallery.demo_flag(id, false);
        let field = field
            .name(name)
            .variant(variant)
            .is_required(true)
            .full_width(true)
            .is_invalid(invalid)
            .on_selection_change(cx.listener(move |this, _: &Option<SharedString>, _, cx| {
                this.set_demo_flag(id, false);
                cx.notify();
            }));
        form = form.field(field.form_field().expect("named select")).child(
            gpui::div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(field)
                .when(invalid, |el| {
                    el.child(h::FieldError::new().message("Please select an item in the list."))
                }),
        );
    }
    picker_form(form, submit_id)
}

fn required_autocomplete(gallery: &mut Gallery, cx: &mut Context<'_, Gallery>) -> h::Form {
    let fields = [
        (
            "ac-required-state",
            "state",
            "State",
            "Select one",
            state_items(),
        ),
        (
            "ac-required-country",
            "country",
            "Country",
            "Select a country",
            countries().into_iter().take(6).collect(),
        ),
    ];
    let mut form = h::Form::new()
        .on_submit(cx.listener(picker_success))
        .on_invalid(cx.listener(|this, data: &h::FormData, _, cx| {
            for (id, name) in [
                ("ac-required-state", "state"),
                ("ac-required-country", "country"),
            ] {
                this.set_demo_flag(id, data.text(name).is_none_or(|value| value.is_empty()));
            }
            cx.notify();
        }));
    for (id, name, label, placeholder, items) in fields {
        let invalid = gallery.demo_flag(id, false);
        let mut field = h::Autocomplete::new(gallery.demo_text(id, "", cx), items)
            .label(label)
            .placeholder(placeholder)
            .name(name)
            .is_required(true)
            .full_width(true)
            .on_change(cx.listener(move |this, _: &SharedString, _, cx| {
                this.set_demo_flag(id, false);
                cx.notify();
            }));
        if invalid {
            field = field.error_message("Please select an item in the list.");
        }
        form = form
            .field(field.form_field().expect("named autocomplete"))
            .child(field);
    }
    picker_form(form, "ac-required-submit")
}

fn variant_autocompletes(
    gallery: &mut Gallery,
    multiple: bool,
    cx: &mut Context<'_, Gallery>,
) -> AnyElement {
    let (mode, title, placeholder, variants) = if multiple {
        (
            SelectionMode::Multiple,
            "Multiple Select Variants",
            "Select multiple",
            [
                (
                    "ac-variant-multiple-Primary",
                    "ac-multiple-primary",
                    FieldVariant::Primary,
                ),
                (
                    "ac-variant-multiple-Secondary",
                    "ac-multiple-secondary",
                    FieldVariant::Secondary,
                ),
            ],
        )
    } else {
        (
            SelectionMode::Single,
            "Single Select Variants",
            "Select one",
            [
                ("ac-variant-Primary", "ac-primary", FieldVariant::Primary),
                (
                    "ac-variant-Secondary",
                    "ac-secondary",
                    FieldVariant::Secondary,
                ),
            ],
        )
    };
    let mut stack = picker_stack(16.).child(
        h::a11y::static_text(title, title, cx)
            .text_size(px(18.))
            .line_height(px(28.))
            .font_weight(gpui::FontWeight::SEMIBOLD),
    );
    for (key, id, variant) in variants {
        if !crate::control::specimen_wanted(key, cx) {
            continue;
        }
        stack = stack.child(
            h::Autocomplete::new(gallery.demo_text(id, "", cx), numbered_options(4))
                .label(format!("{} variant", variant.label()))
                .placeholder(placeholder)
                .selection_mode(mode)
                .variant(variant),
        );
    }
    stack.into_any_element()
}

fn combo_validation(
    gallery: &mut Gallery,
    behavior: h::ValidationBehavior,
    cx: &mut Context<'_, Gallery>,
) -> AnyElement {
    let (id, name, label, description, message) = match behavior {
        h::ValidationBehavior::Native => (
            "cb-vb-native",
            "animal",
            "Animal (native)",
            "Blocks submission when the value is missing",
            "Submitted with native validation.",
        ),
        h::ValidationBehavior::Allow => (
            "cb-vb-allow",
            "animal-aria",
            "Animal (ARIA)",
            "Shows errors in realtime and does not block submission",
            "Submitted with ARIA validation.",
        ),
    };
    let field = h::ComboBox::new(gallery.demo_text(id, "", cx), animal_items())
        .name(name)
        .label(label)
        .placeholder("Select an animal...")
        .full_width(true)
        .description(description)
        .is_required(true)
        .validation_behavior(behavior);
    let form = h::Form::new()
        .validation_behavior(behavior)
        .field(
            field
                .form_field()
                .expect("named combo field")
                .validation_behavior(behavior),
        )
        .on_submit(cx.listener(move |this, _: &h::FormData, _, cx| {
            this.set_demo_flag(id, true);
            cx.notify();
        }))
        .child(field);
    picker_form(form, id)
        .when(gallery.demo_flag(id, false), |form| {
            form.child(picker_caption(name, message, cx))
        })
        .into_any_element()
}

impl Gallery {
    // Pickers
    // -----------------------------------------------------------------------

    pub fn page_autocomplete(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let ac_picked = self
            .demo_strings
            .get("ac-picked")
            .cloned()
            .unwrap_or_else(|| "california".into());
        let ac_query = self.demo_text("ac-controlled", "", cx);
        let ac_input = ac_query.read(cx).value().to_owned();
        let ac_multi = self
            .demo_selections
            .get("ac-controlled-multi")
            .cloned()
            .unwrap_or_else(|| vec!["california".into(), "texas".into()]);
        let ac_usage = self.demo_selection("ac-usage");
        let ac_open = self.demo_flag("ac-open", false);
        let ac_muted = cx.colors().muted;
        component_doc_page!(
            "Autocomplete",
            crate::pages::Page::Autocomplete.description(),
            crate::pages::Page::Autocomplete.import_line(),
            vec![
                // v3's Usage is a controlled multi-select: six states,
                // selected keys rendered as removable tags in the value.
                (
                    "Usage", "Values use 16px text with 24px lines below a 640px viewport and 14px text with 20px lines at larger widths. Options stay at 14px with 20px lines. Section headers use 12px text with 16px lines and keep their own spacing. The popup anchors to the trigger with an 8px gap, flips when the preferred side cannot fit and the opposite side has more room, keeps the search visible, and scrolls the list within the available height up to 320px; virtual paging follows the visible list height.",
                    specimen_body("ac-main", field_col(vec![h::Autocomplete::new(
                        self.ac_entity.clone(),
                        state_items(),
                    )
                    .label("States to Visit")
                    .placeholder("Select states")
                    .selection_mode(SelectionMode::Multiple)
                    .value(ac_usage.iter().cloned())
                    .on_selection_change_all(cx.listener(|this, keys: &[SharedString], _, cx| {
                        this.set_demo_selection("ac-usage", keys.to_vec());
                        cx.notify();
                    }))
                    .into_any_element()]), cx),
                ),
                (
                    "Variants",
                    picker_stack(32.)
                        .child(variant_autocompletes(self, false, cx))
                        .child(variant_autocompletes(self, true, cx))
                        .into_any_element(),
                ),
                (
                    "Full Width",
                    specimen_body(
                        "ac-full-width",
                        picker_surface(
                            380.,
                            h::Autocomplete::new(self.demo_text("ac-full", "", cx), state_items())
                                .label("State")
                                .placeholder("Select one")
                                .variant(FieldVariant::Secondary)
                                .full_width(true),
                        ),
                        cx,
                    ),
                ),
                (
                    "With Description",
                    specimen_body(
                        "ac-description",
                        field_col(vec![h::Autocomplete::new(
                            self.demo_text("ac-desc", "", cx),
                            state_items(),
                        )
                        .label("State")
                        .placeholder("Select one")
                        .description("Select your state of residence")
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Required",
                    specimen_body(
                        "ac-required",
                        picker_stack(16.)
                            .child(required_autocomplete(self, cx))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Disabled",
                    specimen_body(
                        "ac-disabled",
                        picker_stack(16.)
                            .child(
                                h::Autocomplete::new(self.demo_text("ac-disabled", "", cx), state_items())
                                    .label("State")
                                    .placeholder("Select one")
                                    .is_disabled(true)
                                    .default_value(["california"]),
                            )
                            .child(
                                h::Autocomplete::new(
                                    self.demo_text("ac-disabled-multiple", "", cx),
                                    destinations(),
                                )
                                .label("Countries to Visit")
                                .placeholder("Select countries")
                                .selection_mode(SelectionMode::Multiple)
                                .is_disabled(true)
                                .default_value(["argentina", "japan", "france"]),
                            )
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "With Disabled Options",
                    specimen_body(
                        "ac-disabled-options",
                        field_col(vec![h::Autocomplete::new(
                            self.demo_text("ac-disabled-opts", "", cx),
                            options(&["Dog", "Cat", "Bird", "Kangaroo", "Elephant", "Tiger"]),
                        )
                        .label("Animal")
                        .placeholder("Select an animal")
                        .disabled_keys([SharedString::from("cat"), SharedString::from("kangaroo")])
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Allows Empty Collection",
                    specimen_body(
                        "ac-empty-collection",
                        field_col(vec![h::Autocomplete::new(
                            self.demo_text("ac-empty", "", cx),
                            state_items(),
                        )
                        .label("State")
                        .placeholder("Select one")
                        .allows_empty_collection(true)
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "With Sections",
                    specimen_body(
                        "ac-sections",
                        field_col(vec![h::Autocomplete::new(
                            self.demo_text("ac-sections", "", cx),
                            countries(),
                        )
                        .label("Country")
                        .placeholder("Select a country")
                        .section_before("usa", "North America")
                        .section_before("uk", "Europe")
                        .section_before("japan", "Asia")
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Multiple Select",
                    specimen_body(
                        "ac-multiple-select",
                        field_col(vec![h::Autocomplete::new(
                            self.demo_text("ac-multi-select", "", cx),
                            state_items(),
                        )
                        .label("States")
                        .placeholder("Select states")
                        .selection_mode(SelectionMode::Multiple)
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Controlled", "The owner keeps the selected key. The caption shows the matching label.",
                    specimen_body(
                        "ac-controlled",
                        picker_stack(8.)
                            .child(
                                h::Autocomplete::new(
                                    ac_query,
                                    controlled_states(),
                                )
                                .input_value(ac_input)
                                .on_input_change(cx.listener(|_, _: &str, _, cx| cx.notify()))
                                .label("State (controlled)")
                                .placeholder("Select a state")
                                .value([ac_picked.clone()])
                                .on_selection_change(cx.listener(
                                    |this, key: &SharedString, _, cx| {
                                        this.set_demo_text_value("ac-picked", key.to_string());
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(picker_caption(
                                "ac-selection-status",
                                selected_label(&controlled_states(), &ac_picked),
                                cx,
                            ))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Controlled Multiple",
                    specimen_body(
                        "ac-controlled-multiple",
                        picker_stack(8.)
                            .child(
                                h::Autocomplete::new(
                                    self.demo_text("ac-ctl-multi", "", cx),
                                    controlled_states(),
                                )
                                .label("States")
                                .placeholder("Select states")
                                .selection_mode(SelectionMode::Multiple)
                                .value(ac_multi.iter().cloned())
                                .on_selection_change_all(cx.listener(
                                    |this, keys: &[SharedString], _, cx| {
                                        this.set_demo_selection("ac-controlled-multi", keys.to_vec());
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(picker_caption(
                                "ac-multiple-status",
                                selected_keys_caption(&ac_multi),
                                cx,
                            ))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Controlled Open State",
                    specimen_body(
                        "ac-controlled-open",
                        picker_stack(16.)
                            .items_start()
                            .child(
                                h::Autocomplete::new(self.demo_text("ac-open", "", cx), state_items())
                                    .label("State")
                                    .placeholder("Select one")
                                    .is_open(ac_open)
                                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                        this.set_demo_flag("ac-open", *open);
                                        cx.notify();
                                    }))
                                    .full_width(true),
                            )
                            .child(
                                h::Button::new("ac-open-btn")
                                    .label(if ac_open {
                                        "Close Autocomplete"
                                    } else {
                                        "Open Autocomplete"
                                    })
                                    .on_press(cx.listener(move |this, _, _, cx| {
                                        this.set_demo_flag("ac-open", !ac_open);
                                        cx.notify();
                                    })),
                            )
                            .child(picker_caption(
                                "ac-open-status",
                                if ac_open {
                                    "Autocomplete is open"
                                } else {
                                    "Autocomplete is closed"
                                },
                                cx,
                            ))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Asynchronous Filtering", "Type to filter local sample data asynchronously.",
                    specimen_body(
                        "ac-async-filtering",
                        field_col(vec![h::Autocomplete::new(
                            self.demo_text("ac-async", "", cx),
                            character_page(self.demo_flag("ac-async", false)),
                        )
                        .label("Search a Star Wars characters")
                        .placeholder("Search...")
                        .allows_empty_collection(true)
                        .filter({
                            let settled = self.demo_text_value("ac-async");
                            move |label, _| label.to_lowercase().contains(&settled)
                        })
                        .on_input_change(cx.listener(|this, text: &str, _, cx| {
                            request_picker_page(this, "ac-async", text, cx);
                        }))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            picker_open(this, "ac-async", *open, cx);
                        }))
                        .when(self.picker_loads.contains_key("ac-async"), |picker| {
                            picker.indicator(|_| h::Spinner::new("ac-async-spinner").size(Size::Sm).into_any_element())
                        })
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Custom Indicator",
                    specimen_body(
                        "ac-custom-indicator",
                        field_col(vec![h::Autocomplete::new(
                            self.demo_text("ac-indicator", "", cx),
                            state_items(),
                        )
                        .label("State")
                        .placeholder("Select one")
                        .is_open(self.demo_overlay("ac-indicator-open"))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.set_demo_flag("ac-indicator-open", *open);
                            cx.notify();
                        }))
                        .indicator(|_| {
                            gpui::svg()
                                .path(h::IconName::ChevronsUpDown.path())
                                .size(px(16.))
                                .into_any_element()
                        })
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Custom Value", "`Autocomplete.Value` takes a render function that is handed the placeholder and selection state — `is_placeholder`, `selected_keys`, `selected_items` and `selected_text`. This one draws the chosen currency as its symbol, code and muted name, and hands the default back while nothing is chosen. The port's rows carry one text run, so each currency row shows its code and name together, the text v3 filters on.",
                    specimen_body("ac-custom-value", field_col(vec![
                        h::Autocomplete::new(
                            self.demo_text("ac-custom", "", cx),
                            CURRENCIES
                                .iter()
                                .map(|(key, code, name, _)| {
                                    h::PickerItem::new(*key, format!("{code} {name}"))
                                })
                                .collect(),
                        )
                        .label("Currency")
                        .placeholder("Select a currency")
                        .selection_mode(SelectionMode::Single)
                        .default_value(["usd"])
                        .value_content(move |value| {
                            let selected = value
                                .selected_keys
                                .and_then(|keys| keys.first())
                                .and_then(|key| {
                                    CURRENCIES.iter().find(|(id, ..)| *id == key.as_ref())
                                });
                            let Some((_, code, name, symbol)) = selected.filter(|_| !value.is_placeholder) else {
                                return value.default_children;
                            };
                            // `flex min-w-0 items-center gap-1.5`: the
                            // symbol in medium weight, the code, then the
                            // muted, truncating name.
                            gpui::div()
                                .flex()
                                .min_w_0()
                                .items_center()
                                .gap(px(6.))
                                .child(
                                    gpui::div()
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .child(*symbol),
                                )
                                .child(*code)
                                .child(
                                    gpui::div()
                                        .min_w_0()
                                        .truncate()
                                        .text_color(ac_muted)
                                        .child(*name),
                                )
                                .into_any_element()
                        })
                        .into_any_element(),
                    ]), cx),
                ),
                (
                    "In Surface",
                    specimen_body(
                        "ac-in-surface",
                        picker_surface(
                            320.,
                            h::Autocomplete::new(self.demo_text("ac-surface", "", cx), state_items())
                                .label("State")
                                .placeholder("Select one")
                                .variant(FieldVariant::Secondary)
                                .full_width(true),
                        ),
                        cx,
                    ),
                ),
                (
                    "Virtualization", "The virtual list renders the visible 50-pixel rows from a thousand users.",
                    specimen_body(
                        "ac-virtualization",
                        gpui::div()
                            .w(px(300.))
                            .child(
                                h::Autocomplete::new(
                                    self.demo_text("ac-virtual", "", cx),
                                    (0..1000)
                                        .map(|i| h::PickerItem::new((i + 1).to_string(), virtual_user(i).0))
                                        .collect(),
                                )
                                .label("User")
                                .placeholder("Select a user")
                                .max_items(1000)
                                .row_height(px(50.)),
                            )
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Placement",
                    "The field panel can enter above its trigger; the four-pixel entry translation follows the resolved physical side after viewport flipping.",
                    specimen_body("ac-placement-top", field_col(vec![h::Autocomplete::new(
                        self.demo_text("ac-placement-top", "", cx),
                        language_items(),
                    )
                    .label("Language")
                    .placeholder("Select a language")
                    .placement(h::Placement::Top)
                    .into_any_element()]), cx),
                ),
                (
                    "Long Selected Value",
                    "Selected labels follow HeroUI's wrap-break-word value slot: the trigger grows vertically instead of clipping the label with an ellipsis.",
                    specimen_body("ac-long-value", col(vec![
                        gpui::div()
                            .w(px(260.))
                            .child(
                                h::Autocomplete::new(
                                    self.demo_text("ac-long-value", "", cx),
                                    vec![
                                        h::PickerItem::new(
                                            "long",
                                            "A project name that is intentionally long enough to wrap",
                                        ),
                                        h::PickerItem::new("short", "Short option"),
                                    ],
                                )
                                .label("Project")
                                .placeholder("Choose one")
                                .default_value(["long"]),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Box Customisation",
                    "`height`, `padding_x` and `is_bare` size the trigger; `row_padding_x` / `row_padding_y` size the suggestion rows.",
                    specimen_body("ac-box-customisation", field_col(vec![h::Autocomplete::new(
                        self.demo_text("ac-custom-box", "", cx),
                        language_items(),
                    )
                    .label("Compact")
                    .placeholder("Pick one")
                    .height(px(28.))
                    .padding_x(px(4.))
                    .is_bare(true)
                    .row_padding_x(px(16.))
                    .row_padding_y(px(2.))
                    .row_hover_bg(cx.colors().accent.soft())
                    .font_family(crate::app::MONO_FONT)
                    .row_font_family(crate::app::MONO_FONT)
                    .into_any_element()]), cx),
                ),
                (
                    "Hover Colours",
                    "`trigger_hover_bg` names the fill a hovered trigger fades to and `clear_hover_bg` the clear button's hover fill, in place of `--field-hover` and `--default-hover`; hovering the clear button still suppresses the trigger's own hover.",
                    specimen_body("ac-hover-colours", field_col(vec![h::Autocomplete::new(
                        self.demo_text("ac-hover-colours", "", cx),
                        language_items(),
                    )
                    .label("Language")
                    .placeholder("Pick one")
                    .default_value(["rust"])
                    .trigger_hover_bg(cx.colors().accent.soft())
                    .clear_hover_bg(cx.colors().danger.soft())
                    .into_any_element()]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius` is the detached panel's corner; the trigger keeps the field chrome's own.",
                    specimen_body("ac-styling", field_col(vec![h::Autocomplete::new(
                        self.demo_text("ac-styling", "", cx),
                        language_items(),
                    )
                    .label("Language")
                    .placeholder("Select a language")
                    .radius(px(8.))
                    .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_combo_box(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let cb_picked = self
            .demo_strings
            .get("cb-picked")
            .cloned()
            .unwrap_or_else(|| "cat".into());
        let cb_typed = self.demo_text_value("cb-typed");
        let cb_multi = self.demo_selection("cb-multi");
        let cb_value = self
            .demo_selections
            .get("cb-value")
            .cloned()
            .unwrap_or_else(|| vec![SharedString::from("rust")]);
        component_doc_page!(
            "Combo Box",
            crate::pages::Page::ComboBox.description(),
            crate::pages::Page::ComboBox.import_line(),
            vec![
                // v3's Usage is "Favorite Animal" over six animals.
                (
                    "Usage", "Values and options use 14px text with 20px lines. Section headers use 12px text with 16px lines and keep their own spacing. The popup flips near window edges and scrolls to keep options reachable in short windows.",
                    specimen_body("cb-main", field_col(vec![h::ComboBox::new(
                        self.demo_text("cb-usage", "", cx),
                        animal_items(),
                    )
                    .label("Favorite Animal")
                    .placeholder("Search animals...")
                    .is_open(self.demo_overlay("cb-usage-open"))
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.set_demo_flag("cb-usage-open", *open);
                        cx.notify();
                    }))
                    .on_selection_change(cx.listener(|this, _key: &SharedString, _, cx| {
                        this.set_demo_flag("cb-usage-open", false);
                        cx.notify();
                    }))
                    .into_any_element()]), cx),
                ),
                (
                    "Full Width",
                    specimen_body(
                        "cb-full-width",
                        gpui::div()
                            .w(px(400.))
                            .max_w_full()
                            .child(
                                h::ComboBox::new(
                                    self.demo_text("cb-full", "", cx),
                                    options(&["Aardvark", "Cat", "Dog"]),
                                )
                                .label("Favorite Animal")
                                .placeholder("Search animals...")
                                .full_width(true),
                            )
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "With Description",
                    specimen_body(
                        "cb-description",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-desc", "", cx),
                            animal_items(),
                        )
                        .label("Favorite Animal")
                        .placeholder("Search animals...")
                        .description("Search and select your favorite animal")
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Required",
                    specimen_body(
                        "cb-required",
                        picker_stack(16.)
                            .child(required_combo(self, "cb-required", FieldVariant::Primary, false, cx))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Disabled",
                    specimen_body(
                        "cb-disabled",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-disabled", "Cat", cx),
                            animal_items(),
                        )
                        .label("Favorite Animal")
                        .placeholder("Search animals...")
                        .default_value(["cat"])
                        .is_disabled(true)
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "With Disabled Options",
                    specimen_body(
                        "cb-disabled-options",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-disabled-opts", "", cx),
                            options(&["Dog", "Cat", "Bird", "Kangaroo", "Elephant", "Tiger"]),
                        )
                        .label("Animal")
                        .placeholder("Search animals...")
                        .disabled_keys([SharedString::from("cat"), SharedString::from("kangaroo")])
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "With Sections",
                    specimen_body(
                        "cb-sections",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-sections", "", cx),
                            countries(),
                        )
                        .label("Country")
                        .placeholder("Search countries...")
                        .section_before("usa", "North America")
                        .section_before("uk", "Europe")
                        .section_before("japan", "Asia")
                        .is_open(self.demo_overlay("cb-sections-open"))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.set_demo_flag("cb-sections-open", *open);
                            cx.notify();
                        }))
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Controlled", "The owner keeps the selected key. The caption shows the matching label.",
                    specimen_body(
                        "cb-controlled",
                        picker_stack(8.)
                            .child(
                                h::ComboBox::new(self.demo_text("cb-controlled", "Cat", cx), pets())
                                    .label("Animal (controlled)")
                                    .placeholder("Search animals...")
                                    .selected_key(cb_picked.clone())
                                    .on_selection_change(cx.listener(|this, key: &SharedString, _, cx| {
                                        this.set_demo_text_value("cb-picked", key.to_string());
                                        cx.notify();
                                    })),
                            )
                            .child(picker_caption(
                                "cb-selection-status",
                                selected_label(&pets(), &cb_picked),
                                cx,
                            ))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Controlled Input Value",
                    specimen_body(
                        "cb-controlled-input",
                        picker_stack(8.)
                            .child(
                                h::ComboBox::new(self.demo_text("cb-input", "", cx), animal_items())
                                    .label("Search (controlled input)")
                                    .placeholder("Type to search...")
                                    .input_value(cb_typed.clone())
                                    .on_input_change(cx.listener(|this, text: &str, _, cx| {
                                        this.set_demo_text_value("cb-typed", text.to_owned());
                                        cx.notify();
                                    })),
                            )
                            .child(picker_caption(
                                "cb-input-status",
                                format!(
                                    "Input value: {}",
                                    if cb_typed.is_empty() {
                                        "(empty)"
                                    } else {
                                        &cb_typed
                                    }
                                ),
                                cx,
                            ))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Asynchronous Loading", "Open the picker to load a second page of local sample data.",
                    specimen_body(
                        "cb-async-loading",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-async", "", cx),
                            character_page(self.demo_flag("cb-async", false)),
                        )
                        .label("Pick a Character")
                        .placeholder("Star Wars characters...")
                        .max_items(20)
                        .allows_empty_collection(true)
                        .filter({
                            let settled = self.demo_text_value("cb-async");
                            move |label, _| label.to_lowercase().contains(&settled)
                        })
                        .on_input_change(cx.listener(|this, text: &str, _, cx| {
                            request_picker_page(this, "cb-async", text, cx);
                        }))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            picker_open(this, "cb-async", *open, cx);
                        }))
                        .when(self.picker_loads.contains_key("cb-async"), |picker| {
                            picker.trigger_indicator(|_| h::Spinner::new("cb-async-spinner").size(Size::Sm).into_any_element())
                        })
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Default Selected Key",
                    specimen_body(
                        "cb-default-selected",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-default-key", "Cat", cx),
                            animal_items(),
                        )
                        .label("Favorite Animal")
                        .placeholder("Search animals...")
                        .default_value(["cat"])
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Allows Custom Value",
                    specimen_body(
                        "cb-allows-custom-value",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-custom", "", cx),
                            animal_items(),
                        )
                        .label("Favorite Animal")
                        .placeholder("Search or type an animal...")
                        .allows_custom_value(true)
                        .description("You can type any animal name, even if it's not in the list")
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Custom Indicator",
                    specimen_body(
                        "cb-custom-indicator",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-indicator", "", cx),
                            animal_items(),
                        )
                        .label("Favorite Animal")
                        .placeholder("Search animals...")
                        .is_open(self.demo_overlay("cb-indicator-open"))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.set_demo_flag("cb-indicator-open", *open);
                            cx.notify();
                        }))
                        .trigger_indicator(|_| {
                            gpui::svg()
                                .path(h::IconName::ChevronsUpDown.path())
                                .size(px(12.))
                                .into_any_element()
                        })
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Custom Value",
                    specimen_body(
                        "cb-custom-value",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-custom-value", "", cx),
                            picker_users(),
                        )
                        .label("User")
                        .placeholder("Search users...")
                        .is_open(self.demo_overlay("cb-custom-open"))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.set_demo_flag("cb-custom-open", *open);
                            cx.notify();
                        }))
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Custom Filtering", "The custom filter matches a case-insensitive substring anywhere in the name.",
                    specimen_body(
                        "cb-custom-filtering",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-filter", "", cx),
                            pets(),
                        )
                        .label("Animal (custom filter)")
                        .placeholder("Search animals...")
                        .filter(|item, input| item.to_lowercase().contains(&input.to_lowercase()))
                        .is_open(self.demo_overlay("cb-filter-open"))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.set_demo_flag("cb-filter-open", *open);
                            cx.notify();
                        }))
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Menu Trigger",
                    specimen_body(
                        "cb-menu-trigger",
                        {
                            let triggers = [
                                ("cb-mt-focus", h::MenuTrigger::Focus, "Focus (default)",
                                    "Popover opens when the input is focused"),
                                ("cb-mt-input", h::MenuTrigger::Input, "Input",
                                    "Popover opens when the user edits the input text"),
                                ("cb-mt-manual", h::MenuTrigger::Manual, "Manual",
                                    "Popover only opens when the trigger button is pressed or arrow keys are used"),
                            ];
                            picker_stack(32.)
                                .children(triggers.into_iter().map(|(id, trigger, title, description)| {
                                    picker_stack(8.)
                                        .child(picker_caption(id, title, cx).font_weight(gpui::FontWeight::MEDIUM))
                                        .child(h::ComboBox::new(self.demo_text(id, "", cx), animal_items())
                                            .label("Favorite Animal")
                                            .placeholder("Search animals...")
                                            .menu_trigger(trigger)
                                            .description(description))
                                }))
                                .into_any_element()
                        },
                        cx,
                    ),
                ),
                (
                    "Form Value", "Choose an animal in each field. The first submits its key and the second submits its display text.",
                    specimen_body(
                        "cb-form-value",
                        {
                            let key = h::ComboBox::new(self.demo_text("cb-form", "", cx), animal_items())
                                .name("animal")
                                .is_required(true)
                                .form_value(h::ComboBoxFormValue::Key)
                                .label("Animal")
                                .placeholder("Select an animal...")
                                .description("Submits the selected key");
                            let text = h::ComboBox::new(self.demo_text("cb-form-text", "", cx), animal_items())
                                .name("animal-text")
                                .is_required(true)
                                .form_value(h::ComboBoxFormValue::Text)
                                .label("Animal (text)")
                                .placeholder("Select an animal...")
                                .description("Submits the selected text");
                            let form = h::Form::new()
                                .field(key.form_field().expect("named key field"))
                                .field(text.form_field().expect("named text field"))
                                .on_submit(cx.listener(|this, data: &h::FormData, _, cx| {
                                    let key = data.text("animal").unwrap_or_default();
                                    let text = data.text("animal-text").unwrap_or_default();
                                    this.set_demo_text_value(
                                        "cb-form-submitted",
                                        format!("Key: {key}. Text: {text}."),
                                    );
                                    cx.notify();
                                }))
                                .child(key)
                                .child(text);
                            let message = self.demo_text_value("cb-form-submitted");
                            picker_stack(16.)
                                .child(
                                    picker_form(form, "cb-form-submit").when(!message.is_empty(), |form| {
                                        form.child(picker_caption("cb-form-result", message, cx))
                                    }),
                                )
                                .into_any_element()
                        },
                        cx,
                    ),
                ),
                (
                    "Validation Behavior",
                    specimen_body(
                        "cb-validation-behavior",
                        picker_stack(32.)
                            .child(combo_validation(self, h::ValidationBehavior::Native, cx))
                            .child(combo_validation(self, h::ValidationBehavior::Allow, cx))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Custom Validation",
                    specimen_body(
                        "cb-custom-validation",
                        picker_stack(16.)
                            .child(required_combo(self, "cb-custom-validation", FieldVariant::Primary, true, cx))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Read Only",
                    specimen_body(
                        "cb-read-only",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-read-only", "Cat", cx),
                            animal_items(),
                        )
                        .label("Favorite Animal")
                        .placeholder("Search animals...")
                        .default_value(["cat"])
                        .is_read_only(true)
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Multiple Selection",
                    specimen_body(
                        "cb-multiple-selection",
                        field_col(vec![h::ComboBox::new(
                            self.demo_text("cb-multi-sel", "", cx),
                            animal_items(),
                        )
                        .label("Favorite Animals")
                        .placeholder("Search animals...")
                        .selection_mode(SelectionMode::Multiple)
                        .is_open(self.demo_overlay("cb-multi-sel-open"))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.set_demo_flag("cb-multi-sel-open", *open);
                            cx.notify();
                        }))
                        .value_content(|value| {
                            if value.is_placeholder {
                                gpui::div()
                                    .text_size(px(14.))
                                    .line_height(px(20.))
                                    .child("No animals selected")
                                    .into_any_element()
                            } else {
                                value.default_children
                            }
                        })
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "In Surface",
                    specimen_body(
                        "cb-in-surface",
                        picker_surface(
                            320.,
                            required_combo(self, "cb-surface", FieldVariant::Secondary, false, cx),
                        ),
                        cx,
                    ),
                ),
                (
                    "Placement",
                    "The list can enter above its field; the placement translation follows the physical side resolved by the viewport positioner.",
                    specimen_body("cb-placement-top", field_col(vec![h::ComboBox::new(
                        self.demo_text("cb-placement-top", "", cx),
                        language_items(),
                    )
                    .label("Language")
                    .placeholder("Pick or type")
                    .placement(h::Placement::Top)
                    .is_open(self.demo_overlay("cb-placement-top-open"))
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.set_demo_flag("cb-placement-top-open", *open);
                        cx.notify();
                    }))
                    .on_selection_change(cx.listener(|this, _key: &SharedString, _, cx| {
                        this.set_demo_flag("cb-placement-top-open", false);
                        cx.notify();
                    }))
                    .into_any_element()]), cx),
                ),
                (
                    "Box Customisation",
                    "The trigger forwards `height`, `padding_x` and `is_bare` to its input, and `row_padding_x` / `row_padding_y` size the rows.",
                    specimen_body("cb-box-customisation", field_col(vec![h::ComboBox::new(
                        self.demo_text("cb-custom-box", "", cx),
                        language_items(),
                    )
                    .label("Compact")
                    .placeholder("Pick one")
                    .height(px(28.))
                    .padding_x(px(4.))
                    .is_bare(true)
                    .row_padding_x(px(16.))
                    .row_padding_y(px(2.))
                    .row_hover_bg(cx.colors().accent.soft())
                    .font_family(crate::app::MONO_FONT)
                    .row_font_family(crate::app::MONO_FONT)
                    .into_any_element()]), cx),
                ),
                (
                    "Minimum Width",
                    "`min_width` replaces the 180px floor the root keeps while it is not full-width, for a compact filter; a full-width combo box has no floor.",
                    specimen_body("cb-min-width", col(vec![h::ComboBox::new(
                        self.demo_text("cb-min-width", "", cx),
                        language_items(),
                    )
                    .label("Filter")
                    .min_width(px(120.))
                    .into_any_element()]), cx),
                ),
                (
                    "Virtualization", "`row_height` makes the list geometry computable, so a uniform `VirtualList` builds only the rows in view. A thousand options, forty pixels each.",
                    specimen_body("cb-virtualization", col(vec![
                        demo_field(
                            h::ComboBox::new(
                                self.demo_text("cb-virtual", "", cx),
                                virtual_picker_items(),
                            )
                            .label("User")
                            .placeholder("Select a user")
                            .max_items(1000)
                            .row_height(px(40.)),
                        ),
                    ]), cx),
                ),
                (
                    "Controlled Selection",
                    specimen_body("cb-controlled-selection", field_col(vec![h::ComboBox::new(
                        self.demo_text("cb-ctl-sel", "", cx),
                        language_items(),
                    )
                    .label("Languages")
                    .placeholder("Select languages")
                    .selection_mode(SelectionMode::Multiple)
                    .selected_keys(cb_multi.iter().cloned())
                    .on_selection_change_all(cx.listener(|this, keys: &[SharedString], _, cx| {
                        this.set_demo_selection("cb-multi", keys.to_vec());
                        cx.notify();
                    }))
                    .into_any_element()]), cx),
                ),
                (
                    "Value Render Props", "Pick a language with the pointer or keyboard, or clear the input. The value below follows the controlled selection.",
                    specimen_body("cb-value-render", field_col(vec![h::ComboBox::new(
                        self.demo_text("cb-value", "Rust", cx),
                        language_items(),
                    )
                    .label("Language")
                    .placeholder("Select a language")
                    .selected_keys(cb_value.iter().cloned())
                    .on_selection_change_all(cx.listener(
                        |this, keys: &[SharedString], _, cx| {
                            this.set_demo_selection("cb-value", keys.to_vec());
                            cx.notify();
                        },
                    ))
                    .value_content(|value| {
                        if value.is_placeholder {
                            gpui::div()
                                .text_size(px(14.))
                                .child("No language selected")
                                .into_any_element()
                        } else {
                            value.default_children
                        }
                    })
                    .into_any_element()]), cx),
                ),
                (
                    "Long Value Content",
                    "The default `ComboBox.Value` render-prop content follows HeroUI's wrap-break-word contract and grows for long selected labels.",
                    specimen_body("cb-long-value", col(vec![
                        gpui::div()
                            .w(px(260.))
                            .child(
                                h::ComboBox::new(
                                    self.demo_text("cb-long-value", "", cx),
                                    vec![
                                        h::PickerItem::new(
                                            "long",
                                            "A project name that is intentionally long enough to wrap",
                                        ),
                                        h::PickerItem::new("short", "Short option"),
                                    ],
                                )
                                .label("Project")
                                .placeholder("Choose one")
                                .default_value(["long"])
                                .value_content(|value| value.default_children),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Basic Usage", "The plainest combo box: a labeled input over a two-item list, uncontrolled, with the trigger opening the same filtered list.",
                    specimen_body("cb-basic-usage", field_col(vec![h::ComboBox::new(
                        self.demo_text("cb-basic", "", cx),
                        vec![
                            h::PickerItem::new("cat", "Cat"),
                            h::PickerItem::new("dog", "Dog"),
                        ],
                    )
                    .label("Favorite Animal")
                    .placeholder("Search animals...")
                    .into_any_element()]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius` is the detached panel's corner; the trigger is the inner input's box and keeps the field chrome's own.",
                    specimen_body("cb-styling", field_col(vec![h::ComboBox::new(
                        self.demo_text("cb-styling", "", cx),
                        language_items(),
                    )
                    .label("Language")
                    .placeholder("Pick or type")
                    .radius(px(8.))
                    .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_select(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let sel_picked = self
            .demo_strings
            .get("sel-picked")
            .cloned()
            .unwrap_or_else(|| "california".into());
        let sel_open = self.demo_flag("sel-open", false);
        let is_open = self.select_open;
        let sel_multi = self
            .demo_selections
            .get("sel-controlled-multi")
            .cloned()
            .unwrap_or_else(|| vec!["california".into(), "texas".into()]);
        component_doc_page!(
            "Select",
            crate::pages::Page::Select.description(),
            crate::pages::Page::Select.import_line(),
            vec![
                // v3's Usage is an uncontrolled "State" select over six
                // states; `is_open` stays wired for the overlay deep link.
                (
                    "Usage", "Use the arrow keys and Enter or Space to select a state. Selection closes the list and keeps focus on the trigger. Enabled options use the pinned 98% press scale over 250ms ease-out-quart inside a stable row slot. Values use 16px text with 24px lines below a 640px viewport and 14px text with 20px lines at larger widths. Options stay at 14px with 20px lines. Section headers use 12px text with 16px lines and keep their own spacing. The popup flips near window edges and scrolls to keep options reachable in short windows.",
                    specimen_body("sel-main", field_col(vec![h::Select::new("sel-main", state_items())
                        .label("State")
                        .placeholder("Select one")
                        .is_open(is_open)
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.select_open = *open;
                            cx.notify();
                        }))
                        .on_selection_change(cx.listener(|this, _key: &Option<SharedString>, _, cx| {
                            this.select_open = false;
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Variants",
                    picker_stack(16.)
                        .children(FieldVariant::ALL.iter().filter_map(|variant| {
                            let key = format!("sel-variant-{variant:?}");
                            crate::control::specimen_wanted(&key, cx).then(|| {
                                h::Select::new(el_id(format!("sel-{variant:?}")), numbered_options(2))
                                    .label(format!("{} variant", variant.label()))
                                    .placeholder("Select one")
                                    .variant(*variant)
                            })
                        }))
                        .into_any_element(),
                ),
                (
                    "Full Width",
                    specimen_body(
                        "sel-full-width",
                        gpui::div()
                            .w(px(400.))
                            .max_w_full()
                            .child(
                                h::Select::new("sel-full", options(&["Cat", "Dog", "Bird"]))
                                    .label("Favorite Animal")
                                    .placeholder("Select one")
                                    .full_width(true),
                            )
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "With Description",
                    specimen_body(
                        "sel-description",
                        field_col(vec![h::Select::new("sel-desc", state_items())
                            .label("State")
                            .placeholder("Select one")
                            .description("Select your state of residence")
                            .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Required",
                    specimen_body(
                        "sel-required",
                        picker_stack(16.)
                            .child(required_states(self, false, cx))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Disabled",
                    specimen_body(
                        "sel-disabled",
                        picker_stack(16.)
                            .child(
                                h::Select::new("sel-disabled", state_items())
                                    .label("State")
                                    .placeholder("Select one")
                                    .is_disabled(true)
                                    .default_value(Some("california".into())),
                            )
                            .child(
                                h::Select::new("sel-disabled-multiple", destinations())
                                    .label("Countries to Visit")
                                    .placeholder("Select countries")
                                    .selection_mode(SelectionMode::Multiple)
                                    .is_disabled(true)
                                    .default_selected_keys([
                                        "argentina".into(),
                                        "japan".into(),
                                        "france".into(),
                                    ]),
                            )
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "With Disabled Options",
                    specimen_body(
                        "sel-disabled-options",
                        field_col(vec![h::Select::new(
                            "sel-disabled-opts",
                            options(&["Dog", "Cat", "Bird", "Kangaroo", "Elephant", "Tiger"]),
                        )
                        .label("Animal")
                        .placeholder("Select an animal")
                        .disabled_keys([SharedString::from("cat"), SharedString::from("kangaroo")])
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Multiple Select",
                    specimen_body(
                        "sel-multiple-select",
                        field_col(vec![h::Select::new("sel-multiple", destinations())
                            .label("Countries to Visit")
                            .placeholder("Select countries")
                            .selection_mode(SelectionMode::Multiple)
                            .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "With Sections",
                    specimen_body(
                        "sel-sections",
                        field_col(vec![h::Select::new("sel-sections", countries())
                            .label("Country")
                            .placeholder("Select a country")
                            .section_before("usa", "North America")
                            .section_before("uk", "Europe")
                            .section_before("japan", "Asia")
                            .is_open(self.demo_overlay("sel-sections-open"))
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.set_demo_flag("sel-sections-open", *open);
                                cx.notify();
                            }))
                            .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Controlled", "The owner keeps the selected key. The caption shows the matching label.",
                    specimen_body(
                        "sel-controlled",
                        picker_stack(8.)
                            .child(
                                h::Select::new("sel-controlled", controlled_states())
                                    .label("State (controlled)")
                                    .placeholder("Select a state")
                                    .value(Some(sel_picked.clone().into()))
                                    .on_selection_change(cx.listener(
                                        |this, key: &Option<SharedString>, _, cx| {
                                            this.set_demo_text_value(
                                                "sel-picked",
                                                key.clone().unwrap_or_default().to_string(),
                                            );
                                            cx.notify();
                                        },
                                    )),
                            )
                            .child(picker_caption(
                                "sel-selection-status",
                                selected_label(&controlled_states(), &sel_picked),
                                cx,
                            ))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Controlled Multiple",
                    specimen_body(
                        "sel-controlled-multiple",
                        picker_stack(16.)
                            .child(
                                h::Select::new("sel-ctl-multi", controlled_states())
                                    .label("States (controlled multiple)")
                                    .placeholder("Select states")
                                    .selection_mode(SelectionMode::Multiple)
                                    .selected_keys(sel_multi.iter().cloned())
                                    .on_selection_change_all(cx.listener(
                                        |this, keys: &[SharedString], _, cx| {
                                            this.set_demo_selection("sel-controlled-multi", keys.to_vec());
                                            cx.notify();
                                        },
                                    )),
                            )
                            .child(picker_caption(
                                "sel-multiple-status",
                                selected_keys_caption(&sel_multi),
                                cx,
                            ))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Controlled Open State",
                    specimen_body(
                        "sel-open",
                        picker_stack(16.)
                            .items_start()
                            .child(
                                h::Select::new("sel-open", state_items())
                                    .label("State")
                                    .placeholder("Select one")
                                    .is_open(sel_open)
                                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                        this.set_demo_flag("sel-open", *open);
                                        cx.notify();
                                    }))
                                    .full_width(true),
                            )
                            .child(
                                h::Button::new("sel-open-btn")
                                    .label(if sel_open {
                                        "Close Select"
                                    } else {
                                        "Open Select"
                                    })
                                    .on_press(cx.listener(move |this, _, _, cx| {
                                        this.set_demo_flag("sel-open", !sel_open);
                                        cx.notify();
                                    })),
                            )
                            .child(picker_caption(
                                "sel-open-status",
                                if sel_open {
                                    "Select is open"
                                } else {
                                    "Select is closed"
                                },
                                cx,
                            ))
                            .into_any_element(),
                        cx,
                    ),
                ),
                (
                    "Asynchronous Loading", "Open the picker to load a second page of local sample data.",
                    specimen_body(
                        "sel-async-loading",
                        field_col(vec![h::Select::new(
                            "sel-async",
                            pokemon_page(self.demo_flag("sel-async", false)),
                        )
                        .label("Pick a Pokemon")
                        .placeholder("Select a Pokemon")
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            picker_open(this, "sel-async", *open, cx);
                        }))
                        .when(self.picker_loads.contains_key("sel-async"), |picker| {
                            picker.trigger_indicator(|_| h::Spinner::new("sel-async-spinner").size(Size::Sm).into_any_element())
                        })
                        .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Custom Indicator",
                    specimen_body(
                        "sel-custom-indicator",
                        field_col(vec![h::Select::new("sel-indicator", state_items())
                            .label("State")
                            .placeholder("Select one")
                            .is_open(self.demo_overlay("sel-indicator-open"))
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.set_demo_flag("sel-indicator-open", *open);
                                cx.notify();
                            }))
                            .trigger_indicator(|_| {
                                gpui::svg()
                                    .path(h::IconName::ChevronsUpDown.path())
                                    .size(px(16.))
                                    .into_any_element()
                            })
                            .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "With Clear Button", "Clear the selection with the close control or Backspace/Delete on the closed trigger. The close icon scales on press. An empty selection retains the control's layout space.",
                    specimen_body(
                        "sel-clear",
                        field_col(vec![h::Select::new("sel-clear", state_items())
                            .label("State")
                            .placeholder("Select one")
                            .default_value(Some("california".into()))
                            .clear_button(h::SelectClearButton::new())
                            .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "Custom Value",
                    specimen_body(
                        "sel-custom-value",
                        field_col(vec![h::Select::new("sel-value", picker_users())
                            .label("User")
                            .placeholder("Select a user")
                            .value_content(|value| match value.selected_indices.first() {
                                Some(&i) => {
                                    let users = picker_users();
                                    let name = users[i].label().clone();
                                    gpui::div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(
                                            h::Avatar::new("sel-chosen-user")
                                                .name(name.clone())
                                                .size(Size::Sm),
                                        )
                                        .child(name)
                                        .into_any_element()
                                }
                                None => value.default_children,
                            })
                            .into_any_element()]),
                        cx,
                    ),
                ),
                (
                    "In Surface",
                    specimen_body(
                        "sel-in-surface",
                        picker_surface(320., required_states(self, true, cx)),
                        cx,
                    ),
                ),
                (
                    "Placement",
                    "The list can enter above its trigger; the placement translation follows the physical side resolved by the viewport positioner.",
                    specimen_body("sel-placement-top", field_col(vec![h::Select::new(
                        "sel-placement-top",
                        language_items(),
                    )
                    .label("Language")
                    .placeholder("Choose one")
                    .placement(h::Placement::Top)
                    .is_open(self.demo_overlay("sel-placement-top-open"))
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.set_demo_flag("sel-placement-top-open", *open);
                        cx.notify();
                    }))
                    .on_selection_change(cx.listener(|this, _key: &Option<SharedString>, _, cx| {
                        this.set_demo_flag("sel-placement-top-open", false);
                        cx.notify();
                    }))
                    .into_any_element()]), cx),
                ),
                (
                    "Long Values & Option Focus",
                    "Selected option labels keep the normal foreground and use a check indicator. Long selected values and natural-height option rows wrap inside the available width instead of being clipped.",
                    specimen_body("sel-long-values", col(vec![
                        gpui::div()
                            .w(px(260.))
                            .child(
                                h::Select::new(
                                    "sel-long-values",
                                    vec![
                                        h::PickerItem::new(
                                            "long",
                                            "A project name that is intentionally long enough to wrap",
                                        ),
                                        h::PickerItem::new("short", "Short option"),
                                    ],
                                )
                                .label("Project")
                                .default_value(Some("long".into()))
                                .is_open(self.demo_overlay("sel-long-values-open"))
                                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                    this.set_demo_flag("sel-long-values-open", *open);
                                    cx.notify();
                                }))
                                .on_selection_change(cx.listener(
                                    |this, _key: &Option<SharedString>, _, cx| {
                                        this.set_demo_flag("sel-long-values-open", false);
                                        cx.notify();
                                    },
                                )),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Box Customisation",
                    "`height`, `padding_x` and `is_bare` size the trigger; `row_padding_x` / `row_padding_y` size its option rows. This 28px bare trigger uses 12px trigger and row text, 8px row insets and 4px panel padding.",
                    specimen_body("sel-box-customisation", field_col(vec![h::Select::new("sel-custom-box", language_items())
                        .label("Compact")
                        .placeholder("Choose one")
                        .height(px(28.))
                        .padding_x(px(4.))
                        .is_bare(true)
                        .trigger_text_size(px(12.))
                        .row_text_size(px(12.))
                        .panel_padding(px(4.))
                        .row_height(px(28.))
                        .row_padding_x(px(8.))
                        .row_padding_y(px(2.))
                        .row_hover_bg(cx.colors().accent.soft())
                        .font_family(crate::app::MONO_FONT)
                        .row_font_family(crate::app::MONO_FONT)
                        .is_open(self.demo_overlay("sel-custom-box-open"))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.set_demo_flag("sel-custom-box-open", *open);
                            cx.notify();
                        }))
                        .on_selection_change(cx.listener(|this, _key: &Option<SharedString>, _, cx| {
                            this.set_demo_flag("sel-custom-box-open", false);
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Hover Colours",
                    "`trigger_hover_bg` names the fill a hovered trigger fades to, in place of `--field-hover`; focused, invalid and disabled triggers keep their own chrome. `row_hover_bg` does the same for the option rows.",
                    specimen_body("sel-hover-colours", field_col(vec![h::Select::new("sel-hover-colours", language_items())
                        .label("Language")
                        .placeholder("Choose one")
                        .trigger_hover_bg(cx.colors().accent.soft())
                        .row_hover_bg(cx.colors().accent.soft())
                        .into_any_element()]), cx),
                ),
                (
                    "Virtualization", "`row_height` makes the list geometry computable, so gpui's `uniform_list` builds only the rows in view. A thousand options, forty pixels each. The list sizes to the available height. Options remain reachable with the keyboard and mouse wheel.",
                    specimen_body("sel-virtualization", col(vec![
                        demo_field(
                            h::Select::new("sel-virtual", virtual_picker_items())
                                .label("User")
                            .placeholder("Choose one")
                                .row_height(px(40.)),
                        ),
                    ]), cx),
                ),
                (
                    "Row Leading Content",
                    "`item_leading` draws an element before each option's label — v3's `ListBox.Item` render function. The closure takes the row's key and whether it is selected, and returns `None` for a row that takes none.",
                    specimen_body("sel-item-leading", field_col(vec![
                        h::Select::new("sel-leading", swatch_picker_items())
                            .label("Accent")
                            .placeholder("Choose one")
                            .is_open(self.demo_overlay("sel-leading-open"))
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.set_demo_flag("sel-leading-open", *open);
                                cx.notify();
                            }))
                            .on_selection_change(cx.listener(|this, _key: &Option<SharedString>, _, cx| {
                                this.set_demo_flag("sel-leading-open", false);
                                cx.notify();
                            }))
                            .item_leading(|key, _| {
                                Some(
                                    gpui::div()
                                        .size(px(14.))
                                        .rounded(px(4.))
                                        .bg(swatch_colour(key))
                                        .into_any_element(),
                                )
                            })
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Icon-only Options",
                    "Custom row content keeps each option's accessible label and typeahead. The Select still owns selection and its indicator.",
                    specimen_body("sel-icon-only", field_col(vec![
                        h::Select::new("sel-icon-only", swatch_picker_items())
                            .aria_label("Accent")
                            .is_open(self.demo_overlay("sel-icon-open"))
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.set_demo_flag("sel-icon-open", *open);
                                cx.notify();
                            }))
                            .on_selection_change(cx.listener(|this, _: &Option<SharedString>, _, cx| {
                                this.set_demo_flag("sel-icon-open", false);
                                cx.notify();
                            }))
                            .placeholder("Choose one")
                            .panel_gap(px(4.))
                            .panel_min_width(px(64.))
                            .item_content(|key, _, _, _| gpui::div()
                                .flex_1().h(px(16.))
                                .child(gpui::div().size(px(16.)).rounded(px(4.)).bg(swatch_colour(key)))
                                .into_any_element())
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Wrapping Trigger",
                    "The trigger is a `min-h` box, so `padding_y` leaves a single-line value at 36px and only grows a value that has wrapped — v3's `py-2`. The narrow field below forces the wrap.",
                    specimen_body("sel-padding-y", col(vec![
                        gpui::div().w(px(180.)).child(
                            h::Select::new("sel-wrap", layout_picker_items())
                                .label("Layout")
                                .default_value(Some("side".into()))
                                .padding_y(px(8.))
                                .full_width(true),
                        ).into_any_element(),
                    ]), cx),
                ),
                (
                    "Custom Trigger Indicator",
                    specimen_body("sel-trigger-indicator", field_col(vec![
                        h::Select::new("sel-trigger-indicator", language_items())
                            .label("Language")
                            .placeholder("Choose one")
                            .is_open(self.demo_overlay("sel-trigger-indicator-open"))
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.set_demo_flag("sel-trigger-indicator-open", *open);
                                cx.notify();
                            }))
                            .on_selection_change(cx.listener(|this, _key: &Option<SharedString>, _, cx| {
                                this.set_demo_flag("sel-trigger-indicator-open", false);
                                cx.notify();
                            }))
                            .trigger_indicator(|is_open| {
                                gpui::div()
                                    .text_size(px(16.))
                                    .child(if is_open { "−" } else { "+" })
                                    .into_any_element()
                            })
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Uncontrolled",
                    specimen_body("sel-uncontrolled", field_col(vec![h::Select::new("sel-unc", language_items())
                        .label("Language")
                        .placeholder("Choose one")
                        .default_value(Some(SharedString::from("rust")))
                        .into_any_element()]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius` is the detached panel's corner; the trigger keeps the field chrome's own.",
                    specimen_body("sel-styling", field_col(vec![h::Select::new("sel-styling", language_items())
                        .label("Language")
                        .placeholder("Choose one")
                        .radius(px(8.))
                        .into_any_element()]), cx),
                ),
                (
                    "Intrinsic Panel Width",
                    "HeroGPUI extension, not a HeroUI v3 example: `fit_panel_width(true)` measures options, icons, and indicators so narrow triggers expand their detached panel without wrapping labels (`intrinsic_panel_width` exposes the same measurement directly).",
                    specimen_body("sel-fit-width", col(vec![
                        gpui::div().w(px(140.)).child(
                            h::Select::new("sel-fit-width", swatch_picker_items())
                                .label("Accent")
                                .placeholder("Pick")
                                .full_width(true)
                                .fit_panel_width(true)
                                .item_leading(|key, _| {
                                    Some(
                                        gpui::div()
                                            .size(px(14.))
                                            .rounded(px(4.))
                                            .bg(swatch_colour(key))
                                            .into_any_element(),
                                    )
                                }),
                        ).into_any_element(),
                    ]), cx),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}

#[cfg(test)]
mod async_tests {
    use super::*;
    #[gpui::test]
    fn picker_requests_replace_stale_queries_and_cancel_on_close(cx: &mut gpui::TestAppContext) {
        cx.update(herogpui_theme::ThemeProvider::init);
        let gallery = cx.new(Gallery::new);
        let advance = |cx: &mut gpui::TestAppContext, ms| {
            cx.run_until_parked();
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(ms));
            cx.run_until_parked();
        };
        gallery.update(cx, |g, cx| {
            request_picker_page(g, "ac-async", "Luke", cx);
            picker_open(g, "sel-async", true, cx);
            picker_open(g, "cb-async", true, cx);
        });
        advance(cx, 200);
        gallery.update(cx, |g, cx| {
            request_picker_page(g, "ac-async", "YODA", cx);
            picker_open(g, "cb-async", false, cx);
        });
        advance(cx, 150);
        gallery.read_with(cx, |g, _| {
            assert_eq!(g.picker_loads.len(), 1);
            assert_eq!(pokemon_page(g.demo_flag("sel-async", false)).len(), 20);
            assert!(!g.demo_flag("cb-async", false));
            assert!(g.demo_text_value("ac-async").is_empty());
        });
        advance(cx, 200);
        gallery.read_with(cx, |g, _| {
            assert!(g.picker_loads.is_empty());
            assert_eq!(g.demo_text_value("ac-async"), "yoda");
            assert!(character_page(g.demo_flag("ac-async", false))
                .iter()
                .any(|item| item.label() == "Yoda"));
        });
    }
}
