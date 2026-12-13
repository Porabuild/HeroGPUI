//! Collections gallery pages.
#![allow(clippy::redundant_clone)]

use super::*;

// React displays selected tags in insertion order. The component callback
// supplies a set, so keep the existing order and append new keys. When a
// single action adds several keys, use their order in the collection.
fn tag_selection_order(
    previous: &[SharedString],
    keys: &HashSet<SharedString>,
    collection: &[&str],
) -> Vec<SharedString> {
    let mut ordered: Vec<_> = previous
        .iter()
        .filter(|key| keys.contains(*key))
        .cloned()
        .collect();
    for &key in collection {
        if let Some(key) = keys.get(key) {
            if !ordered.contains(key) {
                ordered.push(key.clone());
            }
        }
    }
    ordered
}

impl Gallery {
    // Collections
    // -----------------------------------------------------------------------

    pub fn page_dropdown(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let is_open = self.dropdown_open;
        let selected = self
            .dropdown_selected
            .clone()
            .unwrap_or_else(|| SharedString::from("none"));
        // v3's Usage menu: four plain items, the last danger.
        let items = vec![
            h::MenuItem::new("new-file", "New file"),
            h::MenuItem::new("copy-link", "Copy link"),
            h::MenuItem::new("edit-file", "Edit file"),
            h::MenuItem::new("delete-file", "Delete file").danger(),
        ];
        // A `MenuItem` is moved into the menu that shows it, so each demo builds
        // its own list.
        let plain = || {
            vec![
                h::MenuItem::new("new", "New file"),
                h::MenuItem::new("open", "Open file"),
                h::MenuItem::new("save", "Save"),
            ]
        };
        let dd_multi = self.dropdown_multi.clone();
        component_doc_page!(
            "Dropdown",
            crate::pages::Page::Dropdown.description(),
            crate::pages::Page::Dropdown.import_line(),
            vec![
                (
                    "Usage", "The menu positions against the measured trigger: all 22 union placements flip to the side with more room when the preferred side cannot fit, keep a 12px cross-axis viewport inset, and cap the scroller to the available height with short menus keeping their natural height.",
                    specimen_body("dd-main", col(vec![
                        h::Dropdown::new(
                            "dd-trigger-dd",
                            h::Button::new("dd-trigger")
                                // v3's trigger is `aria-label="Menu"` over the
                                // visible "Actions"; `label` names it while
                                // `content` paints the text.
                                .label("Menu")
                                .content(|_| "Actions".into_any_element())
                                .variant(Variant::Secondary),
                            items,
                            is_open,
                        )
                        .id("dd-trigger-dd")
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.dropdown_open = *open;
                            cx.notify();
                        }))
                        .on_action(cx.listener(|this, key: &SharedString, _, cx| {
                            this.dropdown_selected = Some(key.clone());
                            this.dropdown_open = false;
                            cx.notify();
                        }))
                        .into_any_element(),
                    ]), cx),
                ),
                (
                    "With Icons",
                    specimen_body("dd-disabled", col(vec![h::Dropdown::uncontrolled(
                        "dd-icons-dd",
                        h::Button::new("dd-icons")
                            .label("File")
                            .variant(Variant::Secondary),
                        vec![
                            h::MenuItem::new("new", "New file").icon(h::icons::PLUS),
                            h::MenuItem::new("copy", "Copy").icon(h::icons::COPY),
                            h::MenuItem::new("delete", "Delete")
                                .icon(h::icons::CLOSE)
                                .danger(),
                        ],
                    )
                    .id("dd-icons-dd")
                    .into_any_element()]), cx),
                ),
                (
                    "With Descriptions", "Labels use 14px text with 20px lines; descriptions and section headers use 12px text with 16px lines.",
                    col(vec![h::Dropdown::uncontrolled(
                        "dd-desc-dd",
                        h::Button::new("dd-desc")
                            .label("Merge")
                            .variant(Variant::Secondary),
                        vec![
                            h::MenuItem::new("merge", "Create a merge commit").description(
                                "All commits from this branch are added to the base branch",
                            ),
                            h::MenuItem::new("squash", "Squash and merge")
                                .description("The commits are combined into one"),
                            h::MenuItem::new("rebase", "Rebase and merge")
                                .description("The commits are rebased onto the base branch"),
                        ],
                    )
                    .id("dd-desc-dd")
                    .placement(h::Placement::BottomStart)
                    .into_any_element()]),
                ),
                (
                    "With Disabled Items",
                    col(vec![h::Dropdown::uncontrolled(
                        "dd-disabled-dd",
                        h::Button::new("dd-disabled")
                            .label("Actions")
                            .variant(Variant::Secondary),
                        plain(),
                    )
                    .id("dd-disabled-dd")
                    .disabled_keys([SharedString::from("save")])
                    .into_any_element()]),
                ),
                (
                    "With Sections",
                    col(vec![h::Dropdown::uncontrolled(
                        "dd-sections-dd",
                        h::Button::new("dd-sections")
                            .label("Actions")
                            .variant(Variant::Secondary),
                        vec![
                            h::MenuItem::SectionLabel("File".into()),
                            h::MenuItem::new("new", "New file"),
                            h::MenuItem::new("open", "Open file"),
                            h::MenuItem::Separator,
                            h::MenuItem::SectionLabel("Danger".into()),
                            h::MenuItem::new("delete", "Delete").danger(),
                        ],
                    )
                    .id("dd-sections-dd")
                    .into_any_element()]),
                ),
                (
                    "With Multiple Selection",
                    specimen_body("dd-multiple-selection", col(vec![
                        h::Dropdown::new(
                            "dd-multi-dd",
                            h::Button::new("dd-multi-trigger")
                                .label("Columns")
                                .variant(Variant::Secondary),
                            vec![
                                h::MenuItem::new("name", "Name"),
                                h::MenuItem::new("role", "Role"),
                                h::MenuItem::new("status", "Status"),
                            ],
                            self.dropdown_open,
                        )
                        .id("dd-multi-trigger-dd")
                        .selection_mode(SelectionMode::Multiple)
                        .selected_keys(self.dropdown_multi.clone())
                        .disabled_keys(vec!["status"])
                        .on_selection_change(cx.listener(|this, keys: &[SharedString], _, cx| {
                            this.dropdown_multi = keys.to_vec();
                            cx.notify();
                        }))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.dropdown_open = *open;
                            cx.notify();
                        }))
                        .into_any_element(),
                        para(
                            &format!("Showing {} columns", self.dropdown_multi.len()),
                            cx,
                        ),
                    ]), cx),
                ),
                (
                    "Controlled",
                    specimen_body("dd-controlled", col(vec![
                        h::Dropdown::new(
                            "dd-controlled-dd",
                            h::Button::new("dd-controlled")
                                .label("Actions")
                                .variant(Variant::Secondary),
                            plain(),
                            is_open,
                        )
                        .id("dd-controlled-dd")
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.dropdown_open = *open;
                            cx.notify();
                        }))
                        .on_action(cx.listener(|this, key: &SharedString, _, cx| {
                            this.dropdown_selected = Some(key.clone());
                            this.dropdown_open = false;
                            cx.notify();
                        }))
                        .into_any_element(),
                        para(&format!("Last action: {selected}"), cx),
                    ]), cx),
                ),
                (
                    "Controlled Open State",
                    specimen_body("dd-controlled-open", col(vec![
                        row(vec![
                            h::Button::new("dd-open-btn")
                                .label(if is_open { "Close menu" } else { "Open menu" })
                                .size(Size::Sm)
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.dropdown_open = !this.dropdown_open;
                                    cx.notify();
                                }))
                                .into_any_element(),
                            para(if is_open { "Open" } else { "Closed" }, cx),
                        ]),
                        h::Dropdown::new(
                            "dd-open-dd",
                            h::Button::new("dd-open")
                                .label("Actions")
                                .variant(Variant::Secondary),
                            plain(),
                            is_open,
                        )
                        .id("dd-open-dd")
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.dropdown_open = *open;
                            cx.notify();
                        }))
                        .into_any_element(),
                    ]), cx),
                ),
                (
                    "With Single Selection",
                    specimen_body("dd-single-selection", col(vec![h::Dropdown::uncontrolled(
                        "dd-single-dd",
                        h::Button::new("dd-single")
                            .label("Sort by")
                            .variant(Variant::Secondary),
                        vec![
                            h::MenuItem::new("name", "Name"),
                            h::MenuItem::new("date", "Date"),
                            h::MenuItem::new("size", "Size"),
                        ],
                    )
                    .id("dd-single-dd")
                    .selection_mode(SelectionMode::Single)
                    .default_selected_keys([SharedString::from("date")])
                    .into_any_element()]), cx),
                ),
                (
                    "Single With Custom Indicator",
                    col(vec![h::Dropdown::uncontrolled(
                        "dd-single-ind-dd",
                        h::Button::new("dd-single-ind")
                            .label("Sort by")
                            .variant(Variant::Secondary),
                        vec![
                            h::MenuItem::new("name", "Name"),
                            h::MenuItem::new("date", "Date"),
                        ],
                    )
                    .id("dd-single-ind-dd")
                    .selection_mode(SelectionMode::Single)
                    .default_selected_keys([SharedString::from("name")])
                    .indicator(h::IndicatorKind::Dot)
                    .into_any_element()]),
                ),
                (
                    "With Section Level Selection",
                    specimen_body("dd-section-selection", col(vec![h::Dropdown::uncontrolled(
                        "dd-section-sel-dd",
                        h::Button::new("dd-section-sel")
                            .label("View")
                            .variant(Variant::Secondary),
                        vec![
                            h::MenuItem::SectionLabel("Sort".into()),
                            h::MenuItem::new("name", "Name"),
                            h::MenuItem::new("date", "Date"),
                            h::MenuItem::Separator,
                            h::MenuItem::SectionLabel("Show".into()),
                            h::MenuItem::new("hidden", "Hidden files"),
                        ],
                    )
                    .id("dd-section-sel-dd")
                    .selection_mode(SelectionMode::Multiple)
                    .selected_keys(dd_multi)
                    .on_selection_change(cx.listener(|this, keys: &[SharedString], _, cx| {
                        this.dropdown_multi = keys.to_vec();
                        cx.notify();
                    }))
                    .into_any_element()]), cx),
                ),
                (
                    "With Keyboard Shortcuts",
                    specimen_body("dd-shortcuts", col(vec![h::Dropdown::uncontrolled(
                        "dd-shortcuts-dd",
                        h::Button::new("dd-shortcuts")
                            .label("Edit")
                            .variant(Variant::Secondary),
                        vec![
                            h::MenuItem::new("cut", "Cut").shortcut("Ctrl X"),
                            h::MenuItem::new("copy", "Copy").shortcut("Ctrl C"),
                            h::MenuItem::new("paste", "Paste").shortcut("Ctrl V"),
                        ],
                    )
                    .id("dd-shortcuts-dd")
                    .into_any_element()]), cx),
                ),
                (
                    "With Submenus", "Submenus position independently against their row end top and flip sides to the side with more room when needed; the parent stays anchored and outside presses still dismiss the whole menu.",
                    specimen_body("dd-submenus", col(vec![h::Dropdown::uncontrolled(
                        "dd-submenu-dd",
                        h::Button::new("dd-submenu")
                            .label("Share")
                            .variant(Variant::Secondary),
                        vec![
                            h::MenuItem::new("link", "Copy link"),
                            h::MenuItem::new("email", "Email"),
                            h::MenuItem::new("other", "Other").submenu(vec![
                                h::MenuItem::new("sms", "SMS"),
                                h::MenuItem::new("airdrop", "AirDrop"),
                                h::MenuItem::new("more", "More\u{2026}"),
                            ]),
                        ],
                    )
                    .id("dd-submenu-dd")
                    .into_any_element()]), cx),
                ),
                (
                    "With Custom Submenu Indicator", "`Dropdown.SubmenuIndicator` is the chevron on a row that opens another panel; hover the row to open it.",
                    specimen_body("dd-submenu-indicator", col(vec![
                        h::Dropdown::uncontrolled(
                            "dd-submenu-ind-dd",
                            h::Button::new("dd-submenu-ind")
                                .label("More")
                                .variant(Variant::Secondary),
                            vec![
                                h::MenuItem::new("profile", "Profile"),
                                h::MenuItem::new("workspace", "Workspace").submenu(vec![
                                    h::MenuItem::new("members", "Members"),
                                    h::MenuItem::new("billing", "Billing"),
                                ]),
                            ],
                        )
                        .id("dd-submenu-ind-dd")
                        .into_any_element(),
                    ]), cx),
                ),
                (
                    "Custom Trigger",
                    col(vec![h::Dropdown::uncontrolled(
                        "Jane Doe-dd",
                        h::Button::new("dd-avatar-trigger")
                            .aria_label("Jane Doe")
                            .variant(Variant::Ghost)
                            .is_icon_only(true)
                            .width(px(40.))
                            .height(px(40.))
                            .radius(px(20.))
                            .child(h::Avatar::new("dd-trigger-avatar").name("Jane Doe")),
                        vec![
                            h::MenuItem::new("dashboard", "Dashboard"),
                            h::MenuItem::new("profile", "Profile"),
                            h::MenuItem::new("settings", "Settings").icon(h::icons::GEAR),
                            h::MenuItem::new("new-project", "Create Team"),
                            h::MenuItem::new("logout", "Log Out").danger(),
                        ],
                    )
                    .id("Jane Doe-dd")
                    .into_any_element()]),
                ),
                (
                    "Long Press Trigger", "Hold the button for half a second.",
                    specimen_body("dd-long-press", col(vec![
                        h::Dropdown::uncontrolled(
                            "dd-long-dd",
                            h::Button::new("dd-long")
                                .label("Long press")
                                .variant(Variant::Secondary),
                            plain(),
                        )
                        .id("dd-long-dd")
                        .trigger(h::DropdownTrigger::LongPress)
                        .into_any_element(),
                    ]), cx),
                ),
                (
                    "Row Hover",
                    "`row_hover_bg` names the fill a hovered menu row takes, in place of `--default`.",
                    specimen_body("dd-hover", col(vec![h::Dropdown::uncontrolled(
                        "dd-hover-trigger",
                        h::Button::new("dd-hover")
                            .label("Actions")
                            .variant(Variant::Secondary),
                        plain(),
                    )
                    .row_hover_bg(cx.colors().accent.soft())
                    .into_any_element()]), cx),
                ),
                (
                    "Standalone Compact Menu", "An embedded panel with 28px rows, 12px text and caller-owned dismissal. Its submenu inherits presentation and actions.",
                    col(vec![
                        h::Button::new("dd-standalone-show").label("Show menu")
                            .on_press(cx.listener(|this, _, _, cx| { this.set_demo_flag("dd-standalone", true); cx.notify(); })).into_any_element(),
                        if self.demo_flag("dd-standalone", false) {
                            h::Menu::new("dd-standalone", vec![h::MenuItem::new("tools", "Tools")
                                .submenu(vec![h::MenuItem::new("copy", "Copy")])])
                                .panel_min_width(px(180.)).panel_max_width(px(240.)).panel_max_height(px(160.))
                                .row_height(px(28.)).row_padding_x(px(8.)).row_padding_y(px(2.))
                                .row_text_size(px(12.)).row_gap(px(8.)).panel_padding(px(4.)).panel_gap(px(0.))
                                .animate_entry(false)
                                .row_hover_bg(cx.colors().accent.color)
                                .row_hover_foreground(cx.colors().accent.foreground)
                                .on_action(cx.listener(|this, key: &SharedString, _, cx| { this.dropdown_selected = Some(key.clone()); cx.notify(); }))
                                .on_dismiss(cx.listener(|this, _: &bool, _, cx| { this.set_demo_flag("dd-standalone", false); cx.notify(); }))
                                .into_any_element()
                        } else { gpui::div().into_any_element() },
                    ]),
                ),
                (
                    "Inset Separator", "`separator_inset` and `separator_thickness` (on `Menu`, or on `MenuStyle` for a whole theme) give the rule a per-edge inset inside wider panel bounds and an explicit thickness. Unset, the rule keeps v3's proportional inset: 94% of the panel width, centred. The values below are AppKit's own menu separator: 15pt in on each side, 1pt thick.",
                    col(vec![
                        h::Button::new("dd-inset-show").label("Show menu")
                            .on_press(cx.listener(|this, _, _, cx| { this.set_demo_flag("dd-inset", true); cx.notify(); })).into_any_element(),
                        if self.demo_flag("dd-inset", false) {
                            h::Menu::new("dd-inset", vec![
                                h::MenuItem::new("cut", "Cut"),
                                h::MenuItem::new("copy", "Copy"),
                                h::MenuItem::Separator,
                                h::MenuItem::new("paste", "Paste"),
                            ])
                                .panel_min_width(px(200.)).panel_max_width(px(200.))
                                .separator_inset(px(15.))
                                .separator_thickness(px(1.))
                                .animate_entry(false)
                                .on_dismiss(cx.listener(|this, _: &bool, _, cx| { this.set_demo_flag("dd-inset", false); cx.notify(); }))
                                .into_any_element()
                        } else { gpui::div().into_any_element() },
                    ]),
                ),
                (
                    "Row With An Inline Control", "`MenuItem::is_interactive(true)` hands the row's interaction to the element `item_content` draws for it, so a trailing secondary control answers the press instead of the row picking and closing the menu. The row stays a keyboard stop; Enter and Space belong to the control. A popup the control opens needs no extra wiring — it becomes the topmost overlay, and the menu's own dismissals stand down while it is up.",
                    col(vec![
                        h::Button::new("dd-inline-show").label("Show menu")
                            .on_press(cx.listener(|this, _, _, cx| { this.set_demo_flag("dd-inline", true); cx.notify(); })).into_any_element(),
                        if self.demo_flag("dd-inline", false) {
                            h::Menu::new("dd-inline", vec![
                                h::MenuItem::new("reload", "Reload"),
                                h::MenuItem::new("layout", "Layout").is_interactive(true),
                            ])
                                .panel_min_width(px(260.)).panel_max_width(px(260.))
                                .animate_entry(false)
                                .item_content(|key, _| match key.as_ref() {
                                    "layout" => gpui::div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(8.))
                                        .w_full()
                                        .child("Layout")
                                        .child(
                                            h::Select::new(
                                                "dd-inline-layout",
                                                vec![
                                                    h::PickerItem::new("side", "Side by side"),
                                                    h::PickerItem::new("stack", "Stacked"),
                                                ],
                                            )
                                            .default_value(Some("side".into()))
                                            .height(px(24.))
                                            .padding_x(px(6.))
                                            .trigger_text_size(px(12.)),
                                        )
                                        .into_any_element(),
                                    other => gpui::div().child(other.to_owned()).into_any_element(),
                                })
                                .on_dismiss(cx.listener(|this, _: &bool, _, cx| { this.set_demo_flag("dd-inline", false); cx.notify(); }))
                                .into_any_element()
                        } else { gpui::div().into_any_element() },
                    ]),
                ),
                (
                    "Render Props", "The composed Dropdown forwards item and indicator render state into the live menu. Open it and choose rows to watch the selection move.",
                    specimen_body("dd-render-props", col(vec![
                        h::Dropdown::uncontrolled(
                            "dd-render-props-dd",
                            h::Button::new("dd-render-props")
                                .label("Render state")
                                .variant(Variant::Secondary),
                            vec![
                                h::MenuItem::new("name", "Name"),
                                h::MenuItem::new("date", "Date"),
                                h::MenuItem::new("size", "Size"),
                            ],
                        )
                        .selection_mode(SelectionMode::Multiple)
                        .default_selected_keys([SharedString::from("name")])
                        .item_content(|key, state| {
                            gpui::div()
                                .child(format!(
                                    "{key}: {}",
                                    if state.is_selected {
                                        "selected"
                                    } else {
                                        "idle"
                                    }
                                ))
                                .into_any_element()
                        })
                        .indicator_content(|_, selected, _| {
                            gpui::div()
                                .w(px(16.))
                                .child(if selected { "✓" } else { "" })
                                .into_any_element()
                        })
                        .into_any_element(),
                    ]), cx),
                ),
                (
                    "Basic Usage", "The plainest action menu: `on_action` receives the chosen key, and a danger item renders in the danger palette.",
                    specimen_body("dd-basic", col(vec![
                        h::Dropdown::uncontrolled(
                            "dd-basic-dd",
                            h::Button::new("dd-basic")
                                .label("Actions")
                                .variant(Variant::Secondary),
                            vec![
                                h::MenuItem::new("new-file", "New file"),
                                h::MenuItem::new("open-file", "Open file"),
                                h::MenuItem::new("delete-file", "Delete file").danger(),
                            ],
                        )
                        .id("dd-basic-dd")
                        .on_action(cx.listener(|this, key: &SharedString, _, cx| {
                            this.dropdown_last_basic = key.clone();
                            cx.notify();
                        }))
                        .into_any_element(),
                        para(
                            &format!("Last action: {}", self.dropdown_last_basic),
                            cx,
                        ),
                    ]), cx),
                ),
                (
                    "Controlled Selection", "The selected keys live in the caller and are fed back through `selected_keys`; the caption reads the same set the menu renders.",
                    specimen_body("dd-controlled-selection", col(vec![
                        h::Dropdown::new(
                            "dd-controlled-sel-dd",
                            h::Button::new("dd-controlled-sel")
                                .label("Formatting")
                                .variant(Variant::Secondary),
                            vec![
                                h::MenuItem::new("bold", "Bold"),
                                h::MenuItem::new("italic", "Italic"),
                            ],
                            self.dropdown_open,
                        )
                        .id("dd-controlled-sel-dd")
                        .selection_mode(SelectionMode::Multiple)
                        .selected_keys(self.dropdown_doc_marks.clone())
                        .on_selection_change(cx.listener(|this, keys: &[SharedString], _, cx| {
                            this.dropdown_doc_marks = keys.to_vec();
                            cx.notify();
                        }))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.dropdown_open = *open;
                            cx.notify();
                        }))
                        .into_any_element(),
                        para(
                            &format!(
                                "Active: {}",
                                if self.dropdown_doc_marks.is_empty() {
                                    "none".to_owned()
                                } else {
                                    self.dropdown_doc_marks
                                        .iter()
                                        .map(|k| k.as_ref())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                }
                            ),
                            cx,
                        ),
                    ]), cx),
                ),
                (
                    "Context Menu", "HeroGPUI extension, not a HeroUI v3 example: a secondary press opens at the pointer. Focus the Button and press Shift+F10 or the ContextMenu key to open below it; keyboard focus on unrecorded content falls back to the area's corner. The first item receives focus, and dismissal restores the previous focus.",
                    specimen_body("dd-context-menu", col(vec![
                        h::ContextMenu::new(
                            "dd-context",
                            gpui::div()
                                .w(px(320.))
                                .h(px(140.))
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(12.))
                                .rounded(px(12.))
                                .border_1()
                                .border_color(cx.colors().border)
                                .text_color(cx.colors().muted)
                                .child("Right-click anywhere in this area")
                                .child(h::Button::new("dd-context-focus").label("Focus and press Shift+F10")),
                            vec![
                                h::MenuItem::new("cut", "Cut").shortcut("Ctrl X"),
                                h::MenuItem::new("copy", "Copy").shortcut("Ctrl C"),
                                h::MenuItem::new("paste", "Paste").shortcut("Ctrl V"),
                                h::MenuItem::Separator,
                                h::MenuItem::new("delete", "Delete").danger(),
                            ],
                        )
                        .disabled_keys(["paste"])
                        .on_action(cx.listener(|this, key: &SharedString, _, cx| {
                            this.context_menu_last = key.clone();
                            cx.notify();
                        }))
                        .into_any_element(),
                        para(&format!("Last action: {}", self.context_menu_last), cx),
                    ]), cx),
                ),
                (
                    "Menu Bar", "HeroGPUI extension, not a HeroUI v3 example: `MenuBar` is a horizontal bar of the same menu panels. Left and Right rove between the top-level items (skipping the disabled Help), Enter, Space or Down opens one with its first item focused, and while a menu is open Left, Right or hovering another item switches menus. Escape closes it and returns the focus to its item.",
                    specimen_body("dd-menu-bar", col(vec![
                        h::MenuBar::new(
                            "dd-menu-bar-bar",
                            vec![
                                h::MenuBarMenu::new("file", "File", vec![
                                    h::MenuItem::new("new", "New").shortcut("Ctrl N"),
                                    h::MenuItem::new("open", "Open").shortcut("Ctrl O"),
                                    h::MenuItem::Separator,
                                    h::MenuItem::new("quit", "Quit").danger(),
                                ]),
                                h::MenuBarMenu::new("edit", "Edit", vec![
                                    h::MenuItem::new("undo", "Undo").shortcut("Ctrl Z"),
                                    h::MenuItem::new("redo", "Redo").shortcut("Ctrl Y"),
                                ])
                                .disabled_keys(["redo"]),
                                h::MenuBarMenu::new("view", "View", vec![
                                    h::MenuItem::new("zoom-in", "Zoom In"),
                                    h::MenuItem::new("zoom-out", "Zoom Out"),
                                ]),
                                h::MenuBarMenu::new("help", "Help", vec![h::MenuItem::new("about", "About")])
                                    .is_disabled(true),
                            ],
                        )
                        .on_action({
                            let view = cx.entity().downgrade();
                            move |menu, item, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.menu_bar_last = SharedString::from(format!("{menu} / {item}"));
                                    cx.notify();
                                })
                                .ok();
                            }
                        })
                        .into_any_element(),
                        para(&format!("Last action: {}", self.menu_bar_last), cx),
                    ]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius(px)` replaces the menu panel's default corner.",
                    specimen_body("dd-styling", col(vec![h::Dropdown::uncontrolled(
                        "dd-styling-dd",
                        h::Button::new("dd-styling")
                            .label("Actions")
                            .variant(Variant::Secondary),
                        plain(),
                    )
                    .id("dd-styling-dd")
                    .radius(px(4.))
                    .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_list_box(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let selection = self.list_selection.clone();
        let items = vec![
            h::ListBoxItem::section("Mail"),
            h::ListBoxItem::new("inbox", "Inbox").description("24 unread"),
            h::ListBoxItem::new("sent", "Sent"),
            h::ListBoxItem::new("drafts", "Drafts").is_disabled(true),
            h::ListBoxItem::separator(),
            h::ListBoxItem::new("trash", "Move to trash").danger(),
        ];
        component_doc_page!(
            "List Box",
            crate::pages::Page::ListBox.description(),
            crate::pages::Page::ListBox.import_line(),
            vec![
                // v3's Usage is three users: a small avatar, a label and
                // an email description per row. `ListBoxItem` has no
                // avatar slot, so `item_content` composes each row's
                // leading `Avatar size="sm"` and label/description stack.
                (
                    "Usage", "Labels use 14px text with 20px lines; descriptions and section headers use 12px text with 16px lines.",
                    specimen_body("lb-main", col(vec![{
                        let muted = cx.colors().muted;
                        gpui::div()
                            .w(px(220.))
                            .child(
                                h::ListBox::new(
                                    "lb-usage",
                                    vec![
                                        h::ListBoxItem::new("1", "Bob")
                                            .description("bob@heroui.com"),
                                        h::ListBoxItem::new("2", "Fred")
                                            .description("fred@heroui.com"),
                                        h::ListBoxItem::new("3", "Martha")
                                            .description("martha@heroui.com"),
                                    ],
                                )
                                .aria_label("Users")
                                .selection_mode(SelectionMode::Single)
                                .item_content(move |key, _| {
                                    let (name, email, fallback) = match &**key {
                                        "1" => ("Bob", "bob@heroui.com", "B"),
                                        "2" => ("Fred", "fred@heroui.com", "F"),
                                        _ => ("Martha", "martha@heroui.com", "M"),
                                    };
                                    gpui::div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(12.))
                                        .flex_1()
                                        .min_w_0()
                                        .child(
                                            h::Avatar::new(el_id(format!(
                                                "lb-usage-avatar-{key}"
                                            )))
                                            .name(name)
                                            .src(sample_avatar_source())
                                            .fallback(fallback)
                                            .size(Size::Sm),
                                        )
                                        .child(
                                            gpui::div()
                                                .flex()
                                                .flex_col()
                                                .min_w_0()
                                                .child(
                                                    gpui::div()
                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                        .child(name),
                                                )
                                                .child(
                                                    gpui::div()
                                                        .text_size(px(12.))
                                                        .line_height(px(16.))
                                                        .text_color(muted)
                                                        .child(email),
                                                ),
                                        )
                                        .into_any_element()
                                }),
                            )
                            .into_any_element()
                    }]), cx),
                ),
                (
                    "With Disabled Items",
                    specimen_body("lb-disabled", col(vec![gpui::div()
                        .w(px(280.))
                        .child(
                            h::ListBox::new(
                                "lb-disabled",
                                vec![
                                    h::ListBoxItem::new("inbox", "Inbox"),
                                    h::ListBoxItem::new("sent", "Sent"),
                                    h::ListBoxItem::new("drafts", "Drafts"),
                                ],
                            )
                            .aria_label("Mail folders")
                            .selection_mode(SelectionMode::None)
                            .disabled_keys([SharedString::from("drafts")]),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "With Sections",
                    specimen_body("lb-sections", col(vec![gpui::div()
                        .w(px(256.))
                        .child(h::ListBox::new(
                            "lb-sections",
                            vec![
                                h::ListBoxItem::section("Actions"),
                                h::ListBoxItem::new("new-file", "New file")
                                    .description("Create a new file")
                                    .shortcut("⌘ N"),
                                h::ListBoxItem::new("edit-file", "Edit file")
                                    .description("Make changes")
                                    .shortcut("⌘ E"),
                                h::ListBoxItem::separator(),
                                h::ListBoxItem::section("Danger zone"),
                                h::ListBoxItem::new("delete-file", "Delete file")
                                    .description("Move to trash")
                                    .shortcut("⌘ ⇧ D")
                                    .danger(),
                            ],
                        ).aria_label("File actions").on_action(cx.listener(|this, key: &SharedString, _, cx| {
                            this.set_demo_text_value("lb-section-action", key.to_string());
                            cx.notify();
                        })))
                        .into_any_element(), para(&format!("Selected item: {}", self.demo_text_value("lb-section-action")), cx)]), cx),
                ),
                (
                    "Multi Select",
                    specimen_body("lb-multiple", col(vec![gpui::div()
                        .w(px(280.))
                        .child(
                            h::ListBox::new(
                                "lb-multi-select",
                                vec![
                                    h::ListBoxItem::new("inbox", "Inbox"),
                                    h::ListBoxItem::new("sent", "Sent"),
                                    h::ListBoxItem::new("spam", "Spam"),
                                ],
                            )
                            .aria_label("Mail folders")
                            .selection_mode(SelectionMode::Multiple)
                            .selected_keys(selection.iter().cloned())
                            .on_selection_change(cx.listener(
                                |this, keys: &HashSet<SharedString>, _, cx| {
                                    this.list_selection = keys.clone();
                                    cx.notify();
                                },
                            )),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Controlled",
                    specimen_body("lb-controlled", col(vec![
                        gpui::div()
                            .w(px(280.))
                            .child(
                                h::ListBox::new(
                                    "lb-controlled",
                                    vec![
                                        h::ListBoxItem::new("inbox", "Inbox"),
                                        h::ListBoxItem::new("sent", "Sent"),
                                        h::ListBoxItem::new("spam", "Spam"),
                                    ],
                                )
                                .aria_label("Mail folders")
                                .selection_mode(SelectionMode::Multiple)
                                .selected_keys(selection.iter().cloned())
                                // `onAction` fires on a press, selection or not.
                                .on_action(cx.listener(|this, key: &SharedString, _, cx| {
                                    this.set_demo_text_value("lb-action", key.to_string());
                                    cx.notify();
                                }))
                                .on_selection_change(cx.listener(
                                    |this, keys: &HashSet<SharedString>, _, cx| {
                                        this.list_selection = keys.clone();
                                        cx.notify();
                                    },
                                )),
                            )
                            .into_any_element(),
                        para(&format!("{} selected", selection.len()), cx),
                    ]), cx),
                ),
                (
                    "Scrollbar Modes", "The two visible modes use GPUI overlays and follow the platform auto-hide setting. Hidden keeps wheel and keyboard scrolling.",
                    specimen_body("lb-scrollbar-modes", {
                        let animals = [
                            "Aardvark", "Alpaca", "Antelope", "Bear", "Cat", "Dog", "Fox",
                            "Giraffe", "Kangaroo", "Koala", "Lemur", "Otter", "Panda",
                            "Penguin", "Rabbit", "Snake", "Turtle", "Wombat", "Zebra",
                        ];
                        let modes = [("heroui", "HeroUI thin", Some(6.)), ("browser", "Browser default", Some(8.)), ("hidden", "Hidden", None)];
                        gpui::div().id("animal-lists").w_full().min_h_0().max_h_full().overflow_y_scroll()
                            .child(gpui::div().w_full().flex().flex_wrap().justify_center().gap(px(16.))
                            .children(modes.into_iter().enumerate().map(|(index, (mode, title, thickness))| {
                                let handle = &self.animal_scroll[index];
                                let animals = animals.map(|name| {
                                    h::ListBoxItem::new(format!("{mode}-{}", name.to_ascii_lowercase()), name)
                                });
                                gpui::div().flex().flex_col().flex_none().w(px(260.)).gap(px(8.))
                                    .child(h::a11y::static_text(("animal-title", index), title, cx)
                                        .px(px(4.)).text_size(px(14.)).line_height(px(20.))
                                        .font_weight(gpui::FontWeight::SEMIBOLD).text_color(cx.colors().muted))
                                    .child(h::Surface::new().padding(px(0.)).gap(px(0.))
                                        .sx(|el| el.relative().rounded(px(24.)).overflow_hidden()
                                            .shadow(cx.layout().surface_shadow.clone()))
                                        .child(h::ListBox::new(("animal-list", index), animals.into())
                                            .aria_label(format!("{title} animals"))
                                            .selection_mode(SelectionMode::Single)
                                            .max_h(px(208.)).padding(px(8.)).track_scroll(handle))
                                        .when_some(thickness, |surface, width| surface.child(
                                            h::Scrollbar::new(("animal-scroll", index), handle.clone()).track(px(width))
                                        )))
                            }))).into_any_element()
                    }, cx),
                ),
                (
                    "Virtualization", "`row_height` makes the list geometry computable instead of laid out, so a uniform `VirtualList` builds only the rows in view — one thousand users, fifty pixels each. The fixed-row list caps at `max_h`, shrinks below it in a bounded parent, and PageUp/PageDown move by the visible viewport, including after resize, while skipping disabled stops.",
                    specimen_body("lb-virtualization", col(vec![
                        gpui::div()
                            .w(px(300.))
                            .child(
                                h::ListBox::new("lb-virtual", virtual_users())
                                    .aria_label("Users")
                                    .selection_mode(SelectionMode::None)
                                    .row_height(px(50.))
                                    .max_h(px(400.)),
                            )
                            .into_any_element(),
                        gpui::div()
                            .w(px(300.))
                            .child(
                                h::ListBox::new("lb-virtual-var", virtual_users_described())
                                    .aria_label("Users with descriptions")
                                    .selection_mode(SelectionMode::None)
                                    .estimated_row_height(px(44.))
                                    .heading_height(px(28.))
                                    .max_h(px(400.)),
                            )
                            .into_any_element(),
                        para(
                            "`estimated_row_height` is the other half: rows that are \
                             *not* all one height, measured as they are built. Every \
                             third row here carries a description, so it is taller.",
                            cx,
                        ),
                    ]), cx),
                ),
                (
                    "Custom Check Icon", "There is no separate indicator part; a row's `variant` carries the indicator style, so the danger row below shows the same tick in its own colour.",
                    specimen_body("lb-check-icon", col(vec![
                        gpui::div()
                            .w(px(280.))
                            .child(
                                h::ListBox::new(
                                    "lb-check",
                                    vec![
                                        h::ListBoxItem::new("keep", "Keep"),
                                        h::ListBoxItem::new("delete", "Delete").danger(),
                                    ],
                                )
                                .aria_label("Actions")
                                .selection_mode(SelectionMode::Multiple)
                                .default_selected_keys([SharedString::from("keep")]),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Row Padding",
                    "`row_padding_x` / `row_padding_y` resize the option rows; enabled rows use the pinned 98% ease-out-quart press scale inside a stable footprint, and section headings keep their own inset.",
                    specimen_body("lb-row-padding", col(vec![gpui::div()
                        .w(px(220.))
                        .child(
                            h::ListBox::new(
                                "lb-row-padding",
                                vec![
                                    h::ListBoxItem::new("a", "Alpha"),
                                    h::ListBoxItem::new("b", "Beta"),
                                ],
                            )
                            .aria_label("Letters")
                            .row_padding_x(px(16.))
                            .row_padding_y(px(2.))
                            .row_hover_bg(cx.colors().accent.soft()),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Disallow Empty Selection", "The inherited selection policy keeps the final selected row selected, including when Escape would otherwise clear the collection.",
                    specimen_body("lb-disallow-empty", col(vec![
                        gpui::div()
                            .w(px(280.))
                            .child(
                                h::ListBox::new(
                                    "lb-keep-selection",
                                    vec![
                                        h::ListBoxItem::new("inbox", "Inbox"),
                                        h::ListBoxItem::new("sent", "Sent"),
                                    ],
                                )
                                .aria_label("Mail folders")
                                .selection_mode(SelectionMode::Single)
                                .default_selected_keys([SharedString::from("inbox")])
                                .disallow_empty_selection(true),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Escape Key Behavior", "Press Escape while this list is focused. The `None` policy preserves the selection and leaves Escape available to an enclosing surface.",
                    specimen_body("lb-escape", col(vec![
                        gpui::div()
                            .w(px(280.))
                            .child(
                                h::ListBox::new(
                                    "lb-escape-none",
                                    vec![
                                        h::ListBoxItem::new("inbox", "Inbox"),
                                        h::ListBoxItem::new("sent", "Sent"),
                                    ],
                                )
                                .aria_label("Mail folders")
                                .selection_mode(SelectionMode::Single)
                                .default_selected_keys([SharedString::from("inbox")])
                                .escape_key_behavior(h::EscapeKeyBehavior::None),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Virtual List", "HeroGPUI extension, not a HeroUI v3 example: `VirtualList` is the standalone variable-height virtual list. Rows are measured as they are built (every fifth row here is taller) and only rows near the viewport exist; its `VirtualListHandle` scrolls to a row from outside.",
                    specimen_body("lb-virtual-list", col(vec![
                        row(vec![
                            h::Button::new("vl-jump")
                                .label("Row 500 to top")
                                .variant(Variant::Secondary)
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.virtual_list.scroll_to_item(500, h::VirtualListScroll::Top);
                                    cx.notify();
                                }))
                                .into_any_element(),
                            h::Button::new("vl-first")
                                .label("Back to first")
                                .variant(Variant::Secondary)
                                .on_press(cx.listener(|this, _, _, cx| {
                                    this.virtual_list.scroll_to_item(0, h::VirtualListScroll::Top);
                                    cx.notify();
                                }))
                                .into_any_element(),
                        ]),
                        gpui::div()
                            .w(px(320.))
                            .rounded(px(12.))
                            .border_1()
                            .border_color(cx.colors().border)
                            .child(
                                h::VirtualList::new("lb-virtual-list-rows", &self.virtual_list, |ix, _, cx| {
                                    let (name, email) = virtual_user(ix);
                                    let tall = ix.is_multiple_of(5);
                                    gpui::div()
                                        .px(px(12.))
                                        .py(px(if tall { 14. } else { 6. }))
                                        .flex()
                                        .flex_col()
                                        .child(format!("{ix}. {name}"))
                                        .when(tall, |row| {
                                            row.child(
                                                gpui::div()
                                                    .text_color(cx.colors().muted)
                                                    .child(email),
                                            )
                                        })
                                        .into_any_element()
                                })
                                .height(px(260.)),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Tree View", "HeroGPUI extension, not a HeroUI v3 example: `TreeView` is a hierarchy of `TreeItem`s with one tab stop. Up and Down move over the visible rows (skipping the disabled Secrets), Right expands a folder and then enters it, Left collapses it and then returns to the parent, and the chevron toggles a folder under the pointer. Selection follows the `ListBox` model.",
                    specimen_body("lb-tree-view", col(vec![
                        gpui::div()
                            .w(px(280.))
                            .child(
                                h::TreeView::new(
                                    "lb-tree",
                                    vec![
                                        h::TreeItem::new("src", "src").children(vec![
                                            h::TreeItem::new("components", "components").children(vec![
                                                h::TreeItem::new("button", "button.rs"),
                                                h::TreeItem::new("tree-view", "tree_view.rs"),
                                            ]),
                                            h::TreeItem::new("lib", "lib.rs"),
                                        ]),
                                        h::TreeItem::new("docs", "docs").children(vec![
                                            h::TreeItem::new("guide", "guide.md"),
                                        ]),
                                        h::TreeItem::new("secrets", "secrets").is_disabled(true),
                                        h::TreeItem::new("readme", "README.md"),
                                    ],
                                )
                                .selection_mode(SelectionMode::Single)
                                .default_expanded_keys([SharedString::from("src")])
                                .on_selection_change({
                                    let view = cx.entity().downgrade();
                                    move |keys, _, cx| {
                                        let mut keys: Vec<String> = keys.iter().map(|k| k.to_string()).collect();
                                        keys.sort();
                                        view.update(cx, |this, cx| {
                                            this.tree_selected = if keys.is_empty() {
                                                SharedString::from("nothing")
                                            } else {
                                                SharedString::from(keys.join(", "))
                                            };
                                            cx.notify();
                                        })
                                        .ok();
                                    }
                                }),
                            )
                            .into_any_element(),
                        para(&format!("Selected: {}", self.tree_selected), cx),
                    ]), cx),
                ),
                (
                    "Large Tree View", "HeroGPUI extension: two thousand open rows under `max_h`. Only the rows in view are built, and the keyboard cursor scrolls into view. With `SelectionMode::Multiple`, a press or Space seats the anchor and Shift+Up/Down or a Shift press selects the visible rows between it and the target. Each row reports its level and its position among its siblings to assistive technology.",
                    specimen_body("lb-tree-large", col(vec![
                        gpui::div()
                            .w(px(280.))
                            .child(
                                h::TreeView::new(
                                    "lb-tree-large",
                                    (0..50)
                                        .map(|group| {
                                            h::TreeItem::new(format!("group-{group}"), format!("Folder {group}"))
                                                .children((0..40).map(|file| {
                                                    h::TreeItem::new(
                                                        format!("file-{group}-{file}"),
                                                        format!("file-{file}.rs"),
                                                    )
                                                }))
                                        })
                                        .collect(),
                                )
                                .selection_mode(SelectionMode::Multiple)
                                .default_expanded_keys((0..50).map(|group| SharedString::from(format!("group-{group}"))))
                                .max_h(px(260.)),
                            )
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Single selection",
                    specimen_body("lb-single", col(vec![gpui::div()
                        .w(px(280.))
                        .child(
                            h::ListBox::new("lb-single", items.clone())
                                .aria_label("Mail folders")
                                .selection_mode(SelectionMode::Single)
                                .selected_keys(selection.iter().cloned())
                                .on_selection_change(cx.listener(
                                    |this, keys: &HashSet<SharedString>, _, cx| {
                                        this.list_selection = keys.clone();
                                        cx.notify();
                                    },
                                )),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Multiple selection",
                    specimen_body("lb-multiple-selection", col(vec![gpui::div()
                        .w(px(280.))
                        .child(
                            h::ListBox::new("lb-multi", items)
                                .aria_label("Mail folders")
                                .selection_mode(SelectionMode::Multiple)
                                .selected_keys(selection.iter().cloned())
                                .on_selection_change(cx.listener(
                                    |this, keys: &HashSet<SharedString>, _, cx| {
                                        this.list_selection = keys.clone();
                                        cx.notify();
                                    },
                                )),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Basic Usage", "The plainest list: single selection over rows that carry a label and a description, uncontrolled.",
                    specimen_body("lb-basic", col(vec![gpui::div()
                        .w(px(280.))
                        .child(
                            h::ListBox::new(
                                "lb-basic",
                                vec![
                                    h::ListBoxItem::new("bob", "Bob")
                                        .description("bob@example.com"),
                                    h::ListBoxItem::new("alice", "Alice")
                                        .description("alice@example.com"),
                                ],
                            )
                            .aria_label("Users")
                            .selection_mode(SelectionMode::Single),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Controlled Selection", "The selected keys live in the caller and are fed back through `selected_keys`; the caption reads the same set the list renders.",
                    specimen_body("lb-controlled-selection", col(vec![
                        gpui::div()
                            .w(px(280.))
                            .child(
                                h::ListBox::new(
                                    "lb-controlled-selection",
                                    vec![
                                        h::ListBoxItem::new("opt-1", "Option 1"),
                                        h::ListBoxItem::new("opt-2", "Option 2"),
                                        h::ListBoxItem::new("opt-3", "Option 3"),
                                    ],
                                )
                                .aria_label("Options")
                                .selection_mode(SelectionMode::Multiple)
                                .selected_keys(self.lb_pair_selection.iter().cloned())
                                .on_selection_change(cx.listener(
                                    |this, keys: &HashSet<SharedString>, _, cx| {
                                        this.lb_pair_selection = keys.clone();
                                        cx.notify();
                                    },
                                )),
                            )
                            .into_any_element(),
                        para(&format!("{} selected", self.lb_pair_selection.len()), cx),
                    ]), cx),
                ),
                (
                    "Custom Indicator", "The pair-page twin of the check-icon example: a row's `variant` restyles its selection indicator, here a danger tick on the delete row.",
                    specimen_body("lb-custom-indicator", col(vec![gpui::div()
                        .w(px(280.))
                        .child(
                            h::ListBox::new(
                                "lb-indicator",
                                vec![
                                    h::ListBoxItem::new("archive", "Archive"),
                                    h::ListBoxItem::new("discard", "Discard").danger(),
                                ],
                            )
                            .aria_label("Message actions")
                            .selection_mode(SelectionMode::Multiple)
                            .default_selected_keys([SharedString::from("archive")]),
                        )
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    pub fn page_tag_group(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let tags = || -> Vec<h::Tag> {
            ["Design", "Engineering", "Product", "Research"]
                .into_iter()
                .map(|name| h::Tag::new(name.to_lowercase(), name))
                .collect()
        };
        let removable_tags = self.tags.clone();
        let hover_removed = self.demo_selection("tg-hover-removed");
        let removed_categories = self.demo_selection("tg-removed-categories");
        let removed_frameworks = self.demo_selection("tg-removed-frameworks");
        let removed_members = self.demo_selection("tg-removed-members");
        let members = self
            .demo_selections
            .get("tg-members")
            .cloned()
            .unwrap_or_else(|| vec!["fred".into(), "michael".into()]);
        let member_tag = |group: &'static str| {
            move |tag: &h::Tag, _state: h::InteractiveState| {
                let name = title_case(tag.key());
                gpui::div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        h::Avatar::new(el_id(format!("{group}-{}", tag.key())))
                            .name(name.clone())
                            .size(Size::Sm)
                            .sx(|el| el.size(px(16.))),
                    )
                    .child(name)
                    .into_any_element()
            }
        };
        let selection = self.tag_selection.clone();
        let categories = || {
            vec![
                h::Tag::new("news", "News"),
                h::Tag::new("travel", "Travel"),
                h::Tag::new("gaming", "Gaming"),
            ]
        };
        let all_categories = || {
            let mut items = categories();
            items.push(h::Tag::new("shopping", "Shopping"));
            items
        };
        let selected = self
            .demo_selections
            .get("tg-controlled")
            .cloned()
            .unwrap_or_else(|| vec!["news".into(), "travel".into()]);
        let amenities = self.demo_selection("tg-error");
        component_doc_page!(
            "Tag Group",
            crate::pages::Page::TagGroup.description(),
            crate::pages::Page::TagGroup.import_line(),
            vec![
                // v3's Usage is four icon tags in single-selection mode.
                (
                    "Usage",
                    specimen_body("tg-main", col(vec![h::TagGroup::new(
                        "tg-usage",
                        vec![
                            h::Tag::new("default-news", "News")
                                .icon(h::IconName::FileText.path()),
                            h::Tag::new("default-travel", "Travel")
                                .icon(h::IconName::Globe.path()),
                            h::Tag::new("default-gaming", "Gaming")
                                .icon(h::IconName::Rocket.path()),
                            h::Tag::new("default-shopping", "Shopping")
                                .icon(h::IconName::ShoppingBag.path()),
                        ],
                    )
                    .aria_label("Tags")
                    .selection_mode(SelectionMode::Single)
                    .into_any_element()]), cx),
                ),
                (
                    "Sizes",
                    "Small and medium tags use 16px line boxes; large tags use 20px, independent of inherited text styles.",
                    specimen_body("tg-sizes", gpui::div().flex().flex_col().gap(px(24.))
                        .child(h::TagGroup::new("tg-sm", categories())
                            .selection_mode(SelectionMode::Single).label("Small").size(Size::Sm))
                        .child(h::TagGroup::new("tg-md", categories())
                            .selection_mode(SelectionMode::Single).label("Medium").size(Size::Md))
                        .child(h::TagGroup::new("tg-lg", categories())
                            .selection_mode(SelectionMode::Single).label("Large").size(Size::Lg))
                        .into_any_element(), cx),
                ),
                (
                    "Variants", "The default variant draws each tag as its own bordered pill. The surface variant tints the tag group.",
                    specimen_body("tg-variants", gpui::div().flex().flex_col().gap(px(32.))
                        .child(h::TagGroup::new("tg-default", categories())
                            .selection_mode(SelectionMode::Single).label("Default"))
                        .child(h::TagGroup::new("tg-surface", categories())
                            .selection_mode(SelectionMode::Single).label("Surface")
                            .variant(h::TagVariant::Surface))
                        .into_any_element(), cx),
                ),
                (
                    "Disabled",
                    specimen_body("tg-disabled", gpui::div().flex().flex_col().gap(px(16.))
                        .child(h::TagGroup::new("tg-disabled", vec![
                            h::Tag::new("news", "News").is_disabled(true),
                            h::Tag::new("travel", "Travel"),
                            h::Tag::new("gaming", "Gaming").is_disabled(true),
                        ])
                            .selection_mode(SelectionMode::Single)
                            .label("Disabled Tags")
                            .description("Some tags are disabled"))
                        .child(h::TagGroup::new("tg-disabled-keys", categories())
                            .selection_mode(SelectionMode::Single)
                            .label("Disabled Keys")
                            .description("Tags disabled via disabledKeys prop")
                            .disabled_keys([SharedString::from("travel")]))
                        .into_any_element(), cx),
                ),
                (
                    "Selection Modes",
                    // The tagged example gives the children implicit IDs.
                    // Its string keys do not select any visible row on mount.
                    specimen_body("tg-selection-modes", gpui::div().flex().flex_col().gap(px(32.))
                        .child(h::TagGroup::new("tg-single", all_categories())
                            .label("Single Selection")
                            .selection_mode(SelectionMode::Single)
                            .description("Choose one category"))
                        .child(h::TagGroup::new("tg-multiple", all_categories())
                            .label("Multiple Selection")
                            .selection_mode(SelectionMode::Multiple)
                            .description("Choose multiple categories"))
                        .into_any_element(), cx),
                ),
                (
                    "Controlled",
                    specimen_body("tg-controlled", h::TagGroup::new("tg-controlled", all_categories())
                        .label("Categories (controlled)")
                        .selection_mode(SelectionMode::Multiple)
                        .selected_keys(selected.iter().cloned())
                        .description(format!("Selected: {}", if selected.is_empty() {
                            "None".to_owned()
                        } else {
                            selected.iter().map(SharedString::as_ref).collect::<Vec<_>>().join(", ")
                        }))
                        .on_selection_change(cx.listener({
                            let previous = selected.clone();
                            move |this, keys: &HashSet<SharedString>, _, cx| {
                                let next = tag_selection_order(&previous, keys, &["news", "travel", "gaming", "shopping"]);
                                this.set_demo_selection("tg-controlled", next);
                                cx.notify();
                            }
                        }))
                        .into_any_element(), cx),
                ),
                (
                    "With Error Message",
                    specimen_body("tg-error", gpui::div().flex().flex_col().gap(px(4.))
                        .child(h::TagGroup::new("tg-error", vec![
                            h::Tag::new("laundry", "Laundry"),
                            h::Tag::new("fitness", "Fitness center"),
                            h::Tag::new("parking", "Parking"),
                            h::Tag::new("pool", "Swimming pool"),
                            h::Tag::new("breakfast", "Breakfast"),
                        ])
                            .label("Amenities")
                            .selection_mode(SelectionMode::Multiple)
                            .selected_keys(amenities.iter().cloned())
                            .description(if amenities.is_empty() {
                                "Select at least one category".to_owned()
                            } else {
                                format!("Selected: {}", amenities.iter().map(SharedString::as_ref).collect::<Vec<_>>().join(", "))
                            })
                            .on_selection_change(cx.listener({
                            let previous = amenities.clone();
                            move |this, keys: &HashSet<SharedString>, _, cx| {
                                let next = tag_selection_order(&previous, keys, &["laundry", "fitness", "parking", "pool", "breakfast"]);
                                this.set_demo_selection("tg-error", next);
                                cx.notify();
                            }
                        })))
                        .when(amenities.is_empty(), |el| el.child(
                            gpui::div().p(px(4.)).child(h::ErrorMessage::new("Please select at least one category"))
                        ))
                        .into_any_element(), cx),
                ),
                (
                    "With List Data",
                    specimen_body("tg-list", gpui::div().w(px(384.)).max_w_full().flex().flex_col().gap(px(16.))
                        .child(h::TagGroup::new(
                            "tg-list",
                            ["Fred", "Michael", "Jane", "Alice", "Bob", "Charlie"]
                                .into_iter()
                                .map(|name| h::Tag::new(name.to_lowercase(), name))
                                .filter(|tag| !removed_members.contains(tag.key()))
                                .collect(),
                        )
                        .label("Team Members")
                        .selection_mode(SelectionMode::Multiple)
                        .selected_keys(members.iter().cloned())
                        .description("Select team members for your project")
                        .empty_state("No team members")
                        .tag_content(member_tag("list-member"))
                        .on_selection_change(cx.listener({
                            let previous = members.clone();
                            move |this, keys: &HashSet<SharedString>, _, cx| {
                                let next = tag_selection_order(&previous, keys, &["fred", "michael", "jane", "alice", "bob", "charlie"]);
                                this.set_demo_selection("tg-members", next);
                                cx.notify();
                            }
                        }))
                        .on_remove(cx.listener({
                            let current = members.clone();
                            move |this, keys: &HashSet<SharedString>, _, cx| {
                                this.demo_selections.entry("tg-removed-members").or_default()
                                    .extend(keys.iter().cloned());
                                this.set_demo_selection("tg-members",
                                    current.iter().filter(|key| !keys.contains(*key)).cloned().collect());
                                cx.notify();
                            }
                        })))
                        .when(!members.is_empty(), |el| el.child(
                            gpui::div().flex().flex_col().gap(px(8.)).text_size(px(14.)).line_height(px(20.))
                            .child(gpui::div().font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(cx.colors().muted).child("Selected:"))
                            .child(gpui::div().flex().flex_wrap().gap(px(8.))
                                .children(members.iter().map(|key| {
                                    let name = title_case(key);
                                    gpui::div().flex().items_center().gap(px(8.))
                                        .rounded(px(8.)).bg(cx.colors().surface_tertiary)
                                        .px(px(8.)).py(px(4.))
                                        .child(h::Avatar::new(el_id(format!("selected-{key}")))
                                            .name(name.clone()).size(Size::Sm).sx(|el| el.size(px(16.))))
                                        .child(name)
                                })))
                        ))
                        .into_any_element(), cx),
                ),
                (
                    "With Prefix",
                    specimen_body("tg-prefix", gpui::div().flex().flex_col().gap(px(32.))
                        .child(h::TagGroup::new("tg-prefix", vec![
                            h::Tag::new("news", "News").icon(h::IconName::FileText.path()),
                            h::Tag::new("travel", "Travel").icon(h::IconName::Globe.path()),
                            h::Tag::new("gaming", "Gaming").icon(h::IconName::Rocket.path()),
                            h::Tag::new("shopping", "Shopping").icon(h::IconName::ShoppingBag.path()),
                        ])
                        .selection_mode(SelectionMode::Single)
                        .label("With Icons")
                        .description("Tags with icons"))
                        .child(h::TagGroup::new("tg-prefix-avatars", vec![
                            h::Tag::new("fred", "Fred"),
                            h::Tag::new("michael", "Michael"),
                            h::Tag::new("jane", "Jane"),
                        ])
                        .selection_mode(SelectionMode::Single)
                        .tag_content(member_tag("prefix-member"))
                        .label("With Avatars")
                        .description("Tags with avatars"))
                        .into_any_element(), cx),
                ),
                (
                    "With Remove Button",
                    "The 24px remove target extends around the 12px icon without changing tag spacing.",
                    specimen_body("tg-remove-button", gpui::div().w(px(448.)).max_w_full().flex().flex_col().gap(px(32.))
                        .child(h::TagGroup::new("tg-remove-button", all_categories().into_iter()
                            .filter(|tag| !removed_categories.contains(tag.key())).collect())
                            .label("Default Remove Button")
                            .description("Click the X to remove tags")
                            .selection_mode(SelectionMode::Single)
                            .empty_state("No categories found")
                            .sx(|el| el.w(px(384.)).max_w_full())
                            .on_remove(cx.listener(
                                |this, keys: &HashSet<SharedString>, _, cx| {
                                    this.demo_selections.entry("tg-removed-categories").or_default()
                                        .extend(keys.iter().cloned());
                                    cx.notify();
                                },
                            )))
                        .child(h::TagGroup::new("tg-custom-remove-button",
                            ["React", "Vue", "Angular", "Svelte"]
                                .into_iter()
                                .map(|name| {
                                    let ink = cx.colors().default.foreground;
                                    h::Tag::new(name.to_lowercase(), name)
                                        .remove_content(move || gpui::svg()
                                            .size(px(12.))
                                            .text_color(ink)
                                            .data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill-rule="evenodd" d="M8 1a7 7 0 1 1 0 14A7 7 0 0 1 8 1ZM6 5 5 6l2 2-2 2 1 1 2-2 2 2 1-1-2-2 2-2-1-1-2 2Z"/></svg>"#)
                                            .into_any_element())
                                })
                                .filter(|tag| !removed_frameworks.contains(tag.key()))
                                .collect())
                            .label("Custom Remove Button")
                            .description("Custom remove button with icon")
                            .selection_mode(SelectionMode::Single)
                            .empty_state("No frameworks found")
                            .full_width(true)
                            .on_remove(cx.listener(
                                |this, keys: &HashSet<SharedString>, _, cx| {
                                    this.demo_selections.entry("tg-removed-frameworks").or_default()
                                        .extend(keys.iter().cloned());
                                    cx.notify();
                                },
                            )))
                        .into_any_element(), cx),
                ),
                (
                    "Hover Colour",
                    "`hover_bg` names a hovered tag's fill and `remove_hover_bg` the remove button's, which stays a circle.",
                    specimen_body("tg-hover", col(vec![h::TagGroup::new("tg-hover-bg", tags().into_iter()
                        .filter(|tag| !hover_removed.contains(tag.key())).collect())
                        .label("Skills")
                        .selection_mode(SelectionMode::Single)
                        .hover_bg(cx.colors().accent.soft())
                        .remove_hover_bg(cx.colors().accent.soft_hover())
                        .on_remove(cx.listener(
                            |this, keys: &HashSet<SharedString>, _, cx| {
                                this.demo_selections.entry("tg-hover-removed").or_default().extend(keys.iter().cloned());
                                cx.notify();
                            },
                        ))
                        .into_any_element()]), cx),
                ),
                (
                    "Transitions",
                    "Enabled tags ease their background between resting and hover over the pinned 100ms smooth transition; selection keeps the same stable chip geometry.",
                    specimen_body("tg-transitions", col(vec![
                        h::TagGroup::new("tg-transitions", tags())
                            .label("Hover or select a skill")
                            .selection_mode(SelectionMode::Single)
                            .default_selected_keys([SharedString::from("design")])
                            .into_any_element(),
                    ]), cx),
                ),
                (
                    "Disallow Empty Selection",
                    specimen_body("tg-disallow-empty", col(vec![h::TagGroup::new(
                        "tg-disallow-empty",
                        vec![h::Tag::new("design", "Design"), h::Tag::new("code", "Code")],
                    )
                    .label("At least one skill")
                    .selection_mode(SelectionMode::Single)
                    .default_selected_keys([SharedString::from("design")])
                    .disallow_empty_selection(true)
                    .into_any_element()]), cx),
                ),
                (
                    "Escape Key Behavior", "With `None`, Escape preserves the selected tag and bubbles to any enclosing interaction that handles it.",
                    specimen_body("tg-escape", col(vec![
                        h::TagGroup::new(
                            "tg-escape-none",
                            vec![h::Tag::new("design", "Design"), h::Tag::new("code", "Code")],
                        )
                        .label("Skills")
                        .selection_mode(SelectionMode::Single)
                        .default_selected_keys([SharedString::from("design")])
                        .escape_key_behavior(h::EscapeKeyBehavior::None)
                        .into_any_element(),
                    ]), cx),
                ),
                (
                    "Removable",
                    specimen_body("tg-removable", col(vec![h::TagGroup::new("tg-remove", removable_tags.iter()
                        .map(|key| h::Tag::new(key.clone(), title_case(key))).collect())
                        .label("Team")
                        .description("Remove a tag to see the group update.")
                        .empty_state("All tags removed")
                        .on_remove(cx.listener(|this, keys: &HashSet<SharedString>, _, cx| {
                            this.tags.retain(|key| !keys.contains(key));
                            cx.notify();
                        }))
                        .into_any_element()]), cx),
                ),
                (
                    "Selectable",
                    specimen_body("tg-selectable", col(vec![h::TagGroup::new("tg-select", tags())
                        .aria_label("Team")
                        .selection_mode(SelectionMode::Multiple)
                        .selected_keys(selection.iter().cloned())
                        .on_selection_change(cx.listener(
                            |this, keys: &HashSet<SharedString>, _, cx| {
                                this.tag_selection = keys.clone();
                                cx.notify();
                            },
                        ))
                        .into_any_element()]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius(px)` replaces the chip's size-step corner.",
                    specimen_body("tg-styling", col(vec![h::TagGroup::new("tg-styling", tags())
                        .label("Skills")
                        .radius(px(2.))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_group_selection_retains_click_order_and_appends_ranges() {
        let keys = HashSet::from(["news".into(), "gaming".into(), "travel".into()]);
        let previous = ["travel".into(), "shopping".into()];
        let ordered =
            tag_selection_order(&previous, &keys, &["news", "travel", "gaming", "shopping"]);
        assert_eq!(
            ordered.iter().map(SharedString::as_ref).collect::<Vec<_>>(),
            ["travel", "news", "gaming"]
        );
        assert!(tag_selection_order(&ordered, &HashSet::new(), &["news"]).is_empty());
    }
}
