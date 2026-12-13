//! Data display gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

/// Include the cell's 16px padding on both sides.
fn table_text_width(window: &gpui::Window, copy: &'static str, size: f32, medium: bool) -> f32 {
    let mut run = window.text_style().to_run(copy.len());
    if medium {
        run.font.weight = gpui::FontWeight::MEDIUM;
    }
    let line = window
        .text_system()
        .shape_line(copy.into(), px(size), &[run], None);
    f32::from(line.width) + 32.
}

#[derive(gpui::IntoElement)]
struct FileTable {
    table: h::Table,
    expanded: Vec<SharedString>,
}

impl FileTable {
    // Preorder records with stable keys and direct parent keys.
    const FILES: [(&'static str, &'static str, [&'static str; 3]); 7] = [
        ("1", "", ["Documents", "Directory", "10/20/2025"]),
        ("2", "1", ["Project", "Directory", "8/2/2025"]),
        ("3", "2", ["Weekly Report", "File", "7/10/2025"]),
        ("4", "2", ["Budget", "File", "8/20/2025"]),
        ("5", "", ["Photos", "Directory", "2/3/2026"]),
        ("6", "5", ["Image 1", "File", "1/23/2026"]),
        ("7", "5", ["Image 2", "File", "2/3/2026"]),
    ];

    fn children(parent: &str) -> Vec<h::TableRow> {
        Self::FILES
            .into_iter()
            .filter(|(_, owner, _)| *owner == parent)
            .map(|(key, _, cells)| {
                h::TableRow::from_text(cells)
                    .key(key)
                    .text_value(cells[0])
                    .children(Self::children(key))
            })
            .collect()
    }

    fn visible_depth(&self, mut parent: &str) -> Option<usize> {
        let mut depth = 0;
        while !parent.is_empty() {
            if !self.expanded.iter().any(|key| key.as_ref() == parent) {
                return None;
            }
            parent = Self::FILES.iter().find(|(key, _, _)| *key == parent)?.1;
            depth += 1;
        }
        Some(depth)
    }
}

impl RenderOnce for FileTable {
    fn render(self, window: &mut gpui::Window, _cx: &mut gpui::App) -> impl IntoElement {
        let headings = ["Name", "Type", "Date Modified"];
        let mut widths = headings.map(|label| table_text_width(window, label, 12., true));
        let button = if window.viewport_size().width < px(768.) {
            36.
        } else {
            32.
        };
        for (key, owner, cells) in Self::FILES {
            let Some(depth) = self.visible_depth(owner) else {
                continue;
            };
            let branch = Self::FILES.iter().any(|(_, parent, _)| *parent == key);
            let mut row = cells.map(|cell| table_text_width(window, cell, 14., false));
            row[0] += 16. * depth as f32 + if branch { button + 4. } else { 0. };
            for (width, value) in widths.iter_mut().zip(row) {
                *width = width.max(value);
            }
        }
        let mut table = self.table.expanded_keys(self.expanded);
        let scale = (520. / widths.iter().sum::<f32>()).max(1.);
        let mut edge = 0.0_f32;
        for (i, label) in headings.into_iter().enumerate() {
            let start = edge.round();
            edge += widths[i] * scale;
            table = table.column(
                h::TableColumn::new(label)
                    .is_row_header(i == 0)
                    .default_width_fr(widths[i])
                    .min_width(px(edge.round() - start)),
            );
        }
        for row in Self::children("") {
            table = table.tree_row(row);
        }
        table
    }
}

/// The tagged roster examples share their column sizing and row identities.
#[derive(gpui::IntoElement)]
struct TeamTable {
    table: h::Table,
    rows: Vec<[&'static str; 4]>,
    sortable: bool,
    selection: bool,
    async_rows: bool,
}

impl TeamTable {
    const HEADINGS: [&'static str; 4] = ["Name", "Role", "Status", "Email"];
    const PAGE_SIZE: usize = 4;
    const PEOPLE: [[&'static str; 4]; 8] = [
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
        ["Davis Wilson", "Lead Designer", "Active", "davis@acme.com"],
        [
            "Olivia Martinez",
            "Frontend Engineer",
            "Active",
            "olivia@acme.com",
        ],
        [
            "James Taylor",
            "Backend Engineer",
            "Active",
            "james@acme.com",
        ],
    ];

    const BATCH_SIZE: usize = 6;
    const ADDITIONAL: [[&'static str; 4]; 10] = [
        [
            "Sophia Anderson",
            "QA Engineer",
            "On Leave",
            "sophia@acme.com",
        ],
        ["Liam Thomas", "DevOps Engineer", "Active", "liam@acme.com"],
        [
            "Lucas Martinez",
            "Product Manager",
            "Active",
            "lucas@acme.com",
        ],
        [
            "Emma Johnson",
            "Frontend Engineer",
            "Active",
            "emma@acme.com",
        ],
        ["Noah Davis", "Backend Engineer", "Active", "noah@acme.com"],
        ["Ava Wilson", "Lead Designer", "Active", "ava@acme.com"],
        [
            "Oliver Martinez",
            "Frontend Engineer",
            "Active",
            "oliver@acme.com",
        ],
        [
            "Isabella Johnson",
            "Backend Engineer",
            "Active",
            "isabella@acme.com",
        ],
        ["Mia Davis", "Lead Designer", "Active", "mia@acme.com"],
        [
            "William Wilson",
            "Frontend Engineer",
            "Active",
            "william@acme.com",
        ],
    ];
    const TOTAL: usize = Self::PEOPLE.len() + Self::ADDITIONAL.len();

    fn loaded(batches: usize) -> usize {
        batches.saturating_mul(Self::BATCH_SIZE).min(Self::TOTAL)
    }

    fn person(index: usize) -> [&'static str; 4] {
        Self::PEOPLE
            .get(index)
            .copied()
            .unwrap_or_else(|| Self::ADDITIONAL[index - Self::PEOPLE.len()])
    }

    fn request_batch(gallery: &mut Gallery, cx: &mut Context<'_, Gallery>) {
        if gallery.table_load.is_some() || Self::loaded(gallery.table_batches) == Self::TOTAL {
            return;
        }
        gallery.table_load = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(1500))
                .await;
            let _ = this.update(cx, |gallery, cx| {
                gallery.table_batches += 1;
                gallery.table_load = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn batches(mut self, batches: usize) -> Self {
        self.async_rows = true;
        self.rows = (0..Self::loaded(batches)).map(Self::person).collect();
        self
    }

    fn new(table: h::Table) -> Self {
        Self {
            table,
            rows: Self::PEOPLE[..Self::PAGE_SIZE].to_vec(),
            sortable: false,
            selection: false,
            async_rows: false,
        }
    }

    fn page(mut self, page: usize) -> Self {
        let start = (page - 1) * Self::PAGE_SIZE;
        self.rows = Self::PEOPLE
            .iter()
            .skip(start)
            .take(Self::PAGE_SIZE)
            .copied()
            .collect();
        self
    }

    fn status_chip(status: &'static str) -> AnyElement {
        let color = match status {
            "On Leave" => Color::Warning,
            "Inactive" => Color::Danger,
            _ => Color::Success,
        };
        // In the tagged table an inline 20px Chip leaves one pixel of
        // descent in the line box. The cell adds 24px padding and a border.
        gpui::div()
            .pt(px(1.))
            .child(
                h::Chip::new()
                    .color(color)
                    .size(Size::Sm)
                    .variant(h::ChipVariant::Soft)
                    .child(h::ChipLabel::new().child(status)),
            )
            .into_any_element()
    }

    fn status_row([name, role, status, email]: [&'static str; 4]) -> h::TableRow {
        h::TableRow::from_labeled_cells([
            (name, gpui::div().child(name).into_any_element()),
            (role, gpui::div().child(role).into_any_element()),
            (status, Self::status_chip(status)),
            (email, gpui::div().child(email).into_any_element()),
        ])
        .key(email)
        .text_value(name)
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
        self.rows = Self::PEOPLE[..5].to_vec();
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
        } else if keys.len() == Self::PAGE_SIZE {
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
            async_rows,
        } = self;
        // For these single-line cells the browser distributes space in
        // proportion to each column's widest padded text. Shape whole strings
        // before layout so the web canvas never feeds stretched bounds back.
        let measure = |copy, size, medium| table_text_width(window, copy, size, medium);
        let headings = Self::HEADINGS;
        let widths: [f32; 4] = std::array::from_fn(|i| {
            rows.iter()
                .map(|row| {
                    if async_rows && i == 2 {
                        // Small status chips have 4px outer and 2px label padding per side.
                        measure(row[i], 12., true) + 12.
                    } else {
                        measure(row[i], 14., false)
                    }
                })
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
            if async_rows {
                table = table.tree_row(Self::status_row(row));
                continue;
            }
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

/// The tagged Custom Cells roster uses the same people with full job titles
/// and stable worker IDs. Sort indices so the ID and selection follow a person.
#[derive(gpui::IntoElement)]
struct WorkerTable {
    table: h::Table,
    sort: h::SortDescriptor,
}

impl WorkerTable {
    const HEADINGS: [&'static str; 5] = ["Worker ID", "Member", "Role", "Status", "Actions"];
    const WORKERS: [(&'static str, &'static str); 5] = [
        ("4586932", "Chief Executive Officer"),
        ("5273849", "Chief Technology Officer"),
        ("7492836", "Chief Marketing Officer"),
        ("8293746", "Chief Financial Officer"),
        ("1234567", "Product Manager"),
    ];

    fn order(sort: &h::SortDescriptor) -> [usize; Self::WORKERS.len()] {
        let mut indices = std::array::from_fn(|i| i);
        let value = |i: usize| {
            let (id, role) = Self::WORKERS[i];
            let [name, _, status, _] = TeamTable::PEOPLE[i];
            match sort.column.as_ref() {
                "Worker ID" => id,
                "Role" => role,
                "Status" => status,
                _ => name,
            }
        };
        indices.sort_by(|&a, &b| match sort.direction {
            h::SortDirection::Ascending => value(a).cmp(value(b)),
            h::SortDirection::Descending => value(b).cmp(value(a)),
        });
        indices
    }

    fn row(index: usize, cx: &gpui::App) -> h::TableRow {
        let (id, role) = Self::WORKERS[index];
        let [name, _, status, email] = TeamTable::PEOPLE[index];
        let colors = cx.colors();
        // The tagged icon buttons are illustrative. Keep presses inside the
        // button so they never select the enclosing row.
        let button = |action: &'static str, label: String, variant, path: &'static str, tint| {
            gpui::div()
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    h::Button::new((action, index))
                        .aria_label(label)
                        .variant(variant)
                        .is_icon_only(true)
                        .size(Size::Sm)
                        .on_press(|_, _, cx| cx.stop_propagation())
                        .child(gpui::svg().size(px(16.)).path(path).text_color(tint)),
                )
        };
        let number = format!("#{id}");
        let worker = gpui::div()
            .flex()
            .items_center()
            .gap(px(8.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(number.clone())
            .child(button(
                "tbl-copy",
                format!("Copy ID {number}"),
                Variant::Ghost,
                "herogpui/icons/worker-copy.svg",
                colors.muted,
            ));
        let member = gpui::div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                h::Avatar::new(("tbl-worker", index))
                    .name(name)
                    .size(Size::Sm),
            )
            .child(
                gpui::div()
                    .flex()
                    .flex_col()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .child(gpui::div().child(name))
                    .child(gpui::div().text_color(colors.muted).child(email)),
            );
        let actions = gpui::div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(button(
                "tbl-view",
                format!("View {name}"),
                Variant::Tertiary,
                "herogpui/icons/worker-eye.svg",
                colors.foreground,
            ))
            .child(button(
                "tbl-edit",
                format!("Edit {name}"),
                Variant::Tertiary,
                "herogpui/icons/worker-pencil.svg",
                colors.foreground,
            ))
            .child(button(
                "tbl-delete",
                format!("Delete {name}"),
                Variant::DangerSoft,
                h::icons::TRASH,
                colors.danger.soft_foreground(colors.foreground),
            ));
        h::TableRow::from_labeled_cells([
            (number, worker.into_any_element()),
            (format!("{name}, {email}"), member.into_any_element()),
            (role.to_owned(), gpui::div().child(role).into_any_element()),
            (status.to_owned(), TeamTable::status_chip(status)),
            (format!("Actions for {name}"), actions.into_any_element()),
        ])
        .key(id)
        .text_value(name)
    }
}

impl RenderOnce for WorkerTable {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let button = if window.viewport_size().width < px(768.) {
            36.
        } else {
            32.
        };
        // Padded intrinsic widths. The ID includes the hash, gap and button.
        // Role and Status have min-w-52 and min-w-25 in the tagged demo.
        let mut widths = [0.0_f32, 0., 208., 100., 32. + 3. * button + 8.];
        for (index, (id, role)) in Self::WORKERS.into_iter().enumerate() {
            let [name, _, _, email] = TeamTable::PEOPLE[index];
            widths[0] = widths[0].max(
                table_text_width(window, id, 14., true) + table_text_width(window, "#", 14., true)
                    - 32.
                    + 8.
                    + button,
            );
            for text in [name, email] {
                widths[1] = widths[1].max(table_text_width(window, text, 12., false) + 32. + 12.);
            }
            widths[2] = widths[2].max(table_text_width(window, role, 14., false));
        }
        let order = Self::order(&self.sort);
        let mut table = self
            .table
            .sort_descriptor(self.sort)
            .selection_mode(SelectionMode::Multiple)
            .selection_column_width_fr(32.);
        let mut edge = 0.0_f32;
        for (i, heading) in Self::HEADINGS.into_iter().enumerate() {
            let start = edge.round();
            edge += widths[i];
            table = table.column(
                h::TableColumn::new(heading)
                    .is_row_header(i == 0)
                    .hide_separator(i == 0)
                    .align_header_end(i == 4)
                    .allows_sorting(i < 4)
                    .default_width_fr(widths[i])
                    .min_width(px(edge.round() - start)),
            );
        }
        for index in order {
            table = table.tree_row(Self::row(index, cx));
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
                    "Vibrant Palette",
                    specimen_body("chip-vibrant-palette", {
                        let roles = [Color::Accent, Color::Default, Color::Success, Color::Warning, Color::Danger];
                        let cell = || gpui::div().w(px(130.)).flex_none().flex().items_center().justify_center();
                        let matrix = |vibrant: bool, title: &'static str| {
                            gpui::div().flex().flex_col().flex_none().gap(px(16.)).w(px(806.))
                                .text_size(px(14.)).line_height(px(20.)).text_color(cx.colors().muted)
                                .child(h::a11y::static_text(title, title, cx).font_weight(gpui::FontWeight::SEMIBOLD))
                                .child(gpui::div().flex().gap(px(12.)).child(gpui::div().w(px(96.)).flex_none())
                                    .children(roles.map(|role| cell().text_size(px(12.)).line_height(px(16.))
                                        .child(h::a11y::static_text(el_id(format!("{title}-{role:?}")), role.label(), cx)))))
                                .child(gpui::div().flex().flex_col().gap(px(12.))
                                    .children(h::ChipVariant::ALL.map(|variant| {
                                        gpui::div().flex().items_center().gap(px(12.))
                                            .child(h::a11y::static_text(el_id(format!("{title}-{variant:?}")), variant.label(), cx)
                                                .w(px(96.)).flex_none())
                                            .children(roles.map(|role| {
                                                let label = h::a11y::static_text(el_id(format!("{title}-{variant:?}-{role:?}")), role.label(), cx);
                                                let chip = h::Chip::new().size(Size::Md).variant(variant).color(role)
                                                    .child(h::ChipLabel::new().child(label));
                                                // Scope the palette to this row without mutating the app theme.
                                                cell().child(chip.when(variant != h::ChipVariant::Primary && role != Color::Default, |chip| {
                                                    let ink = cx.colors().role(role).with_vibrant_palette(vibrant)
                                                        .soft_foreground(cx.colors().foreground);
                                                    chip.sx(|el| el.text_color(ink))
                                                }))
                                            }))
                                    })))
                        };
                        gpui::div().id("chip-palette-matrix").w_full().min_w_0().min_h_0()
                            .flex().flex_col().gap(px(32.)).overflow_scroll()
                            .child(matrix(false, "Default palette"))
                            .child(h::Separator::new().id("chip-palette-divider"))
                            .child(matrix(true, "Vibrant palette")).into_any_element()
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
                    "Async Loading", "Scroll to the end to load six more team members. Each request takes 1.5 seconds. The header stays visible as the list grows to 18 rows.",
                    stretch_col(vec![{
                        let mut table = h::Table::new(vec![])
                            .id("tbl-async-loading").aria_label("Async loading table")
                            // The 280px viewport includes the 36px sticky header.
                            .max_h(px(244.))
                            .is_pending(self.table_load.is_some())
                            .loader_height(px(64.))
                            .load_more_content(h::Spinner::new("tbl-async-spinner").size(Size::Md))
                            .scroll_offset(0.);
                        if TeamTable::loaded(self.table_batches) < TeamTable::TOTAL {
                            let gallery = cx.weak_entity();
                            table = table.on_load_more(move |_, cx| {
                                let _ = gallery.update(cx, TeamTable::request_batch);
                            });
                        }
                        TeamTable::new(table).batches(self.table_batches).into_any_element()
                    }]),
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
                    "Expandable Rows", "Documents starts open. Use the row buttons or press Right to expand a directory. Left collapses it or returns focus to its parent.",
                    stretch_col(vec![
                        FileTable {
                            expanded: self.demo_selections.get("tbl-expanded").cloned()
                                .unwrap_or_else(|| vec!["1".into()]),
                            table: h::Table::new(vec![])
                                .id("tbl-expandable-rows").aria_label("Files")
                                .tree_column(0)
                                .on_expanded_change(cx.listener(
                                    |this, keys: &[SharedString], _, cx| {
                                        this.set_demo_selection("tbl-expanded", keys.to_vec());
                                        cx.notify();
                                    },
                                )),
                        }.into_any_element(),
                    ]),
                ),
                (
                    "Pagination",
                    stretch_col(vec![{
                        let total = TeamTable::PEOPLE.len();
                        let page_size = TeamTable::PAGE_SIZE;
                        let pages = total.div_ceil(page_size);
                        let page = table_page.clamp(1, pages);
                        let start = (page - 1) * page_size;
                        let icon = |path: &'static str| gpui::svg()
                            .size(px(16.)).path(path).text_color(cx.colors().foreground);
                        let nav = || gpui::div().flex().items_center().gap(px(6.));
                        let footer = h::Pagination::new("tbl-pages", page, pages)
                            .full_width(true)
                            .size(Size::Sm)
                            .summary(format!("{} to {} of {} results", start + 1,
                                (start + page_size).min(total), total))
                            .previous_icon(nav().child(icon(h::icons::CHEVRON_LEFT)).child("Prev"))
                            .next_icon(nav().child("Next").child(icon(h::icons::CHEVRON_RIGHT)))
                            .on_change(cx.listener(|this, p: &usize, _, cx| {
                                this.set_demo_value("tbl-page", *p as f32);
                                cx.notify();
                            }));
                        TeamTable::new(h::Table::new(vec![]).id("tbl-pagination")
                            .aria_label("Table with pagination")
                            .footer(footer))
                            .page(page)
                            .into_any_element()
                    }]),
                ),
                ("Column Resizing", "Drag a trailing-edge divider, or focus it with Tab, press Enter, and use the arrow keys. The first three columns accept resizing. The example feeds onResize values back as controlled widths and reports completion through onResizeEnd.", {
                    let mut table = h::Table::new(vec![])
                        .id("tbl-column-resizing").aria_label("Table with resizable columns");
                    let keys = ["tbl-resize-name", "tbl-resize-role", "tbl-resize-status-width"];
                    // The reference starts with four 1fr shares. Its 700px
                    // content floor distributes the 20 spare pixels in
                    // proportion to the column minimums, rounded at each edge.
                    let minima = [160., 220., 100., 200.];
                    let scale = 700.0_f32 / minima.iter().sum::<f32>();
                    let mut edge = 0.0_f32;
                    for (i, heading) in TeamTable::HEADINGS.into_iter().enumerate() {
                        let before = edge.round();
                        edge += minima[i] * scale;
                        let mut column = h::TableColumn::new(heading)
                            .is_row_header(i == 0)
                            .default_width_fr(1.)
                            .allows_resizing(i < keys.len())
                            .min_width(px(edge.round() - before));
                        if let Some(key) = keys.get(i) {
                            let width = self.demo_value(key, 0.);
                            if width > 0. {
                                column = column.width(px(width)).min_width(px(minima[i]));
                            }
                        }
                        table = table.column(column);
                    }
                    for record in &TeamTable::PEOPLE[..5] {
                        table = table.tree_row(TeamTable::status_row(*record));
                    }
                    // Only control the column the user moved. Freezing the
                    // other reported widths prevents its siblings sharing
                    // the remaining space after the first drag event.
                    let origins = ["tbl-start-name", "tbl-start-role", "tbl-start-status"];
                    let table = table
                        .on_resize_start(cx.listener(move |this, widths: &[(SharedString, gpui::Pixels)], _, _| {
                            this.set_demo_value("tbl-resize-track", 0.);
                            for (key, (_, width)) in origins.iter().zip(widths) {
                                this.set_demo_value(key, f32::from(*width));
                            }
                        }))
                        .on_resize(cx.listener(move |this, widths: &[(SharedString, gpui::Pixels)], _, cx| {
                            let active = this.demo_value("tbl-resize-track", 0.) as usize;
                            let index = active.checked_sub(1).or_else(|| {
                                origins.iter().zip(widths).position(|(key, (_, width))|
                                    (this.demo_value(key, 0.) - f32::from(*width)).abs() > f32::EPSILON)
                            });
                            if let Some(i) = index.filter(|i| *i < keys.len() && *i < widths.len()) {
                                this.set_demo_value("tbl-resize-track", (i + 1) as f32);
                                this.set_demo_value(keys[i], f32::from(widths[i].1));
                                cx.notify();
                            }
                        }))
                        .on_resize_end(cx.listener(move |this, _, _, cx| {
                            let active = this.demo_value("tbl-resize-track", 0.) as usize;
                            if let Some(i) = active.checked_sub(1).filter(|i| *i < keys.len()) {
                                this.set_demo_text_value("tbl-resize-status", format!("Saved {} at {:.0}px.",
                                    TeamTable::HEADINGS[i], this.demo_value(keys[i], 0.)));
                                cx.notify();
                            }
                        }));
                    let mut children = vec![table.into_any_element()];
                    let status = self.demo_text_value("tbl-resize-status");
                    if !status.is_empty() {
                        children.push(para(&status, cx));
                    }
                    stretch_col(children)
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
                    "Virtualization", "The table builds visible rows from a thousand workers. The header and each row take 42px inside a 300px viewport. PageUp and PageDown move by the visible body height.",
                    stretch_col(vec![
                        h::Table::new(vec![])
                            .id("tbl-virtualization").aria_label("Virtualized table with 1000 rows")
                            // At the tagged 700px content minimum, Email takes
                            // 240px and the other two tracks split the rest.
                            .column(h::TableColumn::new("Name").is_row_header(true).min_width(px(230.)))
                            .column(h::TableColumn::new("Role").min_width(px(230.)))
                            .column(h::TableColumn::new("Email").min_width(px(240.)))
                            .heading_height(px(42.))
                            .row_height(px(42.))
                            .max_h(px(258.))
                            .virtual_rows(
                                1000,
                                "virtual-users",
                                |i| (i + 1).to_string().into(),
                                |i| {
                                    const ROLES: [&str;10] = [
                                        "Software Engineer", "Senior Engineer", "Staff Engineer",
                                        "Product Manager", "Designer", "Data Analyst", "QA Engineer",
                                        "DevOps Engineer", "Marketing Manager", "Sales Representative",
                                    ];
                                    let (name, email) = virtual_user(i);
                                    h::TableRow::from_text([name, ROLES[i % ROLES.len()].to_owned(), email])
                                },
                            )
                            .virtual_text_value(|i| virtual_user(i).0.into())
                            .into_any_element(),
                    ]),
                ),
                (
                    "Variable Row Heights", "Rows start with a 44px estimate and are measured as they appear. Scroll to the end to see the loading row inside the same viewport.",
                    stretch_col(vec![
                        h::Table::new(vec![])
                            .id("tbl-virtual-var").aria_label("Users")
                            .column(h::TableColumn::new("Name").is_row_header(true).min_width(px(32.)))
                            .column(h::TableColumn::new("Email").min_width(px(32.)))
                            .heading_height(px(36.))
                            .estimated_row_height(px(44.))
                            .loader_height(px(44.))
                            .max_h(px(284.))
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
                                                    .line_height(px(16.))
                                                    .child("Signed up this week"),
                                            )
                                        })
                                        .into_any_element();
                                    h::TableRow::from_labeled_cells([
                                        (accessible_name, member),
                                        (email.clone(), gpui::div().whitespace_nowrap().child(email).into_any_element()),
                                    ])
                                },
                            )
                            .virtual_text_value(|i| virtual_user(i).0.into())
                            .into_any_element(),
                    ]),
                ),
                (
                    "Custom Cells",
                    "Sort the roster or select workers. The icon buttons illustrate row actions and leave the records unchanged.",
                    stretch_col(vec![WorkerTable {
                        sort: self.worker_sort.clone().unwrap_or_else(||
                            h::SortDescriptor::new("Member", h::SortDirection::Ascending)),
                        table: h::Table::new(vec![]).id("tbl-custom-cells")
                            .aria_label("Table with custom cells")
                            .selected_keys(self.demo_selection("tbl-custom-cells"))
                            .on_selection_change(cx.listener(|this, keys: &[SharedString], _, cx| {
                                this.set_demo_selection("tbl-custom-cells", keys.to_vec());
                                cx.notify();
                            }))
                            .on_sort_change(cx.listener(|this, sort: &h::SortDescriptor, _, cx| {
                                this.worker_sort = Some(sort.clone());
                                cx.notify();
                            })),
                    }.into_any_element()]),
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
    fn file_table_hides_descendants_of_collapsed_ancestors() {
        let names = |keys: &[&'static str]| {
            let files = FileTable {
                table: h::Table::new(vec![]),
                expanded: keys.iter().copied().map(SharedString::from).collect(),
            };
            FileTable::FILES
                .into_iter()
                .filter_map(|(_, parent, cells)| {
                    files.visible_depth(parent).map(|depth| (cells[0], depth))
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names(&["1"]),
            [("Documents", 0), ("Project", 1), ("Photos", 0)]
        );
        assert_eq!(names(&["2"]), names(&[]));
        assert_eq!(names(&["1", "2"])[2], ("Weekly Report", 2));
        assert_eq!(names(&["1", "2", "5"]).len(), 7);
    }

    #[test]
    fn team_table_custom_cells_sort_worker_ids_and_keep_equal_statuses_stable() {
        let order =
            |label, direction| WorkerTable::order(&h::SortDescriptor::new(label, direction));
        use h::SortDirection::{Ascending, Descending};
        assert_eq!(order("Member", Ascending), [4, 1, 0, 3, 2]);
        assert_eq!(order("Worker ID", Descending), [3, 2, 1, 0, 4]);
        assert_eq!(order("Role", Ascending), [0, 3, 2, 1, 4]);
        assert_eq!(order("Status", Descending), [2, 4, 0, 1, 3]);
    }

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
    fn team_table_pagination_covers_the_roster_in_order() {
        let pages = (1..=2)
            .flat_map(|page| TeamTable::new(h::Table::new(vec![])).page(page).rows)
            .collect::<Vec<_>>();
        assert_eq!(pages, TeamTable::PEOPLE);
        assert_eq!(pages[4][0], "Emily Davis");
        assert_eq!(pages[7][0], "James Taylor");
    }

    #[test]
    fn team_table_loads_complete_batches_without_replacing_existing_keys() {
        let team = |n| TeamTable::new(h::Table::new(vec![])).batches(n).rows;
        let all = team(3);
        assert_eq!(team(1), all[..6]);
        assert_eq!(team(2), all[..12]);
        assert_eq!(all.len(), 18);
        assert_eq!(team(4), all);
        assert_eq!(all[17][0], "William Wilson");
        assert_eq!(
            all.iter().map(|row| row[3]).collect::<HashSet<_>>().len(),
            all.len()
        );
    }

    #[gpui::test]
    fn team_table_requests_are_serial_and_stop_at_the_last_page(cx: &mut gpui::TestAppContext) {
        use std::time::Duration;
        cx.update(herogpui_theme::ThemeProvider::init);
        let gallery = cx.new(Gallery::new);
        for batches in 1..=3 {
            gallery.update(cx, TeamTable::request_batch);
            gallery.update(cx, TeamTable::request_batch);
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(1499));
            cx.run_until_parked();
            gallery.read_with(cx, |view, _| {
                assert_eq!(view.table_batches, batches);
                assert_eq!(view.table_load.is_some(), batches < 3);
            });
            cx.executor().advance_clock(Duration::from_millis(1));
            cx.run_until_parked();
            gallery.read_with(cx, |view, _| {
                assert_eq!(view.table_batches, (batches + 1).min(3));
                assert!(view.table_load.is_none());
            });
        }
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
