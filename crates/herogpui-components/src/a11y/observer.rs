//! Optional gallery adapter for hosts where GPUI cannot activate AccessKit.
//! Collect semantic properties in the same builder calls as the native node.
//! A transparent, absolutely positioned leaf supplies the actual path, clip
//! and geometry at paint time. Nothing is inserted without an observer.
use gpui::{
    accesskit::Node, App, Bounds, Element, ElementId, FocusHandle, GlobalElementId,
    InspectorElementId, LayoutId, ParentElement, Pixels, Refineable, Styled, WeakFocusHandle,
    Window,
};
use std::cell::RefCell;

/// A semantic node painted in the current gallery frame.
#[derive(PartialEq)]
pub struct PaintedControl {
    pub path: Vec<ElementId>,
    pub bounds: Bounds<Pixels>,
    pub node: Node,
    // AccessKit has no role for a non-interactive rule. Keep its DOM
    // semantics distinct from an actionable splitter.
    pub is_separator: bool,
    pub focus: Option<WeakFocusHandle>,
}

/// Single-window gallery sink. Each frame starts with an empty list, even
/// when navigation has removed every control.
pub struct Observer(pub fn(Vec<PaintedControl>, &Window));
impl gpui::Global for Observer {}

#[derive(Default)]
struct Frame(RefCell<Vec<PaintedControl>>);
impl gpui::Global for Frame {}

pub fn begin_frame(window: &Window, cx: &mut App) {
    let Some(Observer(send)) = cx.try_global::<Observer>() else {
        return;
    };
    let send = *send;
    cx.default_global::<Frame>().0.get_mut().clear();
    window.defer(cx, move |window, cx| {
        let nodes = take_frame_nodes(cx);
        send(nodes, window);
    });
}

fn take_frame_nodes(cx: &mut App) -> Vec<PaintedControl> {
    let mut nodes = cx.default_global::<Frame>().0.take();
    // A plain grid has no aria-rowcount. Its mounted rows must stay in
    // the tree as the viewport moves. Virtual grids publish a count
    // instead and should never announce their overscan rows.
    if nodes
        .iter()
        .any(|entry| entry.bounds.size.height == gpui::px(0.))
    {
        let retain: Vec<bool> = {
            let grids: Vec<(&[ElementId], bool)> = nodes
                .iter()
                .filter(|entry| {
                    matches!(entry.node.role(), super::Role::Grid | super::Role::TreeGrid)
                })
                .map(|entry| (entry.path.as_slice(), entry.node.row_count().is_none()))
                .collect();
            nodes
                .iter()
                .map(|entry| {
                    entry.bounds.size.height > gpui::px(0.)
                        || grids
                            .iter()
                            .filter(|(gp, _)| {
                                !gp.is_empty()
                                    && entry.path.len() > gp.len()
                                    && entry.path.starts_with(gp)
                            })
                            .max_by_key(|(gp, _)| gp.len())
                            .is_some_and(|(_, keep_zero)| *keep_zero)
                })
                .collect()
        };
        let mut idx = 0;
        nodes.retain(|_| {
            let keep = retain[idx];
            idx += 1;
            keep
        });
    }
    nodes
}

// The builder methods don't take an App. Scope collection to the synchronous
// builder closure, restoring any outer control even on an early unwind.
thread_local! {
    static NODE: RefCell<Option<Node>> = const { RefCell::new(None) };
}
struct Restore(Option<Node>);
impl Drop for Restore {
    fn drop(&mut self) {
        NODE.set(self.0.take());
    }
}

pub(super) fn write(f: impl FnOnce(&mut Node)) {
    NODE.with_borrow_mut(|current| {
        if let Some(node) = current {
            f(node);
        }
    });
}

pub(super) fn observe<E: ParentElement>(
    element: E,
    focus: Option<&FocusHandle>,
    viewport: Option<&gpui::ScrollHandle>,
    configure: impl FnOnce(E) -> E,
) -> E {
    let _restore = Restore(NODE.replace(Some(Node::new(super::Role::GenericContainer))));
    let element = configure(element);
    let node = NODE.take().expect("inside the control builder");
    element.child(Marker {
        entry: Some((node, focus.map(FocusHandle::downgrade))),
        viewport: viewport.cloned(),
        is_separator: false,
    })
}

pub(crate) fn separator<E: ParentElement>(
    element: E,
    orientation: herogpui_core::Orientation,
) -> E {
    let mut node = Node::new(super::Role::GenericContainer);
    node.set_orientation(match orientation {
        herogpui_core::Orientation::Horizontal => gpui::accesskit::Orientation::Horizontal,
        herogpui_core::Orientation::Vertical => gpui::accesskit::Orientation::Vertical,
    });
    element.child(Marker {
        entry: Some((node, None)),
        viewport: None,
        is_separator: true,
    })
}

struct Marker {
    viewport: Option<gpui::ScrollHandle>,
    entry: Option<(Node, Option<WeakFocusHandle>)>,
    is_separator: bool,
}

impl Element for Marker {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some("herogpui-semantic-bounds".into())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = gpui::Style::default();
        style.refine(&gpui::StyleRefinement::default().absolute().inset_0());
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some((node, focus)) = self.entry.take() else {
            return;
        };
        let Some((_, path)) = id.and_then(|id| id.split_last()) else {
            return;
        };
        // Keep mounted row and column structure in reading order with
        // empty hit bounds. Interactive children still require visibility.
        let bounds = self
            .viewport
            .as_ref()
            .map_or(bounds, gpui::ScrollHandle::bounds);
        let mask = window.content_mask().bounds;
        let mounted = !mask.is_empty() && !bounds.is_empty();
        let column = node.column_index().is_some()
            && matches!(
                node.role(),
                super::Role::ColumnHeader | super::Role::RowHeader | super::Role::GridCell
            );
        let bounds = bounds.intersect(&mask);
        if !bounds.is_empty() || (mounted && (column || node.role() == super::Role::Row)) {
            if let Some(frame) = cx.try_global::<Frame>() {
                frame.0.borrow_mut().push(PaintedControl {
                    path: path.to_vec(),
                    is_separator: self.is_separator,
                    bounds,
                    node,
                    focus,
                });
            }
        }
    }
}

/// Captures one frame of semantic controls for `window` without altering the
/// caller's existing [`Observer`] installation.
#[doc(hidden)]
pub fn snapshot_window(window: &mut Window, cx: &mut App) -> Vec<PaintedControl> {
    let previous = cx.try_global::<Observer>().map(|Observer(send)| *send);
    cx.set_global(Observer(|_, _| {}));
    cx.default_global::<Frame>().0.get_mut().clear();
    window.refresh();
    window.draw(cx).clear(cx);
    let nodes = take_frame_nodes(cx);
    if let Some(prev) = previous {
        cx.set_global(Observer(prev));
    } else {
        cx.remove_global::<Observer>();
    }
    nodes
}
