//! Sparse theme documents, applied through [`ThemeBuilder`].
//!
//! A document records only the tokens a caller overrode, the same way v3
//! authors a `[data-theme]` block: the rest derive from the named `base`
//! (`light` or `dark`). Serializing a complete [`Theme`] would freeze every
//! derived hover / soft mix; going through the builder keeps those mixes live.
//!
//! The JSON keys are the [`ThemeBuilder`] methods. `.shots/theme_serde_audit.py`
//! fails if a builder method is added or renamed without a matching key here.

use std::collections::BTreeMap;
use std::fmt;

use gpui::{px, Hsla, Pixels, Rgba};
use herogpui_core::{
    oklcha, Backdrop, ChipVariant, Color, FieldVariant, Size, ToggleVariant, Variant,
};
use serde::{Deserialize, Serialize};

use crate::{
    Appearance, BadgeStyle, ButtonStyle, CheckboxStyle, ChipStyle, ComponentColor,
    ComponentColorToken, ComponentTheme, ComponentThemes, MenuStyle, ModalStyle, PopoverStyle,
    RadioStyle, SelectStyle, SheetStyle, SliderStyle, SwitchStyle, TableStyle, TabsStyle,
    TextAreaStyle, TextFieldStyle, Theme, ThemeBuilder, ToastStyle, ToggleButtonStyle,
    TooltipStyle,
};

/// A sparse override document for a [`Theme`].
///
/// `id` and `base` are required. Every other field is optional and maps onto
/// one [`ThemeBuilder`] method of the same name (`role` is the map `roles`).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeDocument {
    /// The theme id, as passed to `Theme::builder`.
    pub id: String,
    /// Which built-in theme the overrides extend: `"light"` or `"dark"`.
    pub base: Appearance,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::appearance`.
    pub appearance: Option<Appearance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::radius`, in pixels.
    pub radius: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::field_radius`, in pixels.
    pub field_radius: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::border_width`, in pixels.
    pub border_width: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::disabled_opacity`.
    pub disabled_opacity: Option<f32>,
    /// The hover cursor for interactive controls, by gpui's `CursorStyle`
    /// variant name (`"PointingHand"` is v3's `cursor: pointer`, `"Arrow"`
    /// the platform default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor_interactive: Option<gpui::CursorStyle>,
    /// The opacity a hovered `Tabs` item drops to; clamped to `0..=1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tabs_hover_opacity: Option<f32>,
    /// The warm window after the pointer leaves a tooltip during which the
    /// next tip opens without its delay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip_cooldown_ms: Option<u64>,
    /// How long a `DropdownTrigger::LongPress` waits before it opens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long_press_ms: Option<u64>,
    /// The background fade duration of `anim::hover_fade`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover_fade_ms: Option<u64>,
    /// `--tooltip-delay`: how long a hover waits before the tip opens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip_delay_ms: Option<u64>,
    /// `--tooltip-close-delay`: the per-tooltip close delay default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip_close_delay_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::background`; a color string (`oklch()`, `oklcha()` or hex).
    pub background: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::foreground`; a color string (`oklch()`, `oklcha()` or hex).
    pub foreground: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::muted`; a color string (`oklch()`, `oklcha()` or hex).
    pub muted: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::border`; a color string (`oklch()`, `oklcha()` or hex).
    pub border: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::separator`; a color string (`oklch()`, `oklcha()` or hex).
    pub separator: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::focus`; a color string (`oklch()`, `oklcha()` or hex).
    pub focus: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::link`; a color string (`oklch()`, `oklcha()` or hex).
    pub link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::backdrop`; a color string (`oklch()`, `oklcha()` or hex).
    pub backdrop: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::surface`.
    pub surface: Option<ColorPair>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::surface_levels`.
    pub surface_levels: Option<SurfaceLevels>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::overlay`.
    pub overlay: Option<ColorPair>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::segment`.
    pub segment: Option<ColorPair>,
    /// Shorthand for [`ThemeBuilder::accent`]: sets `--accent` and derives
    /// the foreground. Conflicts with `roles.accent`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Per-role overrides, applied through `ThemeBuilder::role`.
    pub roles: Option<Roles>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::field`.
    pub field: Option<ColorPair>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::field_placeholder`; a color string.
    pub field_placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Overrides `ThemeBuilder::field_border`; a color string.
    pub field_border: Option<String>,
    /// HeroUI's `[data-vibrant-palette="true"]`: reweights the accent,
    /// success, warning and danger `*-soft-foreground` mixes to 92/8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vibrant_palette: Option<bool>,
    /// Typed defaults and named recipes for `Theme.components`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<ComponentThemesDocument>,
}

/// A background / foreground pair, matching the two-argument builder methods.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ColorPair {
    /// Background color string.
    pub background: String,
    /// Foreground color string.
    pub foreground: String,
}

/// `--surface-secondary` and `--surface-tertiary`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceLevels {
    /// Color string for `--surface-secondary`.
    pub secondary: String,
    /// Color string for `--surface-tertiary`.
    pub tertiary: String,
}

/// The five role slots [`ThemeBuilder::role`] accepts.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Roles {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Override for the `default` role.
    pub default: Option<RoleOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Override for the `accent` role.
    pub accent: Option<RoleOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Override for the `success` role.
    pub success: Option<RoleOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Override for the `warning` role.
    pub warning: Option<RoleOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Override for the `danger` role.
    pub danger: Option<RoleOverride>,
}

/// One role's base colour and its on-colour foreground.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoleOverride {
    /// The role's base color string.
    pub color: String,
    /// The on-color foreground string.
    pub foreground: String,
    /// An explicit `*-hover` for the role, in place of the mix-toward-
    /// foreground derivation — the JSON spelling of
    /// [`ThemeBuilder::role_hover`]. Unset keeps the derived shade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover: Option<String>,
}

/// Serializable color value inside [`ComponentThemesDocument`]: a semantic
/// token name (`"foreground"`, `"accent-soft"`), a CSS color string (`#hex`,
/// `oklch(...)`, `oklcha(...)`), or a token paired with an opacity multiplier.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ComponentColorValue {
    /// A semantic token name (e.g. `"foreground"`) or CSS color string.
    String(String),
    /// A semantic token combined with an explicit multiplicative alpha in `0.0..=1.0`.
    TokenAlpha {
        /// Semantic palette token name (e.g. `"foreground"`, `"accent"`).
        token: String,
        /// Opacity multiplier in `0.0..=1.0`.
        alpha: f32,
    },
}

impl<'de> Deserialize<'de> for ComponentColorValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct TokenAlphaDto {
            token: String,
            alpha: f32,
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Helper {
            String(String),
            TokenAlpha(TokenAlphaDto),
        }
        match Helper::deserialize(deserializer)? {
            Helper::String(s) => Ok(Self::String(s)),
            Helper::TokenAlpha(v) => Ok(Self::TokenAlpha {
                token: v.token,
                alpha: v.alpha,
            }),
        }
    }
}

impl From<ComponentColor> for ComponentColorValue {
    fn from(color: ComponentColor) -> Self {
        match color.into_token() {
            Ok((token, None)) => Self::String(token.token_name().to_owned()),
            Ok((token, Some(alpha))) => Self::TokenAlpha {
                token: token.token_name().to_owned(),
                alpha: if alpha.is_finite() {
                    alpha.clamp(0.0, 1.0)
                } else {
                    1.0
                },
            },
            Err(hsla) => Self::String(format_hsla(hsla)),
        }
    }
}

/// Serializable defaults and named recipes for one component family.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentThemeDocument<D> {
    /// Default style overrides for every instance of this component.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defaults: Option<D>,
    /// Named recipes applied via `.recipe("name")`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub recipes: BTreeMap<String, D>,
}

/// Why an existing [`Theme`] or [`ComponentThemes`] could not be exported to a [`ThemeDocument`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeSerializeError {
    /// A `ButtonStyle` carries an opaque GPUI `StyleRefinement` closure (`.style(|el| ...)`),
    /// which cannot be serialized to JSON without silently dropping layout rules.
    NonSerializableClosureStyle {
        /// Component family name (e.g. `"button"`).
        component: &'static str,
        /// Recipe name, or `None` when the closure was set on `defaults`.
        recipe: Option<String>,
    },
}

impl fmt::Display for ThemeSerializeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonSerializableClosureStyle { component, recipe } => match recipe {
                Some(name) => write!(
                    f,
                    "cannot serialize `components.{component}.recipes.{name}`: `ButtonStyle::style` closures are not serializable"
                ),
                None => write!(
                    f,
                    "cannot serialize `components.{component}.defaults`: `ButtonStyle::style` closures are not serializable"
                ),
            },
        }
    }
}

impl std::error::Error for ThemeSerializeError {}

trait StyleDocument: Clone + Default + Sized {
    type Runtime: Clone + Default;
    fn to_style(&self, prefix: &str) -> Result<Self::Runtime, ThemeDocumentError>;
    fn from_style(
        style: &Self::Runtime,
        component: &'static str,
        recipe: Option<&str>,
    ) -> Result<Self, ThemeSerializeError>;
    fn is_empty(&self) -> bool;
}

#[expect(
    private_bounds,
    reason = "StyleDocument is an internal DTO conversion trait implemented only for *StyleDocument types in this module"
)]
impl<D: StyleDocument> ComponentThemeDocument<D> {
    /// Returns `true` when neither `defaults` nor any named `recipes` are populated.
    pub(crate) fn is_empty(&self) -> bool {
        self.defaults.as_ref().is_none_or(StyleDocument::is_empty) && self.recipes.is_empty()
    }

    fn to_component_theme(
        &self,
        component: &str,
    ) -> Result<ComponentTheme<D::Runtime>, ThemeDocumentError> {
        let mut theme = match &self.defaults {
            Some(defaults) => {
                ComponentTheme::new(defaults.to_style(&format!("components.{component}.defaults"))?)
            }
            None => ComponentTheme::default(),
        };
        for (name, style) in &self.recipes {
            let parsed = style.to_style(&format!("components.{component}.recipes.{name}"))?;
            theme = theme.recipe(name.clone(), parsed);
        }
        Ok(theme)
    }

    fn from_component_theme(
        component: &'static str,
        theme: &ComponentTheme<D::Runtime>,
    ) -> Result<Option<Self>, ThemeSerializeError> {
        let default_dto = D::from_style(&theme.defaults, component, None)?;
        let defaults = (!default_dto.is_empty()).then_some(default_dto);
        let mut keys: Vec<_> = theme.recipes.keys().collect();
        keys.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        let mut recipes = BTreeMap::new();
        for key in keys {
            let style = &theme.recipes[key];
            recipes.insert(
                key.to_string(),
                D::from_style(style, component, Some(key.as_str()))?,
            );
        }
        if defaults.is_none() && recipes.is_empty() {
            Ok(None)
        } else {
            Ok(Some(Self { defaults, recipes }))
        }
    }
}

macro_rules! enum_serde {
    ($mod_name:ident, $ty:ty, { $($variant:ident => $repr_variant:ident),+ $(,)? }) => {
        mod $mod_name {
            use super::*;
            #[derive(Deserialize, Serialize)]
            #[serde(rename_all = "kebab-case")]
            enum Repr {
                $($repr_variant,)+
            }
            impl From<$ty> for Repr {
                fn from(v: $ty) -> Self {
                    match v {
                        $(<$ty>::$variant => Repr::$repr_variant,)+
                    }
                }
            }
            impl From<Repr> for $ty {
                fn from(r: Repr) -> Self {
                    match r {
                        $(Repr::$repr_variant => <$ty>::$variant,)+
                    }
                }
            }
            pub fn serialize<S: serde::Serializer>(val: &Option<$ty>, s: S) -> Result<S::Ok, S::Error> {
                match val {
                    Some(v) => Repr::from(*v).serialize(s),
                    None => s.serialize_none(),
                }
            }
            pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<$ty>, D::Error> {
                Option::<Repr>::deserialize(d).map(|opt| opt.map(Into::into))
            }
        }
    };
}

enum_serde!(serde_variant, Variant, {
    Primary => Primary,
    Secondary => Secondary,
    Tertiary => Tertiary,
    Outline => Outline,
    Ghost => Ghost,
    Danger => Danger,
    DangerSoft => DangerSoft,
});
enum_serde!(serde_field_variant, FieldVariant, {
    Primary => Primary,
    Secondary => Secondary,
});
enum_serde!(serde_toggle_variant, ToggleVariant, {
    Default => Default,
    Ghost => Ghost,
});
enum_serde!(serde_chip_variant, ChipVariant, {
    Primary => Primary,
    Secondary => Secondary,
    Tertiary => Tertiary,
    Soft => Soft,
});
enum_serde!(serde_size, Size, {
    Sm => Sm,
    Md => Md,
    Lg => Lg,
});
enum_serde!(serde_backdrop, Backdrop, {
    Opaque => Opaque,
    Blur => Blur,
    Transparent => Transparent,
});

macro_rules! dto_to_runtime {
    ($prefix:expr, $field:ident, $val:expr, px_nonneg) => {
        Some(parse_px_nonneg(
            &format!("{}.{}", $prefix, stringify!($field)),
            $val,
        )?)
    };
    ($prefix:expr, $field:ident, $val:expr, px_signed) => {
        Some(parse_px_signed(
            &format!("{}.{}", $prefix, stringify!($field)),
            $val,
        )?)
    };
    ($prefix:expr, $field:ident, $val:expr, opacity) => {
        Some(parse_opacity(
            &format!("{}.{}", $prefix, stringify!($field)),
            $val,
        )?)
    };
    ($prefix:expr, $field:ident, $val:expr, color) => {
        Some(parse_component_color(
            &format!("{}.{}", $prefix, stringify!($field)),
            $val,
        )?)
    };
    ($prefix:expr, $field:ident, $val:expr, $other:tt) => {
        Some(*$val)
    };
}

macro_rules! dto_from_runtime {
    ($val:expr, px_nonneg) => {
        f32::from(*$val)
    };
    ($val:expr, px_signed) => {
        f32::from(*$val)
    };
    ($val:expr, color) => {
        ComponentColorValue::from(*$val)
    };
    ($val:expr, $other:tt) => {
        *$val
    };
}

macro_rules! closure_check {
    ($style:expr, $component:expr, $recipe:expr, check_closure) => {
        if $style.style.is_some() {
            return Err(ThemeSerializeError::NonSerializableClosureStyle {
                component: $component,
                recipe: $recipe.map(str::to_owned),
            });
        }
    };
    ($style:expr, $component:expr, $recipe:expr) => {};
}

macro_rules! style_document_build {
    (
        @emit
        meta: [$(#[$meta:meta])*],
        doc: $doc:ident,
        rt: $rt:ident,
        closure: [$($closure:ident)?],
        fields: [$($out_field:tt)*],
        raw: [$(($rf:ident, $rkind:tt))*]
    ) => {
        $(#[$meta])*
        #[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
        #[serde(deny_unknown_fields)]
        #[non_exhaustive]
        pub struct $doc {
            $($out_field)*
        }

        impl $doc {
            #[cfg(test)]
            pub(crate) fn schema_fields() -> &'static [&'static str] {
                &[$(stringify!($rf)),*]
            }
        }

        impl StyleDocument for $doc {
            type Runtime = $rt;

            fn to_style(&self, prefix: &str) -> Result<$rt, ThemeDocumentError> {
                let mut out = $rt::default();
                $(if let Some(val) = &self.$rf {
                    out.$rf = dto_to_runtime!(prefix, $rf, val, $rkind);
                })*
                Ok(out)
            }

            fn from_style(
                style: &$rt,
                component: &'static str,
                recipe: Option<&str>,
            ) -> Result<Self, ThemeSerializeError> {
                let _ = (component, recipe);
                closure_check!(style, component, recipe $(, $closure)?);
                let mut out = Self::default();
                $(if let Some(val) = &style.$rf {
                    out.$rf = Some(dto_from_runtime!(val, $rkind));
                })*
                Ok(out)
            }

            fn is_empty(&self) -> bool {
                $(self.$rf.is_none() &&)* true
            }
        }
    };
    (@step [$(#[$meta:meta])*], $doc:ident, $rt:ident, [$($closure:ident)?], fields: [$($out:tt)*], raw: [$($raw:tt)*], $(,)?) => {
        style_document_build!(@emit meta: [$(#[$meta])*], doc: $doc, rt: $rt, closure: [$($closure)?], fields: [$($out)*], raw: [$($raw)*]);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: px_nonneg, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, skip_serializing_if = "Option::is_none")] pub $f: Option<f32>,], raw: [$($raw)* ($f, px_nonneg)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: px_signed, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, skip_serializing_if = "Option::is_none")] pub $f: Option<f32>,], raw: [$($raw)* ($f, px_signed)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: opacity, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, skip_serializing_if = "Option::is_none")] pub $f: Option<f32>,], raw: [$($raw)* ($f, opacity)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: u64, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, skip_serializing_if = "Option::is_none")] pub $f: Option<u64>,], raw: [$($raw)* ($f, u64)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: bool, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, skip_serializing_if = "Option::is_none")] pub $f: Option<bool>,], raw: [$($raw)* ($f, bool)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: color, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, skip_serializing_if = "Option::is_none")] pub $f: Option<ComponentColorValue>,], raw: [$($raw)* ($f, color)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: variant, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, with = "serde_variant", skip_serializing_if = "Option::is_none")] pub $f: Option<Variant>,], raw: [$($raw)* ($f, variant)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: field_variant, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, with = "serde_field_variant", skip_serializing_if = "Option::is_none")] pub $f: Option<FieldVariant>,], raw: [$($raw)* ($f, field_variant)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: toggle_variant, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, with = "serde_toggle_variant", skip_serializing_if = "Option::is_none")] pub $f: Option<ToggleVariant>,], raw: [$($raw)* ($f, toggle_variant)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: chip_variant, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, with = "serde_chip_variant", skip_serializing_if = "Option::is_none")] pub $f: Option<ChipVariant>,], raw: [$($raw)* ($f, chip_variant)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: size, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, with = "serde_size", skip_serializing_if = "Option::is_none")] pub $f: Option<Size>,], raw: [$($raw)* ($f, size)], $($rest)*);
    };
    (@step $ctx:tt, $doc:ident, $rt:ident, $cl:tt, fields: [$($out:tt)*], raw: [$($raw:tt)*], $(#[$fm:meta])* $f:ident: backdrop, $($rest:tt)*) => {
        style_document_build!(@step $ctx, $doc, $rt, $cl, fields: [$($out)* $(#[$fm])* #[serde(default, with = "serde_backdrop", skip_serializing_if = "Option::is_none")] pub $f: Option<Backdrop>,], raw: [$($raw)* ($f, backdrop)], $($rest)*);
    };
}

macro_rules! style_document {
    ($(#[$meta:meta])* $doc:ident for $rt:ident $([$closure:ident])? {
        $($body:tt)*
    }) => {
        style_document_build!(@step [$(#[$meta])*], $doc, $rt, [$($closure)?], fields: [], raw: [], $($body)*);
    };
}

style_document! {
    /// Serializable defaults and recipes for [`SliderStyle`].
    SliderStyleDocument for SliderStyle {
        /// Corner radius in pixels.
        radius: px_nonneg,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`SwitchStyle`].
    SwitchStyleDocument for SwitchStyle {
        /// Corner radius in pixels.
        radius: px_nonneg,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`SelectStyle`].
    SelectStyleDocument for SelectStyle {
        /// Field variant (`"primary"` or `"secondary"`).
        variant: field_variant,
        /// Trigger height in pixels.
        height: px_nonneg,
        /// Trigger horizontal padding in pixels.
        padding_x: px_nonneg,
        /// Trigger vertical padding in pixels.
        padding_y: px_nonneg,
        /// Trigger text size in pixels.
        trigger_text_size: px_nonneg,
        /// Option row height in pixels.
        row_height: px_nonneg,
        /// Option row horizontal padding in pixels.
        row_padding_x: px_nonneg,
        /// Option row vertical padding in pixels.
        row_padding_y: px_nonneg,
        /// Option row text size in pixels.
        row_text_size: px_nonneg,
        /// Panel padding in pixels.
        panel_padding: px_nonneg,
        /// Spacing between option rows in pixels.
        panel_gap: px_nonneg,
        /// Minimum panel width in pixels.
        panel_min_width: px_nonneg,
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Hovered row background color.
        row_hover_bg: color,
        /// Resting option row foreground color.
        row_foreground: color,
        /// Hovered option row foreground color.
        row_hover_foreground: color,
        /// Whether the trigger omits field chrome.
        is_bare: bool,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`MenuStyle`].
    MenuStyleDocument for MenuStyle {
        /// Minimum panel width in pixels.
        panel_min_width: px_nonneg,
        /// Maximum panel width in pixels.
        panel_max_width: px_nonneg,
        /// Maximum panel height in pixels.
        panel_max_height: px_nonneg,
        /// Panel padding in pixels.
        panel_padding: px_nonneg,
        /// Gap between rows in pixels.
        panel_gap: px_nonneg,
        /// Row height in pixels.
        row_height: px_nonneg,
        /// Row horizontal padding in pixels.
        row_padding_x: px_nonneg,
        /// Row vertical padding in pixels.
        row_padding_y: px_nonneg,
        /// Row text size in pixels.
        row_text_size: px_nonneg,
        /// Gap between row contents in pixels.
        row_gap: px_nonneg,
        /// Hovered row background color.
        row_hover_bg: color,
        /// Hovered row foreground color.
        row_hover_foreground: color,
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Separator horizontal inset in pixels.
        separator_inset: px_nonneg,
        /// Separator thickness in pixels.
        separator_thickness: px_nonneg,
        /// Whether the panel plays its entry animation.
        animate_entry: bool,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`ButtonStyle`] (excluding closures).
    ButtonStyleDocument for ButtonStyle [check_closure] {
        /// Button variant (`"primary"`, `"secondary"`, `"tertiary"`, `"outline"`, `"ghost"`, `"danger"`, `"danger-soft"`).
        variant: variant,
        /// Button size (`"sm"`, `"md"`, `"lg"`).
        size: size,
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Explicit height in pixels.
        height: px_nonneg,
        /// Minimum width in pixels.
        min_width: px_nonneg,
        /// Explicit width in pixels.
        width: px_nonneg,
        /// Horizontal padding in pixels.
        padding_x: px_nonneg,
        /// Label text size in pixels.
        text_size: px_nonneg,
        /// Label line height in pixels.
        line_height: px_nonneg,
        /// Gap between child elements in pixels.
        gap: px_nonneg,
        /// Overall opacity multiplier in `0.0..=1.0`.
        opacity: opacity,
        /// Resting background color.
        background: color,
        /// Resting foreground color.
        foreground: color,
        /// Hovered background color.
        hover_bg: color,
        /// Hovered foreground color.
        hover_foreground: color,
        /// Pressed background color.
        pressed_bg: color,
        /// Pressed foreground color.
        pressed_foreground: color,
        /// Disabled foreground color.
        disabled_foreground: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`TextFieldStyle`].
    TextFieldStyleDocument for TextFieldStyle {
        /// Field variant (`"primary"` or `"secondary"`).
        variant: field_variant,
        /// Field height in pixels.
        height: px_nonneg,
        /// Horizontal padding in pixels.
        padding_x: px_nonneg,
        /// Text size in pixels.
        text_size: px_nonneg,
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Whether the field omits its chrome.
        is_bare: bool,
        /// Whether the focus ring is drawn.
        focus_ring: bool,
        /// Background color.
        background: color,
        /// Foreground color.
        foreground: color,
        /// Placeholder color.
        placeholder: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`TooltipStyle`].
    TooltipStyleDocument for TooltipStyle {
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Distance in pixels between trigger and tooltip surface (may be negative).
        offset: px_signed,
        /// Hover delay in milliseconds before opening.
        delay_ms: u64,
        /// Hover delay in milliseconds before closing.
        close_delay_ms: u64,
        /// Uniform inner padding in pixels.
        padding: px_nonneg,
        /// Text size in pixels.
        text_size: px_nonneg,
        /// Surface background color.
        background: color,
        /// Surface foreground color.
        foreground: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`PopoverStyle`].
    PopoverStyleDocument for PopoverStyle {
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Uniform inner padding in pixels.
        padding: px_nonneg,
        /// Distance in pixels between trigger and popover panel (may be negative).
        offset: px_signed,
        /// Detached panel width in pixels.
        panel_width: px_nonneg,
        /// Panel background color.
        background: color,
        /// Panel foreground color.
        foreground: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`TextAreaStyle`].
    TextAreaStyleDocument for TextAreaStyle {
        /// Field variant (`"primary"` or `"secondary"`).
        variant: field_variant,
        /// Horizontal padding in pixels.
        padding_x: px_nonneg,
        /// Text and placeholder size in pixels.
        text_size: px_nonneg,
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Whether the field omits its chrome.
        is_bare: bool,
        /// Whether the focus ring is drawn.
        focus_ring: bool,
        /// Background color.
        background: color,
        /// Foreground color.
        foreground: color,
        /// Placeholder color.
        placeholder: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`TabsStyle`].
    TabsStyleDocument for TabsStyle {
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// List container background color.
        list_bg: color,
        /// Active indicator fill color.
        indicator_bg: color,
        /// Whether the primary indicator renders its surface shadow.
        indicator_shadow: bool,
        /// Uniform padding inside the primary tab list tray in pixels.
        list_padding: px_nonneg,
        /// Whether unselected tabs render the hover wash overlay.
        hover_fill: bool,
        /// Label text size in pixels.
        text_size: px_nonneg,
        /// Minimum tab width in a vertical tab list in pixels.
        vertical_tab_min_width: px_nonneg,
        /// Resting foreground (text/icon) color for an unselected tab.
        tab_foreground: color,
        /// Foreground (text/icon) color for a hovered unselected tab.
        tab_hover_foreground: color,
        /// Foreground (text/icon) color for the selected tab.
        selected_foreground: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`ToggleButtonStyle`].
    ToggleButtonStyleDocument for ToggleButtonStyle {
        /// Toggle variant (`"default"` or `"ghost"`).
        variant: toggle_variant,
        /// Toggle size (`"sm"`, `"md"`, `"lg"`).
        size: size,
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Explicit height in pixels.
        height: px_nonneg,
        /// Minimum width in pixels.
        min_width: px_nonneg,
        /// Explicit width in pixels.
        width: px_nonneg,
        /// Horizontal padding in pixels.
        padding_x: px_nonneg,
        /// Label text size in pixels.
        text_size: px_nonneg,
        /// Label line height in pixels.
        line_height: px_nonneg,
        /// Gap between child elements in pixels.
        gap: px_nonneg,
        /// Overall opacity multiplier in `0.0..=1.0`.
        opacity: opacity,
        /// Resting background color when unselected.
        background: color,
        /// Resting foreground color when unselected.
        foreground: color,
        /// Hovered background color.
        hover_bg: color,
        /// Hovered foreground color.
        hover_foreground: color,
        /// Selected background color.
        selected_bg: color,
        /// Selected foreground color.
        selected_foreground: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`BadgeStyle`].
    BadgeStyleDocument for BadgeStyle {
        /// Badge size (`"sm"`, `"md"`, `"lg"`).
        size: size,
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Background color.
        background: color,
        /// Foreground color.
        foreground: color,
        /// Cutout border/ring color.
        border_color: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`ChipStyle`].
    ChipStyleDocument for ChipStyle {
        /// Chip variant (`"primary"`, `"secondary"`, `"tertiary"`, `"soft"`).
        variant: chip_variant,
        /// Chip size (`"sm"`, `"md"`, `"lg"`).
        size: size,
        /// Corner radius in pixels.
        radius: px_nonneg,
        /// Explicit height in pixels.
        height: px_nonneg,
        /// Horizontal padding in pixels.
        padding_x: px_nonneg,
        /// Text size in pixels.
        text_size: px_nonneg,
        /// Gap between child elements in pixels.
        gap: px_nonneg,
        /// Background color.
        background: color,
        /// Foreground color.
        foreground: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`CheckboxStyle`].
    CheckboxStyleDocument for CheckboxStyle {
        /// Control box corner radius in pixels.
        radius: px_nonneg,
        /// Control box size in pixels.
        control_size: px_nonneg,
        /// Selected/indeterminate fill color.
        accent_bg: color,
        /// Checkmark/dash stroke color.
        accent_foreground: color,
        /// Border color for an unselected or outlined box.
        border_color: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`RadioStyle`].
    RadioStyleDocument for RadioStyle {
        /// Outer radio circle size in pixels.
        control_size: px_nonneg,
        /// Inner selected dot size in pixels.
        indicator_size: px_nonneg,
        /// Selected fill / accent ring color.
        accent_color: color,
        /// Unselected border color.
        border_color: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`ModalStyle`].
    ModalStyleDocument for ModalStyle {
        /// Panel corner radius in pixels.
        radius: px_nonneg,
        /// Inner dialog padding in pixels.
        padding: px_nonneg,
        /// Backdrop scrim style (`"opaque"`, `"blur"`, `"transparent"`).
        backdrop: backdrop,
        /// Dialog panel background color.
        background: color,
        /// Dialog panel foreground color.
        foreground: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`SheetStyle`].
    SheetStyleDocument for SheetStyle {
        /// Panel corner radius in pixels.
        radius: px_nonneg,
        /// Backdrop scrim style (`"opaque"`, `"blur"`, `"transparent"`).
        backdrop: backdrop,
        /// Sheet panel background color.
        background: color,
        /// Sheet panel foreground color.
        foreground: color,
        /// Drag handle bar color.
        handle_color: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`ToastStyle`].
    ToastStyleDocument for ToastStyle {
        /// Toast card corner radius in pixels.
        radius: px_nonneg,
        /// Uniform inner card padding in pixels.
        padding: px_nonneg,
        /// Toast card width in pixels.
        width: px_nonneg,
        /// Vertical gap between stacked expanded toasts in pixels.
        gap: px_nonneg,
        /// Card background color.
        background: color,
        /// Card foreground color.
        foreground: color,
        /// Card border color.
        border_color: color,
    }
}
style_document! {
    /// Serializable defaults and recipes for [`TableStyle`].
    TableStyleDocument for TableStyle {
        /// Shell corner radius in pixels.
        radius: px_nonneg,
        /// Header row height in pixels.
        header_height: px_nonneg,
        /// Body row height in pixels.
        row_height: px_nonneg,
        /// Horizontal cell padding in pixels.
        cell_padding_x: px_nonneg,
        /// Vertical cell padding in pixels.
        cell_padding_y: px_nonneg,
        /// Header cell text size in pixels.
        header_text_size: px_nonneg,
        /// Body cell text size in pixels.
        cell_text_size: px_nonneg,
        /// Header row background color.
        header_bg: color,
        /// Resting body row foreground color.
        row_foreground: color,
        /// Unselected body row hover wash color.
        row_hover_bg: color,
        /// Hovered unselected body row foreground color.
        row_hover_foreground: color,
        /// Selected row background tint color.
        selected_row_bg: color,
        /// Selected body row foreground color.
        selected_row_foreground: color,
        /// Header rule and cell divider color.
        separator_color: color,
    }
}

/// Serializable overrides for [`ComponentThemes`].
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentThemesDocument {
    /// Slider defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slider: Option<ComponentThemeDocument<SliderStyleDocument>>,
    /// Switch defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch: Option<ComponentThemeDocument<SwitchStyleDocument>>,
    /// Select / Autocomplete / ComboBox defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub select: Option<ComponentThemeDocument<SelectStyleDocument>>,
    /// Menu defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menu: Option<ComponentThemeDocument<MenuStyleDocument>>,
    /// Button defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<ComponentThemeDocument<ButtonStyleDocument>>,
    /// TextField / Input / SearchField / NumberField / InputGroup defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_field: Option<ComponentThemeDocument<TextFieldStyleDocument>>,
    /// Tooltip defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<ComponentThemeDocument<TooltipStyleDocument>>,
    /// Popover defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub popover: Option<ComponentThemeDocument<PopoverStyleDocument>>,
    /// TextArea defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub textarea: Option<ComponentThemeDocument<TextAreaStyleDocument>>,
    /// Tabs defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tabs: Option<ComponentThemeDocument<TabsStyleDocument>>,
    /// ToggleButton defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toggle_button: Option<ComponentThemeDocument<ToggleButtonStyleDocument>>,
    /// Badge defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<ComponentThemeDocument<BadgeStyleDocument>>,
    /// Chip defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chip: Option<ComponentThemeDocument<ChipStyleDocument>>,
    /// Checkbox defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkbox: Option<ComponentThemeDocument<CheckboxStyleDocument>>,
    /// RadioGroup / Radio defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radio: Option<ComponentThemeDocument<RadioStyleDocument>>,
    /// Modal defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal: Option<ComponentThemeDocument<ModalStyleDocument>>,
    /// Sheet defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<ComponentThemeDocument<SheetStyleDocument>>,
    /// Toast defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toast: Option<ComponentThemeDocument<ToastStyleDocument>>,
    /// Table defaults and recipes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<ComponentThemeDocument<TableStyleDocument>>,
}

macro_rules! for_each_component_family {
    ($macro:ident) => {
        $macro!(
            (slider, SliderStyleDocument),
            (switch, SwitchStyleDocument),
            (select, SelectStyleDocument),
            (menu, MenuStyleDocument),
            (button, ButtonStyleDocument),
            (text_field, TextFieldStyleDocument),
            (tooltip, TooltipStyleDocument),
            (popover, PopoverStyleDocument),
            (textarea, TextAreaStyleDocument),
            (tabs, TabsStyleDocument),
            (toggle_button, ToggleButtonStyleDocument),
            (badge, BadgeStyleDocument),
            (chip, ChipStyleDocument),
            (checkbox, CheckboxStyleDocument),
            (radio, RadioStyleDocument),
            (modal, ModalStyleDocument),
            (sheet, SheetStyleDocument),
            (toast, ToastStyleDocument),
            (table, TableStyleDocument),
        )
    };
}

impl ComponentThemesDocument {
    /// Returns `true` when all component families are absent or empty.
    pub fn is_empty(&self) -> bool {
        macro_rules! check_empty {
            ($(($field:ident, $doc_ty:ident)),+ $(,)?) => {
                $(self.$field.as_ref().is_none_or(ComponentThemeDocument::is_empty))&&+
            };
        }
        for_each_component_family!(check_empty)
    }

    /// Validates and lowers this document subtree into runtime [`ComponentThemes`].
    pub fn to_component_themes(&self) -> Result<ComponentThemes, ThemeDocumentError> {
        let mut out = ComponentThemes::default();
        macro_rules! apply_family {
            ($(($field:ident, $doc_ty:ident)),+ $(,)?) => {
                $(if let Some(doc) = &self.$field {
                    out = out.$field(doc.to_component_theme(stringify!($field))?);
                })+
            };
        }
        for_each_component_family!(apply_family);
        Ok(out)
    }

    /// Exports runtime [`ComponentThemes`] into its serializable document representation,
    /// failing with [`ThemeSerializeError::NonSerializableClosureStyle`] if any
    /// `ButtonStyle` contains an opaque `.style(...)` closure.
    pub fn from_component_themes(themes: &ComponentThemes) -> Result<Self, ThemeSerializeError> {
        let mut out = Self::default();
        macro_rules! export_family {
            ($(($field:ident, $doc_ty:ident)),+ $(,)?) => {
                $(out.$field = ComponentThemeDocument::from_component_theme(
                    stringify!($field),
                    &themes.$field,
                )?;)+
            };
        }
        for_each_component_family!(export_family);
        Ok(out)
    }

    #[cfg(test)]
    pub(crate) fn schema_family_fields() -> Vec<(&'static str, &'static [&'static str])> {
        macro_rules! collect_fields {
            ($(($field:ident, $doc_ty:ident)),+ $(,)?) => {
                vec![$((stringify!($field), $doc_ty::schema_fields())),+]
            };
        }
        for_each_component_family!(collect_fields)
    }
}

/// Why a document could not become a [`Theme`].
#[derive(Debug)]
pub enum ThemeDocumentError {
    /// The input was not valid JSON for a [`ThemeDocument`].
    Json(serde_json::Error),
    /// A color string could not be parsed.
    Color {
        /// The document field the value came from.
        field: String,
        /// The rejected color string.
        value: String,
        /// Why the color string was rejected.
        detail: String,
    },
    /// Both `accent` and `roles.accent` were set.
    AccentConflict,
    /// A numeric metric in `components` was non-finite or out of range.
    InvalidMetric {
        /// Dotted field path from the document root (e.g. `components.tooltip.recipes.compact.padding`).
        field: String,
        /// The rejected value.
        value: f32,
        /// Why the value was rejected.
        reason: &'static str,
    },
}

impl fmt::Display for ThemeDocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(err) => write!(f, "theme document: {err}"),
            Self::Color {
                field,
                value,
                detail,
            } => {
                write!(
                    f,
                    "theme document: {field} value {value:?} is not a colour ({detail})"
                )
            }
            Self::AccentConflict => write!(
                f,
                "theme document: `accent` and `roles.accent` cannot both be set"
            ),
            Self::InvalidMetric {
                field,
                value,
                reason,
            } => write!(f, "theme document: {field} value {value:?} {reason}"),
        }
    }
}

impl std::error::Error for ThemeDocumentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(err) => Some(err),
            Self::Color { .. } | Self::AccentConflict | Self::InvalidMetric { .. } => None,
        }
    }
}

impl From<serde_json::Error> for ThemeDocumentError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}

impl ThemeDocument {
    /// Parse a JSON document.
    pub fn from_json(json: &str) -> Result<Self, ThemeDocumentError> {
        Ok(serde_json::from_str(json)?)
    }

    /// Parse a JSON document and apply it through [`ThemeBuilder`].
    pub fn theme_from_json(json: &str) -> Result<Theme, ThemeDocumentError> {
        Self::from_json(json)?.to_theme()
    }

    /// Serialize this sparse document. Derived tokens are not written.
    pub fn to_json(&self) -> Result<String, ThemeDocumentError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Exports `theme` as a sparse [`ThemeDocument`] relative to `base`,
    /// failing with [`ThemeSerializeError::NonSerializableClosureStyle`] if any
    /// `ButtonStyle` carries an opaque `.style(...)` closure.
    pub fn from_theme(
        id: impl Into<String>,
        base: Appearance,
        theme: &Theme,
    ) -> Result<Self, ThemeSerializeError> {
        let base_theme = match base {
            Appearance::Light => Theme::light(),
            Appearance::Dark => Theme::dark(),
        };
        let components_doc = ComponentThemesDocument::from_component_themes(&theme.components)?;
        let opt_px = |actual: Pixels, default: Pixels| {
            (f32::from(actual).to_bits() != f32::from(default).to_bits())
                .then_some(f32::from(actual))
        };
        let opt_f32 =
            |actual: f32, default: f32| (actual.to_bits() != default.to_bits()).then_some(actual);
        let opt_u64 = |actual: u64, default: u64| (actual != default).then_some(actual);
        let opt_hsla =
            |actual: Hsla, default: Hsla| (actual != default).then(|| format_hsla(actual));
        let opt_pair = |actual: crate::SurfaceColor, default: crate::SurfaceColor| {
            (actual.background != default.background || actual.foreground != default.foreground)
                .then(|| ColorPair {
                    background: format_hsla(actual.background),
                    foreground: format_hsla(actual.foreground),
                })
        };
        let opt_role = |actual: crate::RoleColor, default: crate::RoleColor| {
            (actual.color != default.color
                || actual.foreground != default.foreground
                || actual.hover_override() != default.hover_override())
            .then(|| RoleOverride {
                color: format_hsla(actual.color),
                foreground: format_hsla(actual.foreground),
                hover: actual.hover_override().map(format_hsla),
            })
        };

        let roles_doc = Roles {
            default: opt_role(theme.colors.default, base_theme.colors.default),
            accent: opt_role(theme.colors.accent, base_theme.colors.accent),
            success: opt_role(theme.colors.success, base_theme.colors.success),
            warning: opt_role(theme.colors.warning, base_theme.colors.warning),
            danger: opt_role(theme.colors.danger, base_theme.colors.danger),
        };
        let has_roles = roles_doc.default.is_some()
            || roles_doc.accent.is_some()
            || roles_doc.success.is_some()
            || roles_doc.warning.is_some()
            || roles_doc.danger.is_some();
        let emit_focus = theme.colors.focus != base_theme.colors.focus
            || (roles_doc.accent.is_some() && theme.colors.focus != theme.colors.accent.color);
        let emit_field = theme.colors.field.background != base_theme.colors.field.background
            || theme.colors.field.foreground != base_theme.colors.field.foreground
            || (roles_doc.default.is_some()
                && theme.colors.field.background != theme.colors.default.color);

        Ok(Self {
            id: id.into(),
            base,
            appearance: (theme.appearance != base).then_some(theme.appearance),
            radius: opt_px(theme.layout.radius, base_theme.layout.radius),
            field_radius: opt_px(theme.layout.field_radius, base_theme.layout.field_radius),
            border_width: opt_px(theme.layout.border_width, base_theme.layout.border_width),
            disabled_opacity: opt_f32(
                theme.layout.disabled_opacity,
                base_theme.layout.disabled_opacity,
            ),
            cursor_interactive: (theme.layout.cursor_interactive
                != base_theme.layout.cursor_interactive)
                .then_some(theme.layout.cursor_interactive),
            tabs_hover_opacity: opt_f32(
                theme.layout.tabs_hover_opacity,
                base_theme.layout.tabs_hover_opacity,
            ),
            tooltip_cooldown_ms: opt_u64(
                theme.layout.tooltip_cooldown_ms,
                base_theme.layout.tooltip_cooldown_ms,
            ),
            long_press_ms: opt_u64(theme.layout.long_press_ms, base_theme.layout.long_press_ms),
            hover_fade_ms: opt_u64(theme.layout.hover_fade_ms, base_theme.layout.hover_fade_ms),
            tooltip_delay_ms: opt_u64(
                theme.layout.tooltip_delay_ms,
                base_theme.layout.tooltip_delay_ms,
            ),
            tooltip_close_delay_ms: opt_u64(
                theme.layout.tooltip_close_delay_ms,
                base_theme.layout.tooltip_close_delay_ms,
            ),
            background: opt_hsla(theme.colors.background, base_theme.colors.background),
            foreground: opt_hsla(theme.colors.foreground, base_theme.colors.foreground),
            muted: opt_hsla(theme.colors.muted, base_theme.colors.muted),
            border: opt_hsla(theme.colors.border, base_theme.colors.border),
            separator: opt_hsla(theme.colors.separator, base_theme.colors.separator),
            focus: emit_focus.then(|| format_hsla(theme.colors.focus)),
            link: opt_hsla(theme.colors.link, base_theme.colors.link),
            backdrop: opt_hsla(theme.colors.backdrop, base_theme.colors.backdrop),
            surface: opt_pair(theme.colors.surface, base_theme.colors.surface),
            surface_levels: (theme.colors.surface_secondary != base_theme.colors.surface_secondary
                || theme.colors.surface_tertiary != base_theme.colors.surface_tertiary)
                .then(|| SurfaceLevels {
                    secondary: format_hsla(theme.colors.surface_secondary),
                    tertiary: format_hsla(theme.colors.surface_tertiary),
                }),
            overlay: opt_pair(theme.colors.overlay, base_theme.colors.overlay),
            segment: opt_pair(theme.colors.segment, base_theme.colors.segment),
            accent: None,
            roles: has_roles.then_some(roles_doc),
            field: emit_field.then(|| ColorPair {
                background: format_hsla(theme.colors.field.background),
                foreground: format_hsla(theme.colors.field.foreground),
            }),
            field_placeholder: opt_hsla(
                theme.colors.field.placeholder,
                base_theme.colors.field.placeholder,
            ),
            field_border: opt_hsla(theme.colors.field.border, base_theme.colors.field.border),
            vibrant_palette: (theme.colors.vibrant_palette()
                != base_theme.colors.vibrant_palette())
            .then(|| theme.colors.vibrant_palette()),
            components: (!components_doc.is_empty()).then_some(components_doc),
        })
    }

    /// Apply the overrides through [`ThemeBuilder`].
    pub fn to_theme(&self) -> Result<Theme, ThemeDocumentError> {
        let base = match self.base {
            Appearance::Light => Theme::light(),
            Appearance::Dark => Theme::dark(),
        };
        let mut builder = Theme::builder(self.id.clone(), base);
        if let Some(appearance) = self.appearance {
            builder = builder.appearance(appearance);
        }
        if let Some(radius) = self.radius {
            builder = builder.radius(px(radius));
        }
        if let Some(radius) = self.field_radius {
            builder = builder.field_radius(px(radius));
        }
        if let Some(width) = self.border_width {
            builder = builder.border_width(px(width));
        }
        if let Some(opacity) = self.disabled_opacity {
            builder = builder.disabled_opacity(opacity);
        }
        if let Some(cursor) = self.cursor_interactive {
            builder = builder.cursor_interactive(cursor);
        }
        if let Some(opacity) = self.tabs_hover_opacity {
            builder = builder.tabs_hover_opacity(opacity);
        }
        if let Some(ms) = self.tooltip_cooldown_ms {
            builder = builder.tooltip_cooldown_ms(ms);
        }
        if let Some(ms) = self.long_press_ms {
            builder = builder.long_press_ms(ms);
        }
        if let Some(ms) = self.hover_fade_ms {
            builder = builder.hover_fade_ms(ms);
        }
        if let Some(ms) = self.tooltip_delay_ms {
            builder = builder.tooltip_delay_ms(ms);
        }
        if let Some(vibrant) = self.vibrant_palette {
            builder = builder.vibrant_palette(vibrant);
        }
        if let Some(ms) = self.tooltip_close_delay_ms {
            builder = builder.tooltip_close_delay_ms(ms);
        }
        builder = apply_color(
            builder,
            "background",
            self.background.as_deref(),
            ThemeBuilder::background,
        )?;
        builder = apply_color(
            builder,
            "foreground",
            self.foreground.as_deref(),
            ThemeBuilder::foreground,
        )?;
        builder = apply_color(builder, "muted", self.muted.as_deref(), ThemeBuilder::muted)?;
        builder = apply_color(
            builder,
            "border",
            self.border.as_deref(),
            ThemeBuilder::border,
        )?;
        builder = apply_color(
            builder,
            "separator",
            self.separator.as_deref(),
            ThemeBuilder::separator,
        )?;
        builder = apply_color(builder, "link", self.link.as_deref(), ThemeBuilder::link)?;
        builder = apply_color(
            builder,
            "backdrop",
            self.backdrop.as_deref(),
            ThemeBuilder::backdrop,
        )?;
        if let Some(pair) = &self.surface {
            builder = builder.surface(
                parse_color("surface.background", &pair.background)?,
                parse_color("surface.foreground", &pair.foreground)?,
            );
        }
        if let Some(levels) = &self.surface_levels {
            builder = builder.surface_levels(
                parse_color("surface_levels.secondary", &levels.secondary)?,
                parse_color("surface_levels.tertiary", &levels.tertiary)?,
            );
        }
        if let Some(pair) = &self.overlay {
            builder = builder.overlay(
                parse_color("overlay.background", &pair.background)?,
                parse_color("overlay.foreground", &pair.foreground)?,
            );
        }
        if let Some(pair) = &self.segment {
            builder = builder.segment(
                parse_color("segment.background", &pair.background)?,
                parse_color("segment.foreground", &pair.foreground)?,
            );
        }
        if self.accent.is_some() && self.roles.as_ref().is_some_and(|r| r.accent.is_some()) {
            return Err(ThemeDocumentError::AccentConflict);
        }
        if let Some(accent) = &self.accent {
            builder = builder.accent(parse_color("accent", accent)?);
        }
        if let Some(roles) = &self.roles {
            builder = apply_role(builder, Color::Default, roles.default.as_ref())?;
            builder = apply_role(builder, Color::Accent, roles.accent.as_ref())?;
            builder = apply_role(builder, Color::Success, roles.success.as_ref())?;
            builder = apply_role(builder, Color::Warning, roles.warning.as_ref())?;
            builder = apply_role(builder, Color::Danger, roles.danger.as_ref())?;
        }
        // Apply focus and field after accent/roles because ThemeBuilder::role
        // links `--focus` to `--accent` and `--field-background` to `--default`.
        builder = apply_color(builder, "focus", self.focus.as_deref(), ThemeBuilder::focus)?;
        if let Some(pair) = &self.field {
            builder = builder.field(
                parse_color("field.background", &pair.background)?,
                parse_color("field.foreground", &pair.foreground)?,
            );
        }
        builder = apply_color(
            builder,
            "field_placeholder",
            self.field_placeholder.as_deref(),
            ThemeBuilder::field_placeholder,
        )?;
        builder = apply_color(
            builder,
            "field_border",
            self.field_border.as_deref(),
            ThemeBuilder::field_border,
        )?;
        if let Some(components) = &self.components {
            builder = builder.components(components.to_component_themes()?);
        }
        Ok(builder.build())
    }
}

fn format_hsla(color: Hsla) -> String {
    let rgba = Rgba::from(color);
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (r, g, b, a) = (byte(rgba.r), byte(rgba.g), byte(rgba.b), byte(rgba.a));
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

fn parse_px_nonneg(field: &str, value: &f32) -> Result<Pixels, ThemeDocumentError> {
    if !value.is_finite() || *value < 0.0 {
        return Err(ThemeDocumentError::InvalidMetric {
            field: field.to_owned(),
            value: *value,
            reason: "must be finite and >= 0",
        });
    }
    Ok(px(*value))
}

fn parse_px_signed(field: &str, value: &f32) -> Result<Pixels, ThemeDocumentError> {
    if !value.is_finite() {
        return Err(ThemeDocumentError::InvalidMetric {
            field: field.to_owned(),
            value: *value,
            reason: "must be finite",
        });
    }
    Ok(px(*value))
}

fn parse_opacity(field: &str, value: &f32) -> Result<f32, ThemeDocumentError> {
    if !value.is_finite() || !(0.0..=1.0).contains(value) {
        return Err(ThemeDocumentError::InvalidMetric {
            field: field.to_owned(),
            value: *value,
            reason: "must be finite and within 0.0..=1.0",
        });
    }
    Ok(*value)
}

fn parse_component_color(
    field: &str,
    value: &ComponentColorValue,
) -> Result<ComponentColor, ThemeDocumentError> {
    match value {
        ComponentColorValue::String(raw) => {
            let trimmed = raw.trim();
            if let Some(token) = ComponentColorToken::from_token_name(trimmed) {
                return Ok(ComponentColor::from_token(token, None));
            }
            parse_color(field, trimmed).map(ComponentColor::Literal)
        }
        ComponentColorValue::TokenAlpha { token, alpha } => {
            let Some(token) = ComponentColorToken::from_token_name(token.trim()) else {
                return Err(ThemeDocumentError::Color {
                    field: format!("{field}.token"),
                    value: token.clone(),
                    detail: "unknown component color token name".into(),
                });
            };
            let alpha = parse_opacity(&format!("{field}.alpha"), alpha)?;
            Ok(ComponentColor::Alpha(token, alpha))
        }
    }
}

fn apply_color(
    builder: ThemeBuilder,
    field: &str,
    raw: Option<&str>,
    apply: fn(ThemeBuilder, Hsla) -> ThemeBuilder,
) -> Result<ThemeBuilder, ThemeDocumentError> {
    match raw {
        Some(value) => Ok(apply(builder, parse_color(field, value)?)),
        None => Ok(builder),
    }
}

fn apply_role(
    builder: ThemeBuilder,
    slot: Color,
    role: Option<&RoleOverride>,
) -> Result<ThemeBuilder, ThemeDocumentError> {
    let name = slot.token();
    match role {
        Some(role) => {
            let builder = builder.role(
                slot,
                parse_color(&format!("roles.{name}.color"), &role.color)?,
                parse_color(&format!("roles.{name}.foreground"), &role.foreground)?,
            );
            match &role.hover {
                Some(hover) => {
                    Ok(builder
                        .role_hover(slot, parse_color(&format!("roles.{name}.hover"), hover)?))
                }
                None => Ok(builder),
            }
        }
        None => Ok(builder),
    }
}

/// Colours are CSS `oklch()` / `oklcha()` or `#RGB` / `#RRGGBB` / `#RRGGBBAA`.
fn parse_color(field: &str, raw: &str) -> Result<Hsla, ThemeDocumentError> {
    let value = raw.trim();
    if let Some(hex) = value.strip_prefix('#') {
        return parse_hex(field, value, hex);
    }
    if let Some(inner) = value
        .strip_prefix("oklch(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_oklch(field, value, inner);
    }
    if let Some(inner) = value
        .strip_prefix("oklcha(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_oklch(field, value, inner);
    }
    Err(ThemeDocumentError::Color {
        field: field.to_owned(),
        value: value.to_owned(),
        detail: "expected oklch(...), oklcha(...) or #hex".into(),
    })
}

fn parse_oklch(field: &str, raw: &str, inner: &str) -> Result<Hsla, ThemeDocumentError> {
    let normalized = inner.replace('/', " ");
    let parts: Vec<&str> = normalized.split_whitespace().collect();
    if parts.len() < 3 || parts.len() > 4 {
        return Err(ThemeDocumentError::Color {
            field: field.to_owned(),
            value: raw.to_owned(),
            detail: "oklch takes L C H, optionally / alpha".into(),
        });
    }
    let l = parse_component(field, raw, parts[0], true)?;
    let c = parse_component(field, raw, parts[1], false)?;
    let h = parse_component(field, raw, parts[2], false)?;
    let a = match parts.get(3) {
        Some(part) => parse_component(field, raw, part, false)?,
        None => 1.0,
    };
    Ok(oklcha(l, c, h, a))
}

fn parse_component(
    field: &str,
    raw: &str,
    part: &str,
    lightness: bool,
) -> Result<f32, ThemeDocumentError> {
    let percent = part.ends_with('%');
    let number = part.trim_end_matches('%');
    // `f32::from_str` also accepts `NaN` and `inf`; neither is a colour.
    let value: f32 = number
        .parse()
        .ok()
        .filter(|v: &f32| v.is_finite())
        .ok_or_else(|| ThemeDocumentError::Color {
            field: field.to_owned(),
            value: raw.to_owned(),
            detail: format!("cannot parse {part:?} as a finite number"),
        })?;
    if percent || (lightness && value > 1.0) {
        Ok(value / 100.0)
    } else {
        Ok(value)
    }
}

fn parse_hex(field: &str, raw: &str, hex: &str) -> Result<Hsla, ThemeDocumentError> {
    let hex = hex.trim();
    let fail = |detail: &str| ThemeDocumentError::Color {
        field: field.to_owned(),
        value: raw.to_owned(),
        detail: detail.into(),
    };
    let nibble = |ch: u8| match ch {
        b'0'..=b'9' => Ok(ch - b'0'),
        b'a'..=b'f' => Ok(ch - b'a' + 10),
        b'A'..=b'F' => Ok(ch - b'A' + 10),
        _ => Err(fail("hex digit is not 0-9A-F")),
    };
    let byte =
        |hi: u8, lo: u8| -> Result<u8, ThemeDocumentError> { Ok((nibble(hi)? << 4) | nibble(lo)?) };
    let bytes = hex.as_bytes();
    let (r, g, b, a) = match bytes {
        [r, g, b] => (nibble(*r)? * 17, nibble(*g)? * 17, nibble(*b)? * 17, 255),
        [r, g, b, a] => (
            nibble(*r)? * 17,
            nibble(*g)? * 17,
            nibble(*b)? * 17,
            nibble(*a)? * 17,
        ),
        [r1, r2, g1, g2, b1, b2] => (byte(*r1, *r2)?, byte(*g1, *g2)?, byte(*b1, *b2)?, 255),
        [r1, r2, g1, g2, b1, b2, a1, a2] => (
            byte(*r1, *r2)?,
            byte(*g1, *g2)?,
            byte(*b1, *b2)?,
            byte(*a1, *a2)?,
        ),
        _ => return Err(fail("hex is #RGB, #RGBA, #RRGGBB or #RRGGBBAA")),
    };
    Ok(Hsla::from(Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: a as f32 / 255.0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use herogpui_core::{oklch, with_alpha};

    /// `f32::from_str` accepts `NaN`, `inf` and `infinity`; a theme file is
    /// untrusted input, so a non-finite component is a parse error rather
    /// than a colour that poisons every blend derived from it.
    #[test]
    fn non_finite_color_components_are_rejected() {
        for raw in [
            "oklch(NaN 0.1 250)",
            "oklch(0.5 inf 250)",
            "oklch(0.5 0.1 -infinity)",
            "oklch(0.5 0.1 250 / nan)",
        ] {
            let json = format!(r#"{{ "id": "x", "base": "light", "accent": "{raw}" }}"#);
            let err = ThemeDocument::theme_from_json(&json).unwrap_err();
            assert!(
                matches!(err, ThemeDocumentError::Color { .. }),
                "{raw}: {err}"
            );
        }
    }

    #[test]
    fn an_empty_document_is_the_named_base_with_a_new_id() {
        let theme =
            ThemeDocument::theme_from_json(r#"{ "id": "brand", "base": "light" }"#).unwrap();
        let base = Theme::light();
        assert_eq!(theme.id.as_ref(), "brand");
        assert_eq!(theme.appearance, Appearance::Light);
        assert_eq!(theme.colors.background, base.colors.background);
        assert_eq!(theme.colors.accent.color, base.colors.accent.color);
        assert_eq!(theme.layout.radius, base.layout.radius);
    }

    #[test]
    fn overrides_go_through_the_builder_so_derived_mixes_stay_live() {
        let accent = oklch(0.55, 0.23, 295.0);
        let via_builder = Theme::builder("violet", Theme::light())
            .accent(accent)
            .foreground(oklch(0.30, 0.05, 120.0))
            .build();
        let via_json = ThemeDocument::theme_from_json(
            r#"{
                "id": "violet",
                "base": "light",
                "accent": "oklch(0.55 0.23 295)",
                "foreground": "oklch(0.30 0.05 120)"
            }"#,
        )
        .unwrap();
        assert_eq!(
            via_json.colors.accent.color,
            via_builder.colors.accent.color
        );
        assert_eq!(
            via_json.colors.accent.foreground,
            via_builder.colors.accent.foreground
        );
        assert_eq!(via_json.colors.scrollbar, via_builder.colors.scrollbar);
        assert_eq!(
            via_json.colors.scrollbar,
            with_alpha(oklch(0.30, 0.05, 120.0), 0.15)
        );
        assert!((via_json.colors.accent.soft().a - 0.15).abs() < 1e-4);
    }

    #[test]
    fn unknown_keys_are_rejected() {
        let err =
            ThemeDocument::from_json(r##"{ "id": "x", "base": "light", "primary": "#f00" }"##)
                .unwrap_err();
        let message = err.to_string();
        assert!(
            message.contains("primary") || message.contains("unknown"),
            "{message}"
        );
    }

    /// A misspelt role in `roles` is a parse error naming the key, never a
    /// silent recolour of `accent` (the old string builder's fallback).
    #[test]
    fn an_unknown_role_is_rejected() {
        let err = ThemeDocument::from_json(
            r##"{ "id": "x", "base": "light",
                  "roles": { "sucess": { "color": "#0f0", "foreground": "#fff" } } }"##,
        )
        .unwrap_err();
        let message = err.to_string();
        assert!(message.contains("sucess"), "{message}");
        assert!(matches!(err, ThemeDocumentError::Json(_)), "{err:?}");
    }

    #[test]
    fn accent_and_roles_accent_cannot_both_be_set() {
        let err = ThemeDocument::theme_from_json(
            r##"{
                "id": "x",
                "base": "light",
                "accent": "#006FEE",
                "roles": { "accent": { "color": "#006FEE", "foreground": "#fff" } }
            }"##,
        )
        .unwrap_err();
        assert!(matches!(err, ThemeDocumentError::AccentConflict));
    }

    #[test]
    fn hex_and_percent_lightness_parse() {
        let theme = ThemeDocument::theme_from_json(
            r##"{
                "id": "x",
                "base": "dark",
                "background": "#111",
                "link": "oklch(55% 0.2 250 / 0.9)"
            }"##,
        )
        .unwrap();
        assert_eq!(theme.id.as_ref(), "x");
        assert_eq!(theme.appearance, Appearance::Dark);
        assert!((theme.colors.link.a - 0.9).abs() < 1e-4);
    }

    #[test]
    fn customisation_tokens_apply_from_json_through_the_builder() {
        let json = r#"{
                "id": "x",
                "base": "light",
                "tabs_hover_opacity": 0.2,
                "tooltip_cooldown_ms": 250,
                "long_press_ms": 350,
                "hover_fade_ms": 0,
                "tooltip_delay_ms": 50,
                "tooltip_close_delay_ms": 75
            }"#;
        let theme = ThemeDocument::theme_from_json(json).unwrap();
        assert!((theme.layout.tabs_hover_opacity - 0.2).abs() < 1e-6);
        assert_eq!(theme.layout.tooltip_cooldown_ms, 250);
        assert_eq!(theme.layout.long_press_ms, 350);
        assert_eq!(theme.layout.hover_fade_ms, 0);
        assert_eq!(theme.layout.tooltip_delay_ms, 50);
        assert_eq!(theme.layout.tooltip_close_delay_ms, 75);

        // Round-trip the sparse document: serializing must not drop a token
        // and re-parsing must apply the same values.
        let round_tripped = ThemeDocument::from_json(json).unwrap().to_json().unwrap();
        let again = ThemeDocument::theme_from_json(&round_tripped).unwrap();
        assert!((again.layout.tabs_hover_opacity - 0.2).abs() < 1e-6);
        assert_eq!(again.layout.tooltip_cooldown_ms, 250);
        assert_eq!(again.layout.long_press_ms, 350);
        assert_eq!(again.layout.hover_fade_ms, 0);
        assert_eq!(again.layout.tooltip_delay_ms, 50);
        assert_eq!(again.layout.tooltip_close_delay_ms, 75);

        let clamped = ThemeDocument::theme_from_json(
            r#"{ "id": "x", "base": "light", "tabs_hover_opacity": 3.0 }"#,
        )
        .unwrap();
        assert!((clamped.layout.tabs_hover_opacity - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_vibrant_palette_key_round_trips_and_reaches_the_builder() {
        let json = r#"{ "id": "x", "base": "light", "vibrant_palette": true }"#;
        let theme = ThemeDocument::theme_from_json(json).unwrap();
        assert!(theme.colors.vibrant_palette());

        let round_tripped = ThemeDocument::from_json(json).unwrap().to_json().unwrap();
        assert!(round_tripped.contains("vibrant_palette"));
        let again = ThemeDocument::theme_from_json(&round_tripped).unwrap();
        assert!(again.colors.vibrant_palette());

        // Absent means off, like a document without the attribute.
        let plain = ThemeDocument::theme_from_json(r#"{ "id": "x", "base": "dark" }"#).unwrap();
        assert!(!plain.colors.vibrant_palette());
        assert!(
            !ThemeDocument::from_json(r#"{ "id": "x", "base": "dark" }"#)
                .unwrap()
                .to_json()
                .unwrap()
                .contains("vibrant_palette")
        );
    }

    #[test]
    fn a_role_hover_override_round_trips_and_reaches_the_builder() {
        let json = r##"{
                "id": "x",
                "base": "light",
                "roles": { "accent": { "color": "#006FEE", "foreground": "#fff", "hover": "#0058BE" } }
            }"##;
        let theme = ThemeDocument::theme_from_json(json).unwrap();
        let via_builder = Theme::builder("x", Theme::light())
            .role(
                Color::Accent,
                parse_color("c", "#006FEE").unwrap(),
                parse_color("f", "#fff").unwrap(),
            )
            .role_hover(Color::Accent, parse_color("h", "#0058BE").unwrap())
            .build();
        assert_eq!(
            theme.colors.accent.hover(),
            via_builder.colors.accent.hover()
        );
        assert_eq!(
            theme.colors.accent.hover_override(),
            via_builder.colors.accent.hover_override()
        );

        let round_tripped = ThemeDocument::from_json(json).unwrap().to_json().unwrap();
        assert!(round_tripped.contains("hover"));
        let again = ThemeDocument::theme_from_json(&round_tripped).unwrap();
        assert!(again.colors.accent.hover_override().is_some());

        // Absent means the derived shade, like a role without the key.
        let plain = ThemeDocument::theme_from_json(
            r##"{ "id": "x", "base": "light", "roles": { "accent": { "color": "#006FEE", "foreground": "#fff" } } }"##,
        )
        .unwrap();
        assert_eq!(plain.colors.accent.hover_override(), None);
        assert!(
            !ThemeDocument::from_json(
                r##"{ "id": "x", "base": "light", "roles": { "accent": { "color": "#006FEE", "foreground": "#fff" } } }"##,
            )
            .unwrap()
            .to_json()
            .unwrap()
            .contains("hover")
        );
    }

    #[test]
    fn a_document_round_trips_without_growing_derived_keys() {
        let original =
            ThemeDocument::from_json(r#"{ "id": "brand", "base": "light", "radius": 8 }"#).unwrap();
        let json = original.to_json().unwrap();
        assert!(!json.contains("scrollbar"));
        assert!(!json.contains("soft"));
        let again = ThemeDocument::from_json(&json).unwrap();
        assert_eq!(again.id, "brand");
        assert_eq!(again.radius, Some(8.0));
    }

    #[test]
    fn component_color_values_parse_tokens_alphas_and_literals_and_reject_bad_inputs() {
        let doc = ThemeDocument::from_json(
            r##"{
                "id": "tokens",
                "base": "dark",
                "components": {
                    "button": {
                        "recipes": {
                            "overlay-trigger": {
                                "variant": "ghost",
                                "size": "sm",
                                "height": 32.0,
                                "width": 48.0,
                                "min_width": 24.0,
                                "padding_x": 6.0,
                                "text_size": 12.0,
                                "line_height": 16.0,
                                "gap": 4.0,
                                "opacity": 0.9,
                                "background": "surface",
                                "foreground": { "token": "foreground", "alpha": 0.85 },
                                "hover_bg": { "token": "foreground", "alpha": 0.15 },
                                "pressed_bg": "#112233",
                                "disabled_foreground": "danger-soft-hover"
                            }
                        }
                    }
                }
            }"##,
        )
        .unwrap();
        let theme = doc.to_theme().unwrap();
        let resolved = theme
            .components
            .button
            .resolve_named("button", &["overlay-trigger".into()]);
        assert_eq!(resolved.variant, Some(Variant::Ghost));
        assert_eq!(resolved.size, Some(Size::Sm));
        assert_eq!(resolved.height, Some(px(32.0)));
        assert_eq!(resolved.width, Some(px(48.0)));
        assert_eq!(resolved.min_width, Some(px(24.0)));
        assert_eq!(resolved.padding_x, Some(px(6.0)));
        assert_eq!(resolved.text_size, Some(px(12.0)));
        assert_eq!(resolved.line_height, Some(px(16.0)));
        assert_eq!(resolved.gap, Some(px(4.0)));
        assert_eq!(resolved.opacity, Some(0.9));
        assert_eq!(
            resolved.background.map(|c| c.resolve(&theme.colors)),
            Some(theme.colors.surface.background)
        );
        assert_eq!(
            resolved.foreground.map(|c| c.resolve(&theme.colors)),
            Some(theme.colors.foreground.opacity(0.85))
        );
        assert_eq!(
            resolved
                .disabled_foreground
                .map(|c| c.resolve(&theme.colors)),
            Some(theme.colors.danger.soft_hover())
        );

        let exported = ThemeDocument::from_theme("tokens", Appearance::Dark, &theme).unwrap();
        let json = exported.to_json().unwrap();
        assert!(json.contains("\"overlay-trigger\""));
        assert!(json.contains("\"alpha\": 0.85"));

        // Reject unknown token name, bad alpha, unknown field on token+alpha object.
        assert!(ThemeDocument::theme_from_json(
            r#"{ "id": "x", "base": "dark", "components": { "button": { "defaults": { "background": { "token": "nope", "alpha": 0.5 } } } } }"#
        )
        .is_err());
        let bad_alpha = ThemeDocument::theme_from_json(
            r#"{ "id": "x", "base": "dark", "components": { "button": { "defaults": { "background": { "token": "foreground", "alpha": 1.25 } } } } }"#
        )
        .unwrap_err();
        assert!(bad_alpha
            .to_string()
            .contains("components.button.defaults.background.alpha"));
        assert!(ThemeDocument::from_json(
            r#"{ "id": "x", "base": "dark", "components": { "button": { "defaults": { "background": { "token": "foreground", "alpha": 0.5, "extra": 1 } } } } }"#
        )
        .is_err());
    }

    #[test]
    fn all_nineteen_component_families_round_trip_and_validate_metrics() {
        let json = r#"{
            "id": "all-19",
            "base": "light",
            "components": {
                "slider": { "defaults": { "radius": 4.0 } },
                "switch": { "defaults": { "radius": 8.0 } },
                "select": { "defaults": { "variant": "secondary", "height": 28.0, "is_bare": true, "row_hover_bg": "accent-soft", "row_foreground": "muted", "row_hover_foreground": "foreground" } },
                "menu": { "defaults": { "panel_padding": 4.0, "separator_inset": 12.0, "separator_thickness": 1.0, "animate_entry": false } },
                "button": { "recipes": { "danger-pill": { "variant": "danger-soft", "size": "lg", "opacity": 0.8 } } },
                "text_field": { "defaults": { "variant": "secondary", "focus_ring": false, "placeholder": "muted" } },
                "tooltip": { "defaults": { "offset": -4.0, "delay_ms": 120, "close_delay_ms": 40 } },
                "popover": { "defaults": { "offset": -2.0, "panel_width": 260.0 } },
                "textarea": { "defaults": { "padding_x": 10.0, "is_bare": false } },
                "tabs": { "defaults": { "indicator_shadow": false, "hover_fill": false, "list_bg": "surface-secondary", "tab_foreground": "muted", "tab_hover_foreground": "foreground", "selected_foreground": "accent-foreground" } },
                "toggle_button": { "recipes": { "ghost-sm": { "variant": "ghost", "size": "sm", "selected_bg": "accent-soft" } } },
                "badge": { "defaults": { "size": "lg", "radius": 12.0, "border_color": "background" } },
                "chip": { "defaults": { "variant": "soft", "size": "sm", "gap": 4.0 } },
                "checkbox": { "defaults": { "radius": 4.0, "control_size": 18.0, "accent_bg": "accent" } },
                "radio": { "defaults": { "control_size": 18.0, "indicator_size": 8.0, "border_color": "field-border" } },
                "modal": { "defaults": { "radius": 16.0, "padding": 20.0, "backdrop": "blur" } },
                "sheet": { "defaults": { "backdrop": "transparent", "handle_color": "separator" } },
                "toast": { "defaults": { "width": 380.0, "gap": 10.0, "border_color": "border" } },
                "table": { "defaults": { "header_height": 34.0, "row_height": 38.0, "header_bg": "surface-secondary", "row_foreground": "muted", "row_hover_foreground": "foreground", "selected_row_bg": { "token": "accent", "alpha": 0.12 }, "selected_row_foreground": "accent-foreground" } }
            }
        }"#;
        let parsed = ThemeDocument::from_json(json).unwrap();
        let theme = parsed.to_theme().unwrap();
        assert_eq!(theme.components.tooltip.defaults.offset, Some(px(-4.0)));
        assert_eq!(theme.components.popover.defaults.offset, Some(px(-2.0)));
        assert_eq!(theme.components.table.defaults.row_height, Some(px(38.0)));
        assert_eq!(
            theme.components.modal.defaults.backdrop,
            Some(Backdrop::Blur)
        );

        let exported = ThemeDocument::from_theme("all-19", Appearance::Light, &theme).unwrap();
        assert_eq!(exported.components, parsed.components);

        // Negative non-offset metric fails with dotted field path.
        let neg = ThemeDocument::theme_from_json(
            r#"{ "id": "bad", "base": "light", "components": { "tooltip": { "recipes": { "compact": { "padding": -1.0 } } } } }"#,
        )
        .unwrap_err();
        assert!(
            matches!(&neg, ThemeDocumentError::InvalidMetric { field, .. } if field == "components.tooltip.recipes.compact.padding"),
            "{neg:?}"
        );

        // Opacity > 1.0 fails with dotted field path.
        let bad_op = ThemeDocument::theme_from_json(
            r#"{ "id": "bad", "base": "light", "components": { "toggle_button": { "defaults": { "opacity": 1.5 } } } }"#,
        )
        .unwrap_err();
        assert!(
            matches!(&bad_op, ThemeDocumentError::InvalidMetric { field, .. } if field == "components.toggle_button.defaults.opacity"),
            "{bad_op:?}"
        );

        // Unknown component family fails via deny_unknown_fields.
        assert!(ThemeDocument::from_json(
            r#"{ "id": "bad", "base": "light", "components": { "unknown_widget": {} } }"#,
        )
        .is_err());
    }

    #[test]
    fn exporting_button_closure_style_returns_explicit_error() {
        use gpui::Styled as _;
        let components =
            ComponentThemes::default().button(ComponentTheme::new(ButtonStyle::default()).recipe(
                "custom-border",
                ButtonStyle::default().style(|el| el.border_1()),
            ));
        let theme = Theme::builder("closure", Theme::light())
            .components(components)
            .build();
        let err = ThemeDocument::from_theme("closure", Appearance::Light, &theme).unwrap_err();
        assert_eq!(
            err,
            ThemeSerializeError::NonSerializableClosureStyle {
                component: "button",
                recipe: Some("custom-border".into()),
            }
        );

        let def_components = ComponentThemes::default().button(ComponentTheme::new(
            ButtonStyle::default().style(|el| el.border_1()),
        ));
        let def_theme = Theme::builder("closure-def", Theme::light())
            .components(def_components)
            .build();
        let err =
            ThemeDocument::from_theme("closure-def", Appearance::Light, &def_theme).unwrap_err();
        assert_eq!(
            err,
            ThemeSerializeError::NonSerializableClosureStyle {
                component: "button",
                recipe: None,
            }
        );
    }

    #[test]
    fn focus_and_field_overrides_survive_accent_and_default_role_round_trips() {
        let json = r##"{"id":"custom-focus","base":"light","accent":"#0055ff","focus":"#ff0000"}"##;
        let theme = ThemeDocument::theme_from_json(json).unwrap();
        let expected_focus = parse_color("expected", "#ff0000").unwrap();
        assert_eq!(theme.colors.focus, expected_focus);
        let round_trip_json = ThemeDocument::from_theme("custom-focus", Appearance::Light, &theme)
            .unwrap()
            .to_json()
            .unwrap();
        let round_tripped = ThemeDocument::theme_from_json(&round_trip_json).unwrap();
        assert_eq!(round_tripped.colors.focus, expected_focus);

        let light = Theme::light();
        let accent = parse_color("accent", "#0055ff").unwrap();
        let default_bg = parse_color("default", "#224466").unwrap();
        let reset_focus_theme = Theme::builder("reset-focus", Theme::light())
            .accent(accent)
            .focus(light.colors.focus)
            .role(Color::Default, default_bg, light.colors.default.foreground)
            .field(light.colors.field.background, light.colors.field.foreground)
            .build();
        let reset_doc =
            ThemeDocument::from_theme("reset-focus", Appearance::Light, &reset_focus_theme)
                .unwrap();
        assert!(reset_doc.focus.is_some());
        assert!(reset_doc.field.is_some());
        let reset_json = reset_doc.to_json().unwrap();
        let reloaded = ThemeDocument::theme_from_json(&reset_json).unwrap();
        let assert_hsla_near = |actual: Hsla, expected: Hsla, label: &str| {
            let dh = (actual.h - expected.h).abs();
            let ds = (actual.s - expected.s).abs();
            let dl = (actual.l - expected.l).abs();
            let da = (actual.a - expected.a).abs();
            assert!(
                dh < 0.005 && ds < 0.005 && dl < 0.005 && da < 0.005,
                "{label}: actual={actual:?} expected={expected:?}"
            );
        };
        assert_hsla_near(reloaded.colors.focus, light.colors.focus, "reset focus");
        assert_hsla_near(
            reloaded.colors.field.background,
            light.colors.field.background,
            "reset field bg",
        );
        assert_hsla_near(reloaded.colors.default.color, default_bg, "default bg");
        let again_doc =
            ThemeDocument::from_theme("reset-focus", Appearance::Light, &reloaded).unwrap();
        assert_eq!(again_doc.focus, reset_doc.focus);
        assert_eq!(
            again_doc
                .field
                .as_ref()
                .map(|p| (&p.background, &p.foreground)),
            reset_doc
                .field
                .as_ref()
                .map(|p| (&p.background, &p.foreground))
        );
    }

    #[test]
    fn non_finite_or_out_of_range_component_alpha_exports_as_clamped_json() {
        let badge = BadgeStyle::default()
            .background(ComponentColor::Alpha(
                ComponentColorToken::Foreground,
                f32::NAN,
            ))
            .border_color(ComponentColor::Alpha(ComponentColorToken::Border, 1.5));
        let theme = Theme::builder("alpha-export", Theme::light())
            .components(ComponentThemes::default().badge(ComponentTheme::new(badge)))
            .build();
        let json = ThemeDocument::from_theme("alpha-export", Appearance::Light, &theme)
            .unwrap()
            .to_json()
            .unwrap();
        let round_tripped = ThemeDocument::theme_from_json(&json).unwrap();
        assert_eq!(
            round_tripped.components.badge.defaults.background,
            Some(ComponentColor::Alpha(ComponentColorToken::Foreground, 1.0))
        );
        assert_eq!(
            round_tripped.components.badge.defaults.border_color,
            Some(ComponentColor::Alpha(ComponentColorToken::Border, 1.0))
        );
    }
}
