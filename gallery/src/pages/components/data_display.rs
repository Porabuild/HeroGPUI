//! Data display gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

/// The tagged roster examples share their column sizing and row identities.
#[derive(gpui::IntoElement)]
struct TeamTable {
    table: h::Table,
    rows: Vec<[&'static str; 4]>,
    sortable: bool,
    selection: bool,
}

impl TeamTable {
    const HEADINGS: [&'static str; 4] = ["Name", "Role", "Status", "Email"];
    const PEOPLE: [[&'static str; 4]; 5] = [
        ["Kate Moore", "CEO", "Active", "kate@acme.com"],
        ["John Smith", "CTO", "Active", "john@acme.com"],
        ["Sara Johnson", "CMO", "On Leave", "sara@acme.com"],
        ["Michael Brown", "CFO", "Active", "michael@acme.com"],
        [
            "Emily Davis",
            "Product Manager",
            "Inactive",
            "emily@acme.com",
        ],
    ];

    fn new(table: h::Table) -> Self {
        Self {
            table,
            rows: Self::PEOPLE[..4].to_vec(),
            sortable: false,
            selection: false,
        }
    }

    fn empty(mut self) -> Self {
        self.rows.clear();
        self
    }

    fn selection(mut self) -> Self {
        self.selection = true;
        self.table = self.table.selection_mode(SelectionMode::Multiple);
        self
    }

    fn sorted(mut self, sort: h::SortDescriptor) -> Self {
        let column = Self::HEADINGS
            .iter()
            .position(|heading| *heading == sort.column.as_ref())
            .unwrap_or(0);
        self.rows = Self::PEOPLE.to_vec();
        self.rows.sort_by(|left, right| match sort.direction {
            h::SortDirection::Ascending => left[column].cmp(right[column]),
            h::SortDirection::Descending => right[column].cmp(left[column]),
        });
        self.sortable = true;
        self.table = self.table.sort_descriptor(sort);
        self
    }

    fn selection_text(keys: &[SharedString]) -> String {
        if keys.is_empty() {
            "None".into()
        } else if keys.len() == Self::PEOPLE.len() - 1 {
            "All".into()
        } else {
            keys.iter()
                .map(SharedString::as_ref)
                .collect::<Vec<&str>>()
                .join(", ")
        }
    }
}

impl RenderOnce for TeamTable {
    fn render(self, window: &mut gpui::Window, _cx: &mut gpui::App) -> impl IntoElement {
        let Self {
            mut table,
            rows,
            sortable,
            selection,
        } = self;
        // For these single-line cells the browser distributes space in
        // proportion to each column's widest padded text. Shape whole strings
        // before layout so the web canvas never feeds stretched bounds back.
        let measure = |copy: &'static str, size, medium| {
            let mut run = window.text_style().to_run(copy.len());
            if medium {
                run.font.weight = gpui::FontWeight::MEDIUM;
            }
            let line = window
                .text_system()
                .shape_line(copy.into(), px(size), &[run], None);
            f32::from(line.width) + 32.
        };
        let headings = Self::HEADINGS;
        let widths: [f32; 4] = std::array::from_fn(|i| {
            rows.iter()
                .map(|row| measure(row[i], 14., false))
                .fold(measure(headings[i], 12., true), f32::max)
        });
        // The selection checkbox occupies the leading 40px track.
        let minimum = if selection { 560. } else { 600. };
        let scale = (minimum / widths.iter().sum::<f32>()).max(1.);
        // Keep the sum of the minimum widths at exactly the content floor.
        // Independent round-up of fractional tracks adds scrollable pixels.
        let mut previous = 0.;
        let mut cumulative = 0.;
        for (i, heading) in headings.into_iter().enumerate() {
            cumulative += widths[i] * scale;
            let edge = cumulative.round();
            table = table.column(
                h::TableColumn::new(heading)
                    .is_row_header(i == 0)
                    .allows_sorting(sortable)
                    .default_width_fr(widths[i])
                    .min_width(px(edge - previous)),
            );
            previous = edge;
        }
        for row in rows {
            let id = Self::PEOPLE
                .iter()
                .position(|person| person == &row)
                .expect("roster row")
                + 1;
            table = table.tree_row(
                h::TableRow::from_text(row)
                    .key(id.to_string())
                    .text_value(row[0]),
            );
        }
        table
    }
}

impl Gallery {
    // Data display
    // -----------------------------------------------------------------------

    pub fn page_badge(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Badge",
            crate::pages::Page::Badge.description(),
            crate::pages::Page::Badge.import_line(),
            vec![
                (
                    "Usage",
                    // v3 anchors three avatars `gap-6` apart: a danger count,
                    // an accent label and a success dot pinned bottom-right.
                    specimen_body(
                        "badge-main",
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(24.))
                            .children(vec![
                            h::BadgeAnchor::new()
                                .child(avatar_box(("badge-anchor", 0usize), "Jane Doe"))
                                .child(
                                    h::Badge::new()
                                    .color(Color::Danger)
                                    .size(Size::Sm)
                                    .child(h::BadgeLabel::new().child("5")),
                                )
                                .into_any_element(),
                            h::BadgeAnchor::new()
                                .child(avatar_box(("badge-anchor", 1usize), "Alex Brown"))
                                .child(
                                    h::Badge::new()
                                        .color(Color::Accent)
                                        .size(Size::Sm)
                                        .child(h::BadgeLabel::new().child("New")),
                                )
                                .into_any_element(),
                            h::BadgeAnchor::new()
                                .child(avatar_box(("badge-anchor", 2usize), "Chris Davis"))
                                .child(
                                    h::Badge::new()
                                        .color(Color::Success)
                                        .size(Size::Sm)
                                        .placement(h::BadgePlacement::BottomRight),
                                )
                                .into_any_element(),
                            ])
                            .into_any_element(),
                        cx
                    ),
                ),
                (
                    "Variants",
                    row(h::BadgeVariant::ALL
                        .iter()
                        .map(|v| {
                            specimen_body(
                                &format!("badge-variant-{v:?}"),
                                spec(
                                    v.label(),
                                    h::BadgeAnchor::new()
                                        .child(avatar_box(("badge-anchor", 6usize), "Jane Doe"))
                                        .child(
                                            h::Badge::new()
                                                .color(Color::Accent)
                                                .variant(*v)
                                                .child(h::BadgeLabel::new().child("5")),
                                        ),
                                    cx,
                                ),
                                cx,
                            )
                        })
                        .collect()),
                ),
                (
                    "Sizes",
                    row(Size::ALL
                        .iter()
                        .map(|sz| {
                            specimen_body(
                                &format!("badge-size-{sz:?}"),
                                spec(
                                    sz.label(),
                                    h::BadgeAnchor::new()
                                        .child(avatar_box(("badge-anchor", 1usize), "Alex Brown"))
                                        .child(
                                            h::Badge::new()
                                                .size(*sz)
                                                .child(h::BadgeLabel::new().child("5")),
                                        ),
                                    cx,
                                ),
                                cx,
                            )
                        })
                        .collect()),
                ),
                (
                    "Colors",
                    row(Color::ALL
                        .iter()
                        .map(|c| {
                            specimen_body(
                                &format!("badge-color-{c:?}"),
                                spec(
                                    c.label(),
                                    h::BadgeAnchor::new()
                                        .child(avatar_box(("badge-anchor", 7usize), "Alex Brown"))
                                        .child(
                                            h::Badge::new()
                                                .color(*c)
                                                .child(h::BadgeLabel::new().child("5")),
                                        ),
                                    cx,
                                ),
                                cx,
                            )
                        })
                        .collect()),
                ),
                (
                    "Placements",
                    specimen_body(
                        "badge-placements",
                        row(vec![
                            // No children is v3's dot badge.
                            h::BadgeAnchor::new()
                                .child(avatar_box(("badge-anchor", 8usize), "Chris Davis"))
                                .child(h::Badge::new().color(Color::Success))
                                .into_any_element(),
                            h::BadgeAnchor::new()
                                .child(avatar_box(("badge-anchor", 9usize), "Jane Doe"))
                                .child(
                                    h::Badge::new()
                                        .placement(h::BadgePlacement::BottomRight)
                                        .child(h::BadgeLabel::new().child("9")),
                                )
                                .into_any_element(),
                            h::BadgeAnchor::new()
                                .child(avatar_box(("badge-anchor", 10usize), "Alex Brown"))
                                .child(
                                    h::Badge::new()
                                        .placement(h::BadgePlacement::TopLeft)
                                        .child(h::BadgeLabel::new().child("New")),
                                )
                                .into_any_element(),
                            // A long label grows the badge past its min box,
                            // and the corner overhang follows the grown box —
                            // a quarter of it, per the pinned translate.
                            h::BadgeAnchor::new()
                                .child(avatar_box(("badge-anchor", 11usize), "Chris Davis"))
                                .child(
                                    h::Badge::new()
                                        .placement(h::BadgePlacement::BottomLeft)
                                        .child(h::BadgeLabel::new().child("999+")),
                                )
                                .into_any_element(),
                        ]),
                        cx
                    ),
                ),
                (
                    "Dot Badge",
                    row(Color::ALL
                        .iter()
                        .map(|c| {
                            specimen_body(
                                &format!("badge-dot-{c:?}"),
                                spec(
                                    c.label(),
                                    // No children is v3's dot badge.
                                    h::BadgeAnchor::new()
                                        .child(avatar_box(("badge-anchor", 2usize), "Chris Davis"))
                                        .child(h::Badge::new().color(*c)),
                                    cx,
                                ),
                                cx,
                            )
                        })
                        .collect()),
                ),
                (
                    "With Content",
                    specimen_body(
                        "badge-content",
                        row(vec![
                            spec(
                                "Number",
                                h::BadgeAnchor::new()
                                    .child(avatar_box(("badge-anchor", 3usize), "Jane Doe"))
                                    .child(
                                        h::Badge::new()
                                            .color(Color::Danger)
                                            .size(Size::Sm)
                                            .child(h::BadgeLabel::new().child("5")),
                                    ),
                                cx,
                            ),
                            spec(
                                "Text",
                                h::BadgeAnchor::new()
                                    .child(avatar_box(("badge-anchor", 4usize), "Alex Brown"))
                                    .child(
                                        h::Badge::new()
                                            .color(Color::Accent)
                                            .child(h::BadgeLabel::new().child("NEW")),
                                    ),
                                cx,
                            ),
                            spec(
                                "Icon",
                                // Only plain text is auto-wrapped upstream; an
                                // element child composes straight into the badge.
                                h::BadgeAnchor::new()
                                    .child(avatar_box(("badge-anchor", 5usize), "Chris Davis"))
                                    .child(
                                        h::Badge::new().color(Color::Success).child(
                                            gpui::svg()
                                                .size(px(10.))
                                                .path(h::icons::CHECK)
                                                .text_color(cx.colors().success.foreground),
                                        ),
                                    ),
                                cx,
                            ),
                        ]),
                        cx
                    ),
                ),
                (
                    "Styling Overrides",
                    "`text_size` sets the label size; `radius(px)` replaces the size step's corner — the step stays the fallback.",
                    specimen_body("badge-styling", row(vec![h::BadgeAnchor::new()
                        .child(avatar_box(("badge-anchor", 12usize), "Jane Doe"))
                        .child(
                            h::Badge::new()
                                .color(Color::Danger)
                                .size(Size::Sm)
                                .text_size(px(14.))
                                .radius(px(4.))
                                .child(h::BadgeLabel::new().child("5")),
                        )
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_chip(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let muted = cx.colors().muted;
        let chip_ink = |color: Color| {
            if color == Color::Default {
                cx.colors().default.foreground
            } else {
                cx.colors()
                    .role(color)
                    .soft_foreground(cx.colors().foreground)
            }
        };
        let dot = |ink: gpui::Hsla| gpui::div().size(px(6.)).rounded_full().bg(ink);
        let symbol = |name, color| h::Icon::new(name).size(px(12.)).color(chip_ink(color));
        component_doc_page!(
            "Chip",
            crate::pages::Page::Chip.description(),
            crate::pages::Page::Chip.import_line(),
            vec![
                (
                    "Usage",
                    // v3's five chips: default, then the four colour roles.
                    specimen_body("chip-main", row(vec![
                        h::Chip::new()
                            .child(h::ChipLabel::new().child("Default"))
                            .into_any_element(),
                        h::Chip::new()
                            .color(Color::Accent)
                            .child(h::ChipLabel::new().child("Accent"))
                            .into_any_element(),
                        h::Chip::new()
                            .color(Color::Success)
                            .child(h::ChipLabel::new().child("Success"))
                            .into_any_element(),
                        h::Chip::new()
                            .color(Color::Warning)
                            .child(h::ChipLabel::new().child("Warning"))
                            .into_any_element(),
                        h::Chip::new()
                            .color(Color::Danger)
                            .child(h::ChipLabel::new().child("Danger"))
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Variants",
                    specimen_body("chip-variants", {
                        let roles = [Color::Accent, Color::Default, Color::Success, Color::Warning, Color::Danger];
                        let cell = || gpui::div().w(px(130.)).flex_none().flex().items_center().justify_center();
                        let label = || gpui::div().w(px(96.)).flex_none().text_color(muted).text_size(px(14.)).line_height(px(20.));
                        let ring = |ink| gpui::svg()
                            .data(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'><circle cx='8' cy='8' r='6.25' fill='none' stroke='black' stroke-width='1.5' stroke-linecap='round' stroke-dasharray='1.75 3.159' transform='rotate(-8 8 8)'/></svg>")
                            .size(px(16.)).text_color(ink);
                        gpui::div().id("chip-variant-matrix")
                            .flex().flex_col().min_h_0().max_w_full().w(px(806.)).overflow_scroll()
                            .children([(Size::Lg, "Lg"), (Size::Md, "Md"), (Size::Sm, "Sm")]
                                .into_iter().enumerate().map(|(index, (size, title))| {
                                    gpui::div().flex().flex_col().flex_none().w(px(806.)).gap(px(16.))
                                        .when(index > 0, |group| group.mt(px(32.)).border_t_1()
                                            .border_color(cx.colors().separator).pt(px(32.)))
                                        .child(label().font_weight(gpui::FontWeight::SEMIBOLD).child(title))
                                        .child(gpui::div().flex().gap(px(12.)).child(label())
                                            .children(roles.map(|role| cell().text_size(px(12.)).line_height(px(16.))
                                                .text_color(muted).child(role.label()))))
                                        .child(gpui::div().flex().flex_col().gap(px(12.))
                                            .children(h::ChipVariant::ALL.map(|variant| {
                                                gpui::div().flex().items_center().gap(px(12.))
                                                    .child(label().child(variant.label()))
                                                    .children(roles.map(|role| {
                                                        let ink = if variant == h::ChipVariant::Primary {
                                                            cx.colors().role(role).foreground
                                                        } else {
                                                            chip_ink(role)
                                                        };
                                                        cell().child(h::Chip::new().size(size).variant(variant).color(role)
                                                            .child(ring(ink))
                                                            .child(h::ChipLabel::new().child("Label"))
                                                            .child(ring(ink)))
                                                    }))
                                            })))
                                })).into_any_element()
                    }, cx),
                ),
                (
                    "Statuses",
                    specimen_body("chip-statuses", gpui::div().flex().flex_col().gap(px(16.)).max_w_full()
                        .child(gpui::div().flex().flex_wrap().gap(px(12.)).children([
                            (Color::Default, "Default"), (Color::Success, "Active"),
                            (Color::Warning, "Pending"), (Color::Danger, "Inactive"),
                        ].map(|(color, text)| h::Chip::new().color(color).variant(h::ChipVariant::Primary)
                            .child(dot(cx.colors().role(color).foreground))
                            .child(h::ChipLabel::new().child(text)))))
                        .child(gpui::div().flex().flex_wrap().gap(px(12.)).children([
                            (Color::Default, h::IconName::Info, "New Feature"),
                            (Color::Success, h::IconName::Check, "Available"),
                            (Color::Warning, h::IconName::TriangleAlert, "Beta"),
                            (Color::Danger, h::IconName::Ban, "Deprecated"),
                        ].map(|(color, glyph, text)| h::Chip::new().color(color)
                            .child(symbol(glyph, color)).child(h::ChipLabel::new().child(text))))).into_any_element(), cx),
                ),
                (
                    "With Icons",
                    specimen_body("chip-icons", gpui::div().flex().flex_wrap().max_w_full().gap(px(12.))
                        .child(h::Chip::new().child(dot(chip_ink(Color::Default)))
                            .child(h::ChipLabel::new().child("Information")))
                        .children([
                            (Color::Success, h::IconName::CircleCheck, "Completed"),
                            (Color::Warning, h::IconName::Clock, "Pending"),
                            (Color::Danger, h::IconName::X, "Failed"),
                        ].map(|(color, glyph, text)| h::Chip::new().color(color)
                            .child(symbol(glyph, color)).child(h::ChipLabel::new().child(text))))
                        .child(h::Chip::new().color(Color::Accent)
                            .child(h::ChipLabel::new().child("Label"))
                            .child(symbol(h::IconName::ChevronDown, Color::Accent))).into_any_element(), cx),
                ),
                (
                    "Colors",
                    specimen_body("chip-colors", row(Color::ALL
                        .iter()
                        .map(|c| {
                            h::Chip::new()
                                .color(*c)
                                .child(h::ChipLabel::new().child(c.label()))
                        })
                        .els()), cx),
                ),
                (
                    "Sizes",
                    specimen_body("chip-sizes", row(Size::ALL
                        .iter()
                        .map(|s| {
                            h::Chip::new()
                                .size(*s)
                                .child(h::ChipLabel::new().child(s.label()))
                        })
                        .els()), cx),
                ),
                (
                    "Styling Overrides",
                    "`text_size` sets the label size and paired leading; `radius` replaces the chip's default corner.",
                    specimen_body("chip-styling", row(vec![h::Chip::new()
                        .text_size(px(14.))
                        .radius(px(4.))
                        .child(h::ChipLabel::new().child("Chip"))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_table(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let table_page = self.demo_value("tbl-page", 1.) as usize;
        let tbl_expanded = self.demo_selection("tbl-expanded");
        let build = |id: &'static str| {
            h::Table::new(vec!["Name".into(), "Role".into(), "Status".into()])
                .id(id)
                .aria_label("Team members")
                .tree_row(
                    h::TableRow::from_labeled_cells([
                        (
                            "Tony Reichert",
                            gpui::div().child("Tony Reichert").into_any_element(),
                        ),
                        ("CEO", gpui::div().child("CEO").into_any_element()),
                        (
                            "Active",
                            h::Chip::new()
                                .color(Color::Success)
                                .size(Size::Sm)
                                .child(h::ChipLabel::new().child("Active"))
                                .into_any_element(),
                        ),
                    ])
                    .text_value("Tony Reichert"),
                )
                .tree_row(
                    h::TableRow::from_labeled_cells([
                        (
                            "Zoey Lang",
                            gpui::div().child("Zoey Lang").into_any_element(),
                        ),
                        (
                            "Tech Lead",
                            gpui::div().child("Tech Lead").into_any_element(),
                        ),
                        (
                            "Paused",
                            h::Chip::new()
                                .color(Color::Warning)
                                .size(Size::Sm)
                                .child(h::ChipLabel::new().child("Paused"))
                                .into_any_element(),
                        ),
                    ])
                    .text_value("Zoey Lang"),
                )
                .tree_row(
                    h::TableRow::from_labeled_cells([
                        (
                            "Jane Fisher",
                            gpui::div().child("Jane Fisher").into_any_element(),
                        ),
                        ("Designer", gpui::div().child("Designer").into_any_element()),
                        (
                            "Vacation",
                            h::Chip::new()
                                .color(Color::Danger)
                                .size(Size::Sm)
                                .child(h::ChipLabel::new().child("Vacation"))
                                .into_any_element(),
                        ),
                    ])
                    .text_value("Jane Fisher"),
                )
        };
        component_doc_page!(
            "Table",
            crate::pages::Page::Table.description(),
            crate::pages::Page::Table.import_line(),
            vec![
                (
                    "Usage",
                    "The columns share the available space and scroll together below the 600px content minimum.",
                    stretch_col(vec![TeamTable::new(h::Table::new(vec![])
                        .id("tbl-usage").aria_label("Team members")).into_any_element()]),
                ),
                (
                    "Secondary Variant",
                    "The flat variant keeps a surface-filled rounded header, tertiary separators on every body cell, and no tray background.",
                    stretch_col(vec![specimen_body(
                        "tbl-secondary-variant",
                        TeamTable::new(h::Table::new(vec![])
                            .id("tbl-secondary-variant").aria_label("Team members")
                            .variant(h::TableVariant::Secondary)).into_any_element(),
                        cx,
                    )]),
                ),
                (
                    "Async Loading", "`isPending` covers the table while a request is in flight; `onLoadMore` fires when the last row scrolls into view.",
                    stretch_col(vec![
                        build("tbl-async-loading").aria_label("Async loading table")
                            .is_pending(true)
                            .on_load_more(|_, _| {})
                            // v3's Async Loading example writes `scrollOffset={0}`.
                            .scroll_offset(0.)
                            .into_any_element(),
                    ]),
                ),
                (
                    "Sorting",
                    "PageUp moves from the body to the first header — from the top of a virtual body; mid-body it pages by viewport. Enter sorts a sortable header; Down or PageDown returns to the first or last enabled row.",
                    stretch_col(vec![TeamTable::new(
                        h::Table::new(vec![])
                            .id("tbl-sorting")
                            .aria_label("Sortable table")
                            .on_sort_change(cx.listener(
                                |this, sort: &h::SortDescriptor, _, cx| {
                                    this.table_sort = Some(sort.clone());
                                    cx.notify();
                                },
                            )),
                    )
                    .sorted(self.table_sort.clone().unwrap_or_else(||
                        h::SortDescriptor::new("Name", h::SortDirection::Ascending)))
                    .into_any_element()]),
                ),
                (
                    "Selection",
                    gpui::div().w_full().max_w(px(608.)).child(stretch_col(vec![
                        TeamTable::new(
                            h::Table::new(vec![]).id("tbl-selection")
                                .aria_label("Table with selection")
                                .selected_keys(self.table_selection.clone())
                                .on_selection_change(cx.listener(
                                    |this, keys: &[SharedString], _, cx| {
                                        this.table_selection = keys.to_vec();
                                        cx.notify();
                                    },
                                )),
                        ).selection().into_any_element(),
                        gpui::div().flex().gap(px(4.)).text_size(px(14.)).line_height(px(20.))
                            .text_color(cx.colors().muted)
                            .child("Selected:")
                            .child(gpui::div().font_weight(gpui::FontWeight::MEDIUM)
                                .child(TeamTable::selection_text(&self.table_selection)))
                            .into_any_element(),
                    ])).into_any_element(),
                ),
                (
                    "Expandable Rows", "A row's children are nested under it, and `expandedKeys` decides which parents show theirs. The chevron sits in the tree column; Right expands the focused parent, and Left collapses it or returns the row cursor to its parent.",
                    stretch_col(vec![
                        {
                            h::Table::new(vec![])
                                .column(h::TableColumn::new("Title").is_row_header(true))
                                .column("Type")
                                .column("Modified")
                                .id("tbl-expandable-rows").aria_label("Files")
                                .tree_column(0)
                                .expanded_keys(tbl_expanded.iter().cloned())
                                .on_expanded_change(cx.listener(
                                    |this, keys: &[SharedString], _, cx| {
                                        this.set_demo_selection("tbl-expanded", keys.to_vec());
                                        cx.notify();
                                    },
                                ))
                                .tree_row(
                                    h::TableRow::from_text(["Documents", "Folder", "8/2/2025"])
                                    .key("documents")
                                    .children(vec![
                                        h::TableRow::from_text(["Reports", "Folder", "8/2/2025"])
                                        .key("reports")
                                        .children(vec![
                                            h::TableRow::from_text(["Weekly Report", "File", "7/10/2025"])
                                            .key("weekly"),
                                            h::TableRow::from_text(["Budget", "File", "8/20/2025"])
                                            .key("budget"),
                                        ]),
                                        h::TableRow::from_text(["Contract.pdf", "File", "6/1/2025"])
                                        .key("contract"),
                                    ]),
                                )
                                .tree_row(
                                    h::TableRow::from_text(["Photos", "Folder", "5/5/2025"])
                                    .key("photos")
                                    .children(vec![
                                        h::TableRow::from_text(["Holiday.jpg", "Image", "5/5/2025"])
                                        .key("holiday"),
                                    ]),
                                )
                                .into_any_element()
                        },
                    ]),
                ),
                (
                    "Pagination",
                    stretch_col(vec![{
                        let start = table_page.saturating_sub(1) * 2;
                        let people = [
                            ("Tony Reichert", "CEO"),
                            ("Zoey Lang", "Tech Lead"),
                            ("Jane Fisher", "Designer"),
                            ("William Howard", "Support"),
                            ("Kristen Copper", "Sales Manager"),
                            ("Emily Collins", "Marketing"),
                        ];
                        let mut paged =
                            h::Table::new(vec!["Name".into(), "Role".into()]).id("tbl-pagination").aria_label("Table with pagination");
                        for (name, role) in people.iter().skip(start).take(2) {
                            paged = paged.tree_row(h::TableRow::from_text([*name, *role]));
                        }
                        // v3 puts the pagination in a `Table.Footer`, with a
                        // `Pagination.Summary` at its start.
                        paged
                            .footer(
                                h::Pagination::new("tbl-pages", table_page, 3)
                                    .size(Size::Sm)
                                    .summary(format!(
                                        "{} to {} of {} results",
                                        start + 1,
                                        (start + 2).min(people.len()),
                                        people.len()
                                    ))
                                    .on_change(cx.listener(|this, p: &usize, _, cx| {
                                        this.set_demo_value("tbl-page", *p as f32);
                                        cx.notify();
                                    })),
                            )
                            .into_any_element()
                    },]),
                ),
                ("Column Resizing", "Drag a trailing-edge divider, or focus it with Tab, press Enter, and use the arrow keys. This example feeds onResize values back as controlled column widths and reports completion through onResizeEnd. Scroll horizontally to reach wide columns; vertical wheel input does not shift them sideways.", {
                    let resize_name = self.demo_value("tbl-resize-name", 220.);
                    let resize_role = self.demo_value("tbl-resize-role", 180.);
                    let resize_status = self.demo_text_value("tbl-resize-status");
                    stretch_col(vec![
                        para(
                            &format!(
                                "{} Name: {:.0}px · Role: {:.0}px",
                                if resize_status.is_empty() {
                                    "Ready."
                                } else {
                                    resize_status.as_str()
                                },
                                resize_name,
                                resize_role,
                            ),
                            cx,
                        ),
                        h::Table::new(vec![])
                            .id("tbl-column-resizing").aria_label("Table with resizable columns")
                            .column(
                                h::TableColumn::new("Name")
                                    .allows_resizing(true)
                                    .width(px(resize_name))
                                    .min_width(px(120.)),
                            )
                            .column(
                                h::TableColumn::new("Role")
                                    .allows_resizing(true)
                                    .width(px(resize_role)),
                            )
                            .column(h::TableColumn::new("Status").default_width(px(140.)))
                            .tree_row(h::TableRow::from_text(["Tony Reichert", "CEO", "Active"]))
                            .tree_row(h::TableRow::from_text(["Zoey Lang", "Tech Lead", "Paused"]))
                            .on_resize_start(cx.listener(|this, _, _, cx| {
                                this.set_demo_text_value(
                                    "tbl-resize-status",
                                    "Resizing.".to_owned(),
                                );
                                cx.notify();
                            }))
                            .on_resize(cx.listener(
                                |this, widths: &[(SharedString, gpui::Pixels)], _, cx| {
                                    for (column, width) in widths {
                                        match column.as_ref() {
                                            "Name" => this.set_demo_value(
                                                "tbl-resize-name",
                                                f32::from(*width),
                                            ),
                                            "Role" => this.set_demo_value(
                                                "tbl-resize-role",
                                                f32::from(*width),
                                            ),
                                            _ => {}
                                        }
                                    }
                                    cx.notify();
                                },
                            ))
                            .on_resize_end(cx.listener(|this, _, _, cx| {
                                this.set_demo_text_value("tbl-resize-status", "Saved.".to_owned());
                                cx.notify();
                            }))
                            .into_any_element(),
                    ])
                },),
                (
                    "Empty State", "An empty collection renders the empty message in place of rows.",
                    stretch_col(vec![
                        TeamTable::new(h::Table::new(vec![])
                            .id("tbl-empty-state").aria_label("Empty table")
                            .empty_state(
                                // 160px body less the two 28px empty-row insets.
                                gpui::div().h(px(104.)).flex().flex_col().items_center()
                                    .justify_center().gap(px(16.)).text_color(cx.colors().muted)
                                    .child(gpui::svg().path("herogpui/icons/tray.svg")
                                        .size(px(24.)).text_color(cx.colors().muted))
                                    .child("No results found"),
                            )).empty().into_any_element(),
                    ]),
                ),
                (
                    "Virtualization", "Cells are built elements, which cannot be handed out twice, so a virtual table takes a row factory and asks for the rows the viewport shows — one thousand of them, forty pixels each. The fixed-row body caps at `max_h`, shrinks below it in a bounded parent, and PageUp/PageDown move by the visible viewport, including after resize, while skipping disabled stops.",
                    stretch_col(vec![
                        h::Table::new(vec![])
                            .id("tbl-virtualization").aria_label("Virtualized table with 1000 rows")
                            .column(h::TableColumn::new("Name").is_row_header(true))
                            .column("Email")
                            .row_height(px(40.))
                            .max_h(px(320.))
                            .virtual_rows(
                                1000,
                                "virtual-users",
                                |i| i.to_string().into(),
                                |i| {
                                    let (name, email) = virtual_user(i);
                                    h::TableRow::from_text([name, email])
                                },
                            )
                            .virtual_text_value(|i| virtual_user(i).0.into())
                            .into_any_element(),
                    ]),
                ),
                (
                    "Variable Row Heights", "`estimated_row_height` lets the list measure each visible row. `loader_height` sets the height of the load-more row below it.",
                    stretch_col(vec![
                        h::Table::new(vec![])
                            .id("tbl-virtual-var").aria_label("Variable row heights")
                            .column(h::TableColumn::new("Name").is_row_header(true))
                            .column("Email")
                            .estimated_row_height(px(44.))
                            .loader_height(px(44.))
                            .max_h(px(320.))
                            .is_pending(true)
                            .virtual_rows(
                                1000,
                                "virtual-variable-users",
                                |i| i.to_string().into(),
                                |i| {
                                    let (name, email) = virtual_user(i);
                                    let accessible_name = if i % 3 == 0 {
                                        format!("{name}, Signed up this week")
                                    } else {
                                        name.clone()
                                    };
                                    let member = gpui::div()
                                        .flex()
                                        .flex_col()
                                        .child(name)
                                        .when(i % 3 == 0, |el| {
                                            el.child(
                                                gpui::div()
                                                    .text_size(px(12.))
                                                    .child("Signed up this week"),
                                            )
                                        })
                                        .into_any_element();
                                    h::TableRow::from_labeled_cells([
                                        (accessible_name, member),
                                        (email.clone(), gpui::div().child(email).into_any_element()),
                                    ])
                                },
                            )
                            .virtual_text_value(|i| virtual_user(i).0.into())
                            .into_any_element(),
                    ]),
                ),
                (
                    "Custom Cells",
                    stretch_col(vec![h::Table::new(vec![
                        "Member".into(),
                        "Role".into(),
                        "Status".into(),
                    ])
                    .id("tbl-custom-cells").aria_label("Table with custom cells")
                    .tree_row(h::TableRow::from_labeled_cells([
                        ("Tony Reichert, tony@example.com", gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(
                                h::Avatar::new("tbl-tony")
                                    .name("Tony Reichert")
                                    .size(Size::Sm)
                            )
                            .child(
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .child(gpui::div().child("Tony Reichert"))
                                    .child(
                                        gpui::div()
                                            .text_size(px(11.5))
                                            .text_color(cx.colors().muted)
                                            .child("tony@example.com"),
                                    ),
                            )
                            .into_any_element()),
                        ("CEO", gpui::div().child("CEO").into_any_element()),
                        ("Active", h::Chip::new()
                            .color(Color::Success)
                            .variant(h::ChipVariant::Soft)
                            .size(Size::Sm)
                            .child(h::ChipLabel::new().child("Active"))
                            .into_any_element()),
                    ]))
                    .tree_row(h::TableRow::from_labeled_cells([
                        ("Zoey Lang, zoey@example.com", gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(h::Avatar::new("tbl-zoey").name("Zoey Lang").size(Size::Sm))
                            .child(
                                gpui::div()
                                    .flex()
                                    .flex_col()
                                    .child(gpui::div().child("Zoey Lang"))
                                    .child(
                                        gpui::div()
                                            .text_size(px(11.5))
                                            .text_color(cx.colors().muted)
                                            .child("zoey@example.com"),
                                    ),
                            )
                            .into_any_element()),
                        ("Tech Lead", gpui::div().child("Tech Lead").into_any_element()),
                        ("Paused", h::Chip::new()
                            .color(Color::Warning)
                            .variant(h::ChipVariant::Soft)
                            .size(Size::Sm)
                            .child(h::ChipLabel::new().child("Paused"))
                            .into_any_element()),
                    ]))
                    .into_any_element()]),
                ),
                (
                    "Row Hover",
                    "`row_hover_bg` names the fill a hovered unselected interactive row takes; a selected row keeps its selection fill.",
                    stretch_col(vec![build("tbl-row-hover")
                        .selection_mode(SelectionMode::Single)
                        .row_hover_bg(cx.colors().accent.soft())
                        .into_any_element()]),
                ),
                (
                    "Variants",
                    stretch_col(h::TableVariant::ALL
                        .iter()
                        .map(|v| {
                            build(match v {
                                h::TableVariant::Primary => "tbl-variant-primary",
                                h::TableVariant::Secondary => "tbl-variant-secondary",
                            })
                            .aria_label(match v {
                                h::TableVariant::Primary => "Team members, primary",
                                h::TableVariant::Secondary => "Team members, secondary",
                            })
                            .variant(*v)
                        })
                        .els()),
                ),
                (
                    "Custom sort indicator",
                    // Sorted on load, so the custom indicator is actually
                    // visible: `indicator` only renders for the sorted column.
                    stretch_col(vec![h::Table::new(vec![])
                        .id("tbl-custom-sort-indicator").aria_label("Team members by name")
                        .column(h::TableColumn::new("Name").allows_sorting(true))
                        .column("Role")
                        .tree_row(h::TableRow::from_text(["Tony Reichert", "CEO"]))
                        .tree_row(h::TableRow::from_text(["Zoey Lang", "Tech Lead"]))
                        .sort_descriptor(h::SortDescriptor::new(
                            "Name",
                            h::SortDirection::Ascending,
                        ))
                        .indicator(|dir| {
                            gpui::div()
                                .text_size(px(11.))
                                .child(match dir {
                                    h::SortDirection::Ascending => "▲",
                                    h::SortDirection::Descending => "▼",
                                })
                                .into_any_element()
                        })
                        .into_any_element()]),
                ),
                (
                    "Selection Behavior",
                    "Replace mode selects the focused row while navigating and makes a plain activation the sole selection; the seeded row cannot be cleared when `disallow_empty_selection` is enabled.",
                    stretch_col(vec![build("tbl-selection-replace")
                        .selection_mode(SelectionMode::Multiple)
                        .selection_behavior(h::SelectionBehavior::Replace)
                        .default_selected_keys(["0"])
                        .disallow_empty_selection(true)
                        .into_any_element()]),
                ),
                (
                    "Narrow Width", "A table narrower than its columns resolves one shared column track set — the widest cell per column sizes the track the header and every body row sit on — and the scroll container slides that whole grid horizontally instead of letting each row squeeze separately.",
                    // The 320px host is the point: the columns' named widths
                    // exceed it, which is the exact constraint under which a
                    // per-row track resolution staggered the body against the
                    // header.
                    stretch_col(vec![
                        gpui::div()
                            .w(px(320.))
                            .child({
                                h::Table::new(vec![])
                                    .id("tbl-narrow-width").aria_label("Team members in a narrow container")
                                    .column(h::TableColumn::new("Name").default_width(px(180.)))
                                    .column(h::TableColumn::new("Role").default_width(px(150.)))
                                    .column(
                                        h::TableColumn::new("Department").default_width(px(170.)),
                                    )
                                    .tree_row(h::TableRow::from_text(["Tony Reichert", "CEO", "Sales"]))
                                    .tree_row(h::TableRow::from_text(["Zoey Lang", "Tech Lead", "Engineering"]))
                                    .tree_row(h::TableRow::from_text(["Jane Fisher", "Designer", "Design"]))
                                    .into_any_element()
                            })
                            .into_any_element(),
                    ]),
                ),
                (
                    "Loading", "The pending skeleton covers the table while a request is in flight.",
                    stretch_col(vec![
                        build("tbl-loading")
                            .is_pending(true)
                            .into_any_element(),
                    ]),
                ),
                (
                    "Column Reordering", "HeroGPUI extension, not a HeroUI v3 example (after gpui-kit's movable columns): `allows_column_reorder` lets a header be dragged onto another column's place, or moved with Alt+Left and Alt+Right while it has the focus (PageUp reaches the headers from the body). `column_order` is controlled here and fed back from `on_column_move`; cells, widths and the tree column move with their column.",
                    specimen_body("tbl-column-reorder", stretch_col(vec![
                        build("tbl-column-reorder")
                            .allows_column_reorder(true)
                            .column_order(self.table_column_order.clone())
                            .on_column_move(cx.listener(|this, m: &h::ColumnMove, _, cx| {
                                this.table_column_order = m.order.clone();
                                cx.notify();
                            }))
                            .into_any_element(),
                        para(
                            &format!(
                                "Order: {}",
                                self.table_column_order
                                    .iter()
                                    .map(|c| ["Name", "Role", "Status"][*c])
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ),
                            cx,
                        ),
                    ]), cx),
                ),
                (
                    "Cell Selection", "HeroGPUI extension, not a HeroUI v3 example (after gpui-kit's cell selection): with `cell_selectable`, a press selects the cell under the pointer, Left and Right move between the cells of a row, Home and End to its ends, and Up and Down to the same column of another row. `selected_cell` is controlled here and fed back from `on_cell_select`.",
                    specimen_body("tbl-cell-selection", stretch_col(vec![
                        build("tbl-cell-selection")
                            .cell_selectable(true)
                            .selected_cell(self.table_selected_cell.clone())
                            .on_cell_select(cx.listener(|this, cell: &h::TableCell, _, cx| {
                                this.table_selected_cell = Some(cell.clone());
                                cx.notify();
                            }))
                            .into_any_element(),
                        para(
                            &match &self.table_selected_cell {
                                Some(cell) => format!(
                                    "Selected: row {}, {}",
                                    cell.row,
                                    ["Name", "Role", "Status"][cell.column]
                                ),
                                None => "Selected: nothing".to_owned(),
                            },
                            cx,
                        ),
                    ]), cx),
                ),
                (
                    "Frozen Columns", "HeroGPUI extension, not a HeroUI v3 example: the Name column and the selection column stay visible while the other columns scroll horizontally. Use a horizontal wheel or trackpad gesture over either part; row selection and keyboard cell navigation still span the whole table.",
                    specimen_body("tbl-frozen-columns", stretch_col(vec![
                        gpui::div()
                            .w(px(520.))
                            .max_w_full()
                            .child({
                                h::Table::new(vec![])
                                    .id("tbl-frozen-columns").aria_label("Team members with frozen columns")
                                    .column(h::TableColumn::new("Name").frozen(true).min_width(px(180.)))
                                    .column(h::TableColumn::new("Role").min_width(px(180.)))
                                    .column(h::TableColumn::new("Department").min_width(px(180.)))
                                    .column(h::TableColumn::new("Location").min_width(px(180.)))
                                    .column(h::TableColumn::new("Status").min_width(px(180.)))
                                    .selection_mode(SelectionMode::Multiple)
                                    .tree_row(h::TableRow::from_text(["Tony Reichert", "CEO", "Leadership", "New York", "Active"]).text_value("Tony Reichert"))
                                    .tree_row(h::TableRow::from_text(["Zoey Lang", "Tech Lead", "Engineering", "London", "Active"]).text_value("Zoey Lang"))
                                    .tree_row(h::TableRow::from_text(["Jane Fisher", "Designer", "Design", "Berlin", "Away"]).text_value("Jane Fisher"))
                                    .into_any_element()
                            })
                            .into_any_element(),
                    ]), cx),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}

#[cfg(test)]
mod team_table_tests {
    use super::*;

    #[test]
    fn team_table_sorting_preserves_equal_status_order() {
        let team = |column, direction| {
            TeamTable::new(h::Table::new(vec![]))
                .sorted(h::SortDescriptor::new(column, direction))
                .rows
        };
        assert_eq!(
            team("Name", h::SortDirection::Ascending)[0][0],
            "Emily Davis"
        );
        assert_eq!(
            team("Role", h::SortDirection::Descending)[0][0],
            "Emily Davis"
        );
        assert_eq!(
            team("Email", h::SortDirection::Descending)[0][0],
            "Sara Johnson"
        );
        let status = team("Status", h::SortDirection::Ascending);
        assert_eq!(
            status.iter().map(|row| row[0]).collect::<Vec<_>>(),
            [
                "Kate Moore",
                "John Smith",
                "Michael Brown",
                "Emily Davis",
                "Sara Johnson"
            ]
        );
    }

    #[test]
    fn team_table_reports_selection_in_callback_order() {
        assert_eq!(TeamTable::selection_text(&[]), "None");
        assert_eq!(TeamTable::selection_text(&["3".into(), "1".into()]), "3, 1");
        assert_eq!(
            TeamTable::selection_text(&["1".into(), "2".into(), "3".into(), "4".into()]),
            "All"
        );
    }
}
