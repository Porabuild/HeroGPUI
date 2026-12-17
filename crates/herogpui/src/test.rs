//! A headless UI test kit for applications built on HeroGPUI (HeroGPUI
//! extension; `test-support` feature).
//!
//! It is the public form of the harness HeroGPUI's own behaviour tests use:
//! open one real window on GPUI's headless test platform with the theme
//! installed, find elements by their **debug selector**, and drive them with
//! simulated clicks, keys and text.
//!
//! Elements are addressed by `.debug_selector(|| "name".into())`, which GPUI
//! records in debug and `test-support` builds only (it is a no-op in release
//! builds). GPUI keeps no public element-id → bounds map, so an element you
//! want to address needs a selector; wrap a component in a `div()` that
//! carries one when the component sets none of its own.
//!
//! ```
//! # #[cfg(feature = "components")] {
//! use herogpui::test::{open_window, TestWindowExt};
//! use herogpui::*;
//!
//! struct Counter(usize);
//!
//! impl Render for Counter {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
//!         div().child(
//!             div().debug_selector(|| "save".into()).child(
//!                 Button::new("save")
//!                     .label("Save")
//!                     .on_press(cx.listener(|this, _, _, cx| {
//!                         this.0 += 1;
//!                         cx.notify();
//!                     })),
//!             ),
//!         )
//!     }
//! }
//!
//! let mut app = TestAppContext::single();
//! let (view, cx) = open_window(&mut app, |_, _| Counter(0));
//! cx.click("save");
//! assert_eq!(view.read_with(cx, |c, _| c.0), 1);
//! # }
//! ```
//!
//! Harness facts worth knowing (they are GPUI's, not this kit's):
//!
//! - GPUI activates a focused element on key **up**; [`TestWindowExt::press`](crate::test::TestWindowExt::press)
//!   sends the matching key-up after the keystrokes, which bare
//!   `simulate_keystrokes` does not.
//! - Hit testing uses the last rendered frame, so every helper here redraws
//!   and parks the executor after its event.
//! - The test platform has no asset source, so `svg()` icons draw nothing;
//!   that does not affect layout or events.

use std::cell::RefCell;
use std::collections::HashSet;

use gpui::{
    point, px, Bounds, Context, KeyUpEvent, Keystroke, Modifiers, MouseButton, Pixels, Point,
    Render, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, VisualTestContext, Window,
};

thread_local! {
    // `VisualTestContext::debug_bounds` takes a `&'static str`. Interning
    // leaks each distinct selector once per thread, which a test binary can
    // afford; a new allocation per lookup would leak on every call.
    static SELECTORS: RefCell<HashSet<&'static str>> = RefCell::new(HashSet::new());
}

fn intern(selector: &str) -> &'static str {
    SELECTORS.with_borrow_mut(|set| {
        if let Some(found) = set.get(selector) {
            return *found;
        }
        let leaked: &'static str = Box::leak(selector.to_owned().into_boxed_str());
        set.insert(leaked);
        leaked
    })
}

/// Initializes HeroGPUI ([`crate::init`]), opens one window whose root view
/// `build` returns, draws it, and parks the pointer outside the window so
/// nothing starts hovered. Returns the view and the window's context.
pub fn open_window<V, F>(
    cx: &mut TestAppContext,
    build: F,
) -> (gpui::Entity<V>, &mut VisualTestContext)
where
    V: Render + 'static,
    F: FnOnce(&mut Window, &mut Context<'_, V>) -> V,
{
    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(build);
    cx.simulate_mouse_move(point(px(-100.), px(-100.)), None, Modifiers::none());
    cx.run_until_parked();
    (view, cx)
}

#[cfg(feature = "components")]
pub use gpui::accesskit::{HasPopup, Role, SortDirection, Toggled};

/// A semantic control captured from a rendered HeroGPUI frame (`components` feature).
#[cfg(feature = "components")]
#[derive(Clone, Debug)]
pub struct SemanticNode {
    /// AccessKit role of the control.
    pub role: Role,
    /// Accessible label (`aria-label` or derived label text).
    pub label: Option<String>,
    /// Accessible description (`aria-describedby` / field description/error).
    pub description: Option<String>,
    /// Current string value, when the control exposes one.
    pub value: Option<String>,
    /// Current numeric value (`Slider`, `ProgressBar`, `Meter`, `NumberField`).
    pub numeric_value: Option<f64>,
    /// Window coordinates painted for this control.
    pub bounds: Bounds<Pixels>,
    /// Whether the control is disabled.
    pub is_disabled: bool,
    /// Expanded/collapsed state for disclosure/trigger controls.
    pub is_expanded: Option<bool>,
    /// Selected state for selectable rows, tabs, or option cells.
    pub is_selected: Option<bool>,
    /// Toggle/check state for switches, checkboxes, and checkable items.
    pub toggled: Option<Toggled>,
    /// Popup type when this control opens a popup menu, listbox, or dialog.
    pub has_popup: Option<HasPopup>,
    /// Column sort direction on sorted table headers.
    pub sort_direction: Option<SortDirection>,
}

#[cfg(feature = "components")]
impl SemanticNode {
    fn from_painted(painted: herogpui_components::a11y::observer::PaintedControl) -> Self {
        let node = &painted.node;
        Self {
            role: node.role(),
            label: node.label().map(str::to_owned),
            description: node.description().map(str::to_owned),
            value: node.value().map(str::to_owned),
            numeric_value: node.numeric_value(),
            bounds: painted.bounds,
            is_disabled: node.is_disabled(),
            is_expanded: node.is_expanded(),
            is_selected: node.is_selected(),
            toggled: node.toggled(),
            has_popup: node.has_popup(),
            sort_direction: node.sort_direction(),
        }
    }

    /// Center point of this control's painted bounds in window coordinates.
    pub fn center(&self) -> Point<Pixels> {
        self.bounds.center()
    }
}

/// Selector-addressed and semantic input and queries on a test window.
pub trait TestWindowExt {
    /// Redraws the window and runs every pending task.
    fn settle(&mut self);
    /// The last-rendered bounds of the element with this debug selector.
    fn find(&mut self, selector: &str) -> Option<Bounds<Pixels>>;
    /// Like [`find`](Self::find), but panics naming the missing selector.
    fn expect(&mut self, selector: &str) -> Bounds<Pixels>;
    /// A left click at the centre of the element with this selector.
    fn click(&mut self, selector: &str);
    /// A left click at window coordinates.
    fn click_at(&mut self, position: Point<Pixels>);
    /// Moves the pointer to the centre of the element with this selector.
    fn hover(&mut self, selector: &str);
    /// Space-separated keystrokes (`"tab enter"`, `"cmd-a"`), then the
    /// key-up of the last one, so a focused control activates.
    fn press(&mut self, keys: &str);
    /// Types `text` into the focused input, as an IME commit would.
    fn type_text(&mut self, text: &str);
    /// Scrolls by `delta` pixels over the element with this selector
    /// (negative `y` scrolls down).
    fn scroll(&mut self, selector: &str, delta: Point<Pixels>);
    /// Returns all semantic nodes painted in the current frame.
    #[cfg(feature = "components")]
    fn semantic_nodes(&mut self) -> Vec<SemanticNode>;
    /// Returns every painted semantic node matching `role` and optional exact `label`.
    #[cfg(feature = "components")]
    fn by_role(&mut self, role: Role, label: Option<&str>) -> Vec<SemanticNode>;
    /// Returns the single painted semantic node matching `role` and exact `label`,
    /// or panics listing what was painted.
    #[cfg(feature = "components")]
    fn get_by_role(&mut self, role: Role, label: &str) -> SemanticNode;
    /// Clicks the center of the unique semantic node matching `role` and `label`.
    #[cfg(feature = "components")]
    fn click_by_role(&mut self, role: Role, label: &str);
}

impl TestWindowExt for VisualTestContext {
    fn settle(&mut self) {
        self.update(|window, _| window.refresh());
        self.run_until_parked();
    }

    fn find(&mut self, selector: &str) -> Option<Bounds<Pixels>> {
        self.settle();
        self.debug_bounds(intern(selector))
    }

    fn expect(&mut self, selector: &str) -> Bounds<Pixels> {
        self.find(selector)
            .unwrap_or_else(|| panic!("no element with debug selector {selector:?} was rendered"))
    }

    fn click(&mut self, selector: &str) {
        let center = self.expect(selector).center();
        self.click_at(center);
    }

    fn click_at(&mut self, position: Point<Pixels>) {
        self.simulate_mouse_move(position, None, Modifiers::none());
        self.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
        self.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
        self.settle();
    }

    fn hover(&mut self, selector: &str) {
        let center = self.expect(selector).center();
        self.simulate_mouse_move(center, None, Modifiers::none());
        self.settle();
    }

    fn press(&mut self, keys: &str) {
        self.simulate_keystrokes(keys);
        if let Some(last) = keys.split_whitespace().next_back() {
            let os = self.cx.read(|app| app.platform_info().os);
            let keystroke = Keystroke::parse_with_os(last, os)
                .unwrap_or_else(|err| panic!("unparseable keystroke {last:?}: {err}"));
            self.simulate_event(KeyUpEvent { keystroke });
        }
        self.settle();
    }

    fn type_text(&mut self, text: &str) {
        self.simulate_input(text);
        self.settle();
    }

    fn scroll(&mut self, selector: &str, delta: Point<Pixels>) {
        let center = self.expect(selector).center();
        self.simulate_mouse_move(center, None, Modifiers::none());
        self.simulate_event(ScrollEvent {
            position: center,
            delta: ScrollDelta::Pixels(delta),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        });
        self.settle();
    }

    #[cfg(feature = "components")]
    fn semantic_nodes(&mut self) -> Vec<SemanticNode> {
        self.settle();
        self.update(|window, cx| {
            herogpui_components::a11y::observer::snapshot_window(window, cx)
                .into_iter()
                .map(SemanticNode::from_painted)
                .collect()
        })
    }

    #[cfg(feature = "components")]
    fn by_role(&mut self, role: Role, label: Option<&str>) -> Vec<SemanticNode> {
        self.semantic_nodes()
            .into_iter()
            .filter(|node| {
                node.role == role && label.is_none_or(|l| node.label.as_deref() == Some(l))
            })
            .collect()
    }

    #[cfg(feature = "components")]
    fn get_by_role(&mut self, role: Role, label: &str) -> SemanticNode {
        let all = self.semantic_nodes();
        let mut matches: Vec<SemanticNode> = all
            .iter()
            .filter(|node| node.role == role && node.label.as_deref() == Some(label))
            .cloned()
            .collect();
        if matches.len() == 1 {
            return matches.remove(0);
        }
        let summary: Vec<String> = all
            .iter()
            .map(|n| format!("({:?}, {:?})", n.role, n.label))
            .collect();
        panic!(
            "expected 1 semantic node for role={role:?} label={label:?}, found {}: [{}]",
            matches.len(),
            summary.join(", ")
        );
    }

    #[cfg(feature = "components")]
    fn click_by_role(&mut self, role: Role, label: &str) {
        let center = self.get_by_role(role, label).center();
        self.click_at(center);
    }
}
