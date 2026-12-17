//! Integration tests for the desktop workbench driven via `herogpui::test`.

use herogpui::test::{open_window, Role, SortDirection as A11ySortDirection, TestWindowExt};
use herogpui::*;
use herogpui_example_desktop_workbench::{install_workbench_theme, Workbench};
// With `test-support`, the root glob also carries GPUI's `test` attribute;
// restore the built-in one, which `#[gpui::test]` expands to.
use ::core::prelude::v1::test;

#[gpui::test]
fn os_menus_bridge_and_semantic_workbench_interactions(cx: &mut TestAppContext) {
    let os_menus = Workbench::os_menus(&Workbench::build_menu_bar());
    assert_eq!(os_menus.len(), 2);
    assert_eq!(os_menus[0].name, "Workspace");
    assert_eq!(os_menus[1].name, "View");
    assert_eq!(os_menus[0].items.len(), 2);

    let (view, cx) = open_window(cx, |_, cx| {
        install_workbench_theme(cx);
        Workbench::new()
    });
    cx.settle();

    assert_eq!(cx.by_role(Role::MenuBar, None).len(), 1);
    let initial_service = cx.get_by_role(Role::ColumnHeader, "Service");
    assert_eq!(
        initial_service.sort_direction,
        Some(A11ySortDirection::Ascending)
    );
    let initial_latency = cx.get_by_role(Role::ColumnHeader, "Latency");
    assert_eq!(initial_latency.sort_direction, None);

    cx.click_by_role(Role::ColumnHeader, "Latency");
    let after_first = cx.get_by_role(Role::ColumnHeader, "Latency");
    assert_eq!(
        after_first.sort_direction,
        Some(A11ySortDirection::Ascending)
    );
    assert_eq!(
        view.read_with(cx, |w, _| {
            w.sorted_records()
                .into_iter()
                .map(|r| r.key.to_string())
                .collect::<Vec<_>>()
        }),
        vec!["search", "auth", "billing"]
    );

    cx.click_by_role(Role::ColumnHeader, "Latency");
    let after_second = cx.get_by_role(Role::ColumnHeader, "Latency");
    assert_eq!(
        after_second.sort_direction,
        Some(A11ySortDirection::Descending)
    );
    assert_eq!(
        view.read_with(cx, |w, _| {
            w.sorted_records()
                .into_iter()
                .map(|r| r.key.to_string())
                .collect::<Vec<_>>()
        }),
        vec!["billing", "auth", "search"]
    );

    assert!(!view.read_with(cx, |w, _| w.is_inspector_open()));
    assert!(cx.by_role(Role::Dialog, None).is_empty());
    cx.click_by_role(Role::Button, "Inspect Selected");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    cx.settle();
    assert!(view.read_with(cx, |w, _| w.is_inspector_open()));
    let dialogs = cx.by_role(Role::Dialog, Some("Service Inspector"));
    assert_eq!(dialogs.len(), 1);
    assert!(dialogs[0].bounds.size.width > px(100.));
}

#[gpui::test]
fn shortcut_and_dark_mode_round_trip_preserve_workbench_theme(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, |_, cx| {
        install_workbench_theme(cx);
        Workbench::new()
    });
    cx.settle();

    assert_eq!(cx.read(|cx| cx.theme().id.to_string()), "workbench-custom");

    cx.simulate_keystrokes("secondary-i");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    cx.settle();
    assert!(
        view.read_with(cx, |w, _| w.is_inspector_open()),
        "secondary-i must trigger InspectSelected to open the inspector sheet"
    );

    cx.update(|window, cx| {
        window.dispatch_action(
            Box::new(herogpui_example_desktop_workbench::ToggleDarkMode),
            cx,
        );
    });
    cx.settle();
    assert!(cx.read(|cx| cx.theme().is_dark()));

    cx.update(|window, cx| {
        window.dispatch_action(
            Box::new(herogpui_example_desktop_workbench::ToggleDarkMode),
            cx,
        );
    });
    cx.settle();
    assert_eq!(
        cx.read(|cx| cx.theme().id.to_string()),
        "workbench-custom",
        "returning from dark mode must restore workbench-custom rather than plain light"
    );
}
