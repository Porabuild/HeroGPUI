//! Desktop workbench shell combining `MenuBar` + OS menu bridging,
//! `ThemeDocument` JSON component recipes, `ResizablePanelGroup`, a sortable
//! `Table`, and an inspector `Sheet`.

use herogpui::*;

herogpui::actions!(
    desktop_workbench,
    [InspectSelected, ResetSort, ToggleDarkMode]
);

/// Theme document demonstrating `components` recipe customization via JSON.
pub const WORKBENCH_THEME_JSON: &str = r#"{
  "id": "workbench-custom",
  "base": "light",
  "components": {
    "button": {
      "recipes": {
        "workbench-cta": {
          "variant": "primary",
          "radius": 10.0
        }
      }
    },
    "table": {
      "recipes": {
        "workbench-grid": {
          "radius": 10.0,
          "header_height": 38.0
        }
      }
    }
  }
}"#;

/// Registers and activates [`WORKBENCH_THEME_JSON`] when not already loaded.
pub fn install_workbench_theme(cx: &mut App) {
    if let Ok(binding) = KeyBinding::load(
        "secondary-i",
        Box::new(InspectSelected),
        None,
        false,
        None,
        cx,
    ) {
        cx.bind_keys([binding]);
    }
    if let Ok(id) = register_theme_json(WORKBENCH_THEME_JSON, cx) {
        let _ = use_theme(id.as_ref(), cx);
    }
}

/// One row displayed in the workbench service table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceRecord {
    /// Stable selection key.
    pub key: SharedString,
    /// Display name of the service.
    pub service: SharedString,
    /// Median request latency in milliseconds.
    pub latency_ms: u32,
    /// Current runtime status label.
    pub status: SharedString,
}

/// Root view of the desktop workbench example.
pub struct Workbench {
    records: Vec<ServiceRecord>,
    selected_key: Option<SharedString>,
    sort: Option<SortDescriptor>,
    panel_sizes: Vec<f32>,
    inspector_open: bool,
}

impl Default for Workbench {
    fn default() -> Self {
        Self::new()
    }
}

impl Workbench {
    /// Creates a workbench preloaded with sample desktop service telemetry.
    pub fn new() -> Self {
        Self {
            records: vec![
                ServiceRecord {
                    key: "auth".into(),
                    service: "Auth Gateway".into(),
                    latency_ms: 42,
                    status: "Healthy".into(),
                },
                ServiceRecord {
                    key: "billing".into(),
                    service: "Billing Worker".into(),
                    latency_ms: 118,
                    status: "Degraded".into(),
                },
                ServiceRecord {
                    key: "search".into(),
                    service: "Vector Index".into(),
                    latency_ms: 19,
                    status: "Healthy".into(),
                },
            ],
            selected_key: Some("auth".into()),
            sort: Some(SortDescriptor::new("Service", SortDirection::Ascending)),
            panel_sizes: vec![26.0, 74.0],
            inspector_open: false,
        }
    }

    /// Returns the currently selected service key.
    pub fn selected_key(&self) -> Option<&SharedString> {
        self.selected_key.as_ref()
    }

    /// Returns the current sort descriptor, if any.
    pub fn sort_descriptor(&self) -> Option<&SortDescriptor> {
        self.sort.as_ref()
    }

    /// Returns whether the detail inspector sheet is open.
    pub fn is_inspector_open(&self) -> bool {
        self.inspector_open
    }

    /// Returns records ordered by the current sort descriptor.
    pub fn sorted_records(&self) -> Vec<ServiceRecord> {
        let mut rows = self.records.clone();
        if let Some(sort) = &self.sort {
            let descending = sort.direction == SortDirection::Descending;
            rows.sort_by(|a, b| {
                let ord = match sort.column.as_ref() {
                    "Latency" => a.latency_ms.cmp(&b.latency_ms),
                    _ => a.service.as_ref().cmp(b.service.as_ref()),
                };
                if descending {
                    ord.reverse()
                } else {
                    ord
                }
            });
        }
        rows
    }

    /// Builds the workbench's top [`MenuBar`] without attaching listeners.
    pub fn build_menu_bar() -> MenuBar {
        MenuBar::new(
            "workbench-menubar",
            vec![
                MenuBarMenu::new(
                    "workspace",
                    "Workspace",
                    vec![
                        MenuItem::new("inspect", "Inspect Selected").shortcut("⌘I"),
                        MenuItem::new("reset-sort", "Reset Sort"),
                    ],
                ),
                MenuBarMenu::new(
                    "view",
                    "View",
                    vec![MenuItem::new("toggle-dark", "Toggle Appearance")],
                ),
            ],
        )
    }

    /// Converts a workbench [`MenuBar`] into GPUI application OS menus.
    pub fn os_menus(bar: &MenuBar) -> Vec<gpui::Menu> {
        bar.to_os_menus(|menu_key, item_key| match (menu_key, item_key) {
            ("workspace", "inspect") => Some(Box::new(InspectSelected)),
            ("workspace", "reset-sort") => Some(Box::new(ResetSort)),
            ("view", "toggle-dark") => Some(Box::new(ToggleDarkMode)),
            _ => None,
        })
    }

    fn run_command(&mut self, menu: &str, item: &str, cx: &mut Context<'_, Self>) {
        match (menu, item) {
            ("workspace", "inspect") => {
                self.inspector_open = true;
                cx.notify();
            }
            ("workspace", "reset-sort") => {
                self.sort = Some(SortDescriptor::new("Service", SortDirection::Ascending));
                cx.notify();
            }
            ("view", "toggle-dark") => {
                let target = if cx.theme().is_dark() {
                    "workbench-custom"
                } else {
                    "dark"
                };
                if use_theme(target, cx).is_err() {
                    toggle_light_dark(cx);
                }
            }
            _ => {}
        }
    }

    fn selected_record(&self) -> Option<&ServiceRecord> {
        self.selected_key
            .as_ref()
            .and_then(|key| self.records.iter().find(|r| &r.key == key))
    }
}

impl Render for Workbench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let menu_bar = Self::build_menu_bar().on_action(move |menu, item, _, cx| {
            let _ = view.update(cx, |this, cx| {
                this.run_command(menu.as_ref(), item.as_ref(), cx);
            });
        });

        let sorted = self.sorted_records();
        let selected_keys: Vec<SharedString> = self.selected_key.iter().cloned().collect();
        let active_record = self.selected_record().cloned();

        let mut table = Table::new(vec![])
            .id("workbench-services-table")
            .recipe("workbench-grid")
            .column(TableColumn::new("Service").allows_sorting(true))
            .column(TableColumn::new("Latency").allows_sorting(true))
            .column(TableColumn::new("Status"))
            .selection_mode(SelectionMode::Single)
            .selected_keys(selected_keys.clone())
            .on_selection_change(cx.listener(|this, keys: &[SharedString], _, cx| {
                this.selected_key = keys.first().cloned();
                cx.notify();
            }))
            .on_sort_change(cx.listener(|this, descriptor: &SortDescriptor, _, cx| {
                this.sort = Some(descriptor.clone());
                cx.notify();
            }));
        if let Some(sort) = self.sort.clone() {
            table = table.sort_descriptor(sort);
        }
        for row in &sorted {
            table = table.keyed_row(
                row.key.clone(),
                vec![
                    div().child(row.service.clone()).into_any_element(),
                    div()
                        .child(format!("{} ms", row.latency_ms))
                        .into_any_element(),
                    div().child(row.status.clone()).into_any_element(),
                ],
            );
        }

        let sidebar_items: Vec<ListBoxItem> = sorted
            .iter()
            .map(|r| ListBoxItem::new(r.key.clone(), r.service.clone()))
            .collect();
        let sidebar = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Services"),
            )
            .child(
                ListBox::new("workbench-sidebar-list", sidebar_items)
                    .selection_mode(SelectionMode::Single)
                    .selected_keys(selected_keys)
                    .on_selection_change(cx.listener(
                        |this, keys: &std::collections::HashSet<SharedString>, _, cx| {
                            this.selected_key = keys.iter().next().cloned();
                            cx.notify();
                        },
                    )),
            )
            .child(
                Button::new("workbench-inspect-btn")
                    .recipe("workbench-cta")
                    .label("Inspect Selected")
                    .on_press(cx.listener(|this, _, _, cx| {
                        this.inspector_open = true;
                        cx.notify();
                    })),
            );

        let main_pane = div().size_full().p_4().child(table);

        let split = ResizablePanelGroup::new("workbench-split")
            .sizes(self.panel_sizes.clone())
            .on_resize(cx.listener(|this, sizes: &[f32], _, cx| {
                this.panel_sizes = sizes.to_vec();
                cx.notify();
            }))
            .panel(
                ResizablePanel::new()
                    .min_size(18.0)
                    .max_size(45.0)
                    .child(sidebar),
            )
            .panel(ResizablePanel::new().min_size(40.0).child(main_pane));

        let sheet_body = match active_record {
            Some(record) => div()
                .flex()
                .flex_col()
                .gap_2()
                .child(format!("Service: {}", record.service))
                .child(format!("Key: {}", record.key))
                .child(format!("Latency: {} ms", record.latency_ms))
                .child(format!("Status: {}", record.status)),
            None => div().child("No service selected."),
        };

        let sheet = Sheet::new("workbench-inspector")
            .placement(DrawerPlacement::Right)
            .title("Service Inspector")
            .is_open(self.inspector_open)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.inspector_open = *open;
                cx.notify();
            }))
            .child(sheet_body);

        app_focus_root(
            div()
                .size_full()
                .flex()
                .flex_col()
                .bg(cx.colors().background)
                .text_color(cx.colors().foreground)
                .on_action(cx.listener(|this, _: &InspectSelected, _, cx| {
                    this.run_command("workspace", "inspect", cx);
                }))
                .on_action(cx.listener(|this, _: &ResetSort, _, cx| {
                    this.run_command("workspace", "reset-sort", cx);
                }))
                .on_action(cx.listener(|this, _: &ToggleDarkMode, _, cx| {
                    this.run_command("view", "toggle-dark", cx);
                }))
                .child(div().px_3().py_2().child(menu_bar))
                .child(div().flex_1().min_h_0().child(split))
                .child(sheet),
            window,
            cx,
        )
    }
}
