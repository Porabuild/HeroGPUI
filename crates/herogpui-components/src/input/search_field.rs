use super::*;

/// The complete state passed to [`SearchField::content`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SearchFieldRenderState {
    /// The field cannot receive focus or input.
    pub is_disabled: bool,
    /// Controlled, server, or custom validation currently fails.
    pub is_invalid: bool,
    /// The value can be selected but not changed.
    pub is_read_only: bool,
    /// The field must contain a value before native form submission.
    pub is_required: bool,
    /// The input itself owns keyboard focus.
    pub is_focused: bool,
    /// The input or another composed child owns keyboard focus.
    pub is_focus_within: bool,
    /// Focus was reached through keyboard navigation.
    pub is_focus_visible: bool,
    /// The current search query.
    pub value: SharedString,
    /// The current search query is empty.
    pub is_empty: bool,
}

/// SearchField — port of `@heroui/search-field` (v3).
///
/// An [`Input`] specialised for search: a leading magnifier icon and a clear
/// button that appears once there is a value. `onSubmit` fires on Enter and
/// `onClear` when the value is cleared.
#[must_use = "a component does nothing until it is rendered: add it as a child or return it from `render`"]
#[derive(IntoElement)]
pub struct SearchField {
    state: Entity<InputState>,
    /// See [`SearchField::content`]: v3's field children-as-a-function.
    content: Option<std::sync::Arc<dyn Fn(SearchFieldRenderState) -> gpui::AnyElement + 'static>>,
    /// `name` — the submission name, forwarded to the inner `Input`.
    name: Option<SharedString>,
    /// `defaultValue` — forwarded to the inner `Input`.
    default_value: Option<SharedString>,
    /// `value` — forwarded to the inner `Input`.
    value: Option<SharedString>,
    /// `validationBehavior` — forwarded to the inner `Input`.
    validation_behavior: Option<crate::form::ValidationBehavior>,
    label: Option<SharedString>,
    /// `aria-label` — the explicit accessible name, forwarded to the inner
    /// `Input` so a label-less search field (v3's professions picker) still
    /// announces what it searches for.
    aria_label: Option<SharedString>,
    placeholder: SharedString,
    /// Whether `placeholder` came from the caller; otherwise render uses
    /// the localized default (`i18n::UiString::Search`).
    placeholder_is_set: bool,
    description: Option<SharedString>,
    variant: FieldVariant,
    variant_is_set: bool,
    recipes: Vec<SharedString>,
    text_size: Option<Pixels>,
    /// The field text's family, forwarded to the inner `Input`.
    font_family: Option<SharedString>,
    radius: Option<Pixels>,
    full_width: bool,
    /// Optional box geometry/chrome overrides forwarded to the inner `Input`.
    field: crate::util::FieldBox,
    is_disabled: bool,
    is_read_only: bool,
    is_required: bool,
    is_invalid: bool,
    /// `autoFocus` — take focus on the first render.
    auto_focus: bool,
    /// `validate` — run by the component, not the caller.
    validate: Option<crate::validation::Validator<str>>,
    /// `validationErrors` — messages from a server round-trip.
    validation_errors: Vec<SharedString>,
    on_change: Option<TextCallback>,
    on_submit: Option<TextCallback>,
    on_clear: Option<std::sync::Arc<dyn Fn(&mut Window, &mut App) + 'static>>,
    /// `SearchField.SearchIcon` — the leading glyph. `None` draws the magnifier.
    search_icon: Option<gpui::AnyElement>,
    /// `SearchField.ClearButton` children. `None` draws the close glyph.
    clear_icon: Option<gpui::AnyElement>,
    /// Trailing content inside the field, before the clear button. v3 composes
    /// it (a `Kbd` with the shortcut, in its "With Keyboard Shortcut" example).
    end_content: Option<gpui::AnyElement>,
    /// The `sx` slot, refined over the root style at the end of render.
    sx: Option<Box<gpui::StyleRefinement>>,
}

impl SearchField {
    /// v3's field `children`-as-a-function, handed the complete resolved field
    /// and query state.
    pub fn content(
        mut self,
        render: impl Fn(SearchFieldRenderState) -> gpui::AnyElement + 'static,
    ) -> Self {
        self.content = Some(std::sync::Arc::new(render));
        self
    }

    /// Builds the search field over `state`, borrowed or owned — see
    /// [`Input::new`].
    pub fn new(state: impl std::borrow::Borrow<Entity<InputState>>) -> Self {
        Self {
            content: None,
            state: state.borrow().clone(),
            name: None,
            default_value: None,
            value: None,
            validation_behavior: None,
            label: None,
            aria_label: None,
            placeholder: "Search".into(),
            placeholder_is_set: false,
            description: None,
            variant: FieldVariant::Primary,
            variant_is_set: false,
            recipes: Vec::new(),
            text_size: None,
            font_family: None,
            radius: None,
            full_width: false,
            field: crate::util::FieldBox::default(),
            is_disabled: false,
            is_read_only: false,
            is_required: false,
            is_invalid: false,
            auto_focus: false,
            validate: None,
            validation_errors: Vec::new(),
            on_change: None,
            on_submit: None,
            on_clear: None,
            search_icon: None,
            clear_icon: None,
            end_content: None,
            sx: None,
        }
    }

    /// Sets the visible label.
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// `aria-label` — see [`Input::aria_label`]. Wins over the label-derived
    /// accessible name without drawing a visible label.
    pub fn aria_label(mut self, text: impl Into<SharedString>) -> Self {
        self.aria_label = Some(text.into());
        self
    }

    /// Sets the placeholder shown while the value is empty.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self.placeholder_is_set = true;
        self
    }

    /// Sets the description text.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Sets the field variant.
    pub fn variant(mut self, variant: FieldVariant) -> Self {
        self.variant = variant;
        self.variant_is_set = true;
        self
    }

    /// Named recipe from `Theme.components.text_field.recipes`. Stackable.
    pub fn recipe(mut self, name: impl Into<SharedString>) -> Self {
        self.recipes.push(name.into());
        self
    }

    /// The field text size — forwarded to the inner [`Input`].
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.text_size = Some(size.into());
        self
    }

    /// The field text's font family — forwarded to the inner [`Input`], so
    /// the query, placeholder and caret measurement all use it (see
    /// [`Input::font_family`]). Not a v3 prop; v3 sets it with a class.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// The box's corner radius — forwarded to the inner [`Input`].
    pub fn radius(mut self, r: impl Into<Pixels>) -> Self {
        self.radius = Some(r.into());
        self
    }

    /// Makes the field fill its parent's width.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Overrides the responsive height of the inner field.
    pub fn height(mut self, h: impl Into<Pixels>) -> Self {
        self.field.height = Some(h.into());
        self
    }

    /// Replaces the box's `px-3` horizontal padding.
    pub fn padding_x(mut self, p: impl Into<Pixels>) -> Self {
        self.field.padding_x = Some(p.into());
        self
    }

    /// Renders the box with no background, border, field shadow or focus ring,
    /// for a caller painting around it.
    pub fn is_bare(mut self, v: bool) -> Self {
        self.field.is_bare = v;
        self.field.is_bare_is_set = true;
        self
    }

    /// Shows or hides only the search field's visual focus ring. The field
    /// remains focusable, editable and accessible when set to `false`.
    pub fn focus_ring(mut self, v: bool) -> Self {
        self.field.focus_ring = Some(v);
        self
    }

    /// Sets whether the field is disabled.
    pub fn is_disabled(mut self, v: bool) -> Self {
        self.is_disabled = v;
        self
    }

    /// Sets the handler called with the new value whenever it changes.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(std::sync::Arc::new(handler));
        self
    }

    /// Sets the handler called with the current value when Enter is pressed.
    pub fn on_submit(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(std::sync::Arc::new(handler));
        self
    }

    /// `name` — see [`Input::name`].
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// `defaultValue` — see [`Input::default_value`].
    pub fn default_value(mut self, text: impl Into<SharedString>) -> Self {
        self.default_value = Some(text.into());
        self
    }

    /// `value` — see [`Input::value`].
    pub fn value(mut self, text: impl Into<SharedString>) -> Self {
        self.value = Some(text.into());
        self
    }

    /// `SearchField.SearchIcon` — replaces the leading magnifier.
    pub fn search_icon(mut self, el: impl IntoElement) -> Self {
        self.search_icon = Some(el.into_any_element());
        self
    }

    /// Replaces the glyph inside `SearchField.ClearButton`.
    pub fn clear_icon(mut self, el: impl IntoElement) -> Self {
        self.clear_icon = Some(el.into_any_element());
        self
    }

    /// Trailing content inside the field — v3 composes a `Kbd` here.
    pub fn end_content(mut self, el: impl IntoElement) -> Self {
        self.end_content = Some(el.into_any_element());
        self
    }

    /// `validationBehavior` — see [`Input::validation_behavior`].
    pub fn validation_behavior(mut self, behavior: crate::form::ValidationBehavior) -> Self {
        self.validation_behavior = Some(behavior);
        self
    }

    /// `validate` — see [`Input::validate`].
    pub fn validate(mut self, f: impl Fn(&str) -> Option<SharedString> + 'static) -> Self {
        self.validate = Some(std::sync::Arc::new(f));
        self
    }

    /// `validationErrors` — see [`Input::validation_errors`].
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

    /// `isReadOnly` — the field shows its value but cannot be edited.
    pub fn is_read_only(mut self, v: bool) -> Self {
        self.is_read_only = v;
        self
    }

    /// `isRequired` — marks the label.
    pub fn is_required(mut self, v: bool) -> Self {
        self.is_required = v;
        self
    }

    /// `isInvalid` — applies the danger treatment.
    pub fn is_invalid(mut self, v: bool) -> Self {
        self.is_invalid = v;
        self
    }

    /// Called after the clear button empties the field.
    pub fn on_clear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(std::sync::Arc::new(handler));
        self
    }

    /// The one slot for caller-owned low-level styling: GPUI's styling methods
    /// (`bg`, `text_color`, `w`, `h`, `p`, `rounded`, `border_color`, …)
    /// applied to the search field's root element after every value the
    /// variant and the active theme chose, so they win. Held here and handed
    /// to the [`Input`] this field builds at render time, whose render
    /// applies it.
    pub fn sx(mut self, style: impl FnOnce(gpui::Div) -> gpui::Div) -> Self {
        crate::util::refine_sx(&mut self.sx, style);
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.colors();
        let validate = self.validate.clone();
        // `useSearchField` defaults `type` to `'search'`, so the rendered
        // input is `<input type="search">` and its role is the search one.
        let mut input = Input::new(self.state)
            .input_type(InputType::Search)
            // The search group is h-9 even when its input uses text-base.
            .height(self.field.resolved_height())
            .when_some(self.content, |i, render| {
                i.field_content(move |state| {
                    let is_empty = state.value.is_empty();
                    render(SearchFieldRenderState {
                        is_disabled: state.is_disabled,
                        is_invalid: state.is_invalid,
                        is_read_only: state.is_read_only,
                        is_required: state.is_required,
                        is_focused: state.focus.is_focused,
                        is_focus_within: state.focus.is_focus_within,
                        is_focus_visible: state.focus.is_focus_visible,
                        value: state.value,
                        is_empty,
                    })
                })
            })
            .placeholder(if self.placeholder_is_set {
                self.placeholder
            } else {
                crate::i18n::ui_string(crate::i18n::UiString::Search, cx)
            })
            .when_some(self.name, |i, n| i.name(n))
            .when_some(self.value, |i, v| i.value(v))
            .when_some(self.default_value, |i, v| i.default_value(v))
            .when_some(self.validation_behavior, |i, b| i.validation_behavior(b))
            .with_recipes(self.recipes)
            .is_disabled(self.is_disabled)
            .is_read_only(self.is_read_only)
            .is_required(self.is_required)
            .is_invalid(self.is_invalid)
            .validation_errors(self.validation_errors.clone())
            .auto_focus(self.auto_focus)
            .when_some(validate, |i, f| i.validate(move |v| f(v)))
            .is_clearable(true)
            .start_content(match self.search_icon {
                Some(icon) => icon,
                None => gpui::svg()
                    .size(crate::util::FIELD_ICON)
                    .path(crate::icons::SEARCH)
                    .flex_shrink_0()
                    .text_color(colors.muted)
                    .into_any_element(),
            });
        if self.variant_is_set {
            input = input.variant(self.variant);
        }
        if let Some(size) = self.text_size {
            input = input.text_size(size);
        }
        if let Some(family) = self.font_family {
            input = input.font_family(family);
        }
        if let Some(r) = self.radius {
            input = input.radius(r);
        }
        input = input.with_field_box(self.field);
        if let Some(icon) = self.clear_icon {
            input = input.clear_content(icon);
        }
        if let Some(end) = self.end_content {
            input = input.end_content(end);
        }

        if self.full_width {
            input = input.full_width();
        }
        if let Some(label) = self.label {
            input = input.label(label);
        }
        if let Some(label) = self.aria_label {
            input = input.aria_label(label);
        }
        if let Some(description) = self.description {
            input = input.description(description);
        }

        // React Aria reports `onClear` only for the clear affordance or its
        // Escape shortcut, never because ordinary editing reached "".
        input = input
            .clear_on_escape(true)
            .when_some(self.on_clear, |input, on_clear| input.on_clear(on_clear));
        if let Some(on_change) = self.on_change {
            input = input.on_change(move |text, window, cx| on_change(text, window, cx));
        }

        if let Some(on_submit) = self.on_submit {
            input = input.on_submit(move |text, window, cx| on_submit(text, window, cx));
        }

        // The `sx` slot rides the inner field, whose render applies it to the
        // root it returns — the same place a plain `Input`'s slot lands.
        input = input.sx_refinement(self.sx);

        input.render(window, cx)
    }
}

crate::util::impl_component_styled!(SearchField);
