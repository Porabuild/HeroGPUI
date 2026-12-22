use super::*;

// ---------------------------------------------------------------------------
// Focus rings (`status-focused`)
// ---------------------------------------------------------------------------

/// Whether the last input this app saw was a keyboard-control key.
///
/// HeroUI / React Aria treat every non-modifier key, including Escape, as
/// focus-visible. Closing a pointer-opened menu then rings its trigger. This
/// port only turns the modality on for keys that actually switch to keyboard
/// controls; Escape and modifier-only keys leave it alone, and any pointer
/// down turns it off.
pub(super) struct FocusVisible(bool);
impl gpui::Global for FocusVisible {}

#[derive(Default)]
pub(super) struct ActiveKeyboardPresses(
    Vec<(gpui::WindowId, String, gpui::WeakEntity<InteractionState>)>,
);
impl gpui::Global for ActiveKeyboardPresses {}

/// `[data-focus-visible]` — whether a focus ring should be showing.
///
/// A browser rings a control focused by the keyboard and not one focused by a
/// click; React Aria says the same thing with `data-focus-visible`, and 41 of
/// v3's stylesheets style that state. gpui reports *that* an element has focus
/// but not how the focus arrived, so the app root records which kind of input
/// was last seen and every ring in the tree reads it.
/// The shared focus portion of v3 field render props.
///
/// Fields draw their focus chrome from these three values, so content closures
/// receive them rather than re-deriving focus. Components with additional
/// render props embed the same values in their component-specific state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldFocus {
    /// `isFocused` — this control holds the keyboard.
    pub is_focused: bool,
    /// `isFocusWithin` — it or something inside it does.
    pub is_focus_within: bool,
    /// `isFocusVisible` — focused, and the last input was a key.
    pub is_focus_visible: bool,
}

/// v3's *value* render props, as one value.
///
/// `Select.Value`, `Autocomplete.Value` and `ComboBox.Value` all hand their
/// children a function and pass in `{defaultChildren, isPlaceholder,
/// selectedItems, selectedText}`. `defaultChildren` is what the slot would have
/// drawn, so a caller can wrap it instead of rebuilding it -- which is what v3's
/// own examples do (`if (isPlaceholder) return defaultChildren`).
#[non_exhaustive]
pub struct SelectionValue<'a> {
    /// `selectedItems` — the chosen items' text. The order is the component's
    /// selection order: Select walks the collection, while ComboBox and
    /// Autocomplete follow their selection set's insertion order, the way
    /// pinned react-stately 3.49.0's `Set` iterates.
    pub selected_items: &'a [gpui::SharedString],
    /// Where those items sit in the collection, for a caller keyed by index,
    /// in the same order as `selected_items`.
    pub selected_indices: &'a [usize],
    /// The chosen items' keys, in selection insertion order, when the
    /// component's collection is keyed and those keys are distinct from the
    /// labels (`Autocomplete`, `ComboBox`). `Select` is index-keyed and
    /// carries no distinct key here. `selected_items` and `selected_indices`
    /// only contain entries for keys that currently resolve to collection
    /// items, so async-loaded or missing keys can make their lengths differ
    /// from `selected_keys`.
    pub selected_keys: Option<&'a [gpui::SharedString]>,
    /// `selectedText` joins resolved labels with the en-US list conjunction.
    pub selected_text: &'a str,
    /// `isPlaceholder` — nothing is chosen, so the placeholder shows.
    pub is_placeholder: bool,
    /// `defaultChildren` — the element this slot would have drawn.
    pub default_children: gpui::AnyElement,
}

/// v3's interactive render props, as one value.
///
/// Every pressable control in v3 hands its children a function and passes these
/// in: `{isHovered, isPressed, isFocused, isFocusVisible, isSelected,
/// isDisabled}`; Button additionally supplies `isPending`. This port draws
/// each of those states itself, and a component
/// that also takes a content closure hands the same values over rather than
/// leaving a caller to re-derive them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct InteractiveState {
    /// `isHovered` — the pointer is over the control. Known one frame late: gpui
    /// reports a hover to a *handler*, not to the render that draws it.
    pub is_hovered: bool,
    /// `isPressed` — the pointer or activation key is down, likewise one frame late.
    pub is_pressed: bool,
    /// `isFocused`
    pub is_focused: bool,
    /// `isFocusVisible` — focused *and* the last input was a key.
    pub is_focus_visible: bool,
    /// `isSelected` — for the controls where selection is a state.
    pub is_selected: bool,
    /// `isDisabled`
    pub is_disabled: bool,
    /// `isPending` — Button is waiting for an operation while remaining focusable.
    pub is_pending: bool,
    /// `isIndeterminate` — a multi-selection row where some but not all of the
    /// group's keys are chosen.
    pub is_indeterminate: bool,
}

/// Hover and press bits stored in a keyed [`Interaction`] slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct InteractionState {
    pub(crate) hovered: bool,
    pub(crate) pressed: bool,
}

/// Where a control keeps the hover and press it will report next frame.
pub type Interaction = gpui::Entity<InteractionState>;

pub(super) fn has_active_keyboard_press(
    slot: &Interaction,
    window: &gpui::Window,
    cx: &App,
) -> bool {
    let weak = slot.downgrade();
    let window_id = window.window_handle().window_id();
    cx.try_global::<ActiveKeyboardPresses>()
        .is_some_and(|pressed| {
            pressed.0.iter().any(|(active_window, _, interaction)| {
                *active_window == window_id && interaction == &weak
            })
        })
}

pub(super) fn clear_inactive_keyboard_press(
    slot: &Interaction,
    window: &gpui::Window,
    cx: &mut App,
) {
    if !has_active_keyboard_press(slot, window, cx) {
        slot.update(cx, |state, cx| {
            if state.pressed {
                state.pressed = false;
                cx.notify();
            }
        });
    }
}

pub(super) fn drain_window_keyboard_presses(
    key: Option<&str>,
    window: &gpui::Window,
    cx: &mut App,
) {
    if key.is_some_and(|key| !matches!(key, "enter" | "space"))
        || cx.try_global::<ActiveKeyboardPresses>().is_none()
    {
        return;
    }
    let window_id = window.window_handle().window_id();
    let interactions = cx.update_global::<ActiveKeyboardPresses, _>(|pressed, _| {
        let mut released = Vec::new();
        pressed
            .0
            .retain(|(active_window, active_key, interaction)| {
                let matches_key = key.is_none_or(|key| active_key == key);
                if *active_window == window_id && matches_key {
                    released.push(interaction.clone());
                    false
                } else {
                    interaction.upgrade().is_some()
                }
            });
        released
    });
    for interaction in interactions {
        if let Some(interaction) = interaction.upgrade() {
            clear_inactive_keyboard_press(&interaction, window, cx);
        }
    }
}

pub(super) fn release_slot_keyboard_press(
    slot: &Interaction,
    key: &str,
    window: &gpui::Window,
    cx: &mut App,
) {
    if !matches!(key, "enter" | "space") || cx.try_global::<ActiveKeyboardPresses>().is_none() {
        return;
    }
    let window_id = window.window_handle().window_id();
    let weak = slot.downgrade();
    let removed = cx.update_global::<ActiveKeyboardPresses, _>(|pressed, _| {
        let mut hit = false;
        pressed
            .0
            .retain(|(active_window, active_key, interaction)| {
                if *active_window == window_id && active_key == key && interaction == &weak {
                    hit = true;
                    false
                } else {
                    interaction.upgrade().is_some()
                }
            });
        hit
    });
    if removed {
        clear_inactive_keyboard_press(slot, window, cx);
    }
}

pub(super) fn release_active_keyboard_presses(key: &str, window: &gpui::Window, cx: &mut App) {
    drain_window_keyboard_presses(Some(key), window, cx);
}

pub(super) fn release_all_window_keyboard_presses(window: &gpui::Window, cx: &mut App) {
    drain_window_keyboard_presses(None, window, cx);
}

pub(crate) fn begin_keyboard_press(
    slot: &Interaction,
    event: &gpui::KeyDownEvent,
    window: &gpui::Window,
    cx: &mut App,
) {
    if event.is_held || !matches!(event.keystroke.key.as_str(), "enter" | "space") {
        return;
    }
    slot.update(cx, |state, cx| {
        if !state.pressed {
            state.pressed = true;
            cx.notify();
        }
    });
    if cx.try_global::<ActiveKeyboardPresses>().is_none() {
        cx.set_global(ActiveKeyboardPresses::default());
    }
    let window_id = window.window_handle().window_id();
    let weak = slot.downgrade();
    cx.update_global::<ActiveKeyboardPresses, _>(|pressed, _| {
        pressed
            .0
            .retain(|(_, _, interaction)| interaction.upgrade().is_some());
        if !pressed
            .0
            .iter()
            .any(|(w, k, i)| *w == window_id && k == &event.keystroke.key && i == &weak)
        {
            pressed
                .0
                .push((window_id, event.keystroke.key.clone(), weak));
        }
    });
}

/// The keyed [`InteractionState`] slot for one control.
///
/// gpui tells a *handler* about a hover and a press; a render can only read what
/// the last frame recorded, which is why this is a piece of state rather than a
/// question asked during layout.
pub fn interaction(id: gpui::ElementId, window: &mut gpui::Window, cx: &mut App) -> Interaction {
    element_id::own_state(window, cx, &id, |_, _| InteractionState::default())
}

/// Wires the hover and press handlers that keep an [`Interaction`] current.
pub fn track_interaction<T>(el: T, slot: &Interaction) -> T
where
    T: StatefulInteractiveElement + ParentElement,
{
    track_interaction_on_mouse_down(el, slot, |_, _| {})
}

/// Wires [`track_interaction`] and performs component-specific focus work in
/// the same mouse-down handler that records the press.
pub(crate) fn track_interaction_on_mouse_down<T>(
    el: T,
    slot: &Interaction,
    on_mouse_down: impl Fn(&mut gpui::Window, &mut App) + 'static,
) -> T
where
    T: StatefulInteractiveElement + ParentElement,
{
    let hover = slot.clone();
    let down = slot.clone();
    let up = slot.clone();
    let key_down = slot.clone();
    let key_up = slot.clone();
    let capture_key_up = slot.clone();
    let outside_up = slot.clone();
    // This listener is deliberately unconditional, not armed while the slot is
    // pressed: `Window::on_mouse_event` is `debug_assert_paint`-only, so a
    // press-armed registration could not exist until the frame *after* the
    // mouse down, and a release dispatched before that frame completes -- a
    // fast click, or a press dragged outside -- would be missed and leave the
    // slot stuck pressed. gpui 0.2.2 has no pointer capture; the per-frame
    // re-registration is what makes any outside release observable at all.
    let release = gpui::canvas(
        |bounds, _, _| bounds,
        move |_, _, window, _| {
            window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Capture
                    && event.button == gpui::MouseButton::Left
                    && !has_active_keyboard_press(&outside_up, window, cx)
                {
                    outside_up.update(cx, |state, cx| {
                        if state.pressed {
                            state.pressed = false;
                            cx.notify();
                        }
                    });
                }
            });
        },
    )
    .absolute()
    .inset_0();
    el.on_hover(move |over, _, cx| {
        let over = *over;
        hover.update(cx, |state, cx| {
            if state.hovered != over {
                state.hovered = over;
                cx.notify();
            }
        });
    })
    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
        down.update(cx, |state, cx| {
            if !state.pressed {
                state.pressed = true;
                cx.notify();
            }
        });
        on_mouse_down(window, cx);
    })
    .on_mouse_up(gpui::MouseButton::Left, move |_, window, cx| {
        if !has_active_keyboard_press(&up, window, cx) {
            up.update(cx, |state, cx| {
                if state.pressed {
                    state.pressed = false;
                    cx.notify();
                }
            });
        }
    })
    .on_key_down(move |event, window, cx| {
        begin_keyboard_press(&key_down, event, window, cx);
    })
    .capture_key_up(move |event, window, cx| {
        let key = event.keystroke.key.as_str();
        release_slot_keyboard_press(&capture_key_up, key, window, cx);
        release_active_keyboard_presses(key, window, cx);
    })
    .on_key_up(move |event, window, cx| {
        release_slot_keyboard_press(&key_up, event.keystroke.key.as_str(), window, cx);
    })
    .child(release)
}

/// Whether focus rings should currently be shown, i.e. the last interaction was keyboard-driven.
pub fn focus_visible(cx: &App) -> bool {
    cx.try_global::<FocusVisible>().is_some_and(|v| v.0)
}

/// Sets whether focus rings should be shown, refreshing windows when the value changes.
pub fn set_focus_visible(visible: bool, cx: &mut App) {
    if focus_visible(cx) != visible {
        cx.set_global(FocusVisible(visible));
        cx.refresh_windows();
    }
}

/// Whether `target` should paint the keyboard focus ring.
pub(crate) fn shows_focus_ring(target: bool, cx: &App) -> bool {
    target && focus_visible(cx)
}

/// Keys that switch the app into keyboard focus-ring modality.
///
/// Escape dismisses overlays; it is not a switch to keyboard controls.
/// Modifier-only keys also do not count. Any other key does, including Tab,
/// arrows, Enter/Space, typeahead and editing keys.
pub(crate) fn key_enables_focus_visible(key: &str) -> bool {
    !matches!(
        key,
        "escape"
            | "shift"
            | "control"
            | "ctrl"
            | "alt"
            | "option"
            | "meta"
            | "command"
            | "win"
            | "windows"
            | "fn"
            | "function"
    )
}

/// The window-level focus root kept by [`app_focus_root`].
pub(super) struct FocusRoot {
    pub(super) handle: gpui::FocusHandle,
    /// The focused element the root last saw painted inside it. Focus that
    /// stays on it after it has left the tree is focus on nothing.
    pub(super) painted_focus: Option<gpui::WeakFocusHandle>,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
}

/// Records keyboard-versus-pointer input, and moves the focus on Tab.
///
/// Put this on the app's root element once. Three things have to be true for a
/// focus ring to work at all, and this is where they are arranged:
///
/// - **The root holds the focus when nothing else does.** gpui delivers a key
///   event to the focused element and then up through its ancestors; with
///   nothing focused there is no chain, so the very first Tab would go nowhere.
///   The root claims the focus only when the window has no focused handle, or
///   when the focused element was painted inside the root and has since left
///   the tree. A handle focused before it first paints — a view focusing its
///   own handle while its window opens, or a panel focusing a field it has
///   not drawn yet — keeps the focus.
/// - **Tab moves the focus.** In a browser the platform does this. Here the app
///   asks for it, and gpui walks the tab stops in tree order.
/// - **The kind of input is recorded**, because a ring shows only after a
///   keyboard-control key, never after a pointer press or Escape. Both halves
///   run in the capture phase, before the event reaches whatever it landed
///   on — a descendant that stops propagation cannot hide the modality.
pub fn app_focus_root<T>(el: T, window: &mut gpui::Window, cx: &mut App) -> T
where
    T: InteractiveElement,
{
    let state = element_id::own_state(
        window,
        cx,
        &gpui::ElementId::Name("herogpui-focus-root".into()),
        |window, cx| {
            let handle = cx.focus_handle();
            let on_focus_out = cx.on_focus_out(&handle, window, |_, _, window, cx| {
                release_all_window_keyboard_presses(window, cx);
            });
            let on_window_activation = cx.observe_window_activation(window, |_, window, cx| {
                if !window.is_window_active() {
                    release_all_window_keyboard_presses(window, cx);
                }
            });
            FocusRoot {
                handle,
                painted_focus: None,
                _subscriptions: vec![on_focus_out, on_window_activation],
            }
        },
    );
    let root = state.read(cx).handle.clone();
    let claim = match window.focused(cx) {
        None => true,
        Some(focused) if root.contains_focused(window, cx) => {
            state.update(cx, |state, _| {
                state.painted_focus = Some(focused.downgrade());
            });
            false
        }
        Some(focused) => state
            .read(cx)
            .painted_focus
            .as_ref()
            .is_some_and(|painted| *painted == focused),
    };
    if claim {
        window.focus(&root, cx);
    }
    el.track_focus(&root)
        .capture_any_mouse_down(|_, _, cx| set_focus_visible(false, cx))
        .capture_key_down(|event, window, cx| {
            // Keyboard modality is recorded in the capture phase, the way
            // React Aria's document-level keydown listener does it: a
            // descendant that stops propagation on this key still leaves the
            // modality recorded, so its focus move shows the ring.
            if key_enables_focus_visible(&event.keystroke.key) {
                set_focus_visible(true, cx);
            }
            if event.keystroke.key == "escape" && dismiss_captured_escape(window, cx) {
                cx.stop_propagation();
            }
        })
        .on_key_down(|event, window, cx| {
            if event.keystroke.key == "tab" {
                if event.keystroke.modifiers.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
                cx.stop_propagation();
            }
        })
        .capture_key_up(|event, window, cx| {
            release_active_keyboard_presses(event.keystroke.key.as_str(), window, cx);
        })
}

/// A focus handle the Tab key can reach, kept in the window's keyed state.
///
/// gpui registers a tab stop from the **handle's** own `tab_stop` flag; the
/// element's `tab_index` builder only configures a handle the element creates
/// for itself, which a component that has to read its own focus state cannot
/// use. Marking the handle is what makes `window.focus_next(cx)` see it.
pub fn tab_stop_handle(
    id: gpui::ElementId,
    window: &mut gpui::Window,
    cx: &mut App,
) -> gpui::FocusHandle {
    element_id::own_state(window, cx, &id, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

/// v3's `ring-2`: the focus ring's own thickness, shared by the shadow and
/// the overlay spellings of it.
pub(super) const RING_WIDTH: Pixels = gpui::px(2.);

/// The shadows that draw v3's focus ring.
///
/// `status-focused` is `ring-2 ring-focus` over a `ring-offset-2` in the
/// background colour: two rings, the inner one separating the accent from the
/// control. A ring costs no layout here because it is a shadow -- a border would
/// move the content inside it -- and they are painted largest first, since a
/// later shadow paints over an earlier one and that overlap is what carves the
/// gap.
///
/// **The blur cannot be zero.** gpui's shadow shader is a Gaussian integral: it
/// samples over `3 * blur_radius`, so a blur of zero integrates over nothing and
/// paints a completely transparent shadow -- which is why the first version of
/// this drew no ring at all. One pixel is the smallest blur that draws, and it
/// softens the ring's outer edge by about a pixel: the closest this gpui gets to
/// a crisp `ring-2`.
///
/// [`focus_ring_overlay`] is the default spelling now; this one remains for the
/// cases its scalar bands cannot draw, listed there.
pub fn focus_ring_shadows(offset: bool, cx: &App) -> Vec<gpui::BoxShadow> {
    let colors = cx.colors();
    let layout = cx.layout();
    let ring = RING_WIDTH;
    let blur = gpui::px(1.);
    let gap = if offset {
        layout.ring_offset_width
    } else {
        gpui::px(0.)
    };
    let mut shadows = vec![gpui::BoxShadow {
        color: colors.focus,
        offset: gpui::point(gpui::px(0.), gpui::px(0.)),
        blur_radius: blur,
        spread_radius: gap + ring,
        inset: false,
    }];
    if gap > gpui::px(0.) {
        shadows.push(gpui::BoxShadow {
            color: colors.background,
            offset: gpui::point(gpui::px(0.), gpui::px(0.)),
            blur_radius: blur,
            spread_radius: gap,
            inset: false,
        });
    }
    shadows
}

/// The `status-focused` ring as geometry rather than shadow.
///
/// [`focus_ring_shadows`] is a faithful *offset* of the ring, but vanilla gpui
/// gets two things wrong about it that no shadow parameter can fix:
///
/// 1. A spread shadow dilates the element's box while keeping the element's
///    corner *radius*, so the ring's outer corner stays as tight as the
///    element's and reads squarer than CSS, where the outer radius of a ring is
///    `r + gap + ring`.
/// 2. The shadow shader is a Gaussian integral over `3 * blur_radius`, so a
///    blur of zero paints nothing at all and the ring has to carry a one-pixel
///    blur. Tailwind's `ring-2` is a crisp `0 0 0 2px`.
///
/// A hollow SVG stroke follows the outer radius and leaves the control's
/// fill untouched. A separate border covers the optional gap. Both sit in
/// an absolutely positioned child outside the control's layout box.
///
/// The overlay takes neither pointer events nor focus: it has no id, no
/// listeners, no `occlude()`, and no mouse cursor, which is exactly the set
/// `Interactivity::should_insert_hitbox` checks, so it inserts no hitbox and
/// cannot shadow a sibling's hover.
///
/// A ring drawn outside the box is the first thing an `overflow_hidden` parent
/// cuts off, so an element that clips does not host the overlay itself: it
/// becomes the only child of a non-clipping carrier (see
/// [`field_ring_carrier`], and the `Switch` track's) and the overlay hangs
/// there instead. What is left on [`focus_ring_shadows`] is the shape it
/// cannot draw: a control whose four corners do not resolve to one radius --
/// a grouped `Button` or `ToggleButton` `Start`/`End` member, or any member an
/// `sx` refinement makes asymmetric -- since the overlay's bands are built
/// from a scalar, plus the one ring that is interpolated frame by frame
/// (`anim::field_chrome_ramp`'s tracked ring) — but only its in-flow form:
/// a clip-escaping (`ring_escapes_clip`) shell cannot host the ring as a
/// child at all, deferred or not, so the ramp hands the caller this same
/// hollow overlay geometry — opacity-tweened — to hang on the non-clipping
/// carrier instead, where a filled spread shadow would have covered the
/// shell's interior.
/// A ring whose opacity tweens --
/// the colour picker's slider thumb, swatch items, and trigger -- still uses
/// this overlay: the caller animates `.opacity(..)` on the returned child
/// instead of shadow alpha.
pub fn focus_ring_overlay(radius: Pixels, offset: bool, cx: &App) -> Div {
    ring_overlay_in(radius, offset, cx.colors().focus, cx)
}

/// [`focus_ring_overlay`] in an explicit colour, for the field family's
/// `status-invalid-field` ring, which is the same geometry in `danger`.
pub(crate) fn ring_overlay_in(radius: Pixels, offset: bool, color: Hsla, cx: &App) -> Div {
    let gap = if offset {
        cx.layout().ring_offset_width
    } else {
        gpui::px(0.)
    };
    let outer = ring_overlay_band(radius, gap, color);
    if gap > gpui::px(0.) {
        outer.child(ring_overlay_gap(radius, gap, cx.colors().background))
    } else {
        outer
    }
}

/// Keep the same canvas padding and scroll gutters as the shadow fallback.
pub(super) const RING_CANVAS_PADDING: Pixels = gpui::px(3.);

/// Full outward reach of [`focus_ring_overlay`] past the control's edge:
/// offset gap plus stroke width plus canvas padding.
pub(crate) fn focus_ring_reach(cx: &App) -> Pixels {
    cx.layout().ring_offset_width + RING_WIDTH + RING_CANVAS_PADDING
}

/// Scroll-viewport gutter required to keep every edge of a row's focus ring
/// unclipped, with 1px headroom so fractional-DPI pixel snapping never shaves
/// off the outer blur edge.
pub(crate) fn focus_ring_gutter(cx: &App) -> Pixels {
    focus_ring_reach(cx) + gpui::px(1.)
}

/// Inner scroll viewport for non-virtualized popup lists (`Select`, `Menu`)
/// whose rows paint an overlay focus ring outside their border-box.
///
/// The viewport itself extends `gutter` past the panel's content box on all
/// four sides (even when `panel_padding` is zero), and each direct child gets
/// symmetrical `py(gutter)` / negative inter-item vertical margins so its
/// border-box used by `ScrollHandle::scroll_to_item` and the scroll endpoints
/// always preserve the full `gutter` above and below the focused row without
/// altering any row's position or width.
pub(crate) fn focus_guttered_scroll_viewport<I>(
    id: gpui::ElementId,
    scroll: &gpui::ScrollHandle,
    gap: Pixels,
    gutter: Pixels,
    items: I,
) -> gpui::Stateful<Div>
where
    I: IntoIterator<Item = gpui::AnyElement>,
    I::IntoIter: ExactSizeIterator,
{
    let iter = items.into_iter();
    let len = iter.len();
    let mut viewport = gpui::div()
        .id(id)
        .flex()
        .flex_col()
        .gap(gap)
        .overflow_y_scroll()
        .track_scroll(scroll)
        .min_h(gpui::px(0.))
        .flex_shrink(1.);
    if len == 0 {
        return viewport;
    }
    viewport = viewport.px(gutter).mx(-gutter).my(-gutter);
    for (i, item) in iter.enumerate() {
        viewport = viewport.child(
            gpui::div()
                .flex()
                .flex_col()
                .py(gutter)
                .when(i > 0, |el| el.mt(-gutter))
                .when(i + 1 < len, |el| el.mb(-gutter))
                .child(item),
        );
    }
    viewport
}

pub(crate) fn shape_multiline_max_width(
    text: &str,
    font: &gpui::Font,
    text_size: Pixels,
    window: &gpui::Window,
) -> Pixels {
    let mut max_w = gpui::px(0.);
    for raw_line in text.split('\n') {
        let line = raw_line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let run = gpui::TextRun {
            len: line.len(),
            font: font.clone(),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let w = window
            .text_system()
            .shape_line(line.to_owned().into(), text_size, &[run], None)
            .width;
        if w > max_w {
            max_w = w;
        }
    }
    max_w
}
pub(super) fn ring_overlay_radius(width: f32, height: f32, radius: f32) -> f32 {
    let inset = f32::from(RING_WIDTH + RING_CANVAS_PADDING);
    // SVG clamps rx and ry independently. Resolve the shared circular radius
    // first, like CSS/GPUI, so a pill never acquires elliptical ring corners.
    radius
        .min((width - 2. * inset).max(0.) / 2.)
        .min((height - 2. * inset).max(0.) / 2.)
}

pub(super) fn ring_overlay_band(radius: Pixels, gap: Pixels, color: Hsla) -> Div {
    ring_overlay_at(radius, gap, color, 1.)
}

/// Grow the stroke outwards, keeping its inner edge flush against the
/// gap. Quantize only the SVG spread to bound sprite atlas entries during
/// interrupted transitions. Color and opacity stay continuous.
pub(super) fn ring_stroke(progress: f32) -> (f32, f32) {
    let width = f32::from(RING_WIDTH) * (progress.clamp(0., 1.) * 16.).round() / 16.;
    let center = f32::from(RING_WIDTH + RING_CANVAS_PADDING) - width / 2.;
    (width, center)
}

/// Focus-ring stroke geometry and content mask captured from [`ring_overlay_at`].
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct PaintedFocusRing {
    /// Bounds passed to `window.paint_svg` in logical pixels.
    pub bounds: gpui::Bounds<Pixels>,
    /// Active `window.content_mask().bounds` when the ring painted, in logical pixels.
    pub content_mask: gpui::Bounds<Pixels>,
    /// Stroke color passed to `window.paint_svg`.
    pub color: Hsla,
}

#[derive(Clone, Default)]
pub(super) struct PaintedFocusRings(
    std::rc::Rc<std::cell::RefCell<Option<Vec<(gpui::WindowId, PaintedFocusRing)>>>>,
);
impl gpui::Global for PaintedFocusRings {}

/// Draws one frame of `window` with focus-ring capture armed and returns every
/// ring painted by [`ring_overlay_at`] in that window.
#[doc(hidden)]
pub fn capture_painted_focus_rings(
    window: &mut gpui::Window,
    cx: &mut App,
) -> Vec<PaintedFocusRing> {
    let previous = cx.try_global::<PaintedFocusRings>().cloned();
    let rings = PaintedFocusRings(std::rc::Rc::new(std::cell::RefCell::new(Some(Vec::new()))));
    cx.set_global(rings.clone());
    window.refresh();
    window.draw(cx).clear(cx);
    if let Some(prev) = previous {
        cx.set_global(prev);
    } else {
        cx.remove_global::<PaintedFocusRings>();
    }
    let window_id = window.window_handle().window_id();
    rings
        .0
        .borrow_mut()
        .take()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(id, ring)| (id == window_id).then_some(ring))
        .collect()
}

/// HeroUI's ring-2 is a zero-blur box shadow. A rounded SVG stroke has
/// smooth corners without a shadow shader's minimum blur. GPUI caches
/// the monochrome mask by geometry and tints it at draw time.
pub(crate) fn ring_overlay_at(radius: Pixels, gap: Pixels, color: Hsla, progress: f32) -> Div {
    let reach = RING_WIDTH + RING_CANVAS_PADDING;
    let corner = radius + gap;
    let canvas = gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let (width, center) = ring_stroke(progress);
            let sw = w - 2. * center;
            let sh = h - 2. * center;
            if width <= 0. || sw <= 0. || sh <= 0. {
                return;
            }
            if let Some(rings) = cx.try_global::<PaintedFocusRings>() {
                if let Some(entries) = &mut *rings.0.borrow_mut() {
                    entries.push((
                        window.window_handle().window_id(),
                        PaintedFocusRing {
                            bounds,
                            content_mask: window.content_mask().bounds,
                            color,
                        },
                    ));
                }
            }
            let radius = ring_overlay_radius(w, h, f32::from(corner)) + width / 2.;
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect x="{center}" y="{center}" width="{sw}" height="{sh}" rx="{radius}" fill="none" stroke="black" stroke-width="{width}"/></svg>"#
            );
            let key: gpui::SharedString =
                format!("herogpui://focus-ring/{w}x{h}/r{radius}/w{width}").into();
            let _ = window.paint_svg(
                bounds,
                key,
                Some(svg.as_bytes()),
                gpui::TransformationMatrix::unit(),
                color,
                cx,
            );
        },
    )
    .absolute()
    .inset(-reach);
    gpui::div()
        .absolute()
        .inset(-gap)
        .rounded(corner)
        .child(canvas)
}

/// The `ring-offset` band, in the background colour, which is what separates
/// the accent from the control: it fills the carrier's box, `gap` wide from
/// the control's edge outward.
pub(crate) fn ring_overlay_gap(radius: Pixels, gap: Pixels, background: Hsla) -> Div {
    gpui::div()
        .absolute()
        .inset(gpui::px(0.))
        .rounded(radius + gap)
        .border(gap)
        .border_color(background)
}

/// [`with_focus_ring`] for an element that can host the ring as a child.
///
/// `base` is still applied as the element's shadow list whether or not it is
/// focused, because `shadow()` replaces rather than adds; only the *ring* moves
/// from the shadow list into an overlay child. The overlay is appended last so
/// it paints above the element's own content.
pub fn with_focus_ring_overlay<T: Styled + ParentElement>(
    el: T,
    focused: bool,
    offset: bool,
    radius: Pixels,
    base: Vec<gpui::BoxShadow>,
    cx: &App,
) -> T {
    let el = if base.is_empty() { el } else { el.shadow(base) };
    if !focused {
        return el;
    }
    el.child(focus_ring_overlay(radius, offset, cx))
}

/// [`ring_if_focused`] painted as an overlay child instead of a shadow.
pub fn ring_overlay_if_focused<T: Styled + ParentElement>(
    el: T,
    handle: &gpui::FocusHandle,
    offset: bool,
    radius: Pixels,
    base: Vec<gpui::BoxShadow>,
    window: &gpui::Window,
    cx: &App,
) -> T {
    let focused = shows_focus_ring(handle.is_focused(window), cx);
    with_focus_ring_overlay(el, focused, offset, radius, base, cx)
}

/// Keeps Tab inside `scope`, which is v3's `Tab` cycles elements.
///
/// gpui's tab order is the window's: a tab group only *orders* its children, so
/// Tab walks straight out of a dialog and into the page behind it. There is no
/// way to enumerate one subtree's stops either, so the trap is done by moving
/// and checking: step, and if the focus left the scope, come back in from the
/// far end. Reversing means walking forward until the focus leaves and stepping
/// back once, which is bounded so a dialog with no stops of its own cannot spin.
///
/// The step has to be ours rather than the app root's, so this stops
/// propagation: `util::app_focus_root` binds Tab to `focus_next` on a listener
/// higher in the tree, and both firing would move twice.
pub fn trap_tab<T: InteractiveElement>(el: T, scope: &gpui::FocusHandle) -> T {
    let scope = scope.clone();
    el.on_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
        if event.keystroke.key != "tab" {
            return;
        }
        // Stopping propagation also skips the root's `set_focus_visible`, and a
        // trapped Tab that moved the focus without turning the ring on looks
        // like it did nothing at all.
        cx.stop_propagation();
        set_focus_visible(true, cx);
        let back = event.keystroke.modifiers.shift;
        if back {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        if scope.contains_focused(window, cx) {
            return;
        }
        // Out of the scope: re-enter from the other side.
        window.focus(&scope, cx);
        window.focus_next(cx);
        if !scope.contains_focused(window, cx) {
            // No tabbable descendants. Keep subsequent keys in the dialog.
            window.focus(&scope, cx);
            return;
        }
        if !back {
            return;
        }
        // Backwards: walk to the last stop inside, then stop one short.
        for _ in 0..256 {
            window.focus_next(cx);
            if !scope.contains_focused(window, cx) {
                window.focus_prev(cx);
                return;
            }
        }
    })
}

/// v3's *inset* focus ring, as an overlay to hang inside the focused element.
///
/// A table is the exception to `status-focused`: `.table__cell` and
/// `.table__column` are `shadow-[inset_0_0_0_2px_var(--focus)]` with
/// `rounded-lg`, and a focused row draws the same ring split across its cells so
/// it reads as one continuous outline *inside* the row. An outset ring cannot
/// work there -- the next cell is flush against it, so a ring drawn outside is
/// either clipped or, on a transparent cell, bleeds through and fills it (a
/// focused column header came out solid accent).
///
/// gpui has no inset shadow and a border would move the content, so the ring is
/// an absolutely positioned child: it paints over the element and costs no
/// layout. The parent needs `.relative()`.
pub fn inset_focus_ring(cx: &App) -> Div {
    let colors = cx.colors();
    gpui::div()
        .absolute()
        .inset_0()
        .border_2()
        .border_color(colors.focus)
        .rounded(key_radius(cx))
}

/// Applies the focus ring on top of whatever the element already casts.
///
/// `base` is the element's own shadow list, because `shadow()` replaces rather
/// than adds: a focused field that dropped its `field_shadow` would flatten as
/// it took focus.
pub fn with_focus_ring<T: Styled>(
    el: T,
    focused: bool,
    offset: bool,
    base: Vec<gpui::BoxShadow>,
    cx: &App,
) -> T {
    if !focused {
        return if base.is_empty() { el } else { el.shadow(base) };
    }
    let mut all = base;
    all.extend(focus_ring_shadows(offset, cx));
    el.shadow(all)
}

/// The ring a control shows when it holds a keyboard focus.
///
/// The two conditions v3's selector has: the element is focused, *and* the focus
/// came from the keyboard.
pub fn ring_if_focused<T: Styled>(
    el: T,
    handle: &gpui::FocusHandle,
    offset: bool,
    base: Vec<gpui::BoxShadow>,
    window: &gpui::Window,
    cx: &App,
) -> T {
    let focused = shows_focus_ring(handle.is_focused(window), cx);
    with_focus_ring(el, focused, offset, base, cx)
}

/// The last laid-out bounds of a focused HeroGPUI control in each window.
/// GPUI exposes the focus handle and prepaint bounds separately, so controls
/// record the pair for keyboard ContextMenu placement. Weak handles prevent
/// the registry from keeping retired controls alive.
#[derive(Clone, Default)]
struct FocusedBounds(
    std::rc::Rc<
        std::cell::RefCell<
            std::collections::HashMap<
                gpui::WindowId,
                (gpui::WeakFocusHandle, gpui::Bounds<Pixels>),
            >,
        >,
    >,
);

impl gpui::Global for FocusedBounds {}

/// Records `el`'s laid-out bounds under `handle` so keyboard
/// [`ContextMenu`](crate::ContextMenu) (`Shift+F10` / Menu key) anchors below
/// the active sub-element instead of falling back to the outer container.
///
/// Composite and roving-focus custom widgets whose `FocusHandle` lives on an
/// outer container should wrap only the currently active child element when
/// `handle.is_focused(window)` holds; unfocused calls return `el` unchanged.
/// A stale prepaint cannot anchor a later focus because lookup checks handle
/// identity.
#[must_use]
pub fn record_focus_bounds<T: ParentElement>(
    el: T,
    handle: &gpui::FocusHandle,
    window: &gpui::Window,
    cx: &mut App,
) -> T {
    if !handle.is_focused(window) {
        return el;
    }
    let registry = if let Some(registry) = cx.try_global::<FocusedBounds>() {
        registry.clone()
    } else {
        let registry = FocusedBounds::default();
        cx.set_global(registry.clone());
        registry
    };
    let weak = handle.downgrade();
    el.child(
        gpui::canvas(
            move |bounds, window, _| {
                registry
                    .0
                    .borrow_mut()
                    .insert(window.window_handle().window_id(), (weak, bounds));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0(),
    )
}

/// Bounds recorded in the last prepaint for this window's current focus.
pub(crate) fn focused_element_bounds(
    window: &gpui::Window,
    cx: &App,
) -> Option<gpui::Bounds<Pixels>> {
    let focused = window.focused(cx)?;
    let registry = cx.try_global::<FocusedBounds>()?;
    let bounds = registry.0.borrow();
    let (handle, bounds) = bounds.get(&window.window_handle().window_id())?;
    (*handle == focused).then_some(*bounds)
}
