//! Input & InputState — port of `@heroui/input`.
//!
//! `InputState` is an entity holding the editable value; [`Input`] is the
//! styled element bound to it (controlled like HeroUI's controlled inputs).

use crate::a11y::{ControlA11y as _, ControlState};
use gpui::{
    prelude::*, px, App, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, Pixels,
    RenderOnce, SharedString, Styled, Window,
};
use herogpui_core::{element_id, FieldVariant};
use herogpui_theme::ActiveTheme;

use crate::a11y::A11y as _;

use editing::*;
use platform::*;
pub(crate) use platform::{char_to_utf16, utf16_to_char};

mod editing;
mod platform;
mod render;
mod search_field;
mod state;
mod text_field;

pub(crate) use render::resolve_field_theme;

mod tests;

pub use search_field::*;
pub use state::*;
pub use text_field::*;

type TextCallback = std::sync::Arc<dyn Fn(&str, &mut Window, &mut App) + 'static>;
type ClearCallback = std::sync::Arc<dyn Fn(&mut Window, &mut App) + 'static>;

struct InputFieldRenderState {
    focus: crate::util::FieldFocus,
    is_disabled: bool,
    is_invalid: bool,
    is_read_only: bool,
    is_required: bool,
    value: SharedString,
}

/// HeroUI Input.
#[must_use = "a component does nothing until it is rendered: add it as a child or return it from `render`"]
#[derive(IntoElement)]
pub struct Input {
    /// See [`Input::content`]: v3's field children-as-a-function.
    content: Option<std::sync::Arc<dyn Fn(crate::util::FieldFocus) -> gpui::AnyElement + 'static>>,
    field_content:
        Option<std::sync::Arc<dyn Fn(InputFieldRenderState) -> gpui::AnyElement + 'static>>,
    /// `validationBehavior` — written into the state on render.
    validation_behavior: Option<crate::form::ValidationBehavior>,
    state: Entity<InputState>,
    label: Option<SharedString>,
    /// An accessible name with no visible label; see [`Input::a11y_label`].
    a11y_label: Option<SharedString>,
    placeholder: Option<SharedString>,
    description: Option<SharedString>,
    error_message: Option<SharedString>,
    /// Crate-internal: a compound field (NumberField, the pickers' inner
    /// field) that owns its own commit-gated validity hands the result here
    /// so this input paints that snapshot instead of composing its own.
    /// `None` — every standalone input — keeps the computed display.
    display_override: Option<crate::validation::Validity>,
    /// `validate` — run by the component, not the caller.
    validate: Option<crate::validation::Validator<str>>,
    /// `validationErrors` — messages from a server round-trip.
    validation_errors: Vec<SharedString>,
    variant: FieldVariant,
    variant_is_set: bool,
    input_type: InputType,
    max_length: Option<usize>,
    min_length: Option<usize>,
    /// `min` / `max` / `step` for the numeric types.
    min: Option<f64>,
    max: Option<f64>,
    step: Option<f64>,
    /// `pattern` — a predicate over the whole value.
    pattern: Option<std::sync::Arc<dyn Fn(&str) -> bool + 'static>>,
    start_content: Option<gpui::AnyElement>,
    end_content: Option<gpui::AnyElement>,
    /// Multi-line height is either an explicit pixel floor or a row count.
    /// Keep rows unresolved until the viewport's line height is known.
    min_h: Option<Pixels>,
    rows: Option<u32>,
    /// [`Input::height`] — the single-line box height. `None` keeps
    /// `util::FIELD_HEIGHT`; the multi-line path ignores it (see the builder).
    height: Option<Pixels>,
    /// [`Input::padding_x`] — the standalone box's horizontal padding. `None`
    /// keeps v3's `px-3`. Ignored inside a group, whose addon rules own the
    /// sides.
    padding_x: Option<Pixels>,
    /// The group owner's padding override (`InputGroup::padding_x`,
    /// `NumberField::padding_x`). Crate-internal: it is not the public
    /// `Input::padding_x`, whose grouped behavior stays as documented.
    group_padding_x: Option<Pixels>,
    tabular_numbers: bool,
    /// [`Input::is_bare`] — render the standalone box with no chrome at all,
    /// the way `InputGroup.Input` already does.
    is_bare: bool,
    is_bare_is_set: bool,
    /// Whether focused state paints the visual focus ring. `None` lets the
    /// active `TextFieldStyle` choose; unset everywhere keeps the stock ring.
    focus_ring: Option<bool>,
    /// [`Input::text_size`] — the field value and placeholder type size.
    text_size: Option<Pixels>,
    /// [`Input::font_family`] — the family the field text is drawn and
    /// measured with. `None` inherits the window's text style.
    font_family: Option<SharedString>,
    /// The corner radius, in place of the owning `field_radius` helper.
    radius: Option<Pixels>,
    /// Set by [`crate::input_group::InputGroup`]: `(has_prefix, has_suffix)`.
    /// `InputGroup.Input` has no chrome of its own -- the group paints it -- and
    /// drops the padding on whichever side touches an addon (`ps-0`/`pe-0`).
    in_group: Option<(bool, bool)>,
    /// Set by [`crate::input_group::InputGroup`]: the group box paints the one
    /// `status-disabled` dim over the whole row, so the field must not nest a
    /// second opacity inside it.
    group_dim: bool,
    full_width: bool,
    is_disabled: bool,
    is_read_only: bool,
    is_required: bool,
    is_invalid: bool,
    /// `autoFocus` — take focus on the first render.
    auto_focus: bool,
    /// `name` — the submission name, written into the state on render.
    name: Option<SharedString>,
    /// Set by `TextArea`: wrap the text, lay lines out top-down, and let Enter
    /// insert a newline instead of submitting.
    multiline: bool,
    /// `defaultValue` — seeds the state on the first render only.
    default_value: Option<SharedString>,
    /// `value` — the controlled spelling; seeds the state on the first render
    /// only, ahead of `default_value`. See [`Input::value`].
    value: Option<SharedString>,
    is_clearable: bool,
    clear_content: Option<gpui::AnyElement>,
    /// The fill the clear button takes on hover, in place of
    /// `--default-hover`.
    clear_hover_bg: Option<gpui::Hsla>,
    /// SearchField-only: Escape clears a non-empty query.
    clear_on_escape: bool,
    /// SearchField-only: the clear affordance and Escape report this action.
    on_clear: Option<ClearCallback>,
    on_change: Option<TextCallback>,
    on_submit: Option<TextCallback>,
    /// ComboBox popup anchor: when set, the field row (not the
    /// label-to-error wrapper) records its bounds into `anchor` and carries
    /// `selector` for headless probes — the way RAC's `triggerRef` reads
    /// `groupRef.current || inputRef.current` (pinned 1.20.0
    /// `dist/private/ComboBox.js`: "Position popover relative to group if
    /// available, otherwise input").
    field_anchor: Option<(
        std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<Pixels>>>>,
        SharedString,
    )>,
    /// The `sx` slot, refined over the root style at the end of render.
    sx: Option<Box<gpui::StyleRefinement>>,
    recipes: Vec<SharedString>,
    use_textarea_theme: bool,
    group_theme: Option<herogpui_theme::TextFieldStyle>,
    pub(crate) textarea_resizable: bool,
}

impl Input {
    /// The bound state, so wrappers can write through to it.
    pub fn state(&self) -> &Entity<InputState> {
        &self.state
    }

    /// The builder's `is_disabled` flag, read without a rendered frame.
    ///
    /// `InputGroup` needs it before [`Input::render`] has run: the state's
    /// success mirror is last frame's trace, and the first frame has none, so
    /// a field disabled while its group is enabled would take an addon click's
    /// focus once before the mirror caught up.
    pub(crate) fn builder_is_disabled(&self) -> bool {
        self.is_disabled
    }

    /// v3's field `children`-as-a-function, handed `{isFocused, isFocusWithin,
    /// isFocusVisible}`.
    ///
    /// v3's caller writes the parts themselves inside that function -- a
    /// `Label`, the group, a `Description` -- and this port exposes the same
    /// three as components, so a closure here replaces the field's own stack
    /// with whatever the caller builds from the state.
    pub fn content(
        mut self,
        render: impl Fn(crate::util::FieldFocus) -> gpui::AnyElement + 'static,
    ) -> Self {
        self.content = Some(std::sync::Arc::new(render));
        self
    }

    fn field_content(
        mut self,
        render: impl Fn(InputFieldRenderState) -> gpui::AnyElement + 'static,
    ) -> Self {
        self.field_content = Some(std::sync::Arc::new(render));
        self
    }

    /// `value` — v3's controlled-value spelling, as a pure builder.
    ///
    /// The bound [`InputState`] owns the text once the field renders, so this
    /// seeds the state on the first render only, winning over
    /// [`Input::default_value`] the way v3's controlled prop outranks the
    /// uncontrolled seed; calling `.value(..)` twice keeps the last call, like
    /// every other builder here. A later value is an imperative update rather
    /// than a builder: `state.update(cx, |s, _| s.set_value(..))`.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Builds the field over `state`.
    ///
    /// The handle may be borrowed — `Input::new(&handle)` — so a caller that
    /// keeps its own handle clones nothing at the call site; an owned
    /// `Entity<InputState>` still works, and the cheap handle clone happens
    /// once inside either way.
    pub fn new(state: impl std::borrow::Borrow<Entity<InputState>>) -> Self {
        Self {
            content: None,
            field_content: None,
            validation_behavior: None,
            state: state.borrow().clone(),
            label: None,
            a11y_label: None,
            placeholder: None,
            description: None,
            error_message: None,
            display_override: None,
            validate: None,
            validation_errors: Vec::new(),
            variant: FieldVariant::Primary,
            variant_is_set: false,
            input_type: InputType::Text,
            max_length: None,
            min_length: None,
            min: None,
            max: None,
            step: None,
            pattern: None,
            start_content: None,
            end_content: None,
            min_h: None,
            rows: None,
            height: None,
            padding_x: None,
            group_padding_x: None,
            tabular_numbers: false,
            is_bare: false,
            is_bare_is_set: false,
            focus_ring: None,
            text_size: None,
            font_family: None,
            radius: None,
            in_group: None,
            group_dim: false,
            full_width: false,
            is_disabled: false,
            is_read_only: false,
            is_required: false,
            is_invalid: false,
            auto_focus: false,
            name: None,
            default_value: None,
            value: None,
            multiline: false,
            is_clearable: false,
            clear_content: None,
            clear_hover_bg: None,
            clear_on_escape: false,
            on_clear: None,
            on_change: None,
            on_submit: None,
            field_anchor: None,
            sx: None,
            recipes: Vec::new(),
            use_textarea_theme: false,
            group_theme: None,
            textarea_resizable: true,
        }
    }

    /// `validationBehavior` — `Allow` shows the message without blocking form
    /// submission.
    ///
    /// Stored on the state beside `name`, because the form reads both from
    /// there.
    pub fn validation_behavior(mut self, behavior: crate::form::ValidationBehavior) -> Self {
        self.validation_behavior = Some(behavior);
        self
    }

    /// Turns this into the multi-line surface `TextArea` renders.
    ///
    /// Not a v3 prop: v3 has a separate `<textarea>`, and this is the flag that
    /// switches one implementation between the two.
    pub(crate) fn multiline(mut self, v: bool) -> Self {
        self.multiline = v;
        self
    }

    pub(crate) fn rows(mut self, rows: u32) -> Self {
        self.rows = Some(rows);
        self.min_h = None;
        self
    }

    pub(crate) fn min_h(mut self, h: Pixels) -> Self {
        self.rows = None;
        self.min_h = Some(h);
        self
    }

    /// The group paints the field parts once, but the focused editor owns
    /// their accessible semantics. Preserve explicit editor overrides.
    pub(crate) fn group_context(
        mut self,
        label: Option<&SharedString>,
        description: Option<&SharedString>,
        error: Option<&SharedString>,
        required: bool,
        invalid: bool,
    ) -> Self {
        if self.label.is_none() && self.a11y_label.is_none() {
            self.a11y_label = label.cloned();
        }
        if self.description.is_none() && error.is_none() {
            self.description = description.cloned();
        }
        if self.error_message.is_none() {
            self.error_message = error.cloned();
        }
        self.is_required |= required;
        self.is_invalid |= invalid;
        self
    }

    /// Renders as v3's `InputGroup.Input`: transparent, unrounded, unshadowed,
    /// and flush against whichever addons surround it.
    pub(crate) fn in_group(mut self, has_prefix: bool, has_suffix: bool) -> Self {
        self.in_group = Some((has_prefix, has_suffix));
        self
    }

    /// The surrounding group box already carries the disabled dim; skip this
    /// field's own so the opacity does not nest twice.
    pub(crate) fn group_dim(mut self, v: bool) -> Self {
        self.group_dim = v;
        self
    }

    /// The ComboBox popup anchor records the field row's bounds
    /// and tags that row with `selector` for headless
    /// probes — the way RAC's `triggerRef` reads `groupRef.current ||
    /// inputRef.current`.
    pub(crate) fn field_anchor(
        mut self,
        anchor: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<Pixels>>>>,
        selector: impl Into<SharedString>,
    ) -> Self {
        self.field_anchor = Some((anchor, selector.into()));
        self
    }

    /// `name` — the name this field submits under.
    ///
    /// Stored on the [`InputState`], because gpui gives a child no way to reach
    /// its `Form`; `FormField::text(state)` reads it back out, so the name is
    /// written once here and not repeated at the form.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// `defaultValue` — the uncontrolled initial text.
    ///
    /// Written into the state on the first render only, so it seeds the field
    /// without overwriting what the user types. `InputState::with_value` does
    /// the same at construction; this is the prop spelling, for a state the
    /// caller made without one.
    pub fn default_value(mut self, text: impl Into<SharedString>) -> Self {
        self.default_value = Some(text.into());
        self
    }

    /// Sets the visible label.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = Some(l.into());
        self
    }

    /// The accessible name for a field whose visible label belongs to a
    /// composite owner.
    ///
    /// `NumberField` renders `field::Label` itself, as v3 composes it as a
    /// sibling of `NumberField.Group`, so handing the inner `Input` the label
    /// through [`Self::label`] would draw it twice. Upstream still passes
    /// `label` down to `useFormattedTextField`, which is where the input's
    /// accessible name comes from, so this carries the name without the box.
    pub(crate) fn a11y_label(mut self, l: impl Into<SharedString>) -> Self {
        self.a11y_label = Some(l.into());
        self
    }

    /// `aria-label` — the explicit accessible name, which wins over the
    /// label-derived name exactly as the HTML name computation ranks it.
    pub fn aria_label(mut self, l: impl Into<SharedString>) -> Self {
        self.a11y_label = Some(l.into());
        self
    }

    /// Sets the placeholder shown while the value is empty.
    pub fn placeholder(mut self, p: impl Into<SharedString>) -> Self {
        self.placeholder = Some(p.into());
        self
    }

    /// Sets the description text.
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// `autoFocus` — take focus on the first render.
    pub fn auto_focus(mut self, v: bool) -> Self {
        self.auto_focus = v;
        self
    }

    /// `validate` — returns the message to show, or `None` when the text is fine.
    ///
    /// The component runs it and surfaces the result, so a caller does not have
    /// to mirror the logic into `is_invalid` / `error_message`.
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

    /// Sets the error message shown when the field is invalid.
    pub fn error_message(mut self, e: impl Into<SharedString>) -> Self {
        self.error_message = Some(e.into());
        self
    }

    /// The `type` attribute — `password` masks, `number` filters keystrokes.
    pub fn input_type(mut self, input_type: InputType) -> Self {
        self.input_type = input_type;
        self
    }

    /// `maxLength` — refuses keystrokes past this many characters.
    pub fn max_length(mut self, n: usize) -> Self {
        self.max_length = Some(n);
        self
    }

    /// `minLength` — reported by [`Input::validity`], not enforced while typing.
    pub fn min_length(mut self, n: usize) -> Self {
        self.min_length = Some(n);
        self
    }

    /// `min` — the lowest accepted value for the numeric types.
    pub fn min(mut self, v: f64) -> Self {
        self.min = Some(v);
        self
    }

    /// `max` — the highest accepted value for the numeric types.
    pub fn max(mut self, v: f64) -> Self {
        self.max = Some(v);
        self
    }

    /// `step` — the numeric granularity, measured from `min` (or 0).
    pub fn step(mut self, v: f64) -> Self {
        self.step = Some(v);
        self
    }

    /// `pattern` — a predicate the whole value must satisfy.
    pub fn pattern(mut self, f: impl Fn(&str) -> bool + 'static) -> Self {
        self.pattern = Some(std::sync::Arc::new(f));
        self
    }

    /// Checks `value` against this field's constraints.
    ///
    /// Callers own their validation lifecycle, so this is a pure query — pass
    /// the outcome back through `is_invalid` / `error_message`.
    pub fn validity(&self, value: &str) -> InputValidity {
        validate_value(
            value,
            self.input_type,
            self.min_length,
            self.min,
            self.max,
            self.step,
            self.pattern.as_deref(),
        )
    }

    /// Sets the field variant.
    pub fn variant(mut self, v: FieldVariant) -> Self {
        self.variant = v;
        self.variant_is_set = true;
        self
    }

    /// Named theme overlay from [`herogpui_theme::ComponentThemes::text_field`].
    /// Stackable; a missing name adds no override.
    pub fn recipe(mut self, name: impl Into<SharedString>) -> Self {
        self.recipes.push(name.into());
        self
    }

    pub(crate) fn with_recipes(mut self, recipes: Vec<SharedString>) -> Self {
        self.recipes = recipes;
        self
    }

    pub(crate) fn with_group_theme(mut self, theme: herogpui_theme::TextFieldStyle) -> Self {
        self.group_theme = Some(theme);
        self
    }

    pub(crate) fn textarea_theme(mut self, v: bool) -> Self {
        self.use_textarea_theme = v;
        self
    }

    /// Overrides the single-line height without changing the text size.
    /// The default is 40px below a 640px viewport and 36px at larger widths.
    /// Multi-line fields use their own content and row count for sizing.
    pub fn height(mut self, h: impl Into<Pixels>) -> Self {
        self.height = Some(h.into());
        self
    }

    /// The horizontal padding of the standalone field box, replacing v3's
    /// `px-3` (12px).
    ///
    /// Inside an [`crate::input_group::InputGroup`] the padding is the group's
    /// rule — the side that touches an addon carries none — so this is ignored
    /// there.
    pub fn padding_x(mut self, p: impl Into<Pixels>) -> Self {
        self.padding_x = Some(p.into());
        self
    }

    /// NumberField uses tabular figures for both painting and hit testing.
    pub(crate) fn tabular_numbers(mut self) -> Self {
        self.tabular_numbers = true;
        self
    }

    /// The group owner's padding override, applied to every side without an
    /// addon. Crate-internal: [`Self::padding_x`] is the public, standalone
    /// spelling, and it remains ignored inside a group.
    pub(crate) fn group_padding_x(mut self, padding_x: impl Into<Pixels>) -> Self {
        self.group_padding_x = Some(padding_x.into());
        self
    }

    /// A compound field's already commit-gated validity, painted in place of
    /// the display this input would compose for itself. The live `validity`
    /// and `pending` writes are untouched, so a `Form`'s blocked decision
    /// still reads the real value.
    pub(crate) fn display_override(mut self, validity: crate::validation::Validity) -> Self {
        self.display_override = Some(validity);
        self
    }

    /// Applies a standalone [`crate::util::FieldBox`] to this field: explicit
    /// height and padding, plus the chrome-less bare mode. Crate-internal for
    /// the components that forward their box seam to a held `Input`.
    /// Hands a wrapper's captured `sx` refinement to this field, so it lands on
    /// the same root [`Input::sx`] would (a `ColorField` composing this field
    /// has no element of its own to refine).
    pub(crate) fn with_sx_refinement(mut self, sx: Option<Box<gpui::StyleRefinement>>) -> Self {
        if sx.is_some() {
            self.sx = sx;
        }
        self
    }

    pub(crate) fn with_field_box(mut self, field: crate::util::FieldBox) -> Self {
        if let Some(height) = field.height {
            self = self.height(height);
        }
        if let Some(padding_x) = field.padding_x {
            self = self.padding_x(padding_x);
        }
        if field.is_bare_is_set {
            self = self.is_bare(field.is_bare);
        }
        if let Some(focus_ring) = field.focus_ring {
            self = self.focus_ring(focus_ring);
        }
        self
    }

    /// Drops the field's own chrome: no background, no border, no field
    /// shadow, and no focus or invalid ring.
    ///
    /// This is exactly the treatment `InputGroup.Input` already gets (v3's
    /// `.input-group__input` is `border-0 bg-transparent shadow-none`), for a
    /// field the caller paints around — a toolbar, a table cell, an editable
    /// label. Everything else, including focus itself and the invalid state
    /// the error line reports, is unchanged.
    pub fn is_bare(mut self, v: bool) -> Self {
        self.is_bare = v;
        self.is_bare_is_set = true;
        self
    }

    /// Shows or hides only the field's visual focus ring.
    ///
    /// `false` keeps the control focusable and editable and keeps invalid
    /// feedback, but suppresses the accent ring painted while it is focused.
    /// Use [`Input::is_bare`] when the surrounding caller should own all field
    /// chrome instead. The default is `true`, or the value supplied by the
    /// active [`herogpui_theme::TextFieldStyle`].
    pub fn focus_ring(mut self, v: bool) -> Self {
        self.focus_ring = Some(v);
        self
    }

    /// The field value and placeholder type size, replacing v3's `text-sm`.
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.text_size = Some(size.into());
        self
    }

    /// The font family the field's value, placeholder and caret measurement
    /// use — a monospace face for a code or token field.
    ///
    /// The field's own text layout captures the font during `render`, before
    /// any element's text style is pushed onto the window's stack, so the
    /// family is threaded into that captured font here as well as set on the
    /// box for the text gpui itself shapes.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// The corner radius, in place of the owning `field_radius` helper. Not a
    /// v3 prop; the removed v2 `radius` prop is prohibited and this is a
    /// per-component repository extension.
    ///
    /// The box and shared field chrome use the same resolved radius. Bare
    /// and grouped fields retain it without painting their own chrome.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// Sets the content rendered before the text.
    pub fn start_content(mut self, el: impl IntoElement) -> Self {
        self.start_content = Some(el.into_any_element());
        self
    }

    /// Sets the content rendered after the text.
    pub fn end_content(mut self, el: impl IntoElement) -> Self {
        self.end_content = Some(el.into_any_element());
        self
    }

    /// Fills the parent instead of the 320px default demo width.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Sets whether the field is disabled.
    pub fn is_disabled(mut self, v: bool) -> Self {
        self.is_disabled = v;
        self
    }

    /// Sets whether the field is read-only.
    pub fn is_read_only(mut self, v: bool) -> Self {
        self.is_read_only = v;
        self
    }

    /// Sets whether the field is required.
    pub fn is_required(mut self, v: bool) -> Self {
        self.is_required = v;
        self
    }

    /// Sets whether the field is invalid.
    pub fn is_invalid(mut self, v: bool) -> Self {
        self.is_invalid = v;
        self
    }

    /// The fill the clear button takes on hover, in place of
    /// `--default-hover`.
    pub fn clear_hover_bg(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.clear_hover_bg = Some(color.into());
        self
    }

    /// Shows a clear button when there is a value.
    pub fn is_clearable(mut self, v: bool) -> Self {
        self.is_clearable = v;
        self
    }

    fn clear_content(mut self, content: impl IntoElement) -> Self {
        self.clear_content = Some(content.into_any_element());
        self
    }

    /// SearchField's Escape shortcut, kept internal because plain Input has no
    /// clear-on-Escape contract.
    pub(crate) fn clear_on_escape(mut self, v: bool) -> Self {
        self.clear_on_escape = v;
        self
    }

    /// SearchField's dedicated clear action, separate from an edit that merely
    /// produces an empty value.
    pub(crate) fn on_clear(mut self, f: ClearCallback) -> Self {
        self.on_clear = Some(f);
        self
    }

    /// Sets the handler called with the new value whenever it changes.
    pub fn on_change(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(std::sync::Arc::new(f));
        self
    }

    /// Sets the handler called with the current value when Enter is pressed.
    pub fn on_submit(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(std::sync::Arc::new(f));
        self
    }

    /// The one slot for caller-owned low-level styling: GPUI's styling methods
    /// (`bg`, `text_color`, `w`, `h`, `p`, `rounded`, `border_color`, …)
    /// applied to the input's root element after every value the variant and
    /// the active theme chose, so they win. The root is the label-to-error
    /// column a standalone field returns; inside an `InputGroup` it is the
    /// field row itself, which is all the group leaves the field.
    pub fn sx(mut self, style: impl FnOnce(gpui::Div) -> gpui::Div) -> Self {
        crate::util::refine_sx(&mut self.sx, style);
        self
    }
}

impl Input {
    /// The focus handle of the state this field is bound to.
    ///
    /// `InputGroup` rings on `focus-within`, and the only thing inside it that
    /// can hold a focus is this field.
    pub(crate) fn state_focus(&self, cx: &App) -> FocusHandle {
        self.state.read(cx).focus_handle.clone()
    }

    /// The captured [`Input::sx`] refinement, handed through by wrappers that
    /// hold their `sx` apart from the field — [`SearchField`] builds its
    /// `Input` at render time, so its slot travels as the refinement itself.
    pub(crate) fn sx_refinement(mut self, sx: Option<Box<gpui::StyleRefinement>>) -> Self {
        self.sx = sx;
        self
    }
}

crate::util::impl_component_styled!(Input);
