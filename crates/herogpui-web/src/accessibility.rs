//! GPUI 0.3.0 skips platform accessibility activation on WASM. Forward live
//! semantic frames to the embedding document and resolve actions against the
//! most recent painted controls. Never accept coordinates from the document.
use super::{APPLICATION, WINDOW};
use gpui::{App, ElementId, Window};
use herogpui_gallery::observer::{Observer, PaintedControl};
use serde_json::json;
use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};
use wasm_bindgen::prelude::*;

#[derive(Default)]
struct Tree {
    published: bool,
    controls: Vec<PaintedControl>,
    focused: Option<usize>,
}

thread_local! {
    static TREE: RefCell<Tree> = RefCell::new(Tree::default());
    static UPDATE: RefCell<Option<js_sys::Function>> = const { RefCell::new(None) };
}

/// Register before launch. Other hosts can continue to call run directly.
#[wasm_bindgen]
pub fn observe_controls(callback: js_sys::Function) {
    UPDATE.set(Some(callback));
}

pub(super) fn install(cx: &mut App) {
    if UPDATE.with_borrow(Option::is_some) {
        cx.set_global(Observer(publish));
    }
}

fn id(path: &[ElementId]) -> String {
    let mut hash = DefaultHasher::new();
    path.hash(&mut hash);
    format!("control-{:016x}", hash.finish())
}

fn publish(controls: Vec<PaintedControl>, window: &Window) {
    // A list and its active option share a keyboard handle. Expose the
    // active descendant even when the viewport was observed first.
    let focused = controls
        .iter()
        .enumerate()
        .filter(|(_, control)| {
            control
                .focus
                .as_ref()
                .and_then(|weak| weak.upgrade())
                .is_some_and(|f| f.is_focused(window))
        })
        .min_by_key(|(_, control)| control.node.role() != gpui::accesskit::Role::ListBoxOption)
        .map(|(index, _)| index);
    // The first frame also names the platform's keyboard input. Publish
    // it even for decorative previews that have no semantic controls.
    if TREE
        .with_borrow(|tree| tree.published && tree.controls == controls && tree.focused == focused)
    {
        return;
    }
    let rows: Vec<_> = controls.iter().enumerate().map(|(index, control)| {
        let n = &control.node;
        let b = control.bounds;
        json!({
            "id": id(&control.path),
            "parents": (1..control.path.len()).rev().map(|i| id(&control.path[..i])).collect::<Vec<_>>(),
            "bounds": [f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height)],
            "focused": focused == Some(index), "focusable": control.focus.is_some(),
            "role": if control.is_separator { "separator".to_owned() } else { format!("{:?}", n.role()) },
            "label": n.label(), "description": n.description(), "placeholder": n.placeholder(),
            "multiselectable": n.is_multiselectable(),
            "disabled": n.is_disabled(), "readonly": n.is_read_only(), "required": n.is_required(),
            "invalid": n.invalid().is_some(), "expanded": n.is_expanded(), "selected": n.is_selected(),
            "toggled": n.toggled().map(|v| format!("{v:?}").to_lowercase()),
            "haspopup": n.has_popup().map(|v| format!("{v:?}").to_lowercase()),
            "current": n.aria_current().map(|v| format!("{v:?}").to_lowercase()),
            "sort": (n.role() == gpui::accesskit::Role::ColumnHeader
                && n.supports_action(gpui::accesskit::Action::Click))
                .then(|| n.sort_direction().map_or_else(|| "none".to_owned(), |v| format!("{v:?}").to_lowercase())),
            "orientation": n.orientation().map(|v| format!("{v:?}").to_lowercase()),
            "level": n.level(), "posinset": n.position_in_set(), "setsize": n.size_of_set(),
            "rowindex": n.row_index(), "colindex": n.column_index(),
            "rowcount": n.row_count(), "colcount": n.column_count(),
            "value": n.value(), "valuenow": n.numeric_value(),
            "valuemin": n.min_numeric_value(), "valuemax": n.max_numeric_value()
        })
    }).collect();
    TREE.set(Tree {
        published: true,
        controls,
        focused,
    });
    let payload = serde_json::to_string(&rows).expect("semantic frame");
    UPDATE.with_borrow(|update| {
        if let Some(update) = update {
            update
                .call1(&JsValue::UNDEFINED, &payload.into())
                .expect("gallery accessibility callback");
        }
    });
}

/// Resolve by path so a stale node cannot activate its replacement by index.
#[wasm_bindgen]
pub fn control_action(key: String, click: bool) {
    let Some((position, focus)) = TREE.with_borrow(|tree| {
        let target = tree
            .controls
            .iter()
            .find(|control| id(&control.path) == key)?;
        if target.node.is_disabled() || target.bounds.is_empty() {
            return None;
        }
        Some((
            target.bounds.center(),
            target.focus.as_ref().and_then(|weak| weak.upgrade()),
        ))
    }) else {
        return;
    };
    APPLICATION.with_borrow(|app| {
        let Some(app) = app else { return };
        app.update(|cx| {
            WINDOW.with_borrow(|handle| {
                if let Some(handle) = handle {
                    // A typed update borrows Gallery. A click can synchronously
                    // invoke a listener that needs to update that same entity.
                    let _ = gpui::AnyWindowHandle::from(*handle).update(cx, |_, window, cx| {
                        if click {
                            herogpui_gallery::activate_at(position, window, cx);
                        } else if let Some(focus) = focus {
                            focus.focus(window, cx);
                        }
                    });
                }
            });
        });
    });
}
