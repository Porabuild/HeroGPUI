//! Date and time gallery pages.

use super::forms::pending_submit;
use super::*;

// @internationalized/date uses region-specific weekend endpoints. Convert
// the pinned table to weekday_index's Monday-first order once per render.
fn weekend_days(tag: &str) -> [usize; 2] {
    let Ok(mut locale) = tag.replace('_', "-").parse::<icu_locale::Locale>() else {
        return [5, 6];
    };
    icu_locale::LocaleExpander::new_extended().maximize(&mut locale.id);
    match locale.id.region.as_ref().map(|region| region.as_str()) {
        Some("AF") => [3, 4],
        Some("IR") => [4, 4],
        Some(
            "AE" | "BH" | "DZ" | "EG" | "IL" | "IQ" | "JO" | "KW" | "LY" | "OM" | "QA" | "SA"
            | "SD" | "SY" | "YE",
        ) => [4, 5],
        _ => [5, 6],
    }
}

fn booking_unavailable(date: h::Date, weekend: [usize; 2]) -> bool {
    weekend.contains(&h::weekday_index(date)) || matches!(date.day, 5 | 6 | 12 | 13 | 14 | 20)
}

fn booking_legend(
    id: &'static str,
    label: &'static str,
    selection: Option<String>,
    cx: &gpui::App,
) -> gpui::Div {
    let colors = cx.colors();
    gpui::div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            gpui::div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(16.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(colors.muted)
                .children(
                    [
                        (label, colors.muted),
                        ("Weekend/Unavailable", colors.default.color),
                    ]
                    .into_iter()
                    .map(|(text, color)| {
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child(gpui::div().size(px(8.)).rounded_full().bg(color))
                            .child(text)
                    }),
                ),
        )
        .when_some(selection, |legend, value| {
            legend.child(
                h::Button::new(id)
                    .size(Size::Sm)
                    .variant(Variant::Primary)
                    .label(format!("Book {value}")),
            )
        })
}

fn format_range_caption(start: Option<h::Date>, end: Option<h::Date>) -> String {
    let Some((start, end)) = start.zip(end) else {
        return "Selected: No date selected".into();
    };
    let first = h::month_abbr(start.month);
    let last = h::month_abbr(end.month);
    let span = if start == end {
        format!("{first} {}, {}", start.day, start.year)
    } else if start.year != end.year {
        format!(
            "{first} {}, {} – {last} {}, {}",
            start.day, start.year, end.day, end.year
        )
    } else if start.month != end.month {
        format!("{first} {} – {last} {}, {}", start.day, end.day, end.year)
    } else {
        format!("{first} {} – {}, {}", start.day, end.day, end.year)
    };
    format!("Selected: {span}")
}

fn picker_options(gallery: &mut Gallery, range: bool, cx: &mut Context<'_, Gallery>) -> AnyElement {
    let (id, unit_key, cycle_key, zone_key, zeros_key, start_key) = if range {
        (
            "drp-format",
            "drp-unit",
            "drp-cycle",
            "drp-zone",
            "drp-zeros",
            "drp-clock-start",
        )
    } else {
        (
            "dp-format",
            "dp-unit",
            "dp-cycle",
            "dp-zone",
            "dp-zeros",
            "dp-clock",
        )
    };
    let (unit, precision) = match gallery.demo_text_value(unit_key).as_str() {
        "Day" => ("Day", None),
        "Hour" => ("Hour", Some(h::TimeGranularity::Hour)),
        "Second" => ("Second", Some(h::TimeGranularity::Second)),
        _ => ("Minute", Some(h::TimeGranularity::Minute)),
    };
    let (cycle_name, cycle) = if gallery.demo_text_value(cycle_key) == "24-hour" {
        ("24-hour", h::HourCycle::H24)
    } else {
        ("12-hour", h::HourCycle::H12)
    };
    let hide_zone = gallery.demo_flag(zone_key, false);
    let zeros = gallery.demo_flag(zeros_key, false);
    let mut clock = |key: &'static str, hour| {
        gallery
            .demo_time
            .entry(key)
            .or_insert_with(|| cx.new(|cx| h::TimeState::with_value(cx, h::Time::new(hour, 45))))
            .clone()
    };
    let times = precision.map(|_| {
        (
            clock(start_key, 8),
            range.then(|| clock("drp-clock-end", 18)),
        )
    });
    let mut root = gpui::div().flex().flex_col().gap(px(16.)).max_w_full();
    if range {
        let year = if precision.is_some() { 2026 } else { 2025 };
        let dates = (h::Date::new(year, 2, 3), h::Date::new(year, 2, 10));
        let state = gallery
            .demo_range
            .entry(id)
            .or_insert_with(|| {
                cx.new(|cx| h::DateRangeState::with_range(cx, Some(dates.0), Some(dates.1)))
            })
            .clone();
        let caption = format_range_caption(state.read(cx).start, state.read(cx).end);
        let owner = cx.entity().downgrade();
        let mut picker = h::DateRangePicker::new(state)
            .sx(|root| root.max_w_full())
            .label("Date range")
            .start_name("startDate")
            .end_name("endDate")
            .should_force_leading_zeros(zeros)
            .popover_footer(gpui::div().mt(px(4.)).child(h::Description::new(caption)))
            .on_change(move |_, cx| {
                let _ = owner.update(cx, |_, cx| cx.notify());
            });
        if let (Some(precision), Some((start, Some(end)))) = (precision, times) {
            picker = picker
                .time_range(start, end, precision, cycle)
                .time_labels("Start Time", "End Time");
            if !hide_zone {
                picker = picker.time_zone_label("UTC");
            }
        }
        // Reserve space for both endpoints, keeping the trigger reachable on narrow stages.
        let width = match unit {
            "Day" => 320.,
            "Hour" => 406.,
            "Second" => 510.,
            _ => 454.,
        };
        let width = if zeros && precision.is_some() {
            width + 52.
        } else {
            width
        };
        root = root
            .w_full()
            .child(gpui::div().w(px(width)).max_w_full().child(picker))
            .child(h::Separator::new().my(px(20.)))
            .child(
                gpui::div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(cx.colors().muted)
                    .child("Format Options"),
            );
    } else {
        let mut picker = h::DatePicker::new(gallery.demo_calendar(id, cx))
            .name("date")
            .label("Date and time")
            .default_value(h::Date::new(2026, 2, 3))
            .should_force_leading_zeros(zeros);
        if let (Some(precision), Some((start, _))) = (precision, times) {
            picker = picker.time(start, precision, cycle).time_label("Time");
            if !hide_zone {
                picker = picker.time_zone_label("UTC");
            }
        }
        root = root
            .w(px(320.))
            .child(gpui::div().w(px(288.)).max_w_full().child(picker));
    }
    let choices = gpui::div().flex().flex_wrap().gap(px(16.)).children(
        [
            (
                unit_key,
                "Granularity",
                unit,
                &["Day", "Hour", "Minute", "Second"][..],
            ),
            (
                cycle_key,
                "Hour cycle",
                cycle_name,
                &["12-hour", "24-hour"][..],
            ),
        ]
        .into_iter()
        .map(|(key, label, value, options)| {
            gpui::div().w(px(120.)).child(
                h::Select::new(
                    key,
                    options
                        .iter()
                        .map(|&option| h::PickerItem::new(option, option))
                        .collect(),
                )
                .label(label)
                .variant(FieldVariant::Secondary)
                .full_width(true)
                .value(Some(value.into()))
                .on_change(cx.listener(
                    move |gallery, choice: &Option<SharedString>, _, cx| {
                        if let Some(choice) = choice {
                            if key == unit_key && choice.as_ref() != value {
                                gallery.demo_time.remove(start_key);
                                if range {
                                    gallery.demo_time.remove("drp-clock-end");
                                    gallery.demo_range.remove(id);
                                } else {
                                    gallery.demo_calendar.remove(id);
                                }
                            }
                            gallery.set_demo_text_value(key, choice.to_string());
                            cx.notify();
                        }
                    },
                )),
            )
        })
        .collect::<Vec<_>>(),
    );
    let switches = gpui::div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .children(
            [
                (zone_key, "Hide timezone", hide_zone),
                (zeros_key, "Force leading zeros", zeros),
            ]
            .into_iter()
            .map(|(key, label, selected)| {
                h::Switch::new(key)
                    .label(label)
                    .is_selected(selected)
                    .on_change(cx.listener(move |gallery, checked: &bool, _, cx| {
                        gallery.set_demo_flag(key, *checked);
                        cx.notify();
                    }))
            })
            .collect::<Vec<_>>(),
        );
    root.child(choices).child(switches).into_any_element()
}

fn appointment_invalid(date: h::Date, today: h::Date) -> bool {
    h::days_from_civil(&date) < h::days_from_civil(&today)
}

fn set_appointment(
    state: &gpui::Entity<h::CalendarState>,
    value: Option<h::Date>,
    cx: &mut gpui::App,
) {
    state.update(cx, |calendar, cx| {
        calendar.selected = value;
        calendar.selected_dates = value.into_iter().collect();
        if let Some(date) = value {
            calendar.set_anchor(date);
        }
        cx.notify();
    });
}

fn submit_appointment(
    gallery: &mut Gallery,
    data: &h::FormData,
    _: &mut gpui::Window,
    cx: &mut Context<'_, Gallery>,
) {
    let state = gallery.demo_calendar["dp-form"].clone();
    let Some(date) = state.read(cx).selected else {
        return;
    };
    if gallery.appointment_submission.is_some()
        || appointment_invalid(date, gallery.demo_today(cx))
        || data.text("appointmentDate").as_deref() != Some(date.format_iso().as_str())
    {
        return;
    }
    gallery.appointment_submission = Some(cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(1200))
            .await;
        let _ = this.update(cx, |gallery, cx| {
            gallery.appointment_submission = None;
            set_appointment(&state, None, cx);
            cx.notify();
        });
    }));
    cx.notify();
}

fn trip_invalid(start: h::Date, end: h::Date, today: h::Date) -> bool {
    appointment_invalid(start, today) || h::days_from_civil(&end) < h::days_from_civil(&start)
}

fn submit_trip(
    gallery: &mut Gallery,
    data: &h::FormData,
    _: &mut gpui::Window,
    cx: &mut Context<'_, Gallery>,
) {
    let state = gallery.demo_range["drp-form"].clone();
    let range = state.read(cx);
    let Some((start, end)) = range.start.zip(range.end) else {
        return;
    };
    if gallery.trip_submission.is_some()
        || trip_invalid(start, end, gallery.demo_today(cx))
        || data.text("tripStartDate").as_deref() != Some(start.format_iso().as_str())
        || data.text("tripEndDate").as_deref() != Some(end.format_iso().as_str())
    {
        return;
    }
    gallery.trip_submission = Some(cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(1200))
            .await;
        let _ = this.update(cx, |gallery, cx| {
            gallery.trip_submission = None;
            state.update(cx, |range, cx| {
                range.start = None;
                range.end = None;
                range.hovered = None;
                cx.notify();
            });
            cx.notify();
        });
    }));
    cx.notify();
}

/// The four duration controls keep independent values, including when
/// both examples share a page. The calendar state survives a size change.
fn duration_view(
    gallery: &mut Gallery,
    id: &'static str,
    initial: h::VisibleDuration,
    cx: &mut Context<'_, Gallery>,
    render: impl FnOnce(h::VisibleDuration) -> AnyElement,
) -> AnyElement {
    let days = matches!(initial, h::VisibleDuration::Days(_));
    let (unit, choices) = if days {
        ("day", [1, 5, 7, 8, 10, 14, 21])
    } else {
        ("week", [1, 2, 3, 4, 5, 6, 8])
    };
    let count = gallery
        .demo_text_value(id)
        .parse()
        .ok()
        .filter(|n| choices.contains(n))
        .unwrap_or_else(|| initial.count());
    let items = choices
        .into_iter()
        .map(|n| {
            let suffix = if n == 1 { "" } else { "s" };
            h::PickerItem::new(n.to_string(), format!("{n} {unit}{suffix}"))
        })
        .collect();
    let select = h::Select::new(id, items)
        .label(format!("Visible {unit}s"))
        .full_width(true)
        .value(Some(count.to_string().into()))
        .on_change(
            cx.listener(move |this, value: &Option<SharedString>, _, cx| {
                if let Some(value) = value {
                    this.set_demo_text_value(id, value.to_string());
                    cx.notify();
                }
            }),
        );
    gpui::div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(24.))
        .child(gpui::div().w(px(160.)).child(select))
        .child(render(if days {
            h::VisibleDuration::Days(count)
        } else {
            h::VisibleDuration::Weeks(count)
        }))
        .into_any_element()
}

impl Gallery {
    // Date and time
    // -----------------------------------------------------------------------

    pub fn page_calendar(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let today = self.demo_today(cx);
        let focused = self.calendar_focus;
        component_doc_page!(
            "Calendar",
            crate::pages::Page::Calendar.description(),
            crate::pages::Page::Calendar.import_line(),
            vec![
                (
                    "Usage",
                    "The heading comes first. Use the two buttons on the right to change months. Weekday labels use 12px medium text and dates use 14px medium text.",
                    specimen_body("cal-usage", col(vec![
                        h::Calendar::new(self.demo_calendar("cal-usage", cx))
                            .on_change(cx.listener(
                                |this, d: &Option<h::Date>, _, cx| {
                                    this.cal_picked = *d;
                                    cx.notify();
                                },
                            ))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Disabled", "A disabled calendar keeps the current month readable but rejects presses, arrows, and leaves the tab order.",
                    specimen_body("cal-disabled", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::Calendar::new(self.demo_calendar("cal-disabled", cx))
                                .default_value(today)
                                .is_disabled(true),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("Calendar is disabled").id("cal-disabled-caption")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Read Only", "A read-only calendar stays focusable and navigable but rejects mutations.",
                    specimen_body("cal-readonly", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::Calendar::new(self.demo_calendar("cal-readonly", cx))
                                .default_value(today)
                                .is_read_only(true),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("Calendar is read-only").id("cal-readonly-caption")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Default Value",
                    "The seven 36px day columns align with the weekday headings without horizontal gaps.",
                    specimen_body("cal-default", h::Calendar::new(self.demo_calendar("cal-default", cx))
                        .default_value(h::Date::new(2025, 2, 14))
                        .into_any_element(), cx),
                ),
                (
                    "Year Picker",
                    specimen_body("cal-year-picker", col(vec![h::Calendar::new(self.demo_calendar("cal-year-picker", cx))
                        .is_year_picker_open(self.cal_year_picker)
                        .on_year_picker_open_change(cx.listener(
                            |this, open: &bool, _, cx| {
                                this.cal_year_picker = *open;
                                cx.notify();
                            },
                        ))
                        .into_any_element()]), cx),
                ),
                (
                    "Controlled",
                    specimen_body("cal-controlled", {
                        let state = self.demo_calendar("cal-controlled", cx);
                        let selected = state.read(cx).selected;
                        let week = h::week_start(today, h::Weekday::default());
                        let month = h::Date::new(today.year, today.month, 1);
                        let christmas = h::Date::new(2025, 12, 25);
                        let preset = |id: &'static str, label: &'static str, date: Option<h::Date>| {
                            let state = state.clone();
                            h::Button::new(id).label(label).on_press(cx.listener(move |this, _, _, cx| {
                                set_appointment(&state, date, cx);
                                if let Some(date) = date {
                                    this.controlled_calendar_focus = date;
                                }
                                cx.notify();
                            }))
                        };
                        let shortcuts = h::ButtonGroup::new().id("cal-presets")
                            .variant(Variant::Tertiary).full_width(true).size(Size::Sm)
                            .button(preset("cal-today", "Today", Some(today)))
                            .button(preset("cal-week", "Week", Some(week)))
                            .button(preset("cal-month", "Month", Some(month)));
                        let actions = gpui::div().flex().gap(px(8.))
                            .child(preset("cal-set-today", "Set Today", Some(today)).size(Size::Sm).variant(Variant::Secondary))
                            .child(preset("cal-christmas", "Set Christmas", Some(christmas)).size(Size::Sm).variant(Variant::Secondary))
                            .child(preset("cal-clear", "Clear", None).size(Size::Sm).variant(Variant::Tertiary));
                        let value = selected.map_or_else(|| "(none)".to_owned(), |d| d.format_iso());
                        gpui::div().flex().flex_col().items_center().gap(px(16.)).w(px(284.)).max_w_full()
                            .debug_selector(|| "cal-controlled-panel".into())
                            .child(shortcuts)
                            .child(h::Calendar::new(state)
                                .value(selected)
                                .focused_value(self.controlled_calendar_focus)
                                .on_focus_change(cx.listener(|this, d: &h::Date, _, cx| {
                                    this.controlled_calendar_focus = *d;
                                    cx.notify();
                                }))
                                .on_change(cx.listener(|_, _: &Option<h::Date>, _, cx| cx.notify())))
                            .child(h::a11y::static_text("cal-selection", format!("Selected date: {value}"), cx)
                                .text_size(px(12.)).line_height(px(16.)).text_color(cx.colors().muted).text_center())
                            .child(actions).into_any_element()
                    }, cx),
                ),
                (
                    "Min and Max Dates",
                    specimen_body("cal-minmax", {
                        let (year, month) = h::calendar::add_months(today.year, today.month, 3);
                        let max_date = h::Date::new(year, month, today.day.min(h::calendar::days_in_month(year, month)));
                        gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::Calendar::new(self.demo_calendar("cal-minmax", cx))
                                .min_value(today)
                                .max_value(max_date),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new(format!("Select a date between today and {}", max_date.format_iso())).id("cal-minmax-caption")),
                        )
                        .into_any_element()
                    }, cx),
                ),
                (
                    "Unavailable Dates",
                    specimen_body("cal-unavailable", {
                        let weekend = weekend_days(&h::i18n::locale(cx));
                        gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::Calendar::new(self.demo_calendar("cal-unavailable", cx))
                                .is_date_unavailable(move |date| weekend.contains(&h::weekday_index(date))),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("Weekends are unavailable").id("cal-unavailable-caption")),
                        )
                        .into_any_element()
                    }, cx),
                ),
                (
                    "Weeks in Month",
                    specimen_body("cal-weeks", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::Calendar::new(self.demo_calendar("cal-weeks", cx))
                                .weeks_in_month(6),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("Always shows 6 weeks per month to avoid layout shift when navigating").id("cal-weeks-caption")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Week View",
                    {
                        let state = self.demo_calendar("cal-week-view", cx);
                        let body = duration_view(self, "cal-week-view-count", h::VisibleDuration::Weeks(1), cx, |duration| {
                            h::Calendar::new(state)
                                .aria_label("Week view")
                                .first_day_of_week(h::Weekday::Sun)
                                .visible_duration(duration)
                                .into_any_element()
                        });
                        specimen_body("cal-week-view", body, cx)
                    },
                ),
                (
                    "Day View",
                    {
                        let state = self.demo_calendar("cal-day-view", cx);
                        let body = duration_view(self, "cal-day-view-count", h::VisibleDuration::Days(5), cx, |duration| {
                            h::Calendar::new(state)
                                .aria_label("Day view")
                                .first_day_of_week(h::Weekday::Sun)
                                .visible_duration(duration)
                                .into_any_element()
                        });
                        specimen_body("cal-day-view", body, cx)
                    },
                ),
                (
                    "Multiple Selection",
                    specimen_body("cal-multiple", {
                        let cal = self.demo_calendar("cal-multiple", cx);
                        // v3's `onChange` carries the whole selection in
                        // multiple mode; the summary below re-reads the state,
                        // and `window.refresh()` forces the repaint that makes
                        // the new frame visible.
                        let dates = cal.read(cx).selected_dates().to_vec();
                        let summary = if dates.is_empty() {
                            "Select multiple dates".to_owned()
                        } else {
                            format!("{} date(s) selected", dates.len())
                        };
                        gpui::div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(16.))
                            .child(h::Calendar::new(cal)
                                .selection_mode(SelectionMode::Multiple)
                                .on_change_all(|_, window, _| window.refresh())
                            )
                            .child(h::a11y::static_text("cal-multiple-caption", summary, cx)
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(cx.colors().muted))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Focused Value",
                    specimen_body("cal-focused", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::Calendar::new(self.demo_calendar("cal-focused", cx))
                                .focused_value(focused)
                                .on_focus_change(cx.listener(|this, date: &h::Date, _, cx| {
                                    this.calendar_focus = *date;
                                    cx.notify();
                                })),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new(format!("Focused: {}", focused.format_iso())).id("cal-focused-caption")),
                        )
                        .child(
                            gpui::div()
                                .flex()
                                .flex_wrap()
                                .justify_center()
                                .gap(px(8.))
                                .children([
                                    ("cal-jan", "Go to Jan", h::Date::new(2025, 1, 1)),
                                    ("cal-jun", "Go to Jun", h::Date::new(2025, 6, 15)),
                                    ("cal-dec", "Go to Christmas", h::Date::new(2025, 12, 25)),
                                ].into_iter().map(|(id, label, date)| {
                                    h::Button::new(id)
                                        .label(label)
                                        .size(Size::Sm)
                                        .variant(Variant::Secondary)
                                        .on_press(cx.listener(move |this, _, _, cx| {
                                            this.calendar_focus = date;
                                            cx.notify();
                                        }))
                                })),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Cell Indicators", "The marked days are the ones with events.",
                    specimen_body("cal-indicators", col(vec![
                        h::Calendar::new(self.demo_calendar("cal-indicators", cx))
                            .cell_indicator(|date| {
                                [3, 7, 12, 15, 21, 28].contains(&date.day)
                            })
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Custom Navigation Icons",
                    specimen_body("cal-nav", col(vec![h::Calendar::new(self.demo_calendar("cal-nav", cx))
                        .nav_icons(h::icons::ARROW_LEFT, h::icons::ARROW_RIGHT)
                        .into_any_element()]), cx),
                ),
                (
                    "Multiple Months",
                    "Scroll horizontally to explore both months in narrow layouts.",
                    specimen_body("cal-months", stretch_col(vec![h::Calendar::new(self.demo_calendar("cal-months", cx))
                        .visible_duration(h::VisibleDuration::Months(2))
                        .into_any_element()]), cx),
                ),
                (
                    "Real-World Example",
                    specimen_body("cal-real", {
                        let weekend = weekend_days(&h::i18n::locale(cx));
                        let state = self.demo_calendar("cal-real", cx);
                        let selected = state.read(cx).selected;
                        gpui::div().flex().flex_col().items_center().gap(px(16.))
                            .child(h::Calendar::new(state)
                                .min_value(today)
                                .value(selected)
                                .is_date_unavailable(move |date| booking_unavailable(date, weekend))
                                .on_change(cx.listener(|_, _: &Option<h::Date>, _, cx| cx.notify())))
                            .child(booking_legend("cal-book", "Has bookings",
                                selected.map(|date| date.format_iso()), cx))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "International Calendars",
                    "The Indian civil calendar uses Hindi month and weekday names. Selected dates remain Gregorian.",
                    specimen_body("cal-hindi", h::Calendar::new(self.demo_calendar("cal-hindi", cx))
                            .aria_label("Event date")
                            .locale("hi-IN-u-ca-indian")
                            .first_day_of_week(h::Weekday::Sun)
                            .year_picker(true)
                            .default_value(today)
                            .into_any_element(), cx),
                ),
                (
                    "Calendar Systems",
                    "Indian and Hebrew calendar grids use English labels here. Navigation follows each calendar while selected values remain Gregorian dates.",
                    row(vec![
                        specimen_body(
                            "cal-indian",
                            spec(
                                "Indian calendar",
                                h::Calendar::new(self.demo_calendar("cal-indian", cx))
                                    .locale("en-US-u-ca-indian")
                                    // v3's International Calendars composes `YearPickerTrigger`.
                                    .year_picker(true)
                                    .default_value(h::Date::new(2026, 1, 15))
                                    .into_any_element(),
                                cx,
                            ),
                            cx,
                        ),
                        specimen_body(
                            "cal-hebrew",
                            spec(
                                "Hebrew calendar",
                                h::Calendar::new(self.demo_calendar("cal-hebrew", cx))
                                    .locale("en-US-u-ca-hebrew")
                                    .year_picker(true)
                                    .default_value(h::Date::new(2024, 3, 25))
                                    .into_any_element(),
                                cx,
                            ),
                            cx,
                        ),
                    ]),
                ),
                (
                    "Constraints", "minValue/maxValue mute the days outside the range; isDateUnavailable strikes through the ones it rejects.",
                    specimen_body("cal-constraints", col(vec![
                        h::Calendar::new(self.demo_calendar("cal-constraints", cx))
                            .min_value(h::Date::new(today.year, today.month, 5))
                            .max_value(h::Date::new(today.year, today.month, 24))
                            .is_date_unavailable(|d: h::Date| d.day.is_multiple_of(7))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "First day of week",
                    specimen_body("cal-first-day", col(vec![h::Calendar::new(self.demo_calendar("cal-first-day", cx))
                        .first_day_of_week(h::Weekday::Mon)
                        .weeks_in_month(6)
                        .into_any_element()]), cx),
                ),
                (
                    "Heading Offset", "`Calendar.YearPickerTriggerHeading.offset` shifts the month heading -- also the year-picker trigger -- while the grid stays on the visible month. Both grids above show August; only the headings differ.",
                    col({
                        let august = h::Date::new(2026, 8, 10);
                        vec![
                            row(vec![
                                specimen_body("cal-heading-anchor", spec(
                                    "Same month",
                                    h::Calendar::new(self.demo_calendar("cal-heading-anchor", cx))
                                        .year_picker(true)
                                        .default_value(august)
                                        .into_any_element(), cx),
                                    cx,
                                ),
                                specimen_body("cal-heading-offset", spec(
                                    "Heading offset",
                                    h::Calendar::new(self.demo_calendar("cal-heading-offset", cx))
                                        .year_picker(true)
                                        .default_value(august)
                                        .offset(1)
                                        .into_any_element(),
                                    cx,
                                ), cx),
                            ]),
                        ]
                    }),
                ),
                (
                    "Styling Overrides",
                    "`day_hover_bg`, `nav_hover_bg` and `year_hover_bg` each replace their own hover fill.",
                    specimen_body("cal-styling", col(vec![h::Calendar::new(self.demo_calendar("cal-styling", cx))
                        .day_hover_bg(cx.colors().accent.soft())
                        .nav_hover_bg(cx.colors().accent.soft())
                        .year_hover_bg(cx.colors().accent.soft())
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_date_field(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let iso = self.date_iso;
        component_doc_page!(
            "Date Field",
            crate::pages::Page::DateField.description(),
            crate::pages::Page::DateField.import_line(),
            vec![
                // v3's Usage is an empty field labelled "Date"; v3 has no
                // `onChange` here, so the demo state is a plain
                // `demo_text` entity rather than the shared `date_input`.
                (
                    "Usage",
                    specimen_body("df-usage", field_col(vec![
                        h::DateField::new(self.demo_text("df-usage", "", cx))
                            .label("Date")
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "With Icons",
                    specimen_body("df-icon", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::DateField::new(self.demo_text("df-icon", "", cx))
                            .label("Date")
                            .full_width(true)
                            .prefix(gpui::svg().size(px(16.)).path(h::icons::CALENDAR).text_color(cx.colors().muted))
                            .suffix(gpui::svg().size(px(16.)).path(h::icons::CHEVRON_DOWN).text_color(cx.colors().muted))
                            .description("Enter a date"))
                        .into_any_element(), cx),
                ),
                (
                    "Variants",
                    gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(specimen_body("df-primary", h::DateField::new(self.demo_text("df-primary", "", cx))
                            .label("Primary variant")
                            .full_width(true).into_any_element(), cx))
                        .child(specimen_body("df-secondary", h::DateField::new(self.demo_text("df-secondary", "", cx))
                            .label("Secondary variant")
                            .full_width(true)
                            .variant(FieldVariant::Secondary).into_any_element(), cx)).into_any_element(),
                ),
                (
                    "In Surface",
                    specimen_body("df-surface", gpui::div().w(px(384.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::Surface::new().padding(px(24.)).gap(px(16.)).sx(|el| el.rounded(px(24.)))
                            .child(h::DateField::new(self.demo_text("df-surface", "", cx))
                            .label("Date")
                            .full_width(true)
                            .variant(FieldVariant::Secondary)
                            .description("Enter a date"))
                            .child(h::DateField::new(self.demo_text("df-surface-appointment", "", cx))
                            .label("Appointment date")
                            .full_width(true)
                            .variant(FieldVariant::Secondary)
                            .prefix(gpui::svg().size(px(16.)).path(h::icons::CALENDAR).text_color(cx.colors().muted))
                            .description("Enter a date for your appointment")))
                        .into_any_element(), cx),
                ),
                (
                    "With Description",
                    specimen_body("df-desc", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::DateField::new(self.demo_text("df-desc", "", cx))
                            .label("Birth date")
                            .full_width(true)
                            .description("Enter your date of birth"))
                        .child(h::DateField::new(self.demo_text("df-desc-appointment", "", cx))
                            .label("Appointment date")
                            .full_width(true)
                            .description("Enter a date for your appointment"))
                        .into_any_element(), cx),
                ),
                (
                    "Required Field",
                    specimen_body("df-req", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::DateField::new(self.demo_text("df-req", "", cx))
                            .label("Date")
                            .full_width(true)
                            .is_required(true))
                        .child(h::DateField::new(self.demo_text("df-req-start", "", cx))
                            .label("Start date")
                            .full_width(true)
                            .is_required(true)
                            .description("Required field"))
                        .into_any_element(), cx),
                ),
                (
                    "Disabled State",
                    specimen_body("df-dis", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::DateField::new(self.demo_text("df-dis", "", cx))
                            .label("Date")
                            .full_width(true)
                            .is_disabled(true)
                            .description("This date field is disabled")
                            .default_value(self.demo_today(cx)))
                        .child(h::DateField::new(self.demo_text("df-dis-empty", "", cx))
                            .label("Date")
                            .full_width(true)
                            .is_disabled(true)
                            .description("This date field is disabled"))
                        .into_any_element(), cx),
                ),
                (
                    "Full Width",
                    specimen_body("df-full", gpui::div().w(px(400.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::DateField::new(self.demo_text("df-full", "", cx))
                            .label("Date")
                            .full_width(true))
                        .child(h::DateField::new(self.demo_text("df-full-icons", "", cx))
                            .label("Date")
                            .full_width(true)
                            .prefix(gpui::svg().size(px(16.)).path(h::icons::CALENDAR).text_color(cx.colors().muted))
                            .suffix(gpui::svg().size(px(16.)).path(h::icons::CHEVRON_DOWN).text_color(cx.colors().muted)))
                        .into_any_element(), cx),
                ),
                (
                    "Validation",
                    specimen_body("df-invalid", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::DateField::new(self.demo_text("df-invalid", "", cx))
                            .label("Date")
                            .full_width(true)
                            .is_required(true)
                            .is_invalid(true)
                            .validation_errors(["Please enter a valid date"]))
                        .child(h::DateField::new(self.demo_text("df-invalid-future", "", cx))
                            .label("Date")
                            .full_width(true)
                            .is_invalid(true)
                            .validation_errors(["Date must be in the future"]))
                        .into_any_element(), cx),
                ),
                (
                    "Granularity", "Choose the smallest unit to display. The field stores a local date or date and time without a time zone.",
                    {
                        let chosen = self.demo_text_value("df-unit");
                        let mut samples = [
                            ("df-gran-day", h::Granularity::Day),
                            ("df-gran-hour", h::Granularity::Hour),
                            ("df-gran-minute", h::Granularity::Minute),
                            ("df-gran-second", h::Granularity::Second),
                            ("df-gran-12h", h::Granularity::Minute),
                        ].map(|(key, unit)| {
                            crate::control::specimen_wanted(key, cx).then(|| (key, unit, unit.label()))
                        }).into_iter().flatten();
                        let first = samples.next().unwrap_or(("df-gran-day", h::Granularity::Day, "Day"));
                        let (key, unit, label) = samples.find(|(_, _, label)| *label == chosen).unwrap_or(first);
                        let seed = match (key, unit) {
                            ("df-gran-12h", _) => "2025-02-03T20:45",
                            (_, h::Granularity::Day) => "2025-02-03",
                            _ => "2025-02-03T08:45:00",
                        };
                        let mut field = h::DateField::new(self.demo_text(key, seed, cx))
                            .label("Appointment Date")
                            .name("granularity-date")
                            .full_width(true)
                            .granularity(unit);
                        if key == "df-gran-12h" {
                            field = field.hour_cycle(h::HourCycle::H12);
                        }
                        let muted = cx.colors().muted;
                        let help = h::Tooltip::new("Determines the smallest unit displayed in the date picker. By default, this is “day” for dates, and “minute” for times.")
                            .delay(0)
                            .placement(h::TooltipPlacement::BottomStart)
                            .child(h::Button::new("df-gran-help")
                                .aria_label("Granularity information")
                                .variant(Variant::Ghost)
                                .is_icon_only(true)
                                .sx(|el| el.size(px(16.)).p_0())
                                .content(move |_| gpui::svg().size(px(16.)).text_color(muted)
                                    .data(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' fill='none' stroke='black' stroke-width='1.5' stroke-linecap='round'><circle cx='8' cy='8' r='7.25'/><path d='M6 6a2 2 0 1 1 3.2 1.6Q8 8.4 8 9.2M8 11.5v.1'/></svg>")
                                    .into_any_element()));
                        let selector = h::Select::new("df-unit", h::Granularity::ALL.into_iter()
                            .map(|g| h::PickerItem::new(g.label(), g.label())).collect())
                            .variant(FieldVariant::Secondary)
                            .placeholder("Select granularity")
                            .aria_label("Granularity")
                            .full_width(true)
                            .value(Some(label.into()))
                            .on_change(cx.listener(|this, selected: &Option<SharedString>, _, cx| {
                                if let Some(unit) = selected {
                                    this.set_demo_text_value("df-unit", unit.to_string());
                                    cx.notify();
                                }
                            }));
                        specimen_body(key, gpui::div().flex().flex_wrap().justify_center().max_w_full().gap(px(16.))
                            .child(gpui::div().w(px(256.)).max_w_full().child(field))
                            .child(gpui::div().w(px(110.)).flex().flex_col().gap(px(4.))
                                .child(gpui::div().flex().items_center().gap(px(8.))
                        .child(h::Label::new("Granularity")).child(help))
                                .child(selector))
                            .into_any_element(), cx)
                    },
                ),
                (
                    "Controlled",
                    {
                        let state = self.demo_text("df-ctl", "", cx);
                        let field = h::DateField::new(state.clone())
                            .label("Date")
                            .name("date")
                            .full_width(true)
                            .value(iso)
                            .description(format!("Current value: {}", iso.map_or_else(|| "(empty)".to_owned(), |d| d.format_iso())))
                            .on_change(cx.listener(|this, d: &Option<h::Date>, _, cx| {
                                this.date_iso = *d;
                                cx.notify();
                            }));
                        let actions = gpui::div().flex().gap(px(8.)).children(
                            [("df-today", "Set today", Some(self.demo_today(cx))), ("df-clear", "Clear", None)]
                                .into_iter().map(|(id, label, date)| {
                                    let state = state.clone();
                                    h::Button::new(id).label(label)
                            .variant(Variant::Tertiary)
                                        .on_press(cx.listener(move |this, _, _, cx| {
                                            this.date_iso = date;
                                            state.update(cx, |state, cx| {
                                                state.set_value(date.map_or_else(String::new, |d| d.format_iso()));
                                                cx.notify();
                                            });
                                            cx.notify();
                                        }))
                                }));
                        specimen_body("df-ctl", gpui::div().w(px(256.)).max_w_full().flex().flex_col()
                            .gap(px(16.)).child(field).child(actions).into_any_element(), cx)
                    },
                ),
                (
                    "Form Example",
                    {
                        let state = self.demo_text("df-form", "", cx);
                        let today = self.demo_today(cx);
                        let pending = self.demo_flag("df-submitting", false);
                        let value = state.read(cx).value();
                        let past = !value.is_empty() && value < today.format_iso().as_str();
                        let disabled = value.is_empty() || past;
                        let mut field = h::DateField::new(state.clone())
                            .name("date").label("Appointment date")
                            .full_width(true)
                            .is_required(true).min_value(today)
                            .prefix(gpui::svg().size(px(16.)).path(h::icons::CALENDAR).text_color(cx.colors().muted))
                            .on_change(cx.listener(|_, _, _, cx| cx.notify()));
                        field = if past {
                            field.is_invalid(true)
                            .validation_errors(["Date must be today or in the future"])
                        } else {
                            field.description("Enter a date from today onwards")
                        };
                        let form = h::Form::new()
                            .field(field.form_field().expect("named appointment"))
                            .on_submit(cx.listener(move |this, _: &h::FormData, _, cx| {
                                if disabled || this.demo_flag("df-submitting", false) {
                                    return;
                                }
                                this.set_demo_flag("df-submitting", true);
                                cx.notify();
                                let state = state.clone();
                                cx.spawn(async move |this, cx| {
                                    cx.background_executor().timer(std::time::Duration::from_millis(1500)).await;
                                    let _ = this.update(cx, |this, cx| {
                                        state.update(cx, |state, cx| {
                                            state.set_value("");
                                            cx.notify();
                                        });
                                        this.set_demo_flag("df-submitting", false);
                                        cx.notify();
                                    });
                                }).detach();
                            }));
                        let submit = form.submit_handler();
                        specimen_body("df-form", gpui::div().w(px(280.)).max_w_full()
                            .child(form.child(field).child(h::Button::new("df-form-submit")
                                .full_width(true).is_pending(pending)
                            .is_disabled(disabled)
                                .label(if pending { "Submitting..." } else { "Submit" })
                                .on_press(move |_, window, cx| submit(window, cx))))
                            .into_any_element(), cx)
                    },
                ),
                (
                    "With Validation",
                    {
                        let today = self.demo_today(cx);
                        let state = self.demo_text("df-validate", "", cx);
                        let value = state.read(cx).value();
                        let past = !value.is_empty() && value < today.format_iso().as_str();
                        let field = h::DateField::new(state)
                            .label("Date").name("date")
                            .is_required(true)
                            .min_value(today)
                            .on_change(cx.listener(|_, _, _, cx| cx.notify()));
                        let field = if past {
                            field.is_invalid(true)
                            .validation_errors(["Date must be today or in the future"])
                        } else {
                            field.description("Enter a date from today onwards")
                        };
                        specimen_body("df-validate", field_col(vec![field.into_any_element()]), cx)
                    },
                ),
                (
                    "Box Customisation",
                    "`height`, `padding_x` and `is_bare` resize the box in one call. A 28px bare box with an 8px inset.",
                    specimen_body("df-box", field_col(vec![h::DateField::new(self.demo_text("df-custom-box", "", cx))
                        .label("Compact")
                        .height(px(28.))
                        .padding_x(px(8.))
                        .is_bare(true)
                        .font_family(crate::app::MONO_FONT)
                        .into_any_element()]), cx),
                ),
                (
                    "Forced Leading Zeros", "The system locale controls date and time segment order, separators, padding, and day-period names. The prop forces month, day, and hour segments to two digits.",
                    gpui::div().w(px(320.)).flex().flex_col().gap(px(12.)).children(vec![
                        specimen_body("df-leading-locale", h::DateField::new(self.demo_text(
                            "df-leading-locale",
                            "2025-02-03T08:05:07",
                            cx,
                        ))
                        .label("System locale")
                        .granularity(h::Granularity::Second)
                        .hour_cycle(h::HourCycle::H12)
                        .into_any_element(), cx),
                        specimen_body("df-leading-forced", h::DateField::new(self.demo_text(
                            "df-leading-forced",
                            "2025-02-03T08:05:07",
                            cx,
                        ))
                        .label("Forced two-digit fields")
                        .granularity(h::Granularity::Second)
                        .hour_cycle(h::HourCycle::H12)
                        .should_force_leading_zeros(true)
                        .into_any_element(), cx),
                    ]).into_any_element(),
                ),
                (
                    "Styling Overrides",
                    "Render each segment in medium weight and use a smaller corner radius.",
                    specimen_body("df-styling", field_col(vec![h::DateField::new(self.demo_text("df-styling", "", cx))
                        .label("Date")
                        .radius(px(4.))
                        .segment(|_, text| gpui::div().font_weight(gpui::FontWeight::MEDIUM)
                            .child(text).into_any_element())
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_date_picker(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let is_open = self.date_picker_open;
        component_doc_page!(
            "Date Picker",
            crate::pages::Page::DatePicker.description(),
            crate::pages::Page::DatePicker.import_line(),
            vec![
                // v3's Usage: `w-72`, `name="date"`, label "Date", and no
                // default value.
                (
                    "Usage",
                    specimen_body("dp-usage", gpui::div()
                        .w(px(288.))
                        .child(h::DatePicker::new(self.demo_calendar("dp-usage", cx))
                            .name("date")
                            .label("Date")
                            .is_open(is_open)
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.date_picker_open = *open;
                                cx.notify();
                            }))
                            .on_change(cx.listener(
                            |this, d: &Option<h::Date>, _, cx| {
                                    this.cal_picked = *d;
                                    this.date_picker_open = false;
                                    cx.notify();
                                },
                            ))
                            .into_any_element())
                        .into_any_element(), cx),
                ),
                (
                    "Disabled",
                    specimen_body("dp-disabled", fixed_demo(288.,
                        gpui::div().flex().flex_col().gap(px(4.))
                            .child(h::DatePicker::new(self.demo_calendar("dp-disabled", cx))
                                .name("date").label("Date").default_value(self.demo_today(cx)).is_disabled(true))
                            .child(h::Description::new("This date picker is disabled."))), cx),
                ),
                (
                    "Controlled",
                    specimen_body("dp-controlled", {
                        let initial = self.demo_today(cx);
                        let state = self.demo_calendar.entry("dp-controlled").or_insert_with(|| {
                            cx.new(|cx| h::CalendarState::with_selected(cx, initial))
                        }).clone();
                        let selected = state.read(cx).selected;
                        let value = selected.map_or_else(|| "(empty)".to_owned(), |d| d.format_iso());
                        let today = state.clone();
                        fixed_demo(288., gpui::div().flex().flex_col().gap(px(16.))
                            .child(h::DatePicker::new(state.clone()).name("date").label("Date")
                                .value(selected).on_change(cx.listener(|_, _, _, cx| cx.notify())))
                            .child(h::Description::new(format!("Current value: {value}")))
                            .child(gpui::div().flex().gap(px(8.))
                                .child(h::Button::new("dp-today").label("Set today").variant(Variant::Tertiary)
                                    .on_press(cx.listener(move |this, _, _, cx| {
                                        set_appointment(&today, Some(this.demo_today(cx)), cx);
                                        cx.notify();
                                    })))
                                .child(h::Button::new("dp-clear").label("Clear").variant(Variant::Tertiary)
                                    .on_press(cx.listener(move |_, _, _, cx| {
                                        set_appointment(&state, None, cx);
                                        cx.notify();
                                    })))))
                    }, cx),
                ),
                (
                    "Validation",
                    specimen_body("dp-invalid", {
                        let state = self.demo_calendar("dp-invalid", cx);
                        let today = self.demo_today(cx);
                        let invalid = state.read(cx).selected.is_some_and(|day| appointment_invalid(day, today));
                        fixed_demo(288., gpui::div().flex().flex_col().gap(px(4.))
                            .child(h::DatePicker::new(state).name("date").label("Appointment date")
                                .is_required(true).min_value(today).is_invalid(invalid)
                                .on_change(cx.listener(|_, _, _, cx| cx.notify())))
                            .when(invalid, |el| el.child(h::FieldError::new().is_invalid(true)
                                .message("Date must be today or in the future."))))
                    }, cx),
                ),
                (
                    "Format Options", "The trigger follows the operating system's regional date order, separators, and numeric padding. Its state and submitted value stay ISO-formatted. This example uses UTC wall times and a display-only zone label.",
                    specimen_body("dp-format", picker_options(self, false, cx), cx),
                ),
                (
                    "Form Example",
                    specimen_body("dp-form", {
                        let state = self.demo_calendar("dp-form", cx);
                        let today = self.demo_today(cx);
                        let date = state.read(cx).selected;
                        let invalid = date.is_some_and(|day| appointment_invalid(day, today));
                        let picker = h::DatePicker::new(state).name("appointmentDate")
                            .label("Appointment date").min_value(today).is_required(true)
                            .is_invalid(invalid).on_change(cx.listener(|_, _, _, cx| cx.notify()));
                        let form = h::Form::new().field(picker.form_field(cx).expect("named appointment date"))
                            .on_submit(cx.listener(submit_appointment));
                        let submit = form.submit_handler();
                        fixed_demo(288., form.child(gpui::div().flex().flex_col().gap(px(12.))
                            .child(gpui::div().flex().flex_col().gap(px(4.)).child(picker)
                                .when(invalid, |el| el.child(h::FieldError::new().is_invalid(true)
                                    .message("Date must be today or in the future.")))
                                .when(!invalid, |el| el.child(h::Description::new("Choose a valid appointment date."))))
                            .child(gpui::div().debug_selector(|| "appointment-submit".into())
                                .child(pending_submit("dp-form-submit", "Submit", "Submitting...", self.appointment_submission.is_some(), cx)
                                    .is_disabled(date.is_none() || invalid).on_press(move |_, w, cx| submit(w, cx))))))
                    }, cx),
                ),
                (
                    "Custom Indicator", "The chevron replaces the default calendar glyph and keeps the calendar trigger behavior.",
                    specimen_body("dp-indicator", fixed_demo(288., gpui::div().flex().flex_col().gap(px(4.))
                        .child(h::DatePicker::new(self.demo_calendar("dp-indicator", cx))
                            .name("date").label("Date")
                            .trigger_indicator(gpui::svg().path("herogpui/icons/accordion-chevron-down.svg")
                                .size(px(16.)).text_color(cx.colors().field.placeholder)))
                        .child(h::Description::new("Replace the default calendar icon by passing custom children."))), cx),
                ),
                (
                    "Render Function",
                    "The native root uses a debug selector in place of a DOM data attribute. The field and calendar keep their built-in behavior.",
                    specimen_body("dp-render-props", fixed_demo(
                        288.,
                        h::DatePicker::new(self.demo_calendar("dp-render-props", cx))
                            .label("Date")
                            .name("date")
                            .sx(|root| root.debug_selector(|| "date-picker-custom-root".into())),
                    ), cx),
                ),
                (
                    "International Calendar",
                    "The field and calendar use the Indian civil calendar with Hindi labels. Edits are stored as Gregorian ISO dates.",
                    specimen_body("dp-indian", fixed_demo(288., h::DatePicker::new(
                        self.demo_calendar("dp-indian", cx),
                    )
                    .label("Event date")
                    .name("international-date")
                    .locale("hi-IN-u-ca-indian")
                    // v3's `defaultValue={today(getLocalTimeZone())}`.
                    .default_value(self.demo_today(cx))
                    .into_any_element()), cx),
                ),
                (
                    "Placement",
                    "The calendar popover accepts the shared 22-value placement vocabulary. HeroUI defaults to a centered bottom popover; this specimen opts into top placement.",
                    specimen_body("dp-placement", field_col(vec![
                        h::DatePicker::new(self.demo_calendar("dp-placement", cx))
                            .label("Top placement")
                            .placement(h::Placement::Top)
                            .into_any_element(),
                    ]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_date_range_picker(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let today = self.demo_today(cx);
        let owner = cx.entity().downgrade();
        let range_change = || {
            let gallery = owner.clone();
            move |_: &mut gpui::Window, cx: &mut gpui::App| {
                let _ = gallery.update(cx, |_, cx| cx.notify());
            }
        };
        let is_open = self.range_open;
        component_doc_page!(
            "Date Range Picker",
            crate::pages::Page::DateRangePicker.description(),
            crate::pages::Page::DateRangePicker.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body("drp-usage", col(vec![gpui::div()
                        .w(px(320.))
                        .child(
                            h::DateRangePicker::new(self.demo_range("drp-usage", cx))
                                .label("Trip dates")
                                .is_open(is_open)
                                .on_open_change(cx.listener(
                                    |this, open: &bool, _, cx| {
                                        this.range_open = *open;
                                        cx.notify();
                                    },
                                )),
                        )
                        .into_any_element()]),
                        cx),
                ),
                (
                    "Input Container", "These UTC wall times share editable seconds with the popover. The calendar trigger stays visible as the input scrolls.",
                    specimen_body("drp-input-container", gpui::div().w(px(320.))
                        .child(h::DateRangePicker::new(self.demo_range("drp-input-container", cx))
                            .label("Date range")
                            .locale("en-US")
                            .default_value((h::Date::new(2026, 2, 3), h::Date::new(2026, 2, 10)))
                            .time_range(self.trip_times[0].clone(), self.trip_times[1].clone(),
                                h::TimeGranularity::Second, h::HourCycle::H12)
                            .should_force_leading_zeros(true)
                            .time_zone_label("UTC")
                            .time_labels("Start Time", "End Time"))
                        .into_any_element(), cx),
                ),
                (
                    "Disabled",
                    specimen_body("drp-disabled", fixed_demo(320.,
                        gpui::div().flex().flex_col().gap(px(4.))
                            .child(h::DateRangePicker::new(self.demo_range("drp-disabled", cx))
                                .label("Trip dates").start_name("startDate").end_name("endDate")
                                .default_value((today, h::add_days(&today, 4))).is_disabled(true))
                            .child(h::Description::new("This date range picker is disabled."))), cx),
                ),
                (
                    "Controlled", "The range lives in the state entity the caller owns.",
                    specimen_body("drp-controlled", {
                        let state = self.demo_range.entry("drp-controlled").or_insert_with(|| {
                            cx.new(|cx| h::DateRangeState::with_range(cx, Some(today), Some(h::add_days(&today, 4))))
                        }).clone();
                        let (start, end) = (state.read(cx).start, state.read(cx).end);
                        let value = start.zip(end).map_or_else(|| "(empty)".to_owned(), |(a,b)| {
                            format!("{} -> {}", a.format_iso(), b.format_iso())
                        });
                        let week = state.clone();
                        fixed_demo(320., gpui::div().flex().flex_col().gap(px(16.))
                            .child(h::DateRangePicker::new(state.clone()).label("Trip dates")
                                .start_name("startDate").end_name("endDate")
                                .value(start, end).on_change(range_change()))
                            .child(h::Description::new(format!("Current value: {value}")))
                            .child(gpui::div().flex().gap(px(8.))
                                .child(h::Button::new("drp-week").label("Set week").variant(Variant::Tertiary)
                                    .on_press(cx.listener(move |this, _, _, cx| {
                                        let start = this.demo_today(cx);
                                        week.update(cx, |range, cx| {
                                            range.start = Some(start);
                                            range.end = Some(h::add_days(&start, 6));
                                            range.hovered = None;
                                            cx.notify();
                                        });
                                        cx.notify();
                                    })))
                                .child(h::Button::new("drp-clear").label("Clear").variant(Variant::Tertiary)
                                    .on_press(cx.listener(move |_, _, _, cx| {
                                        state.update(cx, |range, cx| {
                                            range.start = None;
                                            range.end = None;
                                            range.hovered = None;
                                            cx.notify();
                                        });
                                        cx.notify();
                                    })))))
                    }, cx),
                ),
                (
                    "Validation",
                    specimen_body("drp-invalid", {
                        let state = self.demo_range("drp-invalid", cx);
                        let range = state.read(cx);
                        let invalid = range.start.zip(range.end).is_some_and(|(a,b)| trip_invalid(a,b,today));
                        fixed_demo(320., gpui::div().flex().flex_col().gap(px(4.))
                            .child(h::DateRangePicker::new(state).label("Booking period")
                                .start_name("startDate").end_name("endDate")
                                .min_value(today).is_required(true).is_invalid(invalid).on_change(range_change()))
                            .when(invalid, |el| el.child(h::FieldError::new().is_invalid(true)
                                .message("Select a valid range starting today or later."))))
                    }, cx),
                ),
                (
                    "Format Options", "Both ends follow the operating system's regional date order, separators, and numeric padding. Their state and submitted values stay ISO-formatted. This example uses UTC wall times and a display-only zone label.",
                    specimen_body("drp-format", picker_options(self, true, cx), cx),
                ),
                (
                    "Form Example",
                    specimen_body("drp-form", {
                        let state = self.demo_range("drp-form", cx);
                        let range = state.read(cx);
                        let value = range.start.zip(range.end);
                        let invalid = value.is_some_and(|(a,b)| trip_invalid(a,b,today));
                        let picker = h::DateRangePicker::new(state).label("Trip dates")
                            .start_name("tripStartDate").end_name("tripEndDate")
                            .min_value(today).is_required(true).is_invalid(invalid).on_change(range_change());
                        let form = picker.form_fields(cx).into_iter()
                            .fold(h::Form::new(), |form, field| form.field(field))
                            .on_submit(cx.listener(submit_trip));
                        let submit = form.submit_handler();
                        fixed_demo(320., form.child(gpui::div().flex().flex_col().gap(px(12.))
                            .child(gpui::div().flex().flex_col().gap(px(4.)).child(picker)
                                .when(invalid, |el| el.child(h::FieldError::new().is_invalid(true)
                                    .message("Please choose a valid range in the future.")))
                                .when(!invalid, |el| el.child(h::Description::new("Select your check-in and check-out dates."))))
                            .child(gpui::div().debug_selector(|| "trip-submit".into()).child(pending_submit("drp-form-submit", "Submit", "Submitting...", self.trip_submission.is_some(), cx)
                                .is_disabled(value.is_none() || invalid).on_press(move |_, w, cx| submit(w, cx))))))
                    }, cx),
                ),
                (
                    "Custom Indicator", "The separator follows the start date. In narrow fields, tab between dates to bring each one into view while the calendar trigger stays in place.",
                    specimen_body("drp-indicator", fixed_demo(320., gpui::div().flex().flex_col().gap(px(4.))
                        .child(h::DateRangePicker::new(self.demo_range("drp-indicator", cx))
                            .label("Trip dates").start_name("startDate").end_name("endDate")
                            .trigger_indicator(gpui::svg().path("herogpui/icons/accordion-chevron-down.svg")
                                .size(px(16.)).text_color(cx.colors().muted)))
                        .child(h::Description::new("Replace the default calendar icon by passing custom children."))), cx),
                ),
                (
                    "Render Function",
                    "The native root uses a debug selector in place of a DOM data attribute. The field and calendar keep their built-in behavior.",
                    specimen_body("drp-render-props", fixed_demo(
                        320.,
                        h::DateRangePicker::new(self.demo_range("drp-render-props", cx))
                            .label("Trip dates")
                            .start_name("startDate").end_name("endDate")
                            .sx(|root| root.debug_selector(|| "date-range-picker-custom-root".into())),
                    ), cx),
                ),
                (
                    "International Calendar",
                    "Both endpoints and the calendar use the Indian civil calendar with Hindi labels. Edits are stored as Gregorian ISO dates.",
                    specimen_body("drp-indian", col(vec![fixed_demo(
                        320.,
                        h::DateRangePicker::new(
                            self.demo_range("drp-indian", cx),
                        )
                        .label("Trip dates")
                        .start_name("startDate").end_name("endDate")
                        .locale("hi-IN-u-ca-indian")
                        // v3's `defaultValue={{start: today, end: today + 7d}}`.
                        .default_value((
                            today,
                            h::add_days(&today, 7),
                        )),
                    )]), cx),
                ),
                (
                    "Placement",
                    "The range calendar popover accepts the shared 22-value placement vocabulary. HeroUI defaults to a centered bottom popover; this specimen opts into top placement.",
                    specimen_body("drp-placement", col(vec![fixed_demo(
                        320.,
                        h::DateRangePicker::new(self.demo_range("drp-placement", cx))
                            .label("Top placement")
                            .placement(h::Placement::Top)
                            .is_open(self.demo_overlay("drp-placement-open"))
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.set_demo_flag("drp-placement-open", *open);
                                cx.notify();
                            })),
                    )]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_range_calendar(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let today = self.demo_today(cx);
        let focused = self.range_calendar_focus;
        component_doc_page!(
            "Range Calendar",
            crate::pages::Page::RangeCalendar.description(),
            crate::pages::Page::RangeCalendar.import_line(),
            vec![
                (
                    "Usage",
                    "Use the paired buttons after the heading to change months. Choose a start date and then an end date.",
                    specimen_body("rc-usage", col(vec![h::RangeCalendar::new(self.demo_range("rc-usage", cx))
                        // v3's Usage sets `firstDayOfWeek="mon"`.
                        .first_day_of_week(h::Weekday::Mon)
                        .on_change(|_start, _end, _, _cx| {})
                        .into_any_element()]), cx),
                ),
                (
                    "Disabled",
                    "Disabled day cells retain the same 14px/20px medium typography as selectable and selected dates.",
                    specimen_body("rc-disabled", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::RangeCalendar::new(self.demo_range("rc-disabled", cx))
                                .is_disabled(true),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("Range calendar is disabled").id("rc-disabled-caption")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Year Picker",
                    "Years scroll within the day-grid area. Opening and keyboard navigation reveal the focused year without expanding the calendar.",
                    specimen_body("rc-year", h::RangeCalendar::new(self.demo_range("rc-year", cx))
                        .default_year_picker_open(false)
                        .into_any_element(), cx),
                ),
                (
                    "Default Value",
                    specimen_body("rc-default", h::RangeCalendar::new(self.demo_range("rc-default", cx))
                        .default_value((h::Date::new(2025, 2, 3), h::Date::new(2025, 2, 12)))
                        .first_day_of_week(h::Weekday::Mon)
                        .into_any_element(), cx),
                ),
                (
                    "Controlled",
                    specimen_body("rc-controlled", {
                        let state = self.demo_range("rc-controlled", cx);
                        let (start, end) = (state.read(cx).start, state.read(cx).end);
                        let selected = start.zip(end).map_or_else(|| "(none)".to_owned(),
                            |(a, b)| format!("{} -> {}", a.format_iso(), b.format_iso()));
                        let next_week = h::week_start(h::add_days(&today, 7), h::Weekday::default());
                        let (year, month) = h::calendar::add_months(today.year, today.month, 1);
                        let mut shortcuts = h::ButtonGroup::new().id("rc-presets").variant(Variant::Tertiary);
                        for (id, label, date) in [
                            ("rc-this-week", "This week", today),
                            ("rc-next-week", "Next week", next_week),
                            ("rc-next-month", "Next month", h::Date::new(year, month, 1)),
                        ] {
                            shortcuts = shortcuts.button(h::Button::new(id).label(label)
                                .on_press(cx.listener(move |this, _, _, cx| {
                                    this.controlled_range_focus = date;
                                    cx.notify();
                                })));
                        }
                        let owner = cx.entity().downgrade();
                        let actions = gpui::div().flex().gap(px(8.)).children([
                            ("rc-week", "Set 1 week", Some((today, h::add_days(&today, 6)))),
                            ("rc-holidays", "Set Holidays", Some((h::Date::new(2025, 12, 20), h::Date::new(2025, 12, 31)))),
                            ("rc-clear", "Clear", None),
                        ].into_iter().map(|(id, label, dates)| {
                            let state = state.clone();
                            h::Button::new(id).label(label).size(Size::Sm)
                                .variant(if dates.is_some() { Variant::Secondary } else { Variant::Tertiary })
                                .on_press(cx.listener(move |this, _, _, cx| {
                                    state.update(cx, |range, cx| {
                                        (range.start, range.end) = dates.unzip();
                                        range.hovered = None;
                                        if let Some((start, _)) = dates {
                                            range.set_anchor(start);
                                            this.controlled_range_focus = start;
                                        }
                                        cx.notify();
                                    });
                                    cx.notify();
                                }))
                        }));
                        gpui::div().flex().flex_col().items_center().gap(px(16.)).max_w_full()
                            .debug_selector(|| "rc-controlled-panel".into())
                            .child(shortcuts)
                            .child(h::RangeCalendar::new(state)
                                .first_day_of_week(h::Weekday::Mon)
                                .value(start, end)
                                .focused_value(self.controlled_range_focus)
                                .on_focus_change(cx.listener(|this, d: &h::Date, _, cx| {
                                    this.controlled_range_focus = *d;
                                    cx.notify();
                                }))
                                .on_change(move |_, _, _, cx| {
                                    let _ = owner.update(cx, |_, cx| cx.notify());
                                }))
                            .child(h::a11y::static_text("rc-selection", format!("Selected range: {selected}"), cx)
                                .text_size(px(12.)).line_height(px(16.)).text_color(cx.colors().muted).text_center())
                            .child(actions).into_any_element()
                    }, cx),
                ),
                (
                    "Min and Max Dates",
                    specimen_body("rc-minmax", {
                        let (year, month) = h::calendar::add_months(today.year, today.month, 3);
                        let max_date = h::Date::new(year, month, today.day.min(h::calendar::days_in_month(year, month)));
                        gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::RangeCalendar::new(self.demo_range("rc-minmax", cx))
                                .min_value(today)
                                .max_value(max_date),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new(format!("Select dates between today and {}", max_date.format_iso())).id("rc-minmax-caption")),
                        )
                        .into_any_element()
                    }, cx),
                ),
                (
                    "Unavailable Dates",
                    specimen_body("rc-unavailable", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::RangeCalendar::new(self.demo_range("rc-unavailable", cx))
                                .default_value((h::add_days(&today, 6), h::add_days(&today, 9)))
                                .first_day_of_week(h::Weekday::Mon)
                                .is_date_unavailable(move |date, _| {
                                    let offset = h::days_from_civil(&date) - h::days_from_civil(&today);
                                    matches!(offset, 2..=5 | 12..=13)
                                }),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("Some days are unavailable").id("rc-unavailable-caption")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Anchor-Based Unavailable Dates", "The first selection limits the other endpoint to a seven-day window in either direction.",
                    specimen_body("rc-anchor", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::RangeCalendar::new(self.demo_range("rc-anchor", cx))
                                .min_value(today)
                                .is_date_unavailable(|date, anchor| {
                                    anchor.is_some_and(|start| {
                                        (h::days_from_civil(&date) - h::days_from_civil(&start)).abs() > 7
                                    })
                                }),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("After selecting a start date, only dates within 7 days are available").id("rc-anchor-caption")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Weeks in Month",
                    specimen_body("rc-weeks", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::RangeCalendar::new(self.demo_range("rc-weeks", cx))
                                .weeks_in_month(6),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("Always shows 6 weeks per month to avoid layout shift when navigating").id("rc-weeks-caption")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Week View",
                    {
                        let state = self.demo_range("rc-week-view", cx);
                        let body = duration_view(self, "rc-week-view-count", h::VisibleDuration::Weeks(1), cx, |duration| {
                            h::RangeCalendar::new(state)
                                .aria_label("Trip dates")
                                .first_day_of_week(h::Weekday::Sun)
                                .visible_duration(duration)
                                .into_any_element()
                        });
                        specimen_body("rc-week-view", body, cx)
                    },
                ),
                (
                    "Day View",
                    {
                        let state = self.demo_range("rc-day-view", cx);
                        let body = duration_view(self, "rc-day-view-count", h::VisibleDuration::Days(5), cx, |duration| {
                            h::RangeCalendar::new(state)
                                .aria_label("Trip dates")
                                .first_day_of_week(h::Weekday::Sun)
                                .visible_duration(duration)
                                .into_any_element()
                        });
                        specimen_body("rc-day-view", body, cx)
                    },
                ),
                (
                    "Allows Non-Contiguous Ranges",
                    specimen_body("rc-noncontig", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::RangeCalendar::new(self.demo_range("rc-noncontig", cx))
                                .default_value((h::add_days(&today, 1), h::add_days(&today, 9)))
                                .first_day_of_week(h::Weekday::Mon)
                                .allows_non_contiguous_ranges(true)
                                .is_date_unavailable(move |date, _| {
                                    let offset = h::days_from_civil(&date) - h::days_from_civil(&today);
                                    matches!(offset, 2..=5 | 12..=13)
                                }),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("Non-contiguous ranges are allowed across unavailable dates").id("rc-noncontig-caption")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Read Only",
                    "Browse dates without changing the supplied range.",
                    specimen_body("rc-readonly", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::RangeCalendar::new(self.demo_range("rc-readonly", cx))
                                .default_value((today, h::add_days(&today, 4)))
                                .is_read_only(true),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new("Range calendar is read-only").id("rc-readonly-caption")),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Invalid",
                    specimen_body("rc-invalid", {
                        let state = self.demo_range("rc-invalid", cx);
                        let initial = (h::add_days(&today, 6), h::add_days(&today, 14));
                        let range = state.read(cx);
                        let (start, end) = range.start.zip(range.end).unwrap_or(initial);
                        let invalid = h::days_from_civil(&end) - h::days_from_civil(&start) > 7;
                        gpui::div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(16.))
                            .child(
                                h::RangeCalendar::new(state)
                                    .default_value(initial)
                                    .first_day_of_week(h::Weekday::Mon)
                                    .is_invalid(invalid)
                                    .on_change(|_, _, window, _| window.refresh()),
                            )
                            .child(if invalid {
                                h::a11y::static_text("rc-invalid-message", "Maximum stay duration is 1 week", cx)
                                    .text_size(px(14.))
                                    .line_height(px(20.))
                                    .text_color(cx.colors().danger.color)
                            } else {
                                h::a11y::static_text("rc-invalid-message", "Select a stay of up to 7 days", cx)
                                    .text_size(px(12.))
                                    .line_height(px(16.))
                                    .text_color(cx.colors().muted)
                            })
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Focused Value",
                    specimen_body("rc-focused", gpui::div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            h::RangeCalendar::new(self.demo_range("rc-focused", cx))
                                .first_day_of_week(h::Weekday::Mon)
                                .focused_value(focused)
                                .on_focus_change(cx.listener(|this, date: &h::Date, _, cx| {
                                    this.range_calendar_focus = *date;
                                    cx.notify();
                                })),
                        )
                        .child(
                            gpui::div().text_center().child(h::Description::new(format!("Focused: {}", focused.format_iso())).id("rc-focused-caption")),
                        )
                        .child(
                            gpui::div()
                                .flex()
                                .flex_wrap()
                                .justify_center()
                                .gap(px(8.))
                                .children([
                                    ("rc-jan", "Go to Jan", h::Date::new(2025, 1, 1)),
                                    ("rc-jun", "Go to Jun", h::Date::new(2025, 6, 15)),
                                    ("rc-dec", "Go to Christmas", h::Date::new(2025, 12, 25)),
                                ].into_iter().map(|(id, label, date)| {
                                    h::Button::new(id)
                                        .label(label)
                                        .size(Size::Sm)
                                        .variant(Variant::Secondary)
                                        .on_press(cx.listener(move |this, _, _, cx| {
                                            this.range_calendar_focus = date;
                                            cx.notify();
                                        }))
                                })),
                        )
                        .into_any_element(), cx),
                ),
                (
                    "Cell Indicators",
                    specimen_body("rc-dots", col(vec![h::RangeCalendar::new(self.demo_range("rc-dots", cx))
                        // `RangeCalendar.CellIndicator` marks a day with a dot,
                        // the same part a `Calendar` draws.
                        .cell_indicator(|d| d.day % 7 == 3)
                        .into_any_element()]), cx),
                ),
                (
                    "Real-World Example",
                    specimen_body("rc-real", {
                        let weekend = weekend_days(&h::i18n::locale(cx));
                        let state = self.demo_range("rc-real", cx);
                        let (start, end) = (state.read(cx).start, state.read(cx).end);
                        let owner = cx.entity().downgrade();
                        gpui::div().flex().flex_col().items_center().gap(px(16.))
                            .child(h::RangeCalendar::new(state)
                                .min_value(today)
                                .value(start, end)
                                .is_date_unavailable(move |date, _| booking_unavailable(date, weekend))
                                .on_change(move |_, _, _, cx| {
                                    let _ = owner.update(cx, |_, cx| cx.notify());
                                }))
                            .child(booking_legend("rc-book", "Blocked dates",
                                start.zip(end).map(|(a, b)| format!("{} -> {}", a.format_iso(), b.format_iso())), cx))
                            .into_any_element()
                    }, cx),
                ),
                (
                    "Multiple Months",
                    "Scroll horizontally to explore both months in narrow layouts.",
                    specimen_body("rc-months", stretch_col(vec![h::RangeCalendar::new(
                        self.demo_range("rc-months", cx),
                    )
                    .visible_duration(h::VisibleDuration::Months(2))
                    .into_any_element()]), cx),
                ),
                (
                    "International Calendars",
                    "The Indian civil calendar uses Hindi month and weekday names. Selected dates remain Gregorian.",
                    specimen_body("rc-hindi", h::RangeCalendar::new(self.demo_range("rc-hindi", cx))
                            .aria_label("Trip dates")
                            .locale("hi-IN-u-ca-indian")
                            .first_day_of_week(h::Weekday::Sun)
                            .year_picker(true)
                            .into_any_element(), cx),
                ),
                (
                    "Range Alignment in the Indian Calendar",
                    "An Indian-calendar range aligned to the end of a two-month view. The January 21-22 Gregorian selection stays in the second displayed month.",
                    specimen_body("rc-indian", col(vec![h::RangeCalendar::new(self.demo_range("rc-indian", cx))
                        .locale("en-US-u-ca-indian")
                        .day_hover_bg(cx.colors().accent.soft())
                        .nav_hover_bg(cx.colors().accent.soft())
                        .year_hover_bg(cx.colors().accent.soft())
                        .default_value((h::Date::new(2026, 1, 21), h::Date::new(2026, 1, 22)))
                        .visible_duration(h::VisibleDuration::Months(2))
                        .selection_alignment(h::SelectionAlignment::End)
                        .into_any_element()]), cx),
                ),
                (
                    "Heading Offset", "`RangeCalendar.YearPickerTriggerHeading.offset` shifts the month heading -- also the year-picker trigger -- while the grid stays on the visible month. Both grids above show August; only the headings differ.",
                    col({
                        let august = (h::Date::new(2026, 8, 10), h::Date::new(2026, 8, 16));
                        vec![
                            row(vec![
                                specimen_body("rc-heading-anchor", spec(
                                    "Grid: August 2026; heading: August 2026 (offset 0)",
                                    h::RangeCalendar::new(self.demo_range("rc-heading-anchor", cx))
                                        .year_picker(true)
                                        .default_value(august)
                                        .into_any_element(),
                                    cx,
                                ), cx),
                                specimen_body("rc-heading-offset", spec(
                                    "Grid: August 2026; heading: September 2026 (offset +1)",
                                    h::RangeCalendar::new(self.demo_range("rc-heading-offset", cx))
                                        .year_picker(true)
                                        .default_value(august)
                                        .offset(1)
                                        .into_any_element(),
                                    cx,
                                ), cx),
                            ]),
                        ]
                    }),
                ),
                (
                    "Styling Overrides",
                    "`nav_hover_bg` replaces the navigation buttons' hover fill.",
                    specimen_body("rc-styling", col(vec![h::RangeCalendar::new(self.demo_range("rc-styling", cx))
                        .nav_hover_bg(cx.colors().accent.soft())
                        .on_change(|_start, _end, _, _cx| {})
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_time_field(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Time Field",
            crate::pages::Page::TimeField.description(),
            crate::pages::Page::TimeField.import_line(),
            vec![
                (
                    "Usage", "Uses your system region or browser language for segment order, separators, padding, day-period names and the hour cycle. With pointer buttons hidden, use the arrow keys to adjust a segment.",
                    specimen_body("tmf-usage", field_col(vec![
                        h::TimeField::new(self.demo_time("tmf-usage", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "With Icons",
                    specimen_body("tmf-icon", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::TimeField::new(self.demo_time("tmf-icon", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .full_width(true)
                            .prefix(gpui::svg().size(px(16.)).text_color(cx.colors().muted)
                                .data(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' stroke='black' fill='none' stroke-width='1.5' stroke-linecap='round'><circle cx='8' cy='8' r='6.25'/><path d='M8 4.5V8l2.5 1.5'/></svg>"))
                            .suffix(gpui::svg().size(px(16.)).path(h::icons::CHEVRON_DOWN).text_color(cx.colors().muted))
                            .description("Enter a time"))
                        .into_any_element(), cx),
                ),
                (
                    "On Surface",
                    specimen_body("tmf-surface", gpui::div().w(px(384.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::Surface::new().padding(px(24.)).gap(px(16.)).sx(|el| el.rounded(px(24.)))
                            .child(h::TimeField::new(self.demo_time("tmf-surface", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .full_width(true)
                            .variant(FieldVariant::Secondary)
                            .description("Enter a time"))
                            .child(h::TimeField::new(self.demo_time("tmf-surface-appointment", cx))
                            .label("Appointment time")
                            .hide_steppers(true)
                            .full_width(true)
                            .variant(FieldVariant::Secondary)
                            .prefix(gpui::svg().size(px(16.)).text_color(cx.colors().muted)
                                .data(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' stroke='black' fill='none' stroke-width='1.5' stroke-linecap='round'><circle cx='8' cy='8' r='6.25'/><path d='M8 4.5V8l2.5 1.5'/></svg>"))
                            .description("Enter a time for your appointment")))
                        .into_any_element(), cx),
                ),
                (
                    "With Description",
                    specimen_body("tmf-desc", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::TimeField::new(self.demo_time("tmf-desc", cx))
                            .label("Start time")
                            .hide_steppers(true)
                            .full_width(true)
                            .description("Enter the start time"))
                        .child(h::TimeField::new(self.demo_time("tmf-desc-end", cx))
                            .label("End time")
                            .hide_steppers(true)
                            .full_width(true)
                            .description("Enter the end time"))
                        .into_any_element(), cx),
                ),
                (
                    "Required Field",
                    specimen_body("tmf-req", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::TimeField::new(self.demo_time("tmf-req", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .full_width(true)
                            .is_required(true))
                        .child(h::TimeField::new(self.demo_time("tmf-req-appointment", cx))
                            .label("Appointment time")
                            .hide_steppers(true)
                            .full_width(true)
                            .is_required(true)
                            .description("Required field"))
                        .into_any_element(), cx),
                ),
                (
                    "Disabled State",
                    specimen_body("tmf-dis", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::TimeField::new(self.demo_time("tmf-dis", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .full_width(true)
                            .is_disabled(true)
                            .description("This time field is disabled")
                            .default_value(self.demo_now(cx)))
                        .child(h::TimeField::new(self.demo_time("tmf-dis-empty", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .full_width(true)
                            .is_disabled(true)
                            .description("This time field is disabled"))
                        .into_any_element(), cx),
                ),
                (
                    "Full Width",
                    specimen_body("tmf-full", gpui::div().w(px(400.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::TimeField::new(self.demo_time("tmf-full", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .full_width(true))
                        .child(h::TimeField::new(self.demo_time("tmf-full-icons", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .full_width(true)
                            .prefix(gpui::svg().size(px(16.)).text_color(cx.colors().muted)
                                .data(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' stroke='black' fill='none' stroke-width='1.5' stroke-linecap='round'><circle cx='8' cy='8' r='6.25'/><path d='M8 4.5V8l2.5 1.5'/></svg>"))
                            .suffix(gpui::svg().size(px(16.)).path(h::icons::CHEVRON_DOWN).text_color(cx.colors().muted)))
                        .into_any_element(), cx),
                ),
                (
                    "Validation",
                    specimen_body("tmf-invalid", gpui::div().w(px(256.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::TimeField::new(self.demo_time("tmf-invalid", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .full_width(true)
                            .is_required(true)
                            .is_invalid(true)
                            .error_message("Please enter a valid time"))
                        .child(h::TimeField::new(self.demo_time("tmf-invalid-hours", cx))
                            .label("Time")
                            .hide_steppers(true)
                            .full_width(true)
                            .is_invalid(true)
                            .error_message("Time must be within business hours"))
                        .into_any_element(), cx),
                ),
                (
                    "Controlled",
                    {
                        let state = self.demo_time("tmf-ctl", cx);
                        let value = state.read(cx).value;
                        let controlled = state.clone();
                        let field = h::TimeField::new(state.clone()).hide_steppers(true)
                            .label("Time")
                            .name("time")
                            .full_width(true)
                            .value(value)
                            .description(format!("Current value: {}", value.map_or_else(|| "(empty)".to_owned(), |t| format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second))))
                            .on_change(cx.listener(move |_, time: &Option<h::Time>, _, cx| {
                                controlled.update(cx, |state, cx| {
                                    state.value = *time;
                                    cx.notify();
                                });
                                cx.notify();
                            }));
                        let actions = gpui::div().flex().gap(px(8.)).children(
                            [("tmf-now", "Set now", true), ("tmf-clear", "Clear", false)]
                                .into_iter().map(|(id, label, set_now)| {
                                    let state = state.clone();
                                    h::Button::new(id).label(label)
                            .variant(Variant::Tertiary)
                                        .on_press(cx.listener(move |this, _, _, cx| {
                                            state.update(cx, |state, cx| {
                                                state.value = set_now.then(|| this.demo_now(cx));
                                                cx.notify();
                                            });
                                            cx.notify();
                                        }))
                                }));
                        specimen_body("tmf-ctl", gpui::div().w(px(256.)).max_w_full().flex().flex_col()
                            .gap(px(16.)).child(field).child(actions).into_any_element(), cx)
                    },
                ),
                (
                    "Form Example",
                    {
                        let state = self.demo_time("tmf-form", cx);
                        let pending = self.demo_flag("tmf-submitting", false);
                        let value = state.read(cx).value;
                        let outside = value.is_some_and(|t| {
                            let time = (t.hour, t.minute, t.second);
                            !((9, 0, 0)..=(17, 0, 0)).contains(&time)
                        });
                        let disabled = value.is_none() || outside;
                        let mut field = h::TimeField::new(state.clone())
                            .name("time").label("Appointment time")
                            .full_width(true)
                            .is_required(true).hide_steppers(true)
                            .min_value(h::Time::new(9, 0)).max_value(h::Time::new(17, 0))
                            .prefix(gpui::svg().size(px(16.)).text_color(cx.colors().muted)
                                .data(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' stroke='black' fill='none' stroke-width='1.5' stroke-linecap='round'><circle cx='8' cy='8' r='6.25'/><path d='M8 4.5V8l2.5 1.5'/></svg>"))
                            .on_change(cx.listener(|_, _, _, cx| cx.notify()));
                        field = if outside {
                            field.is_invalid(true)
                            .validation_errors(["Time must be between 9:00 AM and 5:00 PM"])
                        } else {
                            field.description("Enter a time between 9:00 AM and 5:00 PM")
                        };
                        let form = h::Form::new()
                            .field(field.form_field(cx).expect("named appointment"))
                            .on_submit(cx.listener(move |this, _: &h::FormData, _, cx| {
                                if disabled || this.demo_flag("tmf-submitting", false) {
                                    return;
                                }
                                this.set_demo_flag("tmf-submitting", true);
                                cx.notify();
                                let state = state.clone();
                                cx.spawn(async move |this, cx| {
                                    cx.background_executor().timer(std::time::Duration::from_millis(1500)).await;
                                    let _ = this.update(cx, |this, cx| {
                                        state.update(cx, |state, cx| {
                                            state.value = None;
                                            cx.notify();
                                        });
                                        this.set_demo_flag("tmf-submitting", false);
                                        cx.notify();
                                    });
                                }).detach();
                            }));
                        let submit = form.submit_handler();
                        specimen_body("tmf-form", gpui::div().w(px(280.)).max_w_full()
                            .child(form.child(field).child(h::Button::new("tmf-form-submit")
                                .full_width(true).is_pending(pending)
                            .is_disabled(disabled)
                                .label(if pending { "Submitting..." } else { "Submit" })
                                .on_press(move |_, window, cx| submit(window, cx))))
                            .into_any_element(), cx)
                    },
                ),
                (
                    "With Validation",
                    {
                        let state = self.demo_time("tmf-validate", cx);
                        let value = state.read(cx).value;
                        let outside = value.is_some_and(|t| {
                            let time = (t.hour, t.minute, t.second);
                            !((9, 0, 0)..=(17, 0, 0)).contains(&time)
                        });
                        let field = h::TimeField::new(state)
                            .label("Time").name("time")
                            .is_required(true)
                            .hide_steppers(true)
                            .min_value(h::Time::new(9, 0)).max_value(h::Time::new(17, 0))
                            .on_change(cx.listener(|_, _, _, cx| cx.notify()));
                        let field = if outside {
                            field.is_invalid(true)
                            .validation_errors(["Time must be between 9:00 AM and 5:00 PM"])
                        } else {
                            field.description("Enter a time between 9:00 AM and 5:00 PM")
                        };
                        specimen_body("tmf-validate", field_col(vec![field.into_any_element()]), cx)
                    },
                ),
                (
                    "24-hour",
                    specimen_body("tmf-24-hour", field_col(vec![h::TimeField::new(self.demo_time("tmf-24-hour", cx))
                        .default_value(h::Time::new(9, 30))
                        .label("Start time")
                        .hour_cycle(h::HourCycle::H24)
                        .description("Click a segment, then use the steppers.")
                        .on_change(
                            cx.listener(|_, _t: &Option<h::Time>, _, cx| cx.notify()),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "12-hour with seconds",
                    specimen_body("tmf-12-hour-seconds", field_col(vec![h::TimeField::new(self.demo_time("tmf-12-hour-seconds", cx))
                        .default_value(h::Time::new(9, 30))
                        .label("Reminder")
                        .hour_cycle(h::HourCycle::H12)
                        .show_seconds(true)
                        .on_change(
                            cx.listener(|_, _t: &Option<h::Time>, _, cx| cx.notify()),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Forced Leading Zeros", "The system locale controls numeric padding; this prop only forces the hour to two digits.",
                    field_col(vec![
                        specimen_body("tmf-leading-locale", h::TimeField::new(self.demo_time("tmf-leading-locale", cx))
                        .default_value(h::Time::new(9, 30))
                            .label("Locale default")
                            .hour_cycle(h::HourCycle::H12)
                            .show_seconds(true)
                            .into_any_element(), cx),
                        specimen_body("tmf-leading-forced", h::TimeField::new(self.demo_time("tmf-leading-forced", cx))
                        .default_value(h::Time::new(9, 30))
                            .label("Forced two-digit hour")
                            .hour_cycle(h::HourCycle::H12)
                            .show_seconds(true)
                            .should_force_leading_zeros(true)
                            .into_any_element(), cx),
                    ]),
                ),
                (
                    "Box Customisation",
                    "The same box seam as the other fields: `height`, `padding_x` and `is_bare`.",
                    specimen_body("tmf-custom-box", field_col(vec![h::TimeField::new(self.demo_time("tmf-custom-box", cx))
                        .default_value(h::Time::new(9, 30))
                        .label("Compact")
                        .height(px(28.))
                        .padding_x(px(8.))
                        .is_bare(true)
                        .stepper_hover_bg(cx.colors().accent.soft())
                        .font_family(crate::app::MONO_FONT)
                        .into_any_element()]), cx),
                ),
                (
                    "Styling Overrides",
                    "Render each segment in medium weight and use a smaller corner radius.",
                    specimen_body("tmf-styling", field_col(vec![h::TimeField::new(self.demo_time("tmf-styling", cx))
                        .default_value(h::Time::new(9, 30))
                        .label("Time")
                        .radius(px(4.))
                        .segment(|_, text| gpui::div().font_weight(gpui::FontWeight::MEDIUM)
                            .child(text).into_any_element())
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}

#[cfg(test)]
mod booking_tests {
    use super::*;

    #[test]
    fn booking_days_follow_weekends_and_recurring_blocks() {
        let us = weekend_days("en-US");
        let date = |day| h::Date::new(2025, 12, day);
        assert!(!booking_unavailable(date(1), us)); // Monday
        assert!(booking_unavailable(date(27), us)); // Saturday
        assert!(booking_unavailable(date(28), us)); // Sunday
        for day in [5, 6, 12, 13, 14, 20] {
            assert!(booking_unavailable(date(day), us));
        }
        assert!(!booking_unavailable(date(25), us));
        assert_eq!(weekend_days("ar-EG"), [4, 5]);
        assert_eq!(weekend_days("fa"), [4, 4]);
        assert_eq!(weekend_days("fa-AF"), [3, 4]);
    }
}
