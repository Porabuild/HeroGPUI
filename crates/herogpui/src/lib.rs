//! # HeroGPUI
//!
//! Beautiful, fast and modern cross-platform Rust UI library — a faithful port
//! of [HeroUI v3](https://github.com/heroui-inc/heroui) to
//! [GPUI](https://gpui.rs).
//!
//! This crate is the single dependency an application needs. GPUI itself ships
//! as a family of crates that move together (`gpui`, `gpui_platform`, and
//! their per-platform backends, `=0.3.0`); this
//! crate depends on the matching set and re-exports it, so `Cargo.toml` names
//! `herogpui` alone and nothing else for ordinary apps using HeroGPUI
//! components and [`actions!`]. Downstream crates that directly invoke GPUI
//! proc-macros (`#[gpui::test]`, `#[derive(IntoElement)]`, `#[derive(Action)]`,
//! etc.) must also list `gpui = "=0.3.0"` in `[dev-dependencies]` or
//! `[dependencies]` because `gpui-macros 0.3.0` expands to `::gpui::...`.
//! `use herogpui::*;` **is** GPUI, and each layer is reachable by name:
//!
//! | Path                        | Crate                 | Feature                    |
//! | --------------------------- | --------------------- | -------------------------- |
//! | `herogpui::*`, [`gpui`]     | `gpui`                | always                     |
//! | [`platform`], [`application`] | `gpui_platform`     | always                     |
//! | `web`                       | `gpui_platform`       | always, `cfg(wasm)` only   |
//! | [`core`]                    | `herogpui-core`       | `core` (via `theme`)       |
//! | [`theme`]                   | `herogpui-theme`      | `theme` (via `components`) |
//! | [`components`], `herogpui::*` | `herogpui-components` | `components` (**on**)    |
//! | [`anim`], [`extend`]        | `herogpui-components` | `components` (**on**)      |
//!
//! The remaining features carry no layer of their own and only forward:
//!
//! | Feature        | Forwards to                                          |
//! | -------------- | ---------------------------------------------------- |
//! | `test-support` | `gpui/test-support`, `gpui_platform/test-support`; adds `herogpui::test` |
//! | `profiler`     | `gpui/profiler`                                      |
//! | `serde`        | `herogpui-theme/serde` (`ThemeDocument`, theme files) |
//! | `watch`        | `herogpui-theme/watch` (`watch_themes_dir`, theme hot reload; implies `serde`) |
//! | `multithreaded` | `gpui_platform/multithreaded` (GPUI's multi-threaded web platform; wasm32 only, needs nightly + cross-origin isolation) |
//!
//! There is no separate assets or icons feature: the SVG icons HeroGPUI's own
//! component chrome draws (the [`components::icons`] paths) and the public
//! Lucide set ([`IconName`], drawn with [`Icon`]) are embedded in
//! `herogpui-components` (see [`components::assets`]), not a separable crate,
//! so they arrive with the `components` feature and cost nothing to a build
//! that leaves that feature off.
//!
//! ## A whole application, one dependency
//!
//! [`application`] opens the platform, [`init`] initializes the enabled
//! layers, and [`HeroGpuiAssets`] supplies the icons. Ordinary applications
//! need no `gpui` or `gpui_platform` dependency (only crates invoking GPUI
//! proc-macros such as `#[gpui::test]` or `#[derive(IntoElement)]` directly
//! add `gpui = "=0.3.0"`):
//!
//! ```
//! use herogpui::*;
//!
//! actions!(demo, [Quit]);
//!
//! struct Hello;
//!
//! impl Render for Hello {
//!     fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         app_focus_root(
//!             div()
//!                 .size_full()
//!                 .bg(cx.colors().background)
//!                 .text_color(cx.colors().foreground)
//!                 .child(Button::new("save").label("Save changes")),
//!             window,
//!             cx,
//!         )
//!     }
//! }
//!
//! fn open() {
//!     application().with_assets(HeroGpuiAssets).run(|cx: &mut App| {
//!         herogpui::init(cx);
//!         let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
//!         cx.open_window(
//!             WindowOptions {
//!                 window_bounds: Some(WindowBounds::Windowed(bounds)),
//!                 ..Default::default()
//!             },
//!             |_, cx| cx.new(|_| Hello),
//!         )
//!         .detach_and_log_err(cx);
//!     });
//! }
//!
//! fn main() {
//!     // `open` is compiled, not run: a doctest must not open a real window.
//!     let _ = open;
//! }
//! ```
//!
//! ## Two globs, one root
//!
//! The root re-exports GPUI *and* the component library, and eight names exist
//! in both: `ColorSpace`, `FontWeight`, `Menu`, `MenuItem`, `Orientation`,
//! [`Size`], `Surface` and `TextAlign`. At this crate's root the HeroUI v3
//! spelling wins, because that is the one the component builders take —
//! [`Size`] is HeroUI's `sm`/`md`/`lg` scale, not a geometric width/height
//! pair. GPUI's eight keep the `gpui::` path they already have everywhere
//! else: `gpui::Size`, `gpui::FontWeight`, and so on.
//!
//! ```
//! use herogpui::*;
//!
//! // HeroUI's scale at the root...
//! assert_eq!(Size::default(), Size::Md);
//! // ...and GPUI's geometry a path away.
//! let extent: gpui::Size<Pixels> = size(px(320.), px(240.));
//! assert_eq!(extent.width, px(320.));
//! ```
//!
//! [`prelude`] is the narrow import: it carries GPUI's *prelude* rather than
//! all of GPUI, so nothing in it collides with anything else in it.
//!
//! ```
//! use herogpui::prelude::*;
//!
//! assert_eq!(Size::default(), Size::Md);
//! ```

#![warn(missing_docs)]

// Everything in GPUI itself, so `use herogpui::*;` is enough to get started.
// With the `test-support` feature the glob also carries GPUI's `test`
// attribute macro, so a test module has to import explicitly (or add
// `use core::prelude::v1::test;`) to keep the built-in `#[test]`.
pub use ::gpui::*;

// `gpui::*` does not carry `FluentBuilder`: GPUI puts it in `gpui::prelude`
// and re-exports only `FutureExt` and `Timeout` out of the same module. Its
// blanket `impl<T: IntoElement> FluentBuilder for T` therefore already covers
// every component here, but `.when(..)`, `.when_some(..)` and `.map(..)` were
// unreachable after `use herogpui::*;`, and a call site had to spell out an
// if/else duplicating the whole builder chain instead. Re-exported by name so
// the root glob and `herogpui::prelude` agree on what a builder can do.
/// ```
/// // The root glob alone must carry the conditional builders, or a call site
/// // has to duplicate the whole chain in an if/else.
/// use herogpui::*;
///
/// fn shortcut_button(is_recording: bool) -> Button {
///     Button::new("shortcut")
///         .label("Set shortcut")
///         .when(is_recording, |button| button.variant(Variant::Danger))
///         .when_some(None::<gpui::Pixels>, Button::radius)
/// }
/// ```
pub use ::gpui::prelude::FluentBuilder;

// The crate name, so code written with `gpui::…` paths still resolves when
// GPUI is reached through this facade. Note that `gpui-macros 0.3.0`
// derive/attribute macros (`#[gpui::test]`, `#[derive(Action)]`,
// `#[derive(IntoElement)]`, `#[derive(Render)]`, `#[derive(AppContext)]`,
// `#[derive(VisualContext)]`, `register_action`) expand to leading-`::`
// `::gpui::...` paths, so a downstream crate invoking those GPUI proc-macros
// directly must also list `gpui = "=0.3.0"` in `[dev-dependencies]` or
// `[dependencies]`; ordinary apps using HeroGPUI components and
// `herogpui::actions!` need only `herogpui` with `use herogpui::*;` (or
// `use herogpui::gpui;`).
/// GPUI itself, by name: `herogpui::gpui::Size`, `herogpui::gpui::div`, and
/// so on. This is the stable spelling for a GPUI item — it also names the
/// eight GPUI types the HeroUI vocabulary shadows at this crate's root.
pub use ::gpui;
pub use ::gpui_platform as platform;
pub use ::gpui_platform::application;

/// The layer this facade adds on top of GPUI: HeroUI v3's components.
///
/// Every item here is also re-exported at the crate root.
#[cfg(feature = "components")]
pub use ::herogpui_components as components;
#[cfg(feature = "components")]
pub use ::herogpui_components::*;
// The eight names GPUI and HeroUI v3 both spell. Two globs would leave each of
// these an ambiguous re-export that silently resolves to whichever glob rustc
// read first (GPUI's), so every one is named explicitly here -- an explicit
// re-export shadows a glob -- and HeroGPUI wins at HeroGPUI's own root. That is
// the direction the component builders need: `Button::new("x").size(Size::Sm)`
// takes HeroUI's `sm`/`md`/`lg` scale, not a geometric width/height pair. GPUI's
// counterparts keep the `gpui::` path they already have in GPUI's own docs and
// in every source file in this repository: `gpui::Size`, `gpui::FontWeight`,
// `gpui::TextAlign`, `gpui::Menu`, `gpui::MenuItem`, `gpui::Surface`,
// `gpui::ColorSpace`, `gpui::Orientation`.
#[cfg(feature = "components")]
pub use ::herogpui_components::{ColorSpace, FontWeight, Menu, MenuItem, Surface, TextAlign};
/// HeroUI v3's shared vocabularies and OKLCH colour math. No GPUI state.
#[cfg(feature = "core")]
pub use ::herogpui_core as core;
// The v3 vocabulary at the root. `Size` and `Orientation` are two of the eight
// shadowed names above and are listed here rather than beside the other six
// because they live in `herogpui-core`, so they reach the root with the `core`
// feature and without any of the components.
#[cfg(feature = "core")]
pub use ::herogpui_core::{
    Backdrop, ChipVariant, Color, CurrencySign, FieldVariant, NumberFormat, NumberStyle,
    Orientation, Placement, Prominence, SelectionBehavior, SelectionMode, Size, SizeXl,
    ToggleVariant, UnitDisplay, Variant,
};
/// The semantic and layout token layer. [`ThemeProvider`] is a GPUI global;
/// read it through [`ActiveTheme`].
#[cfg(feature = "theme")]
pub use ::herogpui_theme as theme;
// `cx.colors()` is a trait method, so `ActiveTheme` has to be in scope for the
// root glob to be usable at all; the rest is what an application calls to
// install or switch a theme.
#[cfg(feature = "theme")]
pub use ::herogpui_theme::{
    follow_system_appearance, set_reduce_motion, set_theme, set_unknown_recipe_diagnostic_handler,
    stop_following_system_appearance, toggle_light_dark, toggle_reduce_motion, use_theme,
    with_unknown_recipe_diagnostic_handler, ActiveTheme, Appearance, BadgeStyle, ButtonStyle,
    CheckboxStyle, ChipStyle, ComponentColor, ComponentColorToken, ComponentTheme, ComponentThemes,
    MenuStyle, ModalStyle, PopoverStyle, RadioStyle, SelectStyle, SheetStyle, SliderStyle,
    SwitchStyle, TableStyle, TabsStyle, TextAreaStyle, TextFieldStyle, Theme, ThemeProvider,
    ToastStyle, ToggleButtonStyle, TooltipStyle, UnknownRecipeDiagnostic,
    UnknownRecipeDiagnosticHandler,
};
#[cfg(feature = "serde")]
pub use ::herogpui_theme::{
    load_themes_dir, presets, register_theme_json, BadgeStyleDocument, ButtonStyleDocument,
    CheckboxStyleDocument, ChipStyleDocument, ComponentColorValue, ComponentThemeDocument,
    ComponentThemesDocument, MenuStyleDocument, ModalStyleDocument, PopoverStyleDocument,
    RadioStyleDocument, SelectStyleDocument, SheetStyleDocument, SliderStyleDocument,
    SwitchStyleDocument, TableStyleDocument, TabsStyleDocument, TextAreaStyleDocument,
    TextFieldStyleDocument, ThemeDocument, ThemeDocumentError, ThemeLoadError, ThemeSerializeError,
    ToastStyleDocument, ToggleButtonStyleDocument, TooltipStyleDocument, THEME_SCHEMA,
};
#[cfg(feature = "watch")]
pub use ::herogpui_theme::{watch_themes_dir, ThemeReload, ThemeWatcher, THEME_WATCH_INTERVAL};

/// GPUI's web platform entry points, on `wasm32` only.
///
/// `gpui_platform` grows these items under `cfg(target_family = "wasm")` and
/// pulls in GPUI's web backend itself, so this module is a rename rather than
/// a dependency of its own — it is inert on every native target, and it does
/// not depend on the in-progress `herogpui-web` browser entry crate.
///
/// The multi-threaded platform — `application_with_web_backend`'s web workers
/// over shared wasm memory — is compiled only with the `multithreaded`
/// feature, which needs a nightly toolchain and a cross-origin-isolated page;
/// `herogpui-web` starts `single_threaded_web()` regardless.
#[cfg(target_family = "wasm")]
pub mod web {
    pub use ::gpui_platform::{
        application_with_web_backend, single_threaded_web, web_init, WebBackendPreference,
    };
}

/// Defines unit-struct actions and registers them with GPUI.
///
/// Simple actions need only HeroGPUI, including when selectively imported.
/// Explicit GPUI `#[action(...)]` attributes delegate to GPUI's own derive
/// and therefore require a direct `gpui = "=0.3.0"` dependency.
///
/// ```
/// use herogpui::actions;
///
/// actions!(editor, [Save, Quit]);
///
/// # fn main() {
/// use herogpui::Action as _;
/// assert_eq!(Save.name(), "editor::Save");
/// # }
/// ```
#[macro_export]
macro_rules! actions {
    ($namespace:path, [ $( $(#[$($attr:tt)*])* $name:ident),* $(,)? ]) => {
        $($crate::actions!(@item [$namespace] $name [] [] [] $(#[$($attr)*])*);)*
    };
    ([ $( $(#[$($attr:tt)*])* $name:ident),* $(,)? ]) => {
        $($crate::actions!(@item [] $name [] [] [] $(#[$($attr)*])*);)*
    };
    // Keep GPUI's full attribute grammar for explicit derive options.
    (@item [$($ns:path)?] $name:ident [$($attrs:tt)*] $docs:tt $cfg:tt
        #[action($($args:tt)*)] $($rest:tt)*) => {
        $crate::gpui::actions!($($ns,)? [
            $($attrs)* #[action($($args)*)] $($rest)* $name
        ]);
    };
    (@item $ns:tt $name:ident [$($attrs:tt)*] [$($docs:tt)*] $cfg:tt
        #[doc = $line:expr] $($rest:tt)*) => {
        $crate::actions!(@item $ns $name [$($attrs)* #[doc = $line]]
            [$($docs)* $line, "\n",] $cfg $($rest)*);
    };
    (@item $ns:tt $name:ident [$($attrs:tt)*] $docs:tt [$($cfg:tt)*]
        #[cfg($($cond:tt)*)] $($rest:tt)*) => {
        $crate::actions!(@item $ns $name [$($attrs)* #[cfg($($cond)*)]]
            $docs [$($cfg)* #[cfg($($cond)*)]] $($rest)*);
    };
    (@item $ns:tt $name:ident [$($attrs:tt)*] $docs:tt [$($cfg:tt)*]
        #[cfg_attr($pred:meta, cfg($($cond:tt)*) $(,)?)] $($rest:tt)*) => {
        $crate::actions!(@item $ns $name [$($attrs)* #[cfg_attr($pred, cfg($($cond)*))]]
            $docs [$($cfg)* #[cfg_attr($pred, cfg($($cond)*))]] $($rest)*);
    };
    (@item $ns:tt $name:ident [$($attrs:tt)*] $docs:tt $cfg:tt
        #[$other:meta] $($rest:tt)*) => {
        $crate::actions!(@item $ns $name [$($attrs)* #[$other]] $docs $cfg $($rest)*);
    };
    (@item [$($ns:path)?] $name:ident [$($attrs:tt)*] [$($docs:tt)*] [$($cfg:tt)*]) => {
        #[derive(::std::clone::Clone, ::std::cmp::PartialEq, ::std::default::Default, ::std::fmt::Debug)]
        $($attrs)*
        pub struct $name;

        // GPUI 0.3.0's Action derive hardcodes ::gpui in both the impl and
        // the registration. Resolve every such path through this facade.
        $($cfg)*
        const _: () = {
            impl $crate::gpui::Action for $name {
                fn name(&self) -> &'static str {
                    <Self as $crate::gpui::Action>::name_for_type()
                }
                fn name_for_type() -> &'static str {
                    concat!($(stringify!($ns), "::",)? stringify!($name))
                }
                fn partial_eq(&self, other: &dyn $crate::gpui::Action) -> bool {
                    other.as_any().is::<Self>()
                }
                fn boxed_clone(&self) -> ::std::boxed::Box<dyn $crate::gpui::Action> {
                    ::std::boxed::Box::new(Self)
                }
                fn build(_: $crate::gpui::private::serde_json::Value)
                    -> $crate::gpui::Result<::std::boxed::Box<dyn $crate::gpui::Action>>
                {
                    ::std::result::Result::Ok(::std::boxed::Box::new(Self))
                }
                fn documentation() -> ::std::option::Option<&'static str> {
                    let text = concat!($($docs)*).trim();
                    (!text.is_empty()).then_some(text)
                }
            }
            $crate::gpui::private::inventory::submit! {
                $crate::gpui::MacroActionBuilder($crate::__unit_action_data::<$name>)
            }
        };
    };
}

/// Registration bridge for the pinned GPUI action inventory.
#[doc(hidden)]
pub fn __unit_action_data<A: Action>() -> MacroActionData {
    MacroActionData {
        name: A::name_for_type(),
        type_id: ::std::any::TypeId::of::<A>(),
        build: A::build,
        json_schema: A::action_json_schema,
        deprecated_aliases: A::deprecated_aliases(),
        deprecation_message: A::deprecation_message(),
        documentation: A::documentation(),
    }
}

/// Initializes every enabled layer. Call it once, inside
/// [`application`]`().run(..)`, before opening a window.
///
/// With the `theme` feature — which `components`, and therefore the default
/// feature set, turns on — this registers the light and dark themes as a GPUI
/// global, exactly as [`theme::ThemeProvider::init`] does. Use
/// [`theme::ThemeProvider::init_with`] instead of this function to start from a
/// custom [`theme::Theme`]. Without `theme` there is nothing to initialize and
/// this is a no-op, so an application can call it unconditionally.
///
/// The embedded icons are registered separately, on the `Application` rather
/// than the `App`: `application().with_assets(HeroGpuiAssets)`.
#[cfg_attr(not(feature = "theme"), expect(unused_variables))]
pub fn init(cx: &mut App) {
    #[cfg(feature = "theme")]
    ::herogpui_theme::ThemeProvider::init(cx);
}

/// Headless UI test helpers for downstream applications: open a themed
/// test window, find elements by debug selector, click, press and type.
#[cfg(feature = "test-support")]
pub mod test;

/// Convenience prelude re-exporting the most-used items.
///
/// This is the narrow import: GPUI's own prelude (its traits, `div`, and the
/// styling methods) plus HeroGPUI's components and vocabulary — but not the
/// whole of GPUI, so nothing here is ambiguous with anything else here.
pub mod prelude {
    pub use gpui::prelude::*;
    #[cfg(feature = "components")]
    pub use herogpui_components::*;
    #[cfg(feature = "core")]
    pub use herogpui_core::{
        Backdrop, ChipVariant, Color, CurrencySign, FieldVariant, NumberFormat, NumberStyle,
        Orientation, Placement, Prominence, SelectionBehavior, SelectionMode, Size, SizeXl,
        ToggleVariant, UnitDisplay, Variant,
    };
    #[cfg(feature = "theme")]
    pub use herogpui_theme::{
        follow_system_appearance, set_reduce_motion, set_theme,
        set_unknown_recipe_diagnostic_handler, stop_following_system_appearance, toggle_light_dark,
        toggle_reduce_motion, use_theme, with_unknown_recipe_diagnostic_handler, ActiveTheme,
        Appearance, BadgeStyle, ButtonStyle, CheckboxStyle, ChipStyle, ComponentColor,
        ComponentColorToken, ComponentTheme, ComponentThemes, MenuStyle, ModalStyle, PopoverStyle,
        RadioStyle, SelectStyle, SheetStyle, SliderStyle, SwitchStyle, TableStyle, TabsStyle,
        TextAreaStyle, TextFieldStyle, Theme, ThemeProvider, ToastStyle, ToggleButtonStyle,
        TooltipStyle, UnknownRecipeDiagnostic, UnknownRecipeDiagnosticHandler,
    };
}

/// Compile gate for the public API reference. `llms.txt` is the text LLM
/// agents read to write HeroGPUI code, and nothing else builds its ```rust
/// fences; including it here turns each fence into a doctest, so `cargo test
/// --doc -p herogpui` fails when an example stops matching the real API.
/// `.shots/llms_audit.py` checks the inline `Type::method` references.
/// Doctest-only, so no normal build reads the file (a packaged crate has none).
#[cfg(all(doctest, feature = "components"))]
#[doc = include_str!("../../../llms.txt")]
struct LlmsTxtSnippets;
