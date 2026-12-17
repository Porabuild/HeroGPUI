//! Table chrome observed through painted quads: separators, row fills,
//! hover and selection washes, rounded edge cells and the focus ring, instead
//! of the table's source text.

use crate::harness;

use gpui::{point, prelude::*, px, Hsla, Modifiers, TestAppContext, VisualTestContext};
use harness::{open_host, painted, press, still, Painted};
use herogpui_components::{
    SelectionMode, SortDescriptor, SortDirection, Table, TableColumn, TableRow, TableVariant,
};
use herogpui_theme::ActiveTheme;

const KEYS: [&str; 3] = ["a", "b", "c"];

fn table(variant: TableVariant, virtual_rows: bool, selected: &[&'static str]) -> gpui::AnyElement {
    let table = Table::new(vec![])
        .id("t")
        .variant(variant)
        .selection_mode(SelectionMode::Multiple)
        .selected_keys(selected.iter().copied())
        .column(TableColumn::new("Name").allows_sorting(true))
        .column(TableColumn::new("Role"))
        .on_sort_change(|_, _, _| {});
    let table = if virtual_rows {
        table
            .virtual_rows(
                3,
                "vr",
                |i| KEYS[i].into(),
                |i| TableRow::from_text([format!("n{i}"), format!("r{i}")]).key(KEYS[i]),
            )
            .row_height(px(40.))
            .max_h(px(200.))
    } else {
        KEYS.iter().enumerate().fold(table, |table, (i, key)| {
            table.tree_row(TableRow::from_text([format!("n{i}"), format!("r{i}")]).key(*key))
        })
    };
    gpui::div().w(px(400.)).child(table).into_any_element()
}

fn open<'a>(
    cx: &'a mut TestAppContext,
    variant: TableVariant,
    virtual_rows: bool,
    selected: &'static [&'static str],
) -> &'a mut VisualTestContext {
    still();
    let cx = open_host(cx, move || table(variant, virtual_rows, selected));
    cx.update(|window, _| window.refresh());
    cx
}

fn colors(cx: &mut VisualTestContext) -> herogpui_theme::ThemeColors {
    cx.update(|_, cx| cx.colors().clone())
}

/// Quads that draw a bottom border in exactly `color`, as `(top, width)`.
fn bottom_rules(scene: &Painted, color: Hsla) -> Vec<(f32, f32)> {
    scene
        .quads
        .iter()
        .filter(|q| q.border_color == color && scene.borders(q)[2] > 0.)
        .map(|q| {
            let b = scene.bounds(q);
            (f32::from(b.origin.y), f32::from(b.size.width))
        })
        .collect()
}

#[gpui::test]
fn header_and_row_rules_use_the_separator_tokens_at_half_alpha(cx: &mut TestAppContext) {
    let vcx = open(cx, TableVariant::Primary, true, &[]);
    let half = colors(vcx).separator.alpha(0.5);
    let scene = painted(vcx);
    let rules = bottom_rules(&scene, half);
    // The header band (y 0) and the first two 40px rows; the last row has none.
    let mut tops: Vec<_> = rules.iter().map(|r| r.0).collect();
    tops.sort_by(f32::total_cmp);
    assert_eq!(
        tops,
        [0., 40., 80.],
        "header and every row but the last: {rules:?}"
    );
    let vcx = open(cx, TableVariant::Primary, false, &[]);
    let tertiary = colors(vcx).separator_tertiary().alpha(0.5);
    let scene = painted(vcx);
    let rules = bottom_rules(&scene, tertiary);
    for row_top in [36., 81., 126.] {
        assert!(
            rules.iter().any(|r| (r.0 - row_top).abs() < 0.5),
            "a tertiary rule under the row at {row_top}: {rules:?}"
        );
    }
}

#[gpui::test]
fn the_secondary_variant_fills_the_header_surface_and_rules_each_cell(cx: &mut TestAppContext) {
    let vcx = open(cx, TableVariant::Secondary, false, &[]);
    let c = colors(vcx);
    let scene = painted(vcx);
    let header_fills: Vec<_> = scene
        .filled(c.surface_secondary)
        .into_iter()
        .map(|q| scene.bounds(q))
        .collect();
    assert_eq!(
        header_fills.len(),
        3,
        "a header fill per cell, checkbox column included"
    );
    assert!(header_fills.iter().all(|b| f32::from(b.origin.y) == 0.));
    let rules = bottom_rules(&scene, c.separator_tertiary().alpha(0.5));
    assert!(
        rules.iter().filter(|r| (r.0 - 36.).abs() < 0.5).count() >= 3,
        "a tertiary rule under each cell of the first row: {rules:?}"
    );
}

#[gpui::test]
fn header_separators_are_short_and_use_the_separator_token(cx: &mut TestAppContext) {
    let vcx = open(cx, TableVariant::Primary, false, &[]);
    let separator = colors(vcx).separator;
    let scene = painted(vcx);
    let short: Vec<_> = scene
        .filled(separator)
        .into_iter()
        .map(|q| scene.bounds(q))
        .filter(|b| b.size == gpui::size(px(1.), px(16.)))
        .collect();
    // Between the checkbox column and Name, and between Name and Role.
    assert_eq!(short.len(), 2, "{short:?}");
    assert!(short
        .iter()
        .all(|b| (f32::from(b.origin.y) - 10.).abs() < 0.5));
}

#[gpui::test]
fn row_hover_is_variant_specific(cx: &mut TestAppContext) {
    for variant in [TableVariant::Primary, TableVariant::Secondary] {
        let vcx = open(cx, variant, false, &[]);
        let c = colors(vcx);
        let expected = match variant {
            TableVariant::Primary => c.surface.background.alpha(0.4),
            TableVariant::Secondary => c.default.color.alpha(0.5),
        };
        let row = vcx.debug_bounds("table-row-track-1-1").unwrap().center();
        vcx.simulate_mouse_move(row, None, Modifiers::none());
        vcx.update(|window, _| window.refresh());
        let scene = painted(vcx);
        assert!(
            !scene.filled(expected).is_empty(),
            "{variant:?}: hover fill {expected:?}\n{}",
            scene.describe()
        );
    }
}

#[gpui::test]
fn the_selected_row_fills_surface_ten_percent_and_outranks_the_hover(cx: &mut TestAppContext) {
    let vcx = open(cx, TableVariant::Primary, false, &["b"]);
    let c = colors(vcx);
    let selected = c.surface.background.alpha(0.1);
    let hover = c.surface.background.alpha(0.4);
    let scene = painted(vcx);
    assert_eq!(
        scene.filled(selected).len(),
        3,
        "checkbox cell plus two data cells"
    );
    let row = vcx.debug_bounds("table-row-track-1-1").unwrap().center();
    vcx.simulate_mouse_move(row, None, Modifiers::none());
    vcx.update(|window, _| window.refresh());
    let scene = painted(vcx);
    assert_eq!(scene.filled(selected).len(), 3, "still the selected fill");
    assert!(
        scene.filled(hover).is_empty(),
        "a hovered selected row takes no hover fill"
    );
}

#[gpui::test]
fn hovering_a_sortable_header_paints_no_background(cx: &mut TestAppContext) {
    let sink = harness::style_sink();
    let seen = sink.clone();
    still();
    let vcx = open_host(cx, move || {
        let sink = sink.clone();
        let table = KEYS.iter().enumerate().fold(
            Table::new(vec![])
                .id("t")
                .column(TableColumn::new("Name").allows_sorting(true))
                .column(TableColumn::new("Role"))
                .sort_descriptor(SortDescriptor::new("Name", SortDirection::Ascending))
                .indicator(move |_| harness::style_probe(&sink))
                .on_sort_change(|_, _, _| {}),
            |table, (i, key)| {
                table.tree_row(TableRow::from_text([format!("n{i}"), format!("r{i}")]).key(*key))
            },
        );
        gpui::div().w(px(400.)).child(table).into_any_element()
    });
    harness::settle(vcx);
    let c = colors(vcx);
    assert_eq!(
        harness::seen_style(&seen, "resting sortable header").color,
        c.muted,
        "a sortable header rests in the muted foreground colour"
    );
    let before = painted(vcx).solids();
    let header = vcx.debug_bounds("table-header-track-0").unwrap().center();
    vcx.simulate_mouse_move(header, None, Modifiers::none());
    harness::settle(vcx);
    let after = painted(vcx).solids();
    assert_eq!(before, after, "the hover paints no background wash");
    assert_eq!(
        harness::seen_style(&seen, "hovered sortable header").color,
        c.foreground,
        "hovering a sortable header recolours its label text to foreground"
    );
    vcx.simulate_mouse_move(point(px(-100.), px(-100.)), None, Modifiers::none());
    harness::settle(vcx);
    assert_eq!(
        harness::seen_style(&seen, "unhovered sortable header").color,
        c.muted,
        "leaving the sortable header restores the muted label colour"
    );
}

/// The corner radii of the quad that fills exactly one cell.
fn cell_corners(cx: &mut VisualTestContext, cell: &'static str, scene: &Painted) -> [f32; 4] {
    let bounds = cx
        .debug_bounds(cell)
        .unwrap_or_else(|| panic!("{cell} paints"));
    let quad = scene
        .quads
        .iter()
        .find(|q| scene.bounds(q) == bounds && q.background.as_solid().is_some_and(|c| c.a > 0.))
        .unwrap_or_else(|| panic!("a fill quad exactly on {cell}"));
    scene.corners(quad)
}

#[gpui::test]
fn only_the_outer_cells_of_the_edge_rows_round_their_fill(cx: &mut TestAppContext) {
    still();
    let vcx = open_host(cx, || {
        let table = KEYS.iter().enumerate().fold(
            Table::new(vec![])
                .id("t")
                .column(TableColumn::new("Name"))
                .column(TableColumn::new("Role")),
            |table, (i, key)| {
                table.tree_row(TableRow::from_text([format!("n{i}"), format!("r{i}")]).key(*key))
            },
        );
        gpui::div().w(px(400.)).child(table).into_any_element()
    });
    vcx.update(|window, _| window.refresh());
    let scene = painted(vcx);
    let want = [
        ("table-row-track-0-0", [16., 0., 0., 0.]),
        ("table-row-track-0-1", [0., 16., 0., 0.]),
        ("table-row-track-1-0", [0.; 4]),
        ("table-row-track-1-1", [0.; 4]),
        ("table-row-track-2-0", [0., 0., 0., 16.]),
        ("table-row-track-2-1", [0., 0., 16., 0.]),
    ];
    for (cell, corners) in want {
        assert_eq!(cell_corners(vcx, cell, &scene), corners, "{cell}");
    }
}

#[gpui::test]
fn a_virtual_body_rounds_only_the_edges_it_is_scrolled_to(cx: &mut TestAppContext) {
    still();
    let vcx = open_host(cx, || {
        let table = Table::new(vec![])
            .id("t")
            .column(TableColumn::new("Name"))
            .virtual_rows(
                10,
                "vr",
                |i| format!("k{i}").into(),
                |i| TableRow::from_text([format!("n{i}")]).key(format!("k{i}")),
            )
            .row_height(px(40.))
            .max_h(px(160.));
        gpui::div().w(px(400.)).child(table).into_any_element()
    });
    vcx.update(|window, _| window.refresh());
    let rounded = |vcx: &mut VisualTestContext| {
        let scene = painted(vcx);
        let radius = |q: &gpui::Quad| scene.corners(q);
        // Cell fills: opaque quads one row high that are not the tray.
        let cells: Vec<_> = scene
            .quads
            .iter()
            .filter(|q| {
                let b = scene.bounds(q);
                f32::from(b.size.height) <= 40.
                    && f32::from(b.size.width) > 100.
                    && q.background.as_solid().is_some_and(|c| c.a > 0.)
            })
            .map(|q| (f32::from(scene.bounds(q).origin.y), radius(q)))
            .collect();
        let top = cells.iter().any(|(_, c)| c[0] > 0. || c[1] > 0.);
        let bottom = cells.iter().any(|(_, c)| c[2] > 0. || c[3] > 0.);
        (top, bottom)
    };
    assert_eq!(
        rounded(vcx),
        (true, false),
        "at the top only the top rounds"
    );
    let at = point(px(200.), px(100.));
    for _ in 0..4 {
        vcx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-400.))),
            ..Default::default()
        });
        vcx.update(|window, _| window.refresh());
    }
    assert_eq!(
        rounded(vcx),
        (false, true),
        "at the end only the bottom rounds"
    );
}

#[gpui::test]
fn the_focus_ring_is_split_into_strips_inside_each_cell(cx: &mut TestAppContext) {
    still();
    let vcx = open_host(cx, || {
        let table = KEYS
            .iter()
            .enumerate()
            .fold(
                Table::new(vec![])
                    .id("t")
                    .column(TableColumn::new("Name"))
                    .column(TableColumn::new("Role")),
                |table, (i, key)| {
                    table.keyed_row(
                        *key,
                        vec![
                            gpui::div().child(format!("n{i}")).into_any_element(),
                            gpui::div().child(format!("r{i}")).into_any_element(),
                        ],
                    )
                },
            )
            .selection_mode(SelectionMode::None)
            .on_row_click(|_, _, _, _| {});
        gpui::div().w(px(400.)).child(table).into_any_element()
    });
    vcx.update(|window, _| window.refresh());
    vcx.update(|window, _| window.activate_window());
    let focus = colors(vcx).focus;
    press(vcx, "tab");
    press(vcx, "down");
    vcx.update(|window, _| window.refresh());
    let scene = painted(vcx);
    let strips: Vec<_> = scene
        .filled(focus)
        .into_iter()
        .map(|q| scene.bounds(q))
        .collect();
    assert!(
        !strips.is_empty(),
        "a focused row paints ring strips\n{}",
        scene.describe()
    );
    let cells: Vec<_> = ["table-row-track-0-0", "table-row-track-0-1"]
        .into_iter()
        .map(|id| vcx.debug_bounds(id).unwrap())
        .collect();
    for strip in &strips {
        let owners = cells
            .iter()
            .filter(|cell| harness::contains(**cell, *strip))
            .count();
        assert_eq!(
            owners, 1,
            "{strip:?} must sit inside exactly one cell, not bleed across"
        );
    }
    for cell in &cells {
        let in_cell = strips
            .iter()
            .filter(|s| harness::contains(*cell, **s))
            .count();
        assert!(in_cell >= 3, "every cell has its own strips: {cell:?}");
    }
}

#[gpui::test]
fn scrolled_virtual_primary_table_does_not_double_header_hairline(cx: &mut TestAppContext) {
    still();
    let vcx = open_host(cx, || {
        let table = Table::new(vec![])
            .id("t")
            .column(TableColumn::new("Name"))
            .virtual_rows(
                10,
                "vr",
                |i| format!("k{i}").into(),
                |i| TableRow::from_text([format!("n{i}")]).key(format!("k{i}")),
            )
            .heading_height(px(40.))
            .row_height(px(40.))
            .max_h(px(160.));
        gpui::div().w(px(400.)).child(table).into_any_element()
    });
    vcx.update(|window, _| window.refresh());
    let at = point(px(200.), px(100.));
    // Scroll down 39px inside 40px rows so row 0's bottom border would land
    // immediately below the 40px header's bottom rule.
    vcx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-39.))),
        ..Default::default()
    });
    vcx.update(|window, _| window.refresh());
    let half = colors(vcx).separator.alpha(0.5);
    let scene = painted(vcx);
    let mut bottoms: Vec<f32> = scene
        .quads
        .iter()
        .filter(|q| q.border_color == half && scene.borders(q)[2] > 0.)
        .map(|q| f32::from(scene.bounds(q).bottom()))
        .collect();
    bottoms.sort_by(f32::total_cmp);
    // Header bottom sits at y=40; no partial row separator should land within 2px below it.
    assert!(
        bottoms.iter().all(|y| (*y - 40.).abs() < 0.5 || *y > 42.),
        "unexpected seam hairline near y=40: {bottoms:?}"
    );
}

#[gpui::test]
fn variable_height_virtual_table_suppresses_clipped_top_row_seam(cx: &mut TestAppContext) {
    still();
    let vcx = open_host(cx, || {
        let table = Table::new(vec![])
            .id("t-var")
            .column(TableColumn::new("Name"))
            .virtual_rows(
                10,
                "vr-var",
                |i| format!("k{i}").into(),
                |i| TableRow::from_text([format!("n{i}")]).key(format!("k{i}")),
            )
            .heading_height(px(40.))
            .estimated_row_height(px(40.))
            .max_h(px(160.));
        gpui::div().w(px(400.)).child(table).into_any_element()
    });
    vcx.update(|window, _| window.refresh());
    let half = colors(vcx).separator.alpha(0.5);
    let initial = painted(vcx);
    let mut initial_bottoms: Vec<f32> = initial
        .quads
        .iter()
        .filter(|q| q.border_color == half && initial.borders(q)[2] > 0.)
        .map(|q| f32::from(initial.bounds(q).bottom()))
        .collect();
    initial_bottoms.sort_by(f32::total_cmp);
    let row0_bottom = *initial_bottoms
        .iter()
        .find(|y| **y > 42.)
        .expect("measured first row bottom hairline below y=40");
    let scroll_delta = -(row0_bottom - 41.);
    vcx.simulate_event(gpui::ScrollEvent {
        position: point(px(200.), px(100.)),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(scroll_delta))),
        ..Default::default()
    });
    vcx.update(|window, _| window.refresh());
    let scene = painted(vcx);
    let mut bottoms: Vec<f32> = scene
        .quads
        .iter()
        .filter(|q| q.border_color == half && scene.borders(q)[2] > 0.)
        .map(|q| f32::from(scene.bounds(q).bottom()))
        .collect();
    bottoms.sort_by(f32::total_cmp);
    assert!(
        bottoms.iter().all(|y| (*y - 40.).abs() < 0.5 || *y > 42.),
        "unexpected seam hairline near y=40: {bottoms:?}"
    );
}
