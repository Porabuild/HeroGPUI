//! Sparse, typed component defaults and reusable named recipes.
//!
//! Empty styles preserve each component's stock behavior. Recipes are resolved
//! against the active theme during render, not captured when a builder is made.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use gpui::{Div, Hsla, Pixels, SharedString, StyleRefinement, Styled};

use crate::ThemeColors;
use herogpui_core::{Backdrop, ChipVariant, Color, FieldVariant, Size, ToggleVariant, Variant};

/// Diagnostic report emitted when a component requests a recipe name that is
/// absent from [`ComponentTheme::recipes`] while a diagnostic handler is
/// installed via [`set_unknown_recipe_diagnostic_handler`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct UnknownRecipeDiagnostic {
    /// Component family name (for example `"button"` or `"select"`).
    pub component: SharedString,
    /// Requested recipe name that was not found.
    pub requested: SharedString,
    /// Sorted list of recipe names registered on the active theme for `component`.
    pub available: Vec<SharedString>,
}

/// Callback invoked for unrecognized recipe lookups when enabled.
pub type UnknownRecipeDiagnosticHandler = Arc<dyn Fn(&UnknownRecipeDiagnostic) + Send + Sync>;

static UNKNOWN_RECIPE_HANDLER: RwLock<Option<UnknownRecipeDiagnosticHandler>> = RwLock::new(None);

thread_local! {
    static SCOPED_UNKNOWN_RECIPE_HANDLER: RefCell<Option<UnknownRecipeDiagnosticHandler>> =
        const { RefCell::new(None) };
}

/// Installs or clears an opt-in diagnostic callback for unrecognized component
/// recipe names.
///
/// The default handler is `None`, keeping missing recipe lookups silent with
/// graceful fallback to theme defaults and stock styling. Applications can
/// install a logger or panic hook during development without altering release
/// behavior.
///
/// For thread-isolated checks (such as concurrent tests), prefer
/// [`with_unknown_recipe_diagnostic_handler`].
pub fn set_unknown_recipe_diagnostic_handler(handler: Option<UnknownRecipeDiagnosticHandler>) {
    if let Ok(mut slot) = UNKNOWN_RECIPE_HANDLER.write() {
        *slot = handler;
    }
}

/// Runs `f` with a thread-local diagnostic callback installed for unrecognized
/// component recipe names, restoring the previous thread-local handler even if
/// `f` unwinds.
///
/// While active on the calling thread, this handler takes precedence over the
/// process-global handler configured via [`set_unknown_recipe_diagnostic_handler`]
/// without affecting other threads.
pub fn with_unknown_recipe_diagnostic_handler<R>(
    handler: UnknownRecipeDiagnosticHandler,
    f: impl FnOnce() -> R,
) -> R {
    struct Restore(Option<UnknownRecipeDiagnosticHandler>);
    impl Drop for Restore {
        fn drop(&mut self) {
            let prev = self.0.take();
            SCOPED_UNKNOWN_RECIPE_HANDLER.with(|slot| {
                *slot.borrow_mut() = prev;
            });
        }
    }
    let previous = SCOPED_UNKNOWN_RECIPE_HANDLER.with(|slot| slot.borrow_mut().replace(handler));
    let _guard = Restore(previous);
    f()
}

/// Semantic color token name resolved dynamically against [`ThemeColors`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComponentColorToken {
    /// The theme's `--background`.
    Background,
    /// The theme's `--foreground`.
    Foreground,
    /// The theme's `--muted`.
    Muted,
    /// The `--surface` background.
    Surface,
    /// The `--surface-foreground` color.
    SurfaceForeground,
    /// The `--surface-secondary` color.
    SurfaceSecondary,
    /// The `--surface-tertiary` color.
    SurfaceTertiary,
    /// The theme's `--border`.
    Border,
    /// The theme's `--separator`.
    Separator,
    /// The theme's `--focus`.
    Focus,
    /// The `--overlay` background.
    Overlay,
    /// The `--overlay-foreground` color.
    OverlayForeground,
    /// The `--field-background` color.
    FieldBackground,
    /// The `--field-foreground` color.
    FieldForeground,
    /// The `--field-placeholder` color.
    FieldPlaceholder,
    /// The `--field-border` color.
    FieldBorder,
    /// A role's base color.
    Role(Color),
    /// A role's on-color foreground.
    RoleForeground(Color),
    /// A role's hover shade.
    RoleHover(Color),
    /// A role's soft (tinted) shade.
    RoleSoft(Color),
    /// A role's soft hover shade.
    RoleSoftHover(Color),
}

impl ComponentColorToken {
    /// Canonical lowercase CSS token name for JSON serialization.
    pub fn token_name(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Foreground => "foreground",
            Self::Muted => "muted",
            Self::Surface => "surface",
            Self::SurfaceForeground => "surface-foreground",
            Self::SurfaceSecondary => "surface-secondary",
            Self::SurfaceTertiary => "surface-tertiary",
            Self::Border => "border",
            Self::Separator => "separator",
            Self::Focus => "focus",
            Self::Overlay => "overlay",
            Self::OverlayForeground => "overlay-foreground",
            Self::FieldBackground => "field-background",
            Self::FieldForeground => "field-foreground",
            Self::FieldPlaceholder => "field-placeholder",
            Self::FieldBorder => "field-border",
            Self::Role(Color::Default) => "default",
            Self::Role(Color::Accent) => "accent",
            Self::Role(Color::Success) => "success",
            Self::Role(Color::Warning) => "warning",
            Self::Role(Color::Danger) => "danger",
            Self::RoleForeground(Color::Default) => "default-foreground",
            Self::RoleForeground(Color::Accent) => "accent-foreground",
            Self::RoleForeground(Color::Success) => "success-foreground",
            Self::RoleForeground(Color::Warning) => "warning-foreground",
            Self::RoleForeground(Color::Danger) => "danger-foreground",
            Self::RoleHover(Color::Default) => "default-hover",
            Self::RoleHover(Color::Accent) => "accent-hover",
            Self::RoleHover(Color::Success) => "success-hover",
            Self::RoleHover(Color::Warning) => "warning-hover",
            Self::RoleHover(Color::Danger) => "danger-hover",
            Self::RoleSoft(Color::Default) => "default-soft",
            Self::RoleSoft(Color::Accent) => "accent-soft",
            Self::RoleSoft(Color::Success) => "success-soft",
            Self::RoleSoft(Color::Warning) => "warning-soft",
            Self::RoleSoft(Color::Danger) => "danger-soft",
            Self::RoleSoftHover(Color::Default) => "default-soft-hover",
            Self::RoleSoftHover(Color::Accent) => "accent-soft-hover",
            Self::RoleSoftHover(Color::Success) => "success-soft-hover",
            Self::RoleSoftHover(Color::Warning) => "warning-soft-hover",
            Self::RoleSoftHover(Color::Danger) => "danger-soft-hover",
        }
    }

    /// Parses a lowercase hyphenated CSS token name.
    pub fn from_token_name(name: &str) -> Option<Self> {
        match name {
            "background" => Some(Self::Background),
            "foreground" => Some(Self::Foreground),
            "muted" => Some(Self::Muted),
            "surface" => Some(Self::Surface),
            "surface-foreground" => Some(Self::SurfaceForeground),
            "surface-secondary" => Some(Self::SurfaceSecondary),
            "surface-tertiary" => Some(Self::SurfaceTertiary),
            "border" => Some(Self::Border),
            "separator" => Some(Self::Separator),
            "focus" => Some(Self::Focus),
            "overlay" => Some(Self::Overlay),
            "overlay-foreground" => Some(Self::OverlayForeground),
            "field-background" => Some(Self::FieldBackground),
            "field-foreground" => Some(Self::FieldForeground),
            "field-placeholder" => Some(Self::FieldPlaceholder),
            "field-border" => Some(Self::FieldBorder),
            _ => {
                if let Some(prefix) = name.strip_suffix("-soft-hover") {
                    Color::from_token(prefix).map(Self::RoleSoftHover)
                } else if let Some(prefix) = name.strip_suffix("-foreground") {
                    Color::from_token(prefix).map(Self::RoleForeground)
                } else if let Some(prefix) = name.strip_suffix("-hover") {
                    Color::from_token(prefix).map(Self::RoleHover)
                } else if let Some(prefix) = name.strip_suffix("-soft") {
                    Color::from_token(prefix).map(Self::RoleSoft)
                } else {
                    Color::from_token(name).map(Self::Role)
                }
            }
        }
    }

    /// Resolves this semantic token against `colors`.
    pub fn resolve(self, colors: &ThemeColors) -> Hsla {
        let role = |role| match role {
            Color::Default => &colors.default,
            Color::Accent => &colors.accent,
            Color::Success => &colors.success,
            Color::Warning => &colors.warning,
            Color::Danger => &colors.danger,
        };
        match self {
            Self::Background => colors.background,
            Self::Foreground => colors.foreground,
            Self::Muted => colors.muted,
            Self::Surface => colors.surface.background,
            Self::SurfaceForeground => colors.surface.foreground,
            Self::SurfaceSecondary => colors.surface_secondary,
            Self::SurfaceTertiary => colors.surface_tertiary,
            Self::Border => colors.border,
            Self::Separator => colors.separator,
            Self::Focus => colors.focus,
            Self::Overlay => colors.overlay.background,
            Self::OverlayForeground => colors.overlay.foreground,
            Self::FieldBackground => colors.field.background,
            Self::FieldForeground => colors.field.foreground,
            Self::FieldPlaceholder => colors.field.placeholder,
            Self::FieldBorder => colors.field.border,
            Self::Role(color) => role(color).color,
            Self::RoleForeground(color) => role(color).foreground,
            Self::RoleHover(color) => role(color).hover(),
            Self::RoleSoft(color) => role(color).soft(),
            Self::RoleSoftHover(color) => role(color).soft_hover(),
        }
    }
}

/// A color resolved from the active palette, or an application-defined literal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComponentColor {
    /// A literal color supplied by the application.
    Literal(Hsla),
    /// The theme's `--background`.
    Background,
    /// The theme's `--foreground`.
    Foreground,
    /// The theme's `--muted`.
    Muted,
    /// The `--surface` background.
    Surface,
    /// The `--surface-foreground` color.
    SurfaceForeground,
    /// The `--surface-secondary` color.
    SurfaceSecondary,
    /// The `--surface-tertiary` color.
    SurfaceTertiary,
    /// The theme's `--border`.
    Border,
    /// The theme's `--separator`.
    Separator,
    /// The theme's `--focus`.
    Focus,
    /// The `--overlay` background.
    Overlay,
    /// The `--overlay-foreground` color.
    OverlayForeground,
    /// The `--field-background` color.
    FieldBackground,
    /// The `--field-foreground` color.
    FieldForeground,
    /// The `--field-placeholder` color.
    FieldPlaceholder,
    /// The `--field-border` color.
    FieldBorder,
    /// A role's base color.
    Role(Color),
    /// A role's on-color foreground.
    RoleForeground(Color),
    /// A role's hover shade.
    RoleHover(Color),
    /// A role's soft (tinted) shade.
    RoleSoft(Color),
    /// A role's soft hover shade.
    RoleSoftHover(Color),
    /// A semantic token with a multiplicative alpha factor in `0.0..=1.0`.
    Alpha(ComponentColorToken, f32),
}

impl From<Hsla> for ComponentColor {
    fn from(color: Hsla) -> Self {
        Self::Literal(color)
    }
}

impl From<ComponentColorToken> for ComponentColor {
    fn from(token: ComponentColorToken) -> Self {
        Self::from_token(token, None)
    }
}

fn clamp_alpha(alpha: f32) -> f32 {
    if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

impl ComponentColor {
    /// Constructs a [`ComponentColor`] from a semantic token and optional alpha factor.
    pub fn from_token(token: ComponentColorToken, alpha: Option<f32>) -> Self {
        if let Some(alpha) = alpha {
            return Self::Alpha(token, clamp_alpha(alpha));
        }
        match token {
            ComponentColorToken::Background => Self::Background,
            ComponentColorToken::Foreground => Self::Foreground,
            ComponentColorToken::Muted => Self::Muted,
            ComponentColorToken::Surface => Self::Surface,
            ComponentColorToken::SurfaceForeground => Self::SurfaceForeground,
            ComponentColorToken::SurfaceSecondary => Self::SurfaceSecondary,
            ComponentColorToken::SurfaceTertiary => Self::SurfaceTertiary,
            ComponentColorToken::Border => Self::Border,
            ComponentColorToken::Separator => Self::Separator,
            ComponentColorToken::Focus => Self::Focus,
            ComponentColorToken::Overlay => Self::Overlay,
            ComponentColorToken::OverlayForeground => Self::OverlayForeground,
            ComponentColorToken::FieldBackground => Self::FieldBackground,
            ComponentColorToken::FieldForeground => Self::FieldForeground,
            ComponentColorToken::FieldPlaceholder => Self::FieldPlaceholder,
            ComponentColorToken::FieldBorder => Self::FieldBorder,
            ComponentColorToken::Role(role) => Self::Role(role),
            ComponentColorToken::RoleForeground(role) => Self::RoleForeground(role),
            ComponentColorToken::RoleHover(role) => Self::RoleHover(role),
            ComponentColorToken::RoleSoft(role) => Self::RoleSoft(role),
            ComponentColorToken::RoleSoftHover(role) => Self::RoleSoftHover(role),
        }
    }

    /// Returns the underlying semantic token and optional alpha factor, or
    /// `Err(hsla)` when this color is a literal value.
    pub fn into_token(self) -> Result<(ComponentColorToken, Option<f32>), Hsla> {
        match self {
            Self::Literal(color) => Err(color),
            Self::Background => Ok((ComponentColorToken::Background, None)),
            Self::Foreground => Ok((ComponentColorToken::Foreground, None)),
            Self::Muted => Ok((ComponentColorToken::Muted, None)),
            Self::Surface => Ok((ComponentColorToken::Surface, None)),
            Self::SurfaceForeground => Ok((ComponentColorToken::SurfaceForeground, None)),
            Self::SurfaceSecondary => Ok((ComponentColorToken::SurfaceSecondary, None)),
            Self::SurfaceTertiary => Ok((ComponentColorToken::SurfaceTertiary, None)),
            Self::Border => Ok((ComponentColorToken::Border, None)),
            Self::Separator => Ok((ComponentColorToken::Separator, None)),
            Self::Focus => Ok((ComponentColorToken::Focus, None)),
            Self::Overlay => Ok((ComponentColorToken::Overlay, None)),
            Self::OverlayForeground => Ok((ComponentColorToken::OverlayForeground, None)),
            Self::FieldBackground => Ok((ComponentColorToken::FieldBackground, None)),
            Self::FieldForeground => Ok((ComponentColorToken::FieldForeground, None)),
            Self::FieldPlaceholder => Ok((ComponentColorToken::FieldPlaceholder, None)),
            Self::FieldBorder => Ok((ComponentColorToken::FieldBorder, None)),
            Self::Role(role) => Ok((ComponentColorToken::Role(role), None)),
            Self::RoleForeground(role) => Ok((ComponentColorToken::RoleForeground(role), None)),
            Self::RoleHover(role) => Ok((ComponentColorToken::RoleHover(role), None)),
            Self::RoleSoft(role) => Ok((ComponentColorToken::RoleSoft(role), None)),
            Self::RoleSoftHover(role) => Ok((ComponentColorToken::RoleSoftHover(role), None)),
            Self::Alpha(token, alpha) => Ok((token, Some(alpha))),
        }
    }

    /// Scales this color's opacity by `alpha` (clamped to `0.0..=1.0`),
    /// preserving dynamic light/dark token resolution when semantic.
    pub fn with_alpha(self, alpha: f32) -> Self {
        let clamped = clamp_alpha(alpha);
        match self.into_token() {
            Err(color) => Self::Literal(color.opacity(clamped)),
            Ok((token, Some(existing))) => Self::Alpha(token, clamp_alpha(existing) * clamped),
            Ok((token, None)) => Self::Alpha(token, clamped),
        }
    }

    /// Resolves this color against `colors`.
    pub fn resolve(self, colors: &ThemeColors) -> Hsla {
        match self.into_token() {
            Err(color) => color,
            Ok((token, None)) => token.resolve(colors),
            Ok((token, Some(alpha))) => token.resolve(colors).opacity(clamp_alpha(alpha)),
        }
    }
}

/// Sparse overlay semantics for a typed component style.
pub trait ComponentStyle: Clone + Default {
    /// Replace only the properties supplied by `overlay`.
    fn refine(&mut self, overlay: &Self);
}

/// Application-wide defaults plus named overlays for one component family.
#[must_use = "builder methods return a new value; the original is unchanged"]
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct ComponentTheme<T> {
    /// Defaults applied to every instance of the component.
    pub defaults: T,
    /// Named overlays, refined over the defaults in the order they are requested.
    pub recipes: HashMap<SharedString, T>,
}

impl<T: Default> Default for ComponentTheme<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> ComponentTheme<T> {
    /// Creates a theme with the given defaults and no recipes.
    pub fn new(defaults: T) -> Self {
        Self {
            defaults,
            recipes: HashMap::new(),
        }
    }

    /// Replaces the defaults.
    pub fn defaults(mut self, defaults: T) -> Self {
        self.defaults = defaults;
        self
    }

    /// Registers a named recipe, replacing any earlier recipe of that name.
    pub fn recipe(mut self, name: impl Into<SharedString>, style: T) -> Self {
        self.recipes.insert(name.into(), style);
        self
    }
}

impl<T: ComponentStyle> ComponentTheme<T> {
    /// Merges `overlay` onto `self`, refining `defaults` and merging each
    /// named recipe by key instead of discarding existing entries.
    pub fn refine(&mut self, overlay: &Self) {
        self.defaults.refine(&overlay.defaults);
        for (name, style) in &overlay.recipes {
            self.recipes
                .entry(name.clone())
                .and_modify(|existing| existing.refine(style))
                .or_insert_with(|| style.clone());
        }
    }

    fn apply_with(
        &self,
        style: &mut T,
        names: &[SharedString],
        mut on_missing: impl FnMut(&SharedString),
    ) {
        for name in names {
            if let Some(recipe) = self.recipes.get(name) {
                style.refine(recipe);
            } else {
                on_missing(name);
            }
        }
    }

    /// Resolve defaults, then named recipes in order. Missing names add no
    /// override, so switching to a stock theme restores stock presentation.
    pub fn resolve(&self, names: &[SharedString]) -> T {
        let mut style = self.defaults.clone();
        self.apply_with(&mut style, names, |_| {});
        style
    }

    /// Applies named recipes onto an already-resolved `style` without
    /// re-applying `self.defaults`, notifying any active
    /// [`UnknownRecipeDiagnosticHandler`] for missing recipe names.
    pub fn refine_named(&self, component: &str, style: &mut T, names: &[SharedString]) {
        self.apply_with(style, names, |name| {
            if let Some(handler) = SCOPED_UNKNOWN_RECIPE_HANDLER
                .with(|slot| slot.borrow().clone())
                .or_else(|| {
                    UNKNOWN_RECIPE_HANDLER
                        .read()
                        .ok()
                        .and_then(|slot| slot.clone())
                })
            {
                let mut available: Vec<SharedString> = self.recipes.keys().cloned().collect();
                available.sort_by(|a, b| a.as_str().cmp(b.as_str()));
                handler(&UnknownRecipeDiagnostic {
                    component: SharedString::from(component.to_owned()),
                    requested: name.clone(),
                    available,
                });
            }
        });
    }

    /// Like [`ComponentTheme::resolve`], while also notifying any handler
    /// registered with [`set_unknown_recipe_diagnostic_handler`] when a
    /// requested recipe name is absent from `self.recipes`.
    pub fn resolve_named(&self, component: &str, names: &[SharedString]) -> T {
        let mut style = self.defaults.clone();
        self.refine_named(component, &mut style, names);
        style
    }
}

macro_rules! component_style_setter {
    ($(#[$field_meta:meta])* $field:ident: @exact $ty:ty) => {
        $(#[$field_meta])*
        pub fn $field(mut self, value: $ty) -> Self {
            self.$field = Some(value);
            self
        }
    };
    ($(#[$field_meta:meta])* $field:ident: $ty:ty) => {
        $(#[$field_meta])*
        pub fn $field(mut self, value: impl Into<$ty>) -> Self {
            self.$field = Some(value.into());
            self
        }
    };
}

macro_rules! component_style {
    ($(#[$meta:meta])* $name:ident { $($(#[$field_meta:meta])* $field:ident: $(@$tag:ident)? $ty:ty),* $(,)? }) => {
        $(#[$meta])*
        #[must_use = "builder methods return a new value; the original is unchanged"]
        #[derive(Clone, Debug, Default)]
        #[non_exhaustive]
        pub struct $name {
            $($(#[$field_meta])* pub $field: Option<$ty>,)*
        }
        impl $name {
            $(
                component_style_setter!($(#[$field_meta])* $field: $(@$tag)? $ty);
            )*
        }
        impl ComponentStyle for $name {
            fn refine(&mut self, overlay: &Self) {
                $(if overlay.$field.is_some() {
                    self.$field = overlay.$field.clone();
                })*
            }
        }
    };
}

component_style! {
    /// Slider perimeter radius, including both thumb layers and edge caps.
    SliderStyle {
        /// Corner radius.
        radius: Pixels,
    }
}
component_style! {
    /// Switch track and thumb radius.
    SwitchStyle {
        /// Corner radius.
        radius: Pixels,
    }
}
component_style! {
    /// Select trigger and detached option-panel presentation.
    SelectStyle {
        /// Field variant.
        variant: FieldVariant,
        /// Trigger height.
        height: Pixels,
        /// Horizontal padding on the trigger.
        padding_x: Pixels,
        /// Vertical padding on the trigger, in place of v3's `py-2`.
        ///
        /// The trigger is `min-h` based, so a single-line value keeps the
        /// resolved height (36px of `line-height: 20px` plus 8px each side)
        /// while a value that wraps to two lines grows the trigger the way
        /// upstream's `py-2` does. Bare and fixed-height triggers default to zero.
        padding_y: Pixels,
        /// Text size in the trigger.
        trigger_text_size: Pixels,
        /// Option row height.
        row_height: Pixels,
        /// Horizontal padding on an option row.
        row_padding_x: Pixels,
        /// Vertical padding on an option row.
        row_padding_y: Pixels,
        /// Text size in an option row.
        row_text_size: Pixels,
        /// Padding inside the option panel.
        panel_padding: Pixels,
        #[doc = "Spacing between the Select option rows."]
        panel_gap: Pixels,
        #[doc = "Minimum width of the detached option panel."]
        panel_min_width: Pixels,
        /// Corner radius.
        radius: Pixels,
        /// Background of a hovered option row.
        row_hover_bg: ComponentColor,
        /// Resting text/icon foreground of an option row.
        row_foreground: ComponentColor,
        /// Text/icon foreground of a hovered option row.
        row_hover_foreground: ComponentColor,
        /// Whether the trigger drops its own field chrome.
        is_bare: bool,
    }
}
component_style! {
    /// Menu panel and row presentation; also inherited by submenus.
    MenuStyle {
        /// Minimum panel width.
        panel_min_width: Pixels,
        /// Maximum panel width.
        panel_max_width: Pixels,
        /// Maximum panel height.
        panel_max_height: Pixels,
        /// Padding inside the panel.
        panel_padding: Pixels,
        /// Gap between rows in the panel.
        panel_gap: Pixels,
        /// Row height.
        row_height: Pixels,
        /// Horizontal padding on a row.
        row_padding_x: Pixels,
        /// Vertical padding on a row.
        row_padding_y: Pixels,
        /// Row text size.
        row_text_size: Pixels,
        /// Gap between a row's contents.
        row_gap: Pixels,
        /// Background of a hovered row.
        row_hover_bg: ComponentColor,
        /// Foreground of a hovered row.
        row_hover_foreground: ComponentColor,
        /// Corner radius.
        radius: Pixels,
        /// An absolute horizontal inset on each edge of a
        /// `MenuItem::Separator`, in place of v3's proportional
        /// `ms-[3%] w-[94%]`.
        ///
        /// Unset keeps that proportional rule. Set, the inset is the same
        /// number of pixels at any panel width — AppKit's own menu separator
        /// is inset 15pt on each side inside wider panel bounds.
        separator_inset: Pixels,
        /// Thickness of a `MenuItem::Separator`.
        ///
        /// Unset keeps `LayoutTheme::border_width`, the hairline every other
        /// rule in the port uses.
        separator_thickness: Pixels,
        /// Whether the panel and its submenus play their entry animation.
        animate_entry: bool,
    }
}
component_style! {
    /// Shared Input/TextField/SearchField presentation. Glyph hit testing uses
    /// the same text size; the stock 20px line advance remains unchanged.
    TextFieldStyle {
        /// Field variant.
        variant: FieldVariant,
        /// Field height.
        height: Pixels,
        /// Horizontal padding.
        padding_x: Pixels,
        /// Text size.
        text_size: Pixels,
        /// Corner radius.
        radius: Pixels,
        /// Whether the field drops its own chrome (background, border, shadow and rings).
        is_bare: bool,
        /// Whether the focus ring is drawn.
        focus_ring: bool,
        /// Background color.
        background: ComponentColor,
        /// Foreground (text) color.
        foreground: ComponentColor,
        /// Placeholder color.
        placeholder: ComponentColor,
    }
}
component_style! {
    /// Tooltip surface presentation and default hover timing.
    TooltipStyle {
        /// Corner radius of the tooltip surface.
        radius: Pixels,
        /// Distance in pixels between the trigger and the tooltip surface.
        offset: Pixels,
        /// Hover delay in milliseconds before opening.
        delay_ms: @exact u64,
        /// Hover delay in milliseconds before closing.
        close_delay_ms: @exact u64,
        /// Uniform inner padding inside the tooltip panel.
        padding: Pixels,
        /// Text size inside the tooltip surface.
        text_size: Pixels,
        /// Surface background color.
        background: ComponentColor,
        /// Text foreground color.
        foreground: ComponentColor,
    }
}
component_style! {
    /// Popover dialog panel presentation.
    PopoverStyle {
        /// Corner radius of the popover panel.
        radius: Pixels,
        /// Uniform inner padding inside the popover panel.
        padding: Pixels,
        /// Distance in pixels between the trigger and the popover panel.
        offset: Pixels,
        /// Detached panel width.
        panel_width: Pixels,
        /// Panel background color.
        background: ComponentColor,
        /// Panel foreground color.
        foreground: ComponentColor,
    }
}
component_style! {
    /// Multi-line TextArea presentation defaults and recipes.
    TextAreaStyle {
        /// Field variant.
        variant: FieldVariant,
        /// Horizontal padding inside the multi-line box.
        padding_x: Pixels,
        /// Text and placeholder size.
        text_size: Pixels,
        /// Corner radius.
        radius: Pixels,
        /// Whether the field drops its own chrome (background, border, shadow and rings).
        is_bare: bool,
        /// Whether the focus ring is drawn.
        focus_ring: bool,
        /// Background color.
        background: ComponentColor,
        /// Foreground (text) color.
        foreground: ComponentColor,
        /// Placeholder color.
        placeholder: ComponentColor,
    }
}
component_style! {
    /// Tabs list container and indicator presentation.
    TabsStyle {
        /// Corner radius of the list container and sliding indicator.
        radius: Pixels,
        /// List container background color.
        list_bg: ComponentColor,
        /// Active indicator fill color.
        indicator_bg: ComponentColor,
        /// Whether the primary indicator renders its surface shadow.
        indicator_shadow: bool,
        /// Uniform padding inset inside the primary tab list tray.
        list_padding: Pixels,
        /// Whether unselected tabs render the hover wash overlay.
        hover_fill: bool,
        /// Label text size inside each tab.
        text_size: Pixels,
        /// Minimum width of each tab in a vertical tab list.
        vertical_tab_min_width: Pixels,
        /// Resting foreground (text/icon) color for an unselected tab.
        tab_foreground: ComponentColor,
        /// Foreground (text/icon) color for a hovered unselected tab.
        tab_hover_foreground: ComponentColor,
        /// Foreground (text/icon) color for the selected tab.
        selected_foreground: ComponentColor,
    }
}
component_style! {
    /// ToggleButton defaults and named recipes.
    ToggleButtonStyle {
        /// Toggle variant.
        variant: @exact ToggleVariant,
        /// Size step.
        size: @exact Size,
        /// Corner radius.
        radius: Pixels,
        /// Explicit height.
        height: Pixels,
        /// Minimum width.
        min_width: Pixels,
        /// Explicit width.
        width: Pixels,
        /// Horizontal padding.
        padding_x: Pixels,
        /// Label text size.
        text_size: Pixels,
        /// Label line height.
        line_height: Pixels,
        /// Gap between child elements.
        gap: Pixels,
        /// Overall opacity multiplier in `0.0..=1.0`.
        opacity: @exact f32,
        /// Resting background color when unselected.
        background: ComponentColor,
        /// Resting foreground color when unselected.
        foreground: ComponentColor,
        /// Background color while hovered.
        hover_bg: ComponentColor,
        /// Foreground color while hovered.
        hover_foreground: ComponentColor,
        /// Background color while selected.
        selected_bg: ComponentColor,
        /// Foreground color while selected.
        selected_foreground: ComponentColor,
    }
}
component_style! {
    /// Badge defaults and named recipes.
    BadgeStyle {
        /// Size step.
        size: @exact Size,
        /// Corner radius.
        radius: Pixels,
        /// Background fill color.
        background: ComponentColor,
        /// Text foreground color.
        foreground: ComponentColor,
        /// Cutout border/ring color separating the badge from its anchor.
        border_color: ComponentColor,
    }
}
component_style! {
    /// Chip defaults and named recipes.
    ChipStyle {
        /// Visual variant.
        variant: @exact ChipVariant,
        /// Size step.
        size: @exact Size,
        /// Corner radius.
        radius: Pixels,
        /// Explicit height.
        height: Pixels,
        /// Horizontal padding.
        padding_x: Pixels,
        /// Label text size.
        text_size: Pixels,
        /// Gap between child elements.
        gap: Pixels,
        /// Background color.
        background: ComponentColor,
        /// Foreground color.
        foreground: ComponentColor,
    }
}
component_style! {
    /// Checkbox defaults and named recipes.
    CheckboxStyle {
        /// Control box corner radius.
        radius: Pixels,
        /// Square control indicator box size.
        control_size: Pixels,
        /// Selected/indeterminate fill color.
        accent_bg: ComponentColor,
        /// Checkmark/dash stroke color inside the selected box.
        accent_foreground: ComponentColor,
        /// Border color for an unselected or outlined box.
        border_color: ComponentColor,
    }
}
component_style! {
    /// RadioGroup / Radio defaults and named recipes.
    RadioStyle {
        /// Outer radio circle size.
        control_size: Pixels,
        /// Inner selected dot size.
        indicator_size: Pixels,
        /// Selected fill / accent ring color.
        accent_color: ComponentColor,
        /// Unselected border color.
        border_color: ComponentColor,
    }
}
component_style! {
    /// Modal dialog panel and backdrop defaults and named recipes.
    ModalStyle {
        /// Panel corner radius.
        radius: Pixels,
        /// Inner dialog padding.
        padding: Pixels,
        /// Backdrop scrim style.
        backdrop: @exact Backdrop,
        /// Dialog panel background color.
        background: ComponentColor,
        /// Dialog panel foreground color.
        foreground: ComponentColor,
    }
}
component_style! {
    /// Sheet panel and handle defaults and named recipes.
    SheetStyle {
        /// Panel corner radius.
        radius: Pixels,
        /// Backdrop scrim style.
        backdrop: @exact Backdrop,
        /// Sheet panel background color.
        background: ComponentColor,
        /// Sheet panel foreground color.
        foreground: ComponentColor,
        /// Drag handle bar color.
        handle_color: ComponentColor,
    }
}
component_style! {
    /// Toast card and viewport defaults and named recipes.
    ToastStyle {
        /// Toast card corner radius.
        radius: Pixels,
        /// Uniform inner card padding.
        padding: Pixels,
        /// Toast card width in the viewport.
        width: Pixels,
        /// Vertical gap between stacked expanded toasts.
        gap: Pixels,
        /// Card background color.
        background: ComponentColor,
        /// Card foreground color.
        foreground: ComponentColor,
        /// Card border / dark-mode hairline color.
        border_color: ComponentColor,
    }
}
component_style! {
    /// Table metrics and surface defaults and named recipes.
    TableStyle {
        /// Shell corner radius.
        radius: Pixels,
        /// Header row height.
        header_height: Pixels,
        /// Body row height.
        row_height: Pixels,
        /// Horizontal cell padding.
        cell_padding_x: Pixels,
        /// Vertical cell padding.
        cell_padding_y: Pixels,
        /// Header cell text size.
        header_text_size: Pixels,
        /// Body cell text size.
        cell_text_size: Pixels,
        /// Header row background color.
        header_bg: ComponentColor,
        /// Resting text/icon foreground color for body rows.
        row_foreground: ComponentColor,
        /// Unselected body row hover wash color.
        row_hover_bg: ComponentColor,
        /// Text/icon foreground color for hovered unselected body rows.
        row_hover_foreground: ComponentColor,
        /// Selected row background tint color.
        selected_row_bg: ComponentColor,
        /// Text/icon foreground color for selected body rows.
        selected_row_foreground: ComponentColor,
        /// Header rule and cell divider color.
        separator_color: ComponentColor,
    }
}

/// Button recipes can combine semantic colors with a sparse GPUI root style.
/// Instance `sx` is refined over this style; instance builders retain precedence.
#[must_use = "builder methods return a new value; the original is unchanged"]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ButtonStyle {
    /// The variant this recipe selects.
    pub variant: Option<Variant>,
    /// The size this recipe selects.
    pub size: Option<Size>,
    /// Corner radius.
    pub radius: Option<Pixels>,
    /// Explicit height.
    pub height: Option<Pixels>,
    /// Minimum width.
    pub min_width: Option<Pixels>,
    /// Explicit width.
    pub width: Option<Pixels>,
    /// Horizontal padding.
    pub padding_x: Option<Pixels>,
    /// Label text size.
    pub text_size: Option<Pixels>,
    /// Label line height.
    pub line_height: Option<Pixels>,
    /// Gap between child elements.
    pub gap: Option<Pixels>,
    /// Overall opacity multiplier in `0.0..=1.0`.
    pub opacity: Option<f32>,
    /// Resting background.
    pub background: Option<ComponentColor>,
    /// Resting foreground.
    pub foreground: Option<ComponentColor>,
    /// Background while hovered.
    pub hover_bg: Option<ComponentColor>,
    /// Foreground while hovered.
    pub hover_foreground: Option<ComponentColor>,
    /// Background while pressed.
    pub pressed_bg: Option<ComponentColor>,
    /// Foreground while pressed.
    pub pressed_foreground: Option<ComponentColor>,
    /// Foreground while disabled.
    pub disabled_foreground: Option<ComponentColor>,
    /// A sparse GPUI root style refined over the button.
    pub style: Option<StyleRefinement>,
}

impl ButtonStyle {
    /// The variant this recipe selects.
    ///
    /// Ignored on any button whose call site named a variant of its own: the
    /// instance is the more specific source. A recipe that must survive
    /// `.variant(..)` should say what it wants outright —
    /// [`ButtonStyle::hover_bg`], [`ButtonStyle::background`] and their
    /// neighbours all apply whatever variant ends up in force — rather than
    /// express it by selecting a variant whose derived shades happen to match.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the corner radius.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// Sets the explicit height.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Sets the minimum width.
    pub fn min_width(mut self, min_width: impl Into<Pixels>) -> Self {
        self.min_width = Some(min_width.into());
        self
    }

    /// Sets the explicit width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Sets the horizontal padding.
    pub fn padding_x(mut self, padding_x: impl Into<Pixels>) -> Self {
        self.padding_x = Some(padding_x.into());
        self
    }

    /// Sets the label text size.
    pub fn text_size(mut self, text_size: impl Into<Pixels>) -> Self {
        self.text_size = Some(text_size.into());
        self
    }

    /// Sets the label line height.
    pub fn line_height(mut self, line_height: impl Into<Pixels>) -> Self {
        self.line_height = Some(line_height.into());
        self
    }

    /// Sets the gap between child elements.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = Some(gap.into());
        self
    }

    /// Sets the opacity multiplier in `0.0..=1.0`.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = Some(opacity);
        self
    }

    /// Sets the resting background.
    pub fn background(mut self, color: impl Into<ComponentColor>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// Sets the resting foreground.
    pub fn foreground(mut self, color: impl Into<ComponentColor>) -> Self {
        self.foreground = Some(color.into());
        self
    }

    /// Sets the hover background.
    pub fn hover_bg(mut self, color: impl Into<ComponentColor>) -> Self {
        self.hover_bg = Some(color.into());
        self
    }

    /// Sets the hover foreground.
    pub fn hover_foreground(mut self, color: impl Into<ComponentColor>) -> Self {
        self.hover_foreground = Some(color.into());
        self
    }

    /// Sets the pressed background.
    pub fn pressed_bg(mut self, color: impl Into<ComponentColor>) -> Self {
        self.pressed_bg = Some(color.into());
        self
    }

    /// Sets the pressed foreground.
    pub fn pressed_foreground(mut self, color: impl Into<ComponentColor>) -> Self {
        self.pressed_foreground = Some(color.into());
        self
    }

    /// Sets the disabled foreground.
    pub fn disabled_foreground(mut self, color: impl Into<ComponentColor>) -> Self {
        self.disabled_foreground = Some(color.into());
        self
    }

    /// Capture visual metrics such as height, padding, text size and gap.
    /// Prefer keeping flex placement and per-instance widths at the call site.
    pub fn style(mut self, style: impl FnOnce(Div) -> Div) -> Self {
        self.style = Some(style(gpui::div()).style().clone());
        self
    }
}

impl ComponentStyle for ButtonStyle {
    fn refine(&mut self, overlay: &Self) {
        macro_rules! fields {
            ($($field:ident),*) => {
                $(if overlay.$field.is_some() {
                    self.$field = overlay.$field;
                })*
            };
        }
        fields!(
            variant,
            size,
            radius,
            height,
            min_width,
            width,
            padding_x,
            text_size,
            line_height,
            gap,
            opacity,
            background,
            foreground,
            hover_bg,
            hover_foreground,
            pressed_bg,
            pressed_foreground,
            disabled_foreground
        );
        if let Some(style) = &overlay.style {
            use gpui::Refineable as _;
            self.style
                .get_or_insert_with(StyleRefinement::default)
                .refine(style);
        }
    }
}

/// Typed theme-owned defaults. No entry changes stock behavior until configured.
#[must_use = "builder methods return a new value; the original is unchanged"]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ComponentThemes {
    /// Slider defaults and recipes.
    pub slider: ComponentTheme<SliderStyle>,
    /// Switch defaults and recipes.
    pub switch: ComponentTheme<SwitchStyle>,
    /// Select defaults and recipes.
    pub select: ComponentTheme<SelectStyle>,
    /// Menu defaults and recipes.
    pub menu: ComponentTheme<MenuStyle>,
    /// Button defaults and recipes.
    pub button: ComponentTheme<ButtonStyle>,
    /// Text field defaults and recipes.
    pub text_field: ComponentTheme<TextFieldStyle>,
    /// Tooltip defaults and recipes.
    pub tooltip: ComponentTheme<TooltipStyle>,
    /// Popover defaults and recipes.
    pub popover: ComponentTheme<PopoverStyle>,
    /// TextArea defaults and recipes.
    pub textarea: ComponentTheme<TextAreaStyle>,
    /// Tabs defaults and recipes.
    pub tabs: ComponentTheme<TabsStyle>,
    /// ToggleButton defaults and recipes.
    pub toggle_button: ComponentTheme<ToggleButtonStyle>,
    /// Badge defaults and recipes.
    pub badge: ComponentTheme<BadgeStyle>,
    /// Chip defaults and recipes.
    pub chip: ComponentTheme<ChipStyle>,
    /// Checkbox defaults and recipes.
    pub checkbox: ComponentTheme<CheckboxStyle>,
    /// RadioGroup / Radio defaults and recipes.
    pub radio: ComponentTheme<RadioStyle>,
    /// Modal defaults and recipes.
    pub modal: ComponentTheme<ModalStyle>,
    /// Sheet defaults and recipes.
    pub sheet: ComponentTheme<SheetStyle>,
    /// Toast defaults and recipes.
    pub toast: ComponentTheme<ToastStyle>,
    /// Table defaults and recipes.
    pub table: ComponentTheme<TableStyle>,
}

impl ComponentThemes {
    /// Sets the slider defaults and recipes.
    pub fn slider(mut self, slider: ComponentTheme<SliderStyle>) -> Self {
        self.slider = slider;
        self
    }

    /// Sets the switch defaults and recipes.
    pub fn switch(mut self, switch: ComponentTheme<SwitchStyle>) -> Self {
        self.switch = switch;
        self
    }

    /// Sets the select defaults and recipes.
    pub fn select(mut self, select: ComponentTheme<SelectStyle>) -> Self {
        self.select = select;
        self
    }

    /// Sets the menu defaults and recipes.
    pub fn menu(mut self, menu: ComponentTheme<MenuStyle>) -> Self {
        self.menu = menu;
        self
    }

    /// Sets the button defaults and recipes.
    pub fn button(mut self, button: ComponentTheme<ButtonStyle>) -> Self {
        self.button = button;
        self
    }

    /// Sets the text field defaults and recipes.
    pub fn text_field(mut self, text_field: ComponentTheme<TextFieldStyle>) -> Self {
        self.text_field = text_field;
        self
    }

    /// Sets the tooltip defaults and recipes.
    pub fn tooltip(mut self, tooltip: ComponentTheme<TooltipStyle>) -> Self {
        self.tooltip = tooltip;
        self
    }

    /// Sets the popover defaults and recipes.
    pub fn popover(mut self, popover: ComponentTheme<PopoverStyle>) -> Self {
        self.popover = popover;
        self
    }

    /// Sets the textarea defaults and recipes.
    pub fn textarea(mut self, textarea: ComponentTheme<TextAreaStyle>) -> Self {
        self.textarea = textarea;
        self
    }

    /// Sets the tabs defaults and recipes.
    pub fn tabs(mut self, tabs: ComponentTheme<TabsStyle>) -> Self {
        self.tabs = tabs;
        self
    }

    /// Sets the toggle button defaults and recipes.
    pub fn toggle_button(mut self, toggle_button: ComponentTheme<ToggleButtonStyle>) -> Self {
        self.toggle_button = toggle_button;
        self
    }

    /// Sets the badge defaults and recipes.
    pub fn badge(mut self, badge: ComponentTheme<BadgeStyle>) -> Self {
        self.badge = badge;
        self
    }

    /// Sets the chip defaults and recipes.
    pub fn chip(mut self, chip: ComponentTheme<ChipStyle>) -> Self {
        self.chip = chip;
        self
    }

    /// Sets the checkbox defaults and recipes.
    pub fn checkbox(mut self, checkbox: ComponentTheme<CheckboxStyle>) -> Self {
        self.checkbox = checkbox;
        self
    }

    /// Sets the radio defaults and recipes.
    pub fn radio(mut self, radio: ComponentTheme<RadioStyle>) -> Self {
        self.radio = radio;
        self
    }

    /// Sets the modal defaults and recipes.
    pub fn modal(mut self, modal: ComponentTheme<ModalStyle>) -> Self {
        self.modal = modal;
        self
    }

    /// Sets the sheet defaults and recipes.
    pub fn sheet(mut self, sheet: ComponentTheme<SheetStyle>) -> Self {
        self.sheet = sheet;
        self
    }

    /// Sets the toast defaults and recipes.
    pub fn toast(mut self, toast: ComponentTheme<ToastStyle>) -> Self {
        self.toast = toast;
        self
    }

    /// Sets the table defaults and recipes.
    pub fn table(mut self, table: ComponentTheme<TableStyle>) -> Self {
        self.table = table;
        self
    }

    /// Merges `overlay` onto `self` without discarding unmentioned families or recipes.
    pub fn refine(&mut self, overlay: &Self) {
        self.slider.refine(&overlay.slider);
        self.switch.refine(&overlay.switch);
        self.select.refine(&overlay.select);
        self.menu.refine(&overlay.menu);
        self.button.refine(&overlay.button);
        self.text_field.refine(&overlay.text_field);
        self.tooltip.refine(&overlay.tooltip);
        self.popover.refine(&overlay.popover);
        self.textarea.refine(&overlay.textarea);
        self.tabs.refine(&overlay.tabs);
        self.toggle_button.refine(&overlay.toggle_button);
        self.badge.refine(&overlay.badge);
        self.chip.refine(&overlay.chip);
        self.checkbox.refine(&overlay.checkbox);
        self.radio.refine(&overlay.radio);
        self.modal.refine(&overlay.modal);
        self.sheet.refine(&overlay.sheet);
        self.toast.refine(&overlay.toast);
        self.table.refine(&overlay.table);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ThemeColors;
    use gpui::px;
    use herogpui_core::oklch;
    use std::sync::Mutex;

    static DIAGNOSTIC_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn empty_styles_resolve_to_stock_none_fields() {
        let themes = ComponentThemes::default();
        let slider = themes.slider.resolve(&[]);
        assert_eq!(slider.radius, None);
        let button = themes.button.resolve(&[]);
        assert_eq!(button.variant, None);
        assert!(button.style.is_none());
        assert_eq!(themes.tooltip.resolve(&[]).radius, None);
        assert_eq!(themes.popover.resolve(&[]).padding, None);
        assert_eq!(themes.textarea.resolve(&[]).padding_x, None);
        assert_eq!(themes.tabs.resolve(&[]).indicator_shadow, None);
    }

    #[test]
    fn recipes_refine_in_order_and_missing_names_are_ignored() {
        let theme = ComponentTheme::new(MenuStyle::default().panel_gap(px(2.)))
            .recipe(
                "compact",
                MenuStyle::default().row_height(px(28.)).panel_gap(px(0.)),
            )
            .recipe(
                "accent",
                MenuStyle::default().row_hover_bg(ComponentColor::Role(Color::Accent)),
            );
        let missing = theme.resolve(&["missing".into()]);
        assert_eq!(missing.panel_gap, Some(px(2.)));
        assert_eq!(missing.row_height, None);

        let stacked = theme.resolve(&["compact".into(), "accent".into()]);
        assert_eq!(stacked.panel_gap, Some(px(0.)));
        assert_eq!(stacked.row_height, Some(px(28.)));
        assert_eq!(
            stacked.row_hover_bg,
            Some(ComponentColor::Role(Color::Accent))
        );
    }

    #[test]
    fn text_field_theme_can_configure_focus_ring_visibility() {
        let theme = ComponentTheme::new(TextFieldStyle::default().focus_ring(false))
            .recipe("ring", TextFieldStyle::default().focus_ring(true));
        assert_eq!(theme.resolve(&[]).focus_ring, Some(false));
        assert_eq!(theme.resolve(&["ring".into()]).focus_ring, Some(true));
    }

    #[test]
    fn tooltip_popover_textarea_and_tabs_styles_refine_cleanly() {
        let themes = ComponentThemes::default()
            .tooltip(
                ComponentTheme::new(TooltipStyle::default().padding(px(6.)).delay_ms(200))
                    .recipe("compact", TooltipStyle::default().text_size(px(11.))),
            )
            .popover(
                ComponentTheme::new(
                    PopoverStyle::default()
                        .padding(px(12.))
                        .panel_width(px(220.)),
                )
                .recipe("flush", PopoverStyle::default().padding(px(4.))),
            )
            .textarea(
                ComponentTheme::new(TextAreaStyle::default().focus_ring(false))
                    .recipe("compact", TextAreaStyle::default().padding_x(px(8.))),
            )
            .tabs(
                ComponentTheme::new(TabsStyle::default().indicator_shadow(false))
                    .recipe("dense", TabsStyle::default().list_padding(px(0.))),
            );

        let tip = themes.tooltip.resolve(&["compact".into()]);
        assert_eq!(tip.padding, Some(px(6.)));
        assert_eq!(tip.delay_ms, Some(200));
        assert_eq!(tip.text_size, Some(px(11.)));

        let pop = themes.popover.resolve(&["flush".into()]);
        assert_eq!(pop.panel_width, Some(px(220.)));
        assert_eq!(pop.padding, Some(px(4.)));

        let ta = themes.textarea.resolve(&["compact".into()]);
        assert_eq!(ta.focus_ring, Some(false));
        assert_eq!(ta.padding_x, Some(px(8.)));

        let tabs = themes.tabs.resolve(&["dense".into()]);
        assert_eq!(tabs.indicator_shadow, Some(false));
        assert_eq!(tabs.list_padding, Some(px(0.)));
    }

    #[test]
    fn unknown_recipe_diagnostics_are_opt_in_and_silent_by_default() {
        let _guard = DIAGNOSTIC_TEST_LOCK.lock().unwrap();
        set_unknown_recipe_diagnostic_handler(None);

        let theme = ComponentTheme::new(TooltipStyle::default().padding(px(6.)))
            .recipe("zeta", TooltipStyle::default())
            .recipe("alpha", TooltipStyle::default());

        // Default handler is None: silent fallback still returns defaults.
        let resolved = theme.resolve_named("tooltip", &["missing".into()]);
        assert_eq!(resolved.padding, Some(px(6.)));

        let events = Arc::new(Mutex::new(Vec::<UnknownRecipeDiagnostic>::new()));
        let recorded = events.clone();
        set_unknown_recipe_diagnostic_handler(Some(Arc::new(move |diag| {
            recorded.lock().unwrap().push(diag.clone());
        })));

        let _ = theme.resolve_named("tooltip", &["alpha".into(), "typo".into()]);
        set_unknown_recipe_diagnostic_handler(None);

        let captured = events.lock().unwrap();
        assert_eq!(captured.len(), 1);
        assert_eq!(captured[0].component, "tooltip");
        assert_eq!(captured[0].requested, "typo");
        assert_eq!(
            captured[0].available,
            vec![SharedString::from("alpha"), SharedString::from("zeta")]
        );
    }

    #[test]
    fn scoped_unknown_recipe_handler_is_thread_local_and_restores_on_unwind() {
        let _guard = DIAGNOSTIC_TEST_LOCK.lock().unwrap();
        set_unknown_recipe_diagnostic_handler(None);

        let theme =
            ComponentTheme::new(TooltipStyle::default()).recipe("known", TooltipStyle::default());
        let seen = Arc::new(Mutex::new(Vec::<SharedString>::new()));
        let sink = seen.clone();

        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            with_unknown_recipe_diagnostic_handler(
                Arc::new(move |diag| {
                    sink.lock().unwrap().push(diag.requested.clone());
                }),
                || {
                    let _ = theme.resolve_named("tooltip", &["inside-before-panic".into()]);
                    // Another thread must not inherit this thread-local handler.
                    std::thread::spawn({
                        let theme = theme.clone();
                        move || {
                            let _ = theme.resolve_named("tooltip", &["other-thread".into()]);
                        }
                    })
                    .join()
                    .unwrap();
                    panic!("simulated unwind");
                },
            );
        }));

        // After unwinding, the scoped handler is restored and no longer active.
        let _ = theme.resolve_named("tooltip", &["after-unwind".into()]);
        assert_eq!(
            seen.lock().unwrap().as_slice(),
            [SharedString::from("inside-before-panic")]
        );
    }

    #[test]
    fn button_style_merges_refinements() {
        let base = ButtonStyle::default()
            .radius(px(8.))
            .style(|el| el.h(px(36.)).px(px(16.)));
        let overlay = ButtonStyle::default()
            .hover_bg(ComponentColor::Muted)
            .style(|el| el.h(px(28.)));
        let mut merged = base;
        merged.refine(&overlay);
        assert_eq!(merged.radius, Some(px(8.)));
        assert_eq!(merged.hover_bg, Some(ComponentColor::Muted));
        let boxed = Some(Box::new(merged.style.unwrap()));
        let size = {
            // Mirror the component helper: only pixel heights extract.
            match boxed.as_ref().unwrap().size.height {
                Some(gpui::Length::Definite(gpui::DefiniteLength::Absolute(
                    gpui::AbsoluteLength::Pixels(pixels),
                ))) => Some(pixels),
                _ => None,
            }
        };
        assert_eq!(size, Some(px(28.)));
    }

    #[test]
    fn component_color_resolves_roles_against_the_active_palette() {
        let colors = ThemeColors::light();
        assert_eq!(
            ComponentColor::Role(Color::Accent).resolve(&colors),
            colors.accent.color
        );
        let literal = oklch(0.2, 0.0, 0.0);
        assert_eq!(ComponentColor::from(literal).resolve(&colors), literal);

        fn assert_copy<T: Copy>(v: T) -> (T, T) {
            (v, v)
        }
        let (a, b) = assert_copy(ComponentColor::Foreground.with_alpha(0.15));
        assert_eq!(a, b);
        assert_eq!(
            a.resolve(&colors),
            colors.foreground.opacity(0.15),
            "semantic alpha adapts to the active light/dark palette"
        );
        let dark = ThemeColors::dark();
        assert_eq!(a.resolve(&dark), dark.foreground.opacity(0.15));

        assert_eq!(
            ComponentColor::from_token(ComponentColorToken::Foreground, Some(f32::NAN)),
            ComponentColor::Alpha(ComponentColorToken::Foreground, 1.0)
        );
        assert_eq!(
            ComponentColor::Alpha(ComponentColorToken::Foreground, f32::NAN).with_alpha(0.5),
            ComponentColor::Alpha(ComponentColorToken::Foreground, 0.5)
        );
    }

    #[test]
    fn button_promoted_box_metrics_and_theme_refine_merge_cleanly() {
        let mut base = ComponentThemes::default().button(
            ComponentTheme::new(ButtonStyle::default().height(px(36.)).gap(px(6.))).recipe(
                "overlay",
                ButtonStyle::default()
                    .width(px(48.))
                    .padding_x(px(8.))
                    .opacity(0.9),
            ),
        );
        let overlay = ComponentThemes::default().button(
            ComponentTheme::new(ButtonStyle::default().text_size(px(13.)))
                .recipe(
                    "overlay",
                    ButtonStyle::default()
                        .height(px(32.))
                        .min_width(px(40.))
                        .line_height(px(16.)),
                )
                .recipe("added", ButtonStyle::default().gap(px(4.))),
        );
        base.refine(&overlay);
        let resolved_default = base.button.resolve(&[]);
        assert_eq!(resolved_default.height, Some(px(36.)));
        assert_eq!(resolved_default.text_size, Some(px(13.)));

        let resolved_overlay = base.button.resolve(&["overlay".into()]);
        assert_eq!(resolved_overlay.height, Some(px(32.)));
        assert_eq!(resolved_overlay.width, Some(px(48.)));
        assert_eq!(resolved_overlay.min_width, Some(px(40.)));
        assert_eq!(resolved_overlay.padding_x, Some(px(8.)));
        assert_eq!(resolved_overlay.line_height, Some(px(16.)));
        assert_eq!(resolved_overlay.opacity, Some(0.9));
        assert_eq!(base.button.resolve(&["added".into()]).gap, Some(px(4.)));
    }
}
