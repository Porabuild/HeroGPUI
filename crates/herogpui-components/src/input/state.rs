use super::*;

/// Editable state of a single-line text input.
pub struct InputState {
    pub(super) value: String,
    /// Cursor position in char indices (the focused end of the selection).
    pub(super) cursor: usize,
    /// Selection anchor in char indices; `None` when the caret is collapsed.
    pub(super) anchor: Option<usize>,
    pub(super) marked: Option<std::ops::Range<usize>>,
    pub(crate) focus_handle: FocusHandle,
    /// Clear-button handle. Created without `tab_stop`, matching pinned
    /// `useSearchField` `excludeFromTabOrder: true`. Never a `tab_stop_handle`.
    pub(crate) clear_focus_handle: FocusHandle,
    /// `name` — what this field submits under, written in by the component's
    /// `name` builder. The state carries it because gpui gives a child no way
    /// to reach its `Form`; `FormField::text` reads it back out.
    pub(super) name: Option<SharedString>,
    /// `validationBehavior` — travels with the name, for the same reason.
    pub(super) validation_behavior: crate::form::ValidationBehavior,
    /// The resolved validity, written by `Input::render` so a `Form` can see
    /// whether this field blocks a native submission — the same reason `name`
    /// rides on the state.
    pub(super) validity: crate::validation::Validity,
    /// Disabled native controls are not successful and therefore do not
    /// contribute an entry to FormData. Written by `Input::render` so the
    /// registered [`crate::form::FormField`] can read the live state.
    pub(super) is_successful: bool,
    /// Read-only native controls stay successful and focusable, but HTML
    /// constraint validation bars them: neither a missing value nor a stored
    /// error on a read-only field may block a submission. Mirrored by
    /// `Input::render` like `is_successful`, so the form reads the rendered
    /// state rather than a builder snapshot — and `NumberField` inherits the
    /// same mirror through the inner `InputState` it forwards its own
    /// `isReadOnly` to.
    pub(super) is_read_only: bool,
    /// Server messages routed to this field by its `Form`'s
    /// `validationErrors` record (`form.rs`). The form writes them on a new
    /// record, and *this field's own editing* clears them — v3:
    /// "displayed immediately and cleared when user modifies the field" —
    /// so a message never outlives the edit that answers it, and a sibling's
    /// message never disappears with someone else's edit. `Input::render`
    /// merges them into the resolved validity, ahead of the field's own
    /// `validationErrors` prop.
    pub(super) routed_errors: Vec<SharedString>,
    /// The delivery receipt for `routed_errors`: the record revision these
    /// messages last came from, `0` before anything arrived. The form's
    /// delivery consults it — a record the receipt already names is a clone
    /// of one already delivered and re-arms nothing — so it moves with the
    /// messages in one write and survives edit suppression: clearing the
    /// messages must never rewind the receipt, or the next frame's clone
    /// would resurrect what the edit answered.
    pub(super) routed_revision: u64,
    /// The commit-gated validity snapshot — React Stately's `nextValidation`
    /// (rewritten every render) and `currentValidity` (the last commit's
    /// copy). Under `ValidationBehavior::Native` the field paints the
    /// displayed half, not the live result: typing after a commit leaves the
    /// shown error untouched until the next commit (a change-blur or a
    /// submit). `Allow` ignores it and shows the live validity in real time.
    pub(super) validation_display: crate::validation::ValidationDisplay,
}

impl InputState {
    /// Creates an empty state with a fresh focus handle.
    pub fn new(cx: &mut App) -> Self {
        Self {
            value: String::new(),
            cursor: 0,
            anchor: None,
            marked: None,
            // A field is a tab stop: the handle carries that, not the element.
            focus_handle: cx.focus_handle().tab_stop(true),
            // Plain handle: Tab never seats on the clear button.
            clear_focus_handle: cx.focus_handle(),
            name: None,
            validation_behavior: crate::form::ValidationBehavior::Native,
            validity: crate::validation::Validity::default(),
            is_successful: true,
            is_read_only: false,
            routed_errors: Vec::new(),
            routed_revision: 0,
            validation_display: crate::validation::ValidationDisplay::default(),
        }
    }

    /// `defaultValue` — a state seeded with initial text, with the caret at the
    /// end.
    ///
    /// This is the uncontrolled entry point: React needs a `defaultValue` prop
    /// because it has no state object to seed.
    pub fn with_value(cx: &mut App, value: impl Into<String>) -> Self {
        let mut state = Self::new(cx);
        state.set_value(value);
        state
    }

    /// The current text value.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// The `name` this field submits under, if one was set.
    pub fn name(&self) -> Option<SharedString> {
        self.name.clone()
    }

    /// Sets the submission name. Called by the component's `name` builder, not
    /// usually by hand.
    pub fn set_name(&mut self, name: Option<SharedString>) {
        self.name = name;
    }

    /// Whether this field's invalidity blocks form submission.
    pub fn validation_behavior(&self) -> crate::form::ValidationBehavior {
        self.validation_behavior
    }

    /// Set by the component's `validation_behavior` builder.
    pub fn set_validation_behavior(&mut self, behavior: crate::form::ValidationBehavior) {
        self.validation_behavior = behavior;
    }

    /// Records the resolved validity, written by `Input::render` so `Form`
    /// can see why a native submission is blocked. The write is guarded at
    /// the call site (only when the value differs), like `set_name`'s.
    pub(crate) fn set_validity(&mut self, validity: crate::validation::Validity) {
        self.validity = validity;
    }

    /// The resolved validity, as last written by `Input::render`.
    pub(crate) fn validity(&self) -> &crate::validation::Validity {
        &self.validity
    }

    /// Records the commit-gated validity, written by `Input::render` every
    /// frame; a commit copies it into the displayed snapshot.
    pub(crate) fn set_pending(&mut self, pending: crate::validation::Validity) {
        self.validation_display.sync(pending);
    }

    /// The commit-gated validity as last written by `Input::render`.
    pub(crate) fn pending(&self) -> &crate::validation::Validity {
        self.validation_display.pending()
    }

    /// The displayed validity snapshot — what `ValidationBehavior::Native`
    /// paints. Committed by a change-blur or a form submission.
    pub(crate) fn displayed(&self) -> &crate::validation::Validity {
        self.validation_display.displayed()
    }

    /// A commit: the pending gated validity becomes the displayed snapshot.
    /// Called by `Input::render`'s focus tracking and by `FormField::commit`.
    /// Returns whether the displayed half changed, so callers can notify.
    pub(crate) fn commit_display(&mut self) -> bool {
        self.validation_display.commit()
    }

    /// Queue a commit that lands on the next render's sync — a compound
    /// field's calendar pick or step commits the bound state's snapshot the
    /// same way its own event handlers do.
    pub(crate) fn queue_commit_display(&mut self) {
        self.validation_display.queue_commit();
    }

    /// `resetValidation` — the display returns to valid without committing;
    /// the next render's pending result waits for the next commit again.
    /// Returns whether the displayed half changed, so callers can notify.
    pub(crate) fn reset_display(&mut self) -> bool {
        self.validation_display.reset()
    }

    pub(crate) fn is_successful(&self) -> bool {
        self.is_successful
    }

    pub(crate) fn set_successful(&mut self, is_successful: bool) {
        self.is_successful = is_successful;
    }

    /// The rendered read-only state, as last written by `Input::render`.
    pub(crate) fn is_read_only(&self) -> bool {
        self.is_read_only
    }

    pub(crate) fn set_read_only(&mut self, is_read_only: bool) {
        self.is_read_only = is_read_only;
    }

    /// The server messages the form routed to this field, as last written by
    /// the form's `validationErrors` delivery — what this field's error slot
    /// renders, and what a native submit consults beside the stored
    /// validity. Empty once the user edited the field or a reset hid them.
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

    /// Suppresses the routed server messages: the user modified *this* field,
    /// so only its messages clear and its siblings keep theirs. The delivery
    /// receipt is deliberately untouched — the record that delivered already
    /// named this field, so a clone re-rendered on the next frame must not
    /// resurrect what the edit answered.
    pub(crate) fn clear_routed_errors(&mut self) {
        self.routed_errors.clear();
    }

    /// Replaces the value, clears any selection and composition, and moves the cursor to the end.
    pub fn set_value(&mut self, value: impl Into<String>) {
        self.value = value.into();
        self.marked = None;
        self.anchor = None;
        self.cursor = self.value.chars().count();
    }

    /// Whether the value is empty.
    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }

    /// The clear affordance's focus handle. It is not a tab stop.
    pub fn clear_focus_handle(&self) -> FocusHandle {
        self.clear_focus_handle.clone()
    }

    /// Normalized `(start, end)` char range of the active selection.
    pub fn selection(&self) -> Option<(usize, usize)> {
        let a = self.anchor?;
        let c = self.cursor;
        if a == c {
            None
        } else {
            Some((a.min(c), a.max(c)))
        }
    }
}

impl Focusable for InputState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

/// A validation outcome for the current value.
///
/// v3 leaves validation to React Aria; here the caller reads this and passes
/// the result to `is_invalid` / `error_message`, so the rules stay declarative
/// without us owning a validation lifecycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputValidity {
    /// The value satisfies every constraint.
    Valid,
    /// Shorter than `minLength`.
    TooShort,
    /// Below `min` (numeric types).
    BelowMin,
    /// Above `max` (numeric types).
    AboveMax,
    /// Not a multiple of `step` from `min`.
    OffStep,
    /// Does not satisfy `pattern`.
    PatternMismatch,
}

impl InputValidity {
    /// Whether this outcome is `Valid`.
    pub fn is_valid(self) -> bool {
        matches!(self, InputValidity::Valid)
    }
}

/// The `type` attribute. Only the variants that change rendering or input
/// handling in gpui are modelled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputType {
    /// Plain text.
    #[default]
    Text,
    /// Masks the value with bullets.
    Password,
    /// Email address; reports the email input role.
    Email,
    /// Restricts typing to digits, `-` and `.`.
    Number,
    /// Telephone number; reports the telephone input role.
    Tel,
    /// URL; reports the URL input role.
    Url,
    /// Search text; reports the search input role.
    Search,
}

impl InputType {
    /// The role a native `<input>` of this type reports.
    ///
    /// `useTextField` passes `type` straight through to the DOM input
    /// (`inputOnlyProps = { type, pattern }`), so the role is whatever the
    /// platform maps that input type to. AccessKit's role enum is modelled on
    /// exactly those input types, so the mapping is one-to-one.
    pub(crate) fn a11y_role(self) -> crate::a11y::Role {
        match self {
            InputType::Text => crate::a11y::Role::TextInput,
            InputType::Password => crate::a11y::Role::PasswordInput,
            InputType::Email => crate::a11y::Role::EmailInput,
            InputType::Number => crate::a11y::Role::NumberInput,
            InputType::Tel => crate::a11y::Role::PhoneNumberInput,
            InputType::Url => crate::a11y::Role::UrlInput,
            InputType::Search => crate::a11y::Role::SearchInput,
        }
    }

    /// Every input type, in declaration order.
    pub const ALL: [InputType; 7] = [
        InputType::Text,
        InputType::Password,
        InputType::Email,
        InputType::Number,
        InputType::Tel,
        InputType::Url,
        InputType::Search,
    ];

    /// The type's display name.
    pub fn label(self) -> &'static str {
        match self {
            InputType::Text => "Text",
            InputType::Password => "Password",
            InputType::Email => "Email",
            InputType::Number => "Number",
            InputType::Tel => "Tel",
            InputType::Url => "Url",
            InputType::Search => "Search",
        }
    }

    pub(super) fn masks(self) -> bool {
        matches!(self, InputType::Password)
    }

    /// Whether `ch` may be typed into a field of this type.
    pub(super) fn accepts(self, ch: char) -> bool {
        match self {
            InputType::Number => ch.is_ascii_digit() || ch == '-' || ch == '.',
            _ => true,
        }
    }
}
