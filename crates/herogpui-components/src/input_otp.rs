//! InputOTP — port of `@heroui/input-otp`.

use std::{cell::Cell, ops::Range, rc::Rc, time::Duration};

use gpui::{
    prelude::*, px, Animation, AnimationExt, AnyElement, App, Entity, FocusHandle, Focusable,
    IntoElement, KeyDownEvent, Pixels, RenderOnce, SharedString, Styled, Window,
};
use herogpui_core::{element_id, FieldVariant};
use herogpui_theme::ActiveTheme;

use crate::a11y::{A11y as _, ControlA11y as _, ControlState};
use crate::input::{char_to_utf16, utf16_to_char};

/// Which characters an OTP cell accepts (`pattern`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OtpPattern {
    /// `0-9` — the v3 default.
    #[default]
    Digits,
    /// `0-9A-Za-z`
    Alphanumeric,
    /// Any printable character.
    Any,
}

impl OtpPattern {
    /// Every pattern, in display order.
    pub const ALL: [OtpPattern; 3] = [
        OtpPattern::Digits,
        OtpPattern::Alphanumeric,
        OtpPattern::Any,
    ];

    /// Whether `ch` may be entered into a cell.
    pub fn accepts(self, ch: char) -> bool {
        self.predicate()(ch)
    }

    fn predicate(self) -> fn(char) -> bool {
        match self {
            OtpPattern::Digits => |ch| ch.is_ascii_digit(),
            OtpPattern::Alphanumeric => |ch| ch.is_ascii_alphanumeric(),
            OtpPattern::Any => |ch| !ch.is_control(),
        }
    }

    /// The display name of this pattern.
    pub fn label(self) -> &'static str {
        match self {
            OtpPattern::Digits => "Digits",
            OtpPattern::Alphanumeric => "Alphanumeric",
            OtpPattern::Any => "Any",
        }
    }
}

/// State of an OTP input: the entered characters, the cursor and focus.
pub struct OtpState {
    cells: Vec<char>,
    marked: Option<(Range<usize>, String)>,
    cursor: usize,
    pub(crate) focus_handle: FocusHandle,
    /// Disabled native controls are omitted from FormData and native form validation.
    /// Written by `InputOTP::render` for the registered FormField to read.
    is_successful: bool,
    /// Resolved component validation, read by native Form submission.
    validity: crate::validation::Validity,
    /// Server messages routed to this field by its `Form`'s
    /// `validationErrors` record (`form.rs`). The form writes them on a new
    /// record; an accepted edit in any cell clears them — v3: "displayed
    /// immediately and cleared when user modifies the field".
    routed_errors: Vec<SharedString>,
    /// The delivery receipt for `routed_errors`: the record revision these
    /// messages last came from, `0` before anything arrived. The form's
    /// delivery consults it — a record the receipt already names is a clone
    /// of one already delivered and re-arms nothing — and an accepted edit
    /// clears the messages without rewinding it, so the next frame's clone
    /// cannot resurrect what the keystroke answered.
    routed_revision: u64,
}

impl OtpState {
    /// Fills the cells from `code`, padding with blanks and dropping any
    /// overflow.
    pub fn set_code(&mut self, code: &str) {
        self.marked = None;
        let len = self.cells.len();
        let mut chars = code.chars();
        for cell in &mut self.cells {
            *cell = chars.next().unwrap_or(' ');
        }
        self.cursor = code.chars().count().min(len.saturating_sub(1));
    }

    /// `length` = number of cells (HeroUI default 4).
    pub fn with_length(cx: &mut App, length: usize) -> Self {
        Self {
            cells: vec![' '; length.max(1)],
            cursor: 0,
            marked: None,
            // A field is a tab stop: the handle carries that, not the element.
            focus_handle: cx.focus_handle().tab_stop(true),
            is_successful: true,
            validity: crate::validation::Validity::default(),
            routed_errors: Vec::new(),
            routed_revision: 0,
        }
    }

    /// Returns the entered characters as a string, omitting empty cells.
    pub fn code(&self) -> String {
        self.cells.iter().filter(|c| **c != ' ').collect()
    }

    // Internal holes have to occupy a position in the IME mirror, even
    // though code() omits them from the submitted value.
    fn mirror(&self) -> String {
        let filled = self
            .cells
            .iter()
            .rposition(|ch| *ch != ' ')
            .map_or(0, |i| i + 1);
        self.cells[..filled.max(self.cursor)].iter().collect()
    }

    /// Returns whether every cell is filled.
    pub fn is_complete(&self) -> bool {
        self.cells.iter().all(|c| *c != ' ')
    }

    /// Empties every cell and resets the cursor.
    pub fn clear(&mut self) {
        self.cells.iter_mut().for_each(|c| *c = ' ');
        self.marked = None;
        self.cursor = 0;
    }

    pub(crate) fn is_successful(&self) -> bool {
        self.is_successful
    }

    pub(crate) fn set_successful(&mut self, is_successful: bool) {
        self.is_successful = is_successful;
    }

    pub(crate) fn validity(&self) -> &crate::validation::Validity {
        &self.validity
    }

    pub(crate) fn set_validity(&mut self, validity: crate::validation::Validity) {
        self.validity = validity;
    }

    /// The server messages the form routed to this field, as last written by
    /// the form's `validationErrors` delivery — what this field's error slot
    /// renders. Empty once an accepted edit suppressed them or a reset hid
    /// them.
    pub fn routed_errors(&self) -> &[SharedString] {
        &self.routed_errors
    }

    /// The delivery receipt beside [`Self::routed_errors`] — the record
    /// revision these messages last came from, `0` before any delivery.
    pub(crate) fn routed_revision(&self) -> u64 {
        self.routed_revision
    }

    /// Replaces the routed server messages *and* the receipt that names the
    /// record they came from, in one update. Guarded by the caller, which
    /// compares the receipt before writing so a render cannot notify-loop.
    pub(crate) fn set_routed(&mut self, messages: Vec<SharedString>, revision: u64) {
        self.routed_errors = messages;
        self.routed_revision = revision;
    }

    /// Suppresses the routed server messages after an accepted edit. The
    /// delivery receipt is deliberately untouched — the record that delivered
    /// already named this field, so the next frame's clone must not resurrect
    /// what the keystroke answered.
    pub(crate) fn clear_routed_errors(&mut self) {
        self.routed_errors.clear();
    }
}

impl Focusable for OtpState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

type OnComplete = std::sync::Arc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

/// An accepted edit — a typed digit, a paste, a backspace that removed
/// something — suppresses the routed server messages (v3: server errors are
/// "cleared when user modifies the field"). A rejected keystroke is not an
/// edit and clears nothing.
fn suppress_routed_errors(state: &Entity<OtpState>, cx: &mut App) {
    if !state.read(cx).routed_errors().is_empty() {
        state.update(cx, |state, cx| {
            state.clear_routed_errors();
            cx.notify();
        });
    }
}

/// An accepted edit also refreshes the stored validity mirror. `render`
/// writes that mirror, so without this it is one frame old — and a
/// completion handler may submit the form synchronously (the one-time-code
/// auto-submit v3's `onComplete` invites) before any frame catches up. The
/// routed messages the edit just suppressed are left out, so the mirror
/// says what the field says *now*: its own `isInvalid`, `validationErrors`
/// and `validate` against the current code.
fn refresh_stored_validity(
    state: &Entity<OtpState>,
    is_invalid: bool,
    validation_errors: &[SharedString],
    validate: Option<&crate::validation::Validator<str>>,
    cx: &mut App,
) {
    let code: String = state.read(cx).code();
    let validity = crate::validation::resolve(
        is_invalid,
        validation_errors,
        validate.and_then(|f| f(code.as_str())),
        None,
    );
    if state.read(cx).validity() != &validity {
        state.update(cx, |s, _| s.set_validity(validity));
    }
}

/// The platform text system can commit a whole code without a keydown
/// (mobile keyboard, IME, or browser insertion). Keep one editor for it,
/// keyboard input and paste so validation always runs before callbacks.
#[derive(Clone)]
struct OtpEditor {
    state: Entity<OtpState>,
    slots: Rc<Vec<Cell<gpui::Bounds<Pixels>>>>,
    pattern: fn(char) -> bool,
    paste_transformer: Option<std::sync::Arc<dyn Fn(&str) -> String>>,
    on_change: Option<OnComplete>,
    on_complete: Option<OnComplete>,
    is_invalid: bool,
    errors: Vec<SharedString>,
    validate: Option<crate::validation::Validator<str>>,
}

impl OtpEditor {
    fn notify_edit(&self, complete: bool, window: &mut Window, cx: &mut App) {
        suppress_routed_errors(&self.state, cx);
        refresh_stored_validity(
            &self.state,
            self.is_invalid,
            &self.errors,
            self.validate.as_ref(),
            cx,
        );
        let code = self.state.read(cx).code();
        if let Some(cb) = &self.on_change {
            cb(&code, window, cx);
        }
        if complete {
            if let Some(cb) = &self.on_complete {
                cb(&code, window, cx);
            }
        }
    }

    fn edit(
        &self,
        range: Option<Range<usize>>,
        text: &str,
        pasted: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.state.read(cx).is_successful() {
            return;
        }
        let mut chars = text.chars().filter(|ch| (self.pattern)(*ch)).peekable();
        if !text.is_empty() && chars.peek().is_none() {
            return;
        }
        let (changed, complete) = self.state.update(cx, |s, cx| {
            let was_complete = s.is_complete();
            let mut changed = false;
            let mut start = s.cursor;
            if let Some(range) = range {
                let value = s.mirror();
                let first = utf16_to_char(&value, range.start);
                start = first.min(s.cells.len() - 1);
                let end = utf16_to_char(&value, range.end);
                if end > first {
                    let selected = &mut s.cells[first..end];
                    changed = selected.iter().any(|ch| *ch != ' ');
                    selected.fill(' ');
                }
            }
            for (slot, ch) in s.cells[start..].iter_mut().zip(chars) {
                *slot = ch;
                start += 1;
                changed = true;
            }
            if changed {
                s.cursor = start.min(s.cells.len() - 1);
                s.marked = None;
                cx.notify();
            }
            (changed, s.is_complete() && (!pasted || !was_complete))
        });
        if changed {
            self.notify_edit(complete, window, cx);
        }
    }

    fn paste_code(&self, text: &str, window: &mut Window, cx: &mut App) {
        if let Some(transform) = &self.paste_transformer {
            self.edit(None, &transform(text), true, window, cx);
        } else {
            self.edit(None, text, true, window, cx);
        }
    }

    fn nearest(&self, x: Pixels) -> usize {
        self.slots
            .iter()
            .enumerate()
            .min_by_key(|(_, slot)| (slot.get().center().x - x).abs())
            .map_or(0, |(i, _)| i)
    }
}

impl gpui::InputHandler for OtpEditor {
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::UTF16Selection> {
        let s = self.state.read(cx);
        let value = s.mirror();
        let cursor = char_to_utf16(&value, s.cursor);
        // The next edit replaces an occupied slot. Select its full UTF-16
        // extent so the platform mirror also overwrites that character.
        let end = char_to_utf16(&value, s.cursor + 1);
        Some(gpui::UTF16Selection {
            range: cursor..end,
            reversed: false,
        })
    }
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<String> {
        let value = self.state.read(cx).mirror();
        let start = utf16_to_char(&value, range.start);
        let end = utf16_to_char(&value, range.end).max(start);
        *actual = Some(char_to_utf16(&value, start)..char_to_utf16(&value, end));
        Some(value.chars().skip(start).take(end - start).collect())
    }
    fn text_length_utf16(&mut self, _: &mut Window, cx: &mut App) -> Option<usize> {
        Some(self.state.read(cx).mirror().encode_utf16().count())
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        let marked = self.state.update(cx, |s, _| s.marked.take());
        if marked.is_some() && text.is_empty() {
            return;
        }
        self.edit(
            marked.map(|(range, _)| range).or(range),
            text,
            false,
            window,
            cx,
        );
    }
    fn paste(&mut self, item: gpui::ClipboardItem, window: &mut Window, cx: &mut App) {
        if let Some(text) = item.text() {
            self.paste_code(&text, window, cx);
        }
    }
    // Do not submit or validate a partial composition. GPUI web checks for
    // a marked range before it sends the final compositionend text.
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let range = range.or_else(|| self.selected_text_range(false, window, cx).map(|s| s.range));
        self.state
            .update(cx, |s, _| s.marked = range.map(|r| (r, text.to_owned())));
    }
    fn marked_text_range(&mut self, _: &mut Window, cx: &mut App) -> Option<Range<usize>> {
        self.state
            .read(cx)
            .marked
            .as_ref()
            .map(|(range, text)| range.start..range.start + text.encode_utf16().count())
    }
    fn unmark_text(&mut self, window: &mut Window, cx: &mut App) {
        if let Some((range, text)) = self.state.update(cx, |s, _| s.marked.take()) {
            self.edit(Some(range), &text, false, window, cx);
        }
    }
    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::Bounds<Pixels>> {
        let i = utf16_to_char(&self.state.read(cx).mirror(), range.start).min(self.slots.len() - 1);
        Some(self.slots[i].get())
    }
    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        Some(char_to_utf16(
            &self.state.read(cx).mirror(),
            self.nearest(point.x),
        ))
    }
    fn set_selected_text_range(&mut self, range: Range<usize>, _: &mut Window, cx: &mut App) {
        self.state.update(cx, |s, cx| {
            let cursor = utf16_to_char(&s.mirror(), range.start).min(s.cells.len() - 1);
            if s.cursor != cursor {
                s.cursor = cursor;
                cx.notify();
            }
        });
    }
}

type Slot = std::sync::Arc<dyn Fn(usize, Option<char>) -> AnyElement + 'static>;

/// HeroUI's `.input-otp__slot-value` enters over 250ms with the smooth curve.
/// GPUI's 0.3.3 public Div API does not expose a transform builder, so the
/// portable part of that endpoint is animated here through opacity. The slot
/// owner remains stable while the listener-free value child owns the animation,
/// so typing a new character cannot lose the field's input path.
const SLOT_VALUE_IN_MS: u64 = 250;

#[derive(Clone)]
struct SlotValueMotion {
    value: Option<char>,
    generation: usize,
    from: f32,
    opacity: Rc<Cell<f32>>,
}

struct SlotValueMotionFrame {
    base: gpui::ElementId,
    generation: usize,
    from: f32,
    to: f32,
    opacity: Rc<Cell<f32>>,
    animate: bool,
}

impl SlotValueMotionFrame {
    fn render(self, value: gpui::Div) -> AnyElement {
        if !self.animate {
            self.opacity.set(self.to);
            return value.opacity(self.to).into_any_element();
        }

        let opacity = self.opacity;
        let from = self.from;
        let to = self.to;
        value
            .with_animation(
                element_id::indexed(&self.base, "value-in", self.generation),
                Animation::new(Duration::from_millis(SLOT_VALUE_IN_MS))
                    .with_easing(|t| crate::anim::Curve::Smooth.at(t)),
                move |value, delta| {
                    let next = from + (to - from) * delta;
                    opacity.set(next);
                    value.opacity(next)
                },
            )
            .into_any_element()
    }
}

fn slot_value_motion(
    id: &gpui::ElementId,
    value: Option<char>,
    window: &mut Window,
    cx: &mut App,
) -> SlotValueMotionFrame {
    let state = element_id::keyed_state(window, cx, id, "value-motion", |_, _| {
        let opacity = if value.is_some() { 1.0 } else { 0.0 };
        SlotValueMotion {
            value,
            generation: 0,
            from: opacity,
            opacity: Rc::new(Cell::new(opacity)),
        }
    });
    let mut current = state.read(cx).clone();
    let target = if value.is_some() { 1.0 } else { 0.0 };
    if current.value != value {
        current.value = value;
        current.generation = current.generation.wrapping_add(1);
        current.from = current.opacity.get();
        state.update(cx, |stored, _| *stored = current.clone());
    }
    if ActiveTheme::reduce_motion(cx) && (current.opacity.get() - target).abs() > f32::EPSILON {
        current.from = target;
        current.opacity.set(target);
        state.update(cx, |stored, _| *stored = current.clone());
    }
    SlotValueMotionFrame {
        base: id.clone(),
        generation: current.generation,
        from: current.from,
        to: target,
        opacity: current.opacity,
        animate: current.generation != 0
            && !ActiveTheme::reduce_motion(cx)
            && (current.from - target).abs() > f32::EPSILON,
    }
}

/// `textAlign` — where a digit sits inside its slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OtpTextAlign {
    /// Aligns text to the left.
    Left,
    /// Centers text.
    #[default]
    Center,
    /// Aligns text to the right.
    Right,
}

impl OtpTextAlign {
    /// Every alignment, in display order.
    pub const ALL: [OtpTextAlign; 3] = [
        OtpTextAlign::Left,
        OtpTextAlign::Center,
        OtpTextAlign::Right,
    ];

    /// The display name of this alignment.
    pub fn label(self) -> &'static str {
        match self {
            OtpTextAlign::Left => "Left",
            OtpTextAlign::Center => "Center",
            OtpTextAlign::Right => "Right",
        }
    }
}

/// HeroUI InputOTP.
#[must_use = "a component does nothing until it is rendered: add it as a child or return it from `render`"]
#[derive(IntoElement)]
pub struct InputOTP {
    /// `children` on `InputOTP.Slot` — v3's render prop, handed the slot's
    /// `index` and its character.
    slot: Option<Slot>,
    /// `name` — the name this control submits under; read back by
    /// [`Self::form_field`].
    name: Option<SharedString>,
    /// `aria-label` — the explicit accessible name, which wins over the
    /// name-derived name exactly as the HTML name computation ranks it.
    aria_label: Option<SharedString>,
    variant: FieldVariant,
    /// `validate` — run by the component, not the caller.
    validate: Option<crate::validation::Validator<str>>,
    /// `validationErrors` — messages from a server round-trip.
    validation_errors: Vec<SharedString>,
    /// `textAlign` — where the digit sits inside its slot.
    text_align: OtpTextAlign,
    /// `autoFocus` — take focus on the first render.
    auto_focus: bool,
    /// `pasteTransformer` — rewrites pasted text before the slots take it.
    paste_transformer: Option<std::sync::Arc<dyn Fn(&str) -> String + 'static>>,
    is_invalid: bool,
    placeholder: Option<SharedString>,
    pattern: fn(char) -> bool,
    on_change: Option<std::sync::Arc<dyn Fn(&str, &mut Window, &mut App) + 'static>>,
    state: Entity<OtpState>,
    is_disabled: bool,
    separator: bool,
    on_complete: Option<OnComplete>,
    /// `value` — the controlled code, stored for the first render only.
    value: Option<String>,
    /// The fill a hovered slot takes, in place of `--default-hover`.
    slot_hover_bg: Option<gpui::Hsla>,
    /// The corner radius of each slot, in place of the owning `field_radius`
    /// helper.
    radius: Option<Pixels>,
    /// The `sx` slot, refined over the root style at the end of render.
    sx: Option<Box<gpui::StyleRefinement>>,
}

impl InputOTP {
    /// `value` — v3's controlled-code spelling, as a pure builder.
    ///
    /// The bound [`OtpState`] owns the code once the field renders, so this
    /// seeds the state on the first render only — one char per cell — winning
    /// over nothing else here (InputOTP has no `defaultValue`); calling
    /// `.value(..)` twice keeps the last call, like every other builder here.
    /// A later code is an imperative update rather than a builder:
    /// `state.update(cx, |s, _| s.set_code(..))`.
    pub fn value(mut self, code: impl Into<String>) -> Self {
        self.value = Some(code.into());
        self
    }

    /// The fill a hovered slot takes, in place of `--default-hover`.
    pub fn slot_hover_bg(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.slot_hover_bg = Some(color.into());
        self
    }

    /// The corner radius of every slot, in place of the owning `field_radius`
    /// helper. Not a v3 prop; the removed v2 `radius` prop is prohibited and
    /// this is a per-component repository extension.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// Creates an OTP input backed by the given state.
    pub fn new(state: Entity<OtpState>) -> Self {
        Self {
            slot: None,
            name: None,
            aria_label: None,
            variant: FieldVariant::Primary,
            validate: None,
            validation_errors: Vec::new(),
            text_align: OtpTextAlign::Center,
            auto_focus: false,
            paste_transformer: None,
            is_invalid: false,
            placeholder: None,
            pattern: OtpPattern::Digits.predicate(),
            on_change: None,
            state,
            is_disabled: false,
            separator: false,
            on_complete: None,
            value: None,
            slot_hover_bg: None,
            radius: None,
            sx: None,
        }
    }

    /// `children` on `InputOTP.Slot` — replaces a slot's contents.
    ///
    /// The closure receives the slot's `index` and its character (`None` when
    /// empty), the values v3 passes into the same render prop.
    pub fn slot(mut self, render: impl Fn(usize, Option<char>) -> AnyElement + 'static) -> Self {
        self.slot = Some(std::sync::Arc::new(render));
        self
    }

    /// `name` — the name this control submits under.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// `aria-label` — the explicit accessible name, which wins over the
    /// name-derived name exactly as the HTML name computation ranks it.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// The `Form` field this control submits, when it has a `name`.
    ///
    /// v3 discovers a field through the DOM; gpui gives a child no way to reach
    /// its ancestor, so the control hands the pair over instead. Borrows, so the
    /// control is still yours to place:
    ///
    /// ```
    /// # use gpui::{prelude::*, Window};
    /// # use herogpui_components::{Form, InputOTP, OtpState};
    /// # struct Demo;
    /// # impl Render for Demo {
    /// #     fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    /// #         let form = Form::new();
    /// #         let state = cx.new(|cx| OtpState::with_length(cx, 4));
    /// #         let control = InputOTP::new(state).name("code");
    /// let field = control.form_field();
    /// form.field(field.unwrap()).child(control)
    /// #     }
    /// # }
    /// # let mut tcx = gpui::TestAppContext::single();
    /// # tcx.update(herogpui_theme::ThemeProvider::init);
    /// # let _ = tcx.add_window_view(|_, _| Demo);
    /// ```
    pub fn form_field(&self) -> Option<crate::form::FormField> {
        let name = self.name.clone()?;
        let state = self.state.clone();
        Some(crate::form::FormField::code(name, state).is_required(false))
    }

    /// Sets the field variant (v3 `variant`).
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// `validate` — returns the message to show, or `None` when the code is fine.
    ///
    /// The component runs it and surfaces the result.
    pub fn validate(mut self, f: impl Fn(&str) -> Option<SharedString> + 'static) -> Self {
        self.validate = Some(std::sync::Arc::new(f));
        self
    }

    /// `validationErrors` — messages produced elsewhere, shown ahead of
    /// whatever `validate` returns.
    pub fn validation_errors(
        mut self,
        errors: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.validation_errors = errors.into_iter().map(Into::into).collect();
        self
    }

    /// `autoFocus` — take focus on the first render.
    pub fn auto_focus(mut self, v: bool) -> Self {
        self.auto_focus = v;
        self
    }

    /// `pasteTransformer` — rewrites pasted text before it fills the slots.
    ///
    /// Useful for stripping separators from a code the user copied out of an
    /// email, e.g. `|t| t.replace('-', "")`.
    pub fn paste_transformer(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.paste_transformer = Some(std::sync::Arc::new(f));
        self
    }

    /// `textAlign` — where each digit sits inside its slot.
    ///
    /// v3 documents `left` as the default; a single character in a square slot
    /// reads better centred, which is what the slots render, so `Center` is the
    /// default here and the other two are available.
    pub fn text_align(mut self, align: OtpTextAlign) -> Self {
        self.text_align = align;
        self
    }

    /// Sets the invalid state (v3 `isInvalid`).
    pub fn is_invalid(mut self, v: bool) -> Self {
        self.is_invalid = v;
        self
    }

    /// `placeholder` — the text shown in an empty cell.
    ///
    /// v3 documents no default: `input-otp.css` gives an empty slot nothing to
    /// draw. This port used to default it to `'-'`, which is what the docs
    /// table prints in its *Default* column to mean "none" — so every unfilled
    /// cell showed a dash upstream leaves blank.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// `pattern` — the characters a cell accepts. Defaults to digits.
    pub fn pattern(mut self, pattern: OtpPattern) -> Self {
        self.pattern = pattern.predicate();
        self
    }

    /// Accept individual characters from typing, text insertion and paste.
    /// The last call to this builder or [Self::pattern] wins. As with the
    /// built-in patterns, programmatically assigned values are left alone.
    pub fn pattern_filter(mut self, accepts: fn(char) -> bool) -> Self {
        self.pattern = accepts;
        self
    }

    /// Fires on every cell change, not just completion (`onChange`).
    pub fn on_change(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(std::sync::Arc::new(f));
        self
    }

    /// Sets the disabled state (v3 `isDisabled`).
    pub fn is_disabled(mut self, v: bool) -> Self {
        self.is_disabled = v;
        self
    }

    /// `InputOTP.Separator` — the dash between cell groups.
    ///
    /// It takes no content in v3: `.input-otp__separator` is `h-[2px] w-[6px]
    /// rounded-sm bg-separator`, a bar rather than a glyph, so this is a flag
    /// and not the string it used to accept.
    pub fn separator(mut self) -> Self {
        self.separator = true;
        self
    }

    /// Sets the handler called with the code once every cell is filled (v3 `onComplete`).
    pub fn on_complete(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_complete = Some(std::sync::Arc::new(f));
        self
    }

    /// The one slot for caller-owned low-level styling: GPUI's styling methods
    /// (`bg`, `text_color`, `w`, `h`, `p`, `rounded`, `border_color`, …)
    /// applied to the field's root element after every value the variant and
    /// the active theme chose, so they win. The root is the row of cells —
    /// or the column that also holds the error message, when one shows.
    pub fn sx(mut self, style: impl FnOnce(gpui::Div) -> gpui::Div) -> Self {
        crate::util::refine_sx(&mut self.sx, style);
        self
    }
}

impl RenderOnce for InputOTP {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_successful = !self.is_disabled;
        if self.state.read(cx).is_successful() != is_successful {
            self.state
                .update(cx, |state, _| state.set_successful(is_successful));
        }
        // The mount-time autofocus decision runs before the tokens. A disabled
        // field consumes the one-shot without focusing, just like a disabled
        // native input whose `autofocus` attribute does not rerun if enabled.
        // Every part of the field hangs off the state entity: an `InputOTP`
        // takes no id of its own, and the entity is the identity it does have.
        let base_id = gpui::ElementId::named_usize("otp", self.state.entity_id().as_u64() as usize);
        // `value` seeds the code once, before anything reads it. The state
        // owns the cells afterwards, and `OtpState::set_code` is the
        // imperative update. `seed_once` takes `cx` mutably, so it runs
        // before the theme tokens, like `focus_once` below.
        if let Some(code) = self.value.clone() {
            let state = self.state.clone();
            crate::util::seed_once(
                window,
                cx,
                element_id::scoped(&base_id, "default"),
                move |cx| {
                    state.update(cx, |s, cx| {
                        s.set_code(&code);
                        cx.notify();
                    });
                },
            );
        }
        let focused_handle = self.state.read(cx).focus_handle.clone();
        if self.auto_focus {
            let done = element_id::keyed_state(window, cx, &base_id, "autofocus", |_, _| false);
            if !*done.read(cx) {
                if !self.is_disabled {
                    window.focus(&focused_handle, cx);
                }
                done.update(cx, |done, _| *done = true);
            }
        }

        // `.input-otp__slot` is `h-10 w-9.5` with `text-sm`, and the row and
        // group are both `gap-2`.
        let (cell_w, cell_h, text, slot_gap) = (px(38.), px(40.), px(14.), px(8.));

        let focused = focused_handle.is_focused(window);
        let (cells_snapshot, cursor) = {
            let st = self.state.read(cx);
            (st.cells.clone(), st.cursor)
        };
        let editor = OtpEditor {
            state: self.state.clone(),
            slots: Rc::new(vec![
                Cell::new(gpui::Bounds::default());
                cells_snapshot.len()
            ]),
            pattern: self.pattern,
            paste_transformer: self.paste_transformer.clone(),
            on_change: self.on_change.clone(),
            on_complete: self.on_complete.clone(),
            is_invalid: self.is_invalid,
            errors: self.validation_errors.clone(),
            validate: self.validate.clone(),
        };
        let disabled = self.is_disabled;
        // Every slot in the row below paints the same corner, so it resolves
        // once here.
        let radius = self.radius.unwrap_or_else(|| crate::util::field_radius(cx));

        // v3 order: the controlled flag, then server errors, then `validate`.
        // The server slot carries the messages the `Form`'s
        // `validationErrors` record routed into this state by name, ahead of
        // this field's own `validationErrors` prop.
        let code_now = self.state.read(cx).code();
        let mut server_errors = self.state.read(cx).routed_errors().to_vec();
        server_errors.extend(self.validation_errors.iter().cloned());
        let validity = crate::validation::resolve(
            self.is_invalid,
            &server_errors,
            self.validate.as_ref().and_then(|f| f(code_now.as_str())),
            None,
        );
        if self.state.read(cx).validity() != &validity {
            self.state
                .update(cx, |state, _| state.set_validity(validity.clone()));
        }
        let invalid = validity.is_invalid;
        // Clone the small token records before per-slot keyed animation state
        // borrows `cx` mutably. This keeps the render loop free to update a
        // character's motion without holding an immutable theme borrow over it.
        let colors = cx.colors().clone();
        let layout = cx.layout().clone();

        // v3's `InputOTP` wraps the `input-otp` package, which renders one
        // real `<input>` behind the slots — `aria-placeholder`,
        // `autocomplete="one-time-code"`, no role of its own, so a text box.
        // The slots themselves are presentational divs and stay out of the
        // tree. The row here is that input.
        let name = crate::a11y::Name::field(
            self.aria_label.as_ref().or(self.name.as_ref()),
            None,
            &validity,
        );
        let mut row = gpui::div()
            .id(base_id.clone())
            .map(|el| {
                crate::a11y::observe(el, cx, None, |el| {
                    el.a11y_named(crate::a11y::Role::TextInput, &name)
                        .a11y_text(&code_now, self.placeholder.as_ref())
                        .a11y_state(ControlState {
                            disabled,
                            invalid,
                            ..ControlState::default()
                        })
                })
            })
            .flex()
            .items_center()
            .gap(slot_gap)
            .cursor(if disabled {
                gpui::CursorStyle::Arrow
            } else {
                gpui::CursorStyle::IBeam
            })
            // A disabled field is not a tab stop.
            .when(!self.is_disabled, |el| el.track_focus(&focused_handle))
            .key_context("InputOTP")
            .on_mouse_down(gpui::MouseButton::Left, {
                let fh = focused_handle.clone();
                let editor = editor.clone();
                let st = self.state.clone();
                let disabled = self.is_disabled;
                move |ev: &gpui::MouseDownEvent, window, cx| {
                    if disabled {
                        return;
                    }
                    // The click that *grants* the focus must not disturb a
                    // caret the value placed (a seeded code parks it after
                    // the last filled slot); only a click on an already
                    // focused row re-homes it, which is what v3's input-otp
                    // does when a slot is clicked.
                    let was_focused = fh.is_focused(window);
                    window.focus(&fh, cx);
                    if !was_focused {
                        return;
                    }
                    // Use actual painted slots so the separator, shrinking and
                    // themed text alignment do not change the click target.
                    let cell = editor.nearest(ev.position.x);
                    st.update(cx, |s, cx| {
                        s.cursor = cell;
                        cx.notify();
                    });
                }
            });

        if disabled {
            row = row.opacity(layout.disabled_opacity);
        } else {
            let input = editor.clone();
            let handle = focused_handle.clone();
            row = row.relative().child(
                gpui::canvas(
                    |_, _, _| (),
                    move |_, _, window, cx| {
                        window.handle_input(&handle, input.clone(), cx);
                    },
                )
                .absolute()
                .inset_0(),
            );
        }

        for (i, cell_ch) in cells_snapshot.iter().enumerate() {
            // group separator every 3 cells
            if i > 0 && i % 3 == 0 && self.separator {
                row = row.child(
                    gpui::div()
                        .flex_shrink_0()
                        .w(px(6.))
                        .h(px(2.))
                        .rounded(crate::util::hairline_radius(cx))
                        .bg(colors.separator),
                );
            }

            let ch = *cell_ch;
            let is_cursor_cell = focused && i == cursor && !disabled;
            let filled = ch != ' ';
            // The slot carries its own id because its hover listener needs
            // element state: gpui wires hover listeners only for elements the
            // tree can name, and the chrome ramp below tracks hover through
            // one. The id derives from the row's, so instances never share a
            // timeline.
            let slot_id = element_id::indexed(&base_id, "slot", i);

            let mut cell = gpui::div()
                .id(slot_id.clone())
                .flex()
                .items_center()
                .relative()
                // `textAlign` positions the digit inside its slot.
                .map(|c| match self.text_align {
                    OtpTextAlign::Left => c.justify_start().pl(px(6.)),
                    OtpTextAlign::Center => c.justify_center(),
                    OtpTextAlign::Right => c.justify_end().pr(px(6.)),
                })
                .w(cell_w)
                .h(cell_h)
                .rounded(radius)
                .text_size(text)
                .line_height(px(20.))
                .font_weight(gpui::FontWeight::SEMIBOLD);

            // Every slot is filled and shadowed, empty or not. The pinned CSS
            // gives the slot the theme field border width/color, then changes
            // its background by variant and active/filled state — and
            // transitions all three chrome properties rather than swapping
            // them, so the endpoints resolve here and the shared chrome ramp
            // (`.input-otp__slot`, lines 28-32: `background-color 150ms
            // var(--ease-smooth), border-color 150ms var(--ease-smooth),
            // box-shadow 150ms var(--ease-out)`) interpolates between them.
            let slot_bg = match self.variant {
                FieldVariant::Primary => colors.field.background,
                FieldVariant::Secondary => colors.default.color,
            };
            let active_bg = match self.variant {
                FieldVariant::Primary => colors.field.focus(),
                FieldVariant::Secondary => colors.default.color,
            };
            // HeroUI's invalid rule comes after active and filled rules:
            // every invalid slot keeps the focus background and receives
            // the danger outline, including the keyboard-active slot — which
            // is why the ring below is skipped once `invalid` holds.
            // v3's `[data-active]` slot rings on pointer focus too: `isActive`
            // is "input focused && caret on this slot" on any modality, the
            // same focus-within rule NumberField and Input already follow —
            // `focus_visible` would wrongly gate it to keyboard.
            let focus_ring = (!invalid && is_cursor_cell).then_some(colors.focus);
            let idle = crate::anim::FieldChrome {
                bg: if invalid {
                    colors.field.focus()
                } else if is_cursor_cell || filled {
                    active_bg
                } else {
                    slot_bg
                },
                border: if invalid {
                    colors.danger.color
                } else {
                    colors.field.border
                },
                border_width: if invalid {
                    layout.border_width.max(px(1.))
                } else {
                    layout.field_border_width
                },
                ring: None,
            };
            // `--input-otp-slot-bg-hover` is `--default-hover` for the
            // secondary variant; primary slots use the field hover token.
            // Active and filled slots keep their focus background while their
            // hover border still follows the shared field token.
            let hover_bg = self.slot_hover_bg.unwrap_or(match self.variant {
                FieldVariant::Primary => colors.field.hover(),
                FieldVariant::Secondary => colors.default.hover(),
            });
            let hovered_bg = if is_cursor_cell || filled {
                idle.bg
            } else {
                hover_bg
            };
            let hovered = (!self.is_disabled).then(|| crate::anim::FieldChrome {
                bg: hovered_bg,
                border: colors.field.border_hover(),
                border_width: idle.border_width,
                ring: None,
            });
            // The settled slot chrome comes from the endpoints themselves, and
            // the ring rides `status-focused-field` through the shared painter
            // on top of the slot's constant field shadow — the same paint the
            // other field parts take.
            let base_shadows = match self.variant {
                FieldVariant::Primary => layout.field_shadow.clone(),
                FieldVariant::Secondary => Vec::new(),
            };
            cell = cell
                .bg(idle.bg)
                .border(idle.border_width)
                .border_color(idle.border);
            // A filled spread shadow would cover the active slot. Keep
            // the border/background ramp separate from the hollow ring.
            let transition =
                crate::anim::input_ring_transition(&slot_id, focus_ring, radius, window, cx);
            cell = crate::util::with_focus_ring_overlay(
                cell,
                focus_ring.is_some() && transition.is_none(),
                false,
                radius,
                base_shadows.clone(),
                cx,
            )
            .children(transition);
            (cell, _, _) = crate::anim::field_chrome_ramp(
                cell,
                &slot_id,
                idle,
                hovered,
                crate::anim::ChromeShell {
                    base_shadows,
                    radius,
                    ring_escapes_clip: false,
                },
                window,
                cx,
            );
            cell = cell.text_color(colors.foreground);

            // `slot` is v3's render prop on `InputOTP.Slot`: it receives the
            // slot's `index` and its character, so a caller can draw the cell's
            // contents without re-deriving either.
            if let Some(render) = &self.slot {
                cell = cell.child(render(i, if ch == ' ' { None } else { Some(ch) }));
            } else if ch != ' ' {
                // `.input-otp__slot-value` is `text-lg leading-6`: the digit is
                // a step larger than the slot's own `text-sm`. The shared
                // motion frame covers the portable opacity part of
                // `slot-value-in`; GPUI has no public scale/translate builder.
                let value_motion = slot_value_motion(
                    &element_id::indexed(&base_id, "slot-value", i),
                    Some(ch),
                    window,
                    cx,
                );
                cell = cell.child(
                    value_motion.render(
                        gpui::div()
                            .text_size(px(18.))
                            .line_height(px(24.))
                            .child(ch.to_string()),
                    ),
                );
            } else if is_cursor_cell {
                // v3's `@keyframes caret-blink`.
                cell = cell.child(crate::anim::caret_blink(
                    // `.input-otp__caret` is `h-4 w-[2px] rounded-sm
                    // bg-field-placeholder`.
                    gpui::div()
                        .absolute()
                        .left(match self.text_align {
                            OtpTextAlign::Left => px(6.),
                            OtpTextAlign::Center => px(18.),
                            OtpTextAlign::Right => px(30.),
                        })
                        .top(px(12.))
                        .w(px(2.))
                        .h(px(16.))
                        .rounded(crate::util::hairline_radius(cx))
                        .bg(colors.field.placeholder),
                    element_id::indexed(&base_id, "caret", i),
                    cx,
                ));
            } else if let Some(placeholder) = &self.placeholder {
                // `placeholder` fills the empty, unfocused cells.
                cell = cell.text_color(colors.muted).child(placeholder.clone());
            }

            let slots = editor.slots.clone();
            row = row.child(
                cell.child(
                    gpui::canvas(move |bounds, _, _| slots[i].set(bounds), |_, _, _, _| {})
                        .absolute()
                        .inset_0(),
                ),
            );
        }

        row = row.on_key_down(move |ev: &KeyDownEvent, window, cx| {
            if disabled {
                return;
            }
            let key = ev.keystroke.key.as_str();
            let mods = ev.keystroke.modifiers;
            if mods.control || mods.platform {
                if key == "v" {
                    if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        editor.paste_code(&text, window, cx);
                        cx.stop_propagation();
                    }
                }
                return;
            }
            match key {
                "backspace" => {
                    let changed = editor.state.update(cx, |s, cx| {
                        if s.cells[s.cursor] == ' ' && s.cursor > 0 {
                            s.cursor -= 1;
                        }
                        let changed = s.cells[s.cursor] != ' ';
                        s.cells[s.cursor] = ' ';
                        s.marked = None;
                        cx.notify();
                        changed
                    });
                    if changed {
                        editor.notify_edit(false, window, cx);
                    }
                }
                "left" | "right" => editor.state.update(cx, |s, cx| {
                    s.cursor = if key == "left" {
                        s.cursor.saturating_sub(1)
                    } else {
                        (s.cursor + 1).min(s.cells.len() - 1)
                    };
                    cx.notify();
                }),
                single if single.chars().count() == 1 => {
                    let typed = ev.keystroke.key_char.as_deref().unwrap_or(single);
                    editor.edit(None, typed, false, window, cx);
                }
                _ => return,
            }
            // GPUI forwards unconsumed printable keys to InputHandler.
            // A digit handled here must reach its slot exactly once.
            cx.stop_propagation();
        });
        if !self.is_disabled {
            row = crate::util::record_focus_bounds(row, &focused_handle, window, cx);
        }

        // A field that can be invalid has to be able to say why — every
        // message, space-joined in upstream order (React Aria's `FieldError`
        // default), not just the first.
        let error = (!validity.messages.is_empty()).then(|| validity.joined().into());
        let error_panel = crate::anim::field_error_panel(&base_id, error, window, cx);
        if let Some(error_panel) = error_panel {
            let el = gpui::div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(row)
                .child(error_panel);
            crate::util::apply_sx(el, self.sx.as_deref()).into_any_element()
        } else {
            crate::util::apply_sx(row, self.sx.as_deref()).into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_pattern_is_the_default() {
        assert_eq!(OtpPattern::default(), OtpPattern::Digits);
    }

    #[test]
    fn digits_rejects_letters_and_symbols() {
        assert!(OtpPattern::Digits.accepts('7'));
        assert!(!OtpPattern::Digits.accepts('a'));
        assert!(!OtpPattern::Digits.accepts('-'));
    }

    #[test]
    fn alphanumeric_accepts_both_cases() {
        assert!(OtpPattern::Alphanumeric.accepts('7'));
        assert!(OtpPattern::Alphanumeric.accepts('a'));
        assert!(OtpPattern::Alphanumeric.accepts('Z'));
        assert!(!OtpPattern::Alphanumeric.accepts('-'));
    }

    #[test]
    fn any_accepts_printables_but_not_controls() {
        assert!(OtpPattern::Any.accepts('-'));
        assert!(OtpPattern::Any.accepts(' '));
        assert!(!OtpPattern::Any.accepts('\n'));
        assert!(!OtpPattern::Any.accepts('\t'));
    }

    #[gpui::test]
    fn slot_chrome_precedence_and_hover_ramp(cx: &mut gpui::TestAppContext) {
        use crate::test_probe::{painted_quads, render_in, same_hsla};

        let field_border = gpui::hsla(0.55, 0.7, 0.45, 1.0);
        let mut theme = herogpui_theme::Theme::light();
        theme.layout.field_border_width = px(2.);
        theme.layout.border_width = px(0.5);
        theme.colors.field.border = field_border;
        cx.update(|cx| herogpui_theme::ThemeProvider::init_with(theme, cx));

        let state = cx.new(|cx| {
            let mut s = OtpState::with_length(cx, 2);
            s.set_code("1");
            s
        });
        let invalid = Rc::new(Cell::new(false));
        let invalid_in_view = invalid.clone();
        let (_, vcx) = render_in(cx, move |_, _| {
            gpui::div()
                .p(px(24.))
                .child(
                    InputOTP::new(state.clone())
                        .variant(FieldVariant::Secondary)
                        .is_invalid(invalid_in_view.get()),
                )
                .into_any_element()
        });
        vcx.simulate_mouse_move(
            gpui::point(px(-100.), px(-100.)),
            None,
            gpui::Modifiers::none(),
        );
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            0,
            "an unfocused InputOTP must mount settled"
        );

        let colors = vcx.update(|_, cx| cx.colors().clone());
        let scale = vcx.update(|window, _| window.scale_factor());

        // Partition painted 38x40 slot quads into left (slot 0, filled) and
        // right (slot 1, empty) buckets.
        let slot_buckets =
            |quads: &[gpui::Quad]| -> (Vec<gpui::Quad>, Vec<gpui::Quad>, f32, f32, f32) {
                let slots: Vec<gpui::Quad> = quads
                    .iter()
                    .filter(|q| {
                        let w = q.bounds.size.width.0 / scale;
                        let h = q.bounds.size.height.0 / scale;
                        (w - 38.).abs() < 1. && (h - 40.).abs() < 1.
                    })
                    .copied()
                    .collect();
                let min_x = slots
                    .iter()
                    .map(|q| q.bounds.origin.x.0 / scale)
                    .reduce(f32::min)
                    .expect("at least one slot quad");
                let max_x = slots
                    .iter()
                    .map(|q| q.bounds.origin.x.0 / scale)
                    .reduce(f32::max)
                    .expect("at least one slot quad");
                assert!(max_x - min_x > 20., "two distinct slot columns");
                let mid_x = (min_x + max_x) / 2.;
                let y = slots[0].bounds.origin.y.0 / scale;
                let left = slots
                    .iter()
                    .filter(|q| q.bounds.origin.x.0 / scale < mid_x)
                    .copied()
                    .collect();
                let right = slots
                    .iter()
                    .filter(|q| q.bounds.origin.x.0 / scale >= mid_x)
                    .copied()
                    .collect();
                (left, right, min_x, max_x, y)
            };

        let has_fill = |quads: &[gpui::Quad], color: gpui::Hsla| {
            quads
                .iter()
                .any(|q| q.background.as_solid().is_some_and(|c| same_hsla(c, color)))
        };
        let has_border = |quads: &[gpui::Quad], color: gpui::Hsla, width: f32| {
            quads.iter().any(|q| {
                same_hsla(q.border_color, color)
                    && (q.border_widths.top.0 / scale - width).abs() < 0.25
            })
        };

        // 1. Resting slots use the variant surface and `layout.field_border_width`.
        let (slot0_rest, slot1_rest, x0, x1, y) =
            slot_buckets(&vcx.update(|w, _| w.painted_quads()));
        assert!(has_fill(&slot0_rest, colors.default.color));
        assert!(has_fill(&slot1_rest, colors.default.color));
        assert!(
            has_border(&slot0_rest, field_border, 2.0)
                && has_border(&slot1_rest, field_border, 2.0),
            "valid slots must paint `layout.field_border_width` in `field.border`"
        );

        // 2. Hovering an empty slot eases both fill and border through
        // `field_chrome_ramp` over 150ms to `default.hover()` and `field.border_hover()`.
        let slot1_center = gpui::point(px(x1 + 19.), px(y + 20.));
        vcx.simulate_mouse_move(slot1_center, None, gpui::Modifiers::none());
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(60));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        assert!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)) > 0,
            "150ms slot chrome ramp must still be running at 60ms"
        );
        let (_, slot1_mid, _, _, _) = slot_buckets(&vcx.update(|w, _| w.painted_quads()));
        assert!(
            !has_border(&slot1_mid, colors.field.border_hover(), 2.0),
            "60ms into hover the slot border must still be easing toward `field.border_hover()`"
        );

        vcx.executor().advance_clock(Duration::from_millis(150));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            0,
            "slot chrome ramp must settle after 210ms"
        );
        let (_, slot1_hover, _, _, _) = slot_buckets(&vcx.update(|w, _| w.painted_quads()));
        assert!(
            has_fill(&slot1_hover, colors.default.hover()),
            "hovered empty secondary slot must settle to `default.hover()`"
        );
        assert!(
            has_border(&slot1_hover, colors.field.border_hover(), 2.0),
            "hovered slot must settle to `field.border_hover()`"
        );

        // 3. Hovering a filled slot keeps its active fill while taking `field.border_hover()`.
        let slot0_center = gpui::point(px(x0 + 19.), px(y + 20.));
        vcx.simulate_mouse_move(slot0_center, None, gpui::Modifiers::none());
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(210));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        let (slot0_hover, _, _, _, _) = slot_buckets(&vcx.update(|w, _| w.painted_quads()));
        assert!(
            has_fill(&slot0_hover, colors.default.color)
                && !has_fill(&slot0_hover, colors.default.hover()),
            "filled slot must keep its active fill on hover"
        );
        assert!(
            has_border(&slot0_hover, colors.field.border_hover(), 2.0),
            "filled slot must still take `field.border_hover()` on hover"
        );

        // 4. Invalid precedence: overrides active/filled and resting with
        // `colors.field.focus()` fill, `colors.danger.color` border, and
        // `layout.border_width.max(px(1.))` (clamping 0.5px up to 1.0px).
        vcx.simulate_mouse_move(
            gpui::point(px(-100.), px(-100.)),
            None,
            gpui::Modifiers::none(),
        );
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(210));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();

        invalid.set(true);
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(210));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        let (slot0_inv, slot1_inv, _, _, _) = slot_buckets(&vcx.update(|w, _| w.painted_quads()));
        assert!(
            has_fill(&slot0_inv, colors.field.focus()) && has_fill(&slot1_inv, colors.field.focus()),
            "invalid slots must override both filled and resting backgrounds with `colors.field.focus()`"
        );
        assert!(
            has_border(&slot0_inv, colors.danger.color, 1.0)
                && has_border(&slot1_inv, colors.danger.color, 1.0),
            "invalid slots must clamp `border_width` (0.5px) up to 1.0px in `colors.danger.color`"
        );

        // 5. A thicker theme `border_width` (3px) is preserved by `max(px(1.))`.
        let mut thick_theme = herogpui_theme::Theme::light();
        thick_theme.layout.border_width = px(3.);
        cx.update(|cx| {
            herogpui_theme::set_theme(thick_theme, cx);
            herogpui_theme::set_reduce_motion(true, cx);
        });
        let thick_state = cx.new(|cx| OtpState::with_length(cx, 2));
        let (_, thick_vcx) = render_in(cx, move |_, _| {
            gpui::div()
                .p(px(24.))
                .child(InputOTP::new(thick_state.clone()).is_invalid(true))
                .into_any_element()
        });
        let thick_quads = painted_quads(thick_vcx);
        let thick_danger = thick_vcx.update(|_, cx| cx.colors().danger.color);
        let thick_scale = thick_vcx.update(|window, _| window.scale_factor());
        assert!(
            thick_quads.iter().any(|q| {
                let w = q.bounds.size.width.0 / thick_scale;
                let h = q.bounds.size.height.0 / thick_scale;
                (w - 38.).abs() < 1.
                    && (h - 40.).abs() < 1.
                    && same_hsla(q.border_color, thick_danger)
                    && (q.border_widths.top.0 / thick_scale - 3.0).abs() < 0.25
            }),
            "invalid slots must honour theme `border_width` above 1px"
        );
    }

    #[gpui::test]
    fn slot_caret_is_absolutely_positioned_at_12px_top(cx: &mut gpui::TestAppContext) {
        use crate::test_probe::{painted_quads, render_in};

        cx.update(|cx| {
            herogpui_theme::ThemeProvider::init(cx);
            herogpui_theme::set_reduce_motion(true, cx);
        });

        for (align, expected_left) in [
            (OtpTextAlign::Left, 6.0_f32),
            (OtpTextAlign::Center, 18.0_f32),
            (OtpTextAlign::Right, 30.0_f32),
        ] {
            let state = cx.new(|cx| OtpState::with_length(cx, 4));
            let (_, vcx) = render_in(cx, move |_, _| {
                gpui::div()
                    .p(px(24.))
                    .child(
                        InputOTP::new(state.clone())
                            .auto_focus(true)
                            .text_align(align),
                    )
                    .into_any_element()
            });
            let quads = painted_quads(vcx);
            let scale = vcx.update(|window, _| window.scale_factor());
            let placeholder = vcx.update(|_, cx| cx.colors().field.placeholder);
            let slot0 = quads
                .iter()
                .filter(|q| {
                    let w = q.bounds.size.width.0 / scale;
                    let h = q.bounds.size.height.0 / scale;
                    (w - 38.).abs() < 1. && (h - 40.).abs() < 1.
                })
                .min_by(|a, b| a.bounds.origin.x.0.total_cmp(&b.bounds.origin.x.0))
                .expect("first slot quad");
            let caret = quads
                .iter()
                .find(|q| {
                    let w = q.bounds.size.width.0 / scale;
                    let h = q.bounds.size.height.0 / scale;
                    q.background.as_solid() == Some(placeholder)
                        && (w - 2.).abs() < 0.5
                        && (h - 16.).abs() < 0.5
                })
                .expect("focused empty slot must paint its 2x16 caret");
            let rel_x = (caret.bounds.origin.x.0 - slot0.bounds.origin.x.0) / scale;
            let rel_y = (caret.bounds.origin.y.0 - slot0.bounds.origin.y.0) / scale;
            assert!(
                (rel_x - expected_left).abs() < 0.5 && (rel_y - 12.0).abs() < 0.5,
                "{align:?}: caret must sit absolutely at ({expected_left}, 12), got ({rel_x}, {rel_y})"
            );
        }
    }

    #[gpui::test]
    fn slot_value_entrance_uses_250ms_smooth_opacity_transition(cx: &mut gpui::TestAppContext) {
        use crate::test_probe::render_in;

        let fill = gpui::hsla(0.2, 0.7, 0.5, 1.0);
        let value = Rc::new(Cell::new(None::<char>));
        let value_in_view = value.clone();
        let (_, vcx) = render_in(cx, move |window, cx| {
            let id = gpui::ElementId::Name("otp-value-probe".into());
            slot_value_motion(&id, value_in_view.get(), window, cx)
                .render(gpui::div().size(px(20.)).bg(fill))
        });
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        assert_eq!(vcx.update(|w, cx| w.simulate_next_frame(cx)), 0);

        let quad_alpha = |quads: &[gpui::Quad]| -> f32 {
            quads
                .iter()
                .filter_map(|q| q.background.as_solid())
                .map(|c| c.a)
                .reduce(f32::max)
                .unwrap_or(0.0)
        };
        assert!(quad_alpha(&vcx.update(|w, _| w.painted_quads())) < 0.01);

        value.set(Some('7'));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            1,
            "filling an empty slot must launch the `value-in` opacity animation"
        );

        vcx.executor().advance_clock(Duration::from_millis(125));
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            1,
            "250ms `value-in` transition must still be active at 125ms"
        );
        let mid_alpha = quad_alpha(&vcx.update(|w, _| w.painted_quads()));
        let expected_mid = crate::anim::Curve::Smooth.at(0.5);
        assert!(
            (mid_alpha - expected_mid).abs() < 0.03,
            "125ms into 250ms smooth `value-in`, opacity must match Curve::Smooth(0.5)={expected_mid}, got {mid_alpha}"
        );

        vcx.executor().advance_clock(Duration::from_millis(115));
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            1,
            "250ms `value-in` transition must still be active at 240ms"
        );

        vcx.executor().advance_clock(Duration::from_millis(20));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            0,
            "250ms `value-in` transition must settle by 260ms"
        );
        assert!(
            (quad_alpha(&vcx.update(|w, _| w.painted_quads())) - 1.0).abs() < 0.01,
            "settled `value-in` opacity must reach 1.0"
        );
    }

    #[gpui::test]
    fn cursor_slot_ring_transitions_without_keyboard_modality_gate(cx: &mut gpui::TestAppContext) {
        use crate::test_probe::render_in;

        // Fill every cell so no caret blink runs: any animation started on
        // focus or cursor motion comes solely from `anim::input_ring_transition`.
        let state = cx.new(|cx| {
            let mut s = OtpState::with_length(cx, 4);
            s.set_code("1234");
            s
        });
        let focus_handle = cx.read(|cx| state.read(cx).focus_handle.clone());
        let invalid = Rc::new(Cell::new(false));
        let invalid_in_view = invalid.clone();
        let state_for_move = state.clone();
        let (_, vcx) = render_in(cx, move |_, _| {
            gpui::div()
                .p(px(24.))
                .child(InputOTP::new(state.clone()).is_invalid(invalid_in_view.get()))
                .into_any_element()
        });
        vcx.simulate_mouse_move(
            gpui::point(px(-100.), px(-100.)),
            None,
            gpui::Modifiers::none(),
        );
        // Explicitly simulate pointer modality (`focus_visible == false`).
        vcx.update(|_, cx| crate::util::set_focus_visible(false, cx));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        assert_eq!(vcx.update(|w, cx| w.simulate_next_frame(cx)), 0);

        // Focusing under pointer modality must still start `input_ring_transition`
        // on the cursor slot (modality-free `[data-active="true"]` ring).
        vcx.update(|window, cx| window.focus(&focus_handle, cx));
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(60));
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            1,
            "pointer-focusing the OTP must animate the cursor slot's focus ring without requiring `focus_visible`"
        );
        vcx.executor().advance_clock(Duration::from_millis(150));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        assert_eq!(vcx.update(|w, cx| w.simulate_next_frame(cx)), 0);

        // Moving the cursor from slot 3 to slot 2 fades the old slot's ring out
        // and the new slot's ring in simultaneously (two ring transitions).
        vcx.update(|_, cx| {
            state_for_move.update(cx, |s, cx| {
                s.cursor = 2;
                cx.notify();
            });
        });
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(60));
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            2,
            "moving the cursor between slots must run both exit and entry ring transitions"
        );
        vcx.executor().advance_clock(Duration::from_millis(150));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        assert_eq!(vcx.update(|w, cx| w.simulate_next_frame(cx)), 0);

        // Invalid suppresses the focus ring: focusing an invalid OTP starts no
        // ring transition.
        vcx.update(|window, cx| window.blur(cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(210));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        invalid.set(true);
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(210));
        vcx.update(|w, cx| w.simulate_next_frame(cx));
        vcx.update(|w, cx| w.simulate_next_frame(cx));

        vcx.update(|window, cx| window.focus(&focus_handle, cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        assert_eq!(
            vcx.update(|w, cx| w.simulate_next_frame(cx)),
            0,
            "an invalid OTP suppresses the active-slot focus ring"
        );
    }

    #[gpui::test]
    fn settled_slot_ring_uses_the_hollow_overlay(cx: &mut gpui::TestAppContext) {
        use crate::test_probe::{painted_quads, render_in, same_hsla};

        let state = cx.new(|cx| OtpState::with_length(cx, 2));
        let (_, vcx) = render_in(cx, move |_, _| {
            gpui::div()
                .p(px(24.))
                .child(InputOTP::new(state.clone()))
                .into_any_element()
        });
        let focus_color = vcx.update(|window, cx| {
            crate::util::set_focus_visible(true, cx);
            window.focus_next(cx);
            assert!(window.focused(cx).is_some(), "InputOTP must take focus");
            cx.colors().focus
        });
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(250));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();

        let rings = vcx.update(crate::util::capture_painted_focus_rings);
        assert_eq!(
            rings.len(),
            1,
            "settled focused InputOTP must paint one hollow SVG focus-ring overlay"
        );
        let ring = rings[0];
        assert!(
            ring.content_mask.contains(&ring.bounds.origin)
                && ring.content_mask.right() >= ring.bounds.right()
                && ring.content_mask.bottom() >= ring.bounds.bottom(),
            "settled slot ring must not be clipped: {ring:?}"
        );

        let quads = painted_quads(vcx);
        assert!(
            !quads.iter().any(|q| {
                q.background
                    .as_solid()
                    .is_some_and(|c| same_hsla(c, focus_color))
            }),
            "focus ring must stay hollow rather than painting a solid focus quad over the slot"
        );
    }
}

crate::util::impl_component_styled!(InputOTP);
