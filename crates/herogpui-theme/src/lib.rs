//! HeroUI design tokens and theming for GPUI.
//!
//! This crate is a faithful port of HeroUI v3's `packages/styles`: the semantic
//! OKLCH color tokens for the light and dark appearances, the layout tokens
//! (radius, border width, shadows), and a global [`ThemeProvider`] with an
//! [`ActiveTheme`] accessor trait.

#![warn(missing_docs)]

mod components;
mod layout;
mod provider;
mod semantic;
mod theme;
#[cfg(feature = "serde")]
mod theme_document;
#[cfg(feature = "serde")]
mod theme_registry;
#[cfg(feature = "watch")]
mod theme_watch;

pub use components::*;
pub use layout::*;
pub use provider::*;
pub use semantic::*;
pub use theme::*;
#[cfg(feature = "serde")]
pub use theme_document::{
    BadgeStyleDocument, ButtonStyleDocument, CheckboxStyleDocument, ChipStyleDocument, ColorPair,
    ComponentColorValue, ComponentThemeDocument, ComponentThemesDocument, MenuStyleDocument,
    ModalStyleDocument, PopoverStyleDocument, RadioStyleDocument, RoleOverride, Roles,
    SelectStyleDocument, SheetStyleDocument, SliderStyleDocument, SurfaceLevels,
    SwitchStyleDocument, TableStyleDocument, TabsStyleDocument, TextAreaStyleDocument,
    TextFieldStyleDocument, ThemeDocument, ThemeDocumentError, ThemeSerializeError,
    ToastStyleDocument, ToggleButtonStyleDocument, TooltipStyleDocument,
};
#[cfg(feature = "serde")]
pub use theme_registry::{
    load_themes_dir, presets, register_theme_json, ThemeLoadError, THEME_SCHEMA,
};
#[cfg(feature = "watch")]
pub use theme_watch::{watch_themes_dir, ThemeReload, ThemeWatcher, THEME_WATCH_INTERVAL};
