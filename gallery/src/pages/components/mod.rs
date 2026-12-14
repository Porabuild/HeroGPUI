//! Component gallery pages — one page per HeroUI v3 component.
//!
//! `redundant_clone` reads this file wrongly. Every page is one doc-page macro
//! invocation, and the lint analyses the expanded body:
//! it sees a collection cloned into one example and reports the clone as
//! needless without accounting for the later example that moves the original.
//! Removing the ten it flags does not compile -- `items` feeds ListBox's
//! single-selection example and then its multi-selection one, `options` feeds
//! three RadioGroup examples in a row, and so on. The lint is allowed here for
//! that reason and nowhere else; a genuinely redundant clone in a component
//! crate still fails the gate.
#![allow(clippy::redundant_clone)]

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use gpui::{prelude::*, px, AnyElement, Context, SharedString};
use herogpui_components as h;
use herogpui_core::{Color, FieldVariant, Orientation, SelectionMode, Size, SizeXl, Variant};
use herogpui_theme::ActiveTheme;

use crate::app::Gallery;
use crate::pages::{muted_para, para};

thread_local! {
    /// The Form "Server Errors" demo's current `validationErrors` record.
    ///
    /// Held outside the page function on purpose: the page rebuilds its
    /// elements every frame, and the record's *identity* is the contract the
    /// demo exists to show. A record minted per frame would re-arm both
    /// fields on every keystroke; this one is cloned per frame — clones keep
    /// the record's revision — and replaced only by the demo's New response
    /// button, which is a genuinely new response.
    pub(super) static FORM_SERVER_RECORD: RefCell<Option<h::ValidationErrors>> = const { RefCell::new(None) };
}

impl Gallery {
    pub(crate) fn reset_shared_demo_state(cx: &mut gpui::App) {
        FORM_SERVER_RECORD.with(|record| *record.borrow_mut() = None);
        h::clear_toasts(cx);
        h::pause_toasts(false, cx);
        crate::app::reset_toast_closed(cx);
    }
}

macro_rules! component_doc_section {
    (($heading:expr, $body:expr $(,)?)) => {
        ($heading, None, $body, stringify!($body))
    };
    (($heading:expr, $description:literal, $body:expr $(,)?)) => {
        ($heading, Some($description), $body, stringify!($body))
    };
}

pub(super) fn preview_wrapper(body: impl IntoElement, cx: &gpui::App) -> AnyElement {
    let dot = cx.colors().muted.alpha(0.22);
    let stage = cx.colors().background;
    gpui::div()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .size_full()
        .bg(stage)
        .when(
            cx.try_global::<crate::control::PlainStage>().is_none(),
            |stage| stage.child(crate::pages::stage_dot_grid(dot)),
        )
        .child(body)
        .into_any_element()
}

// Inspect headings without constructing the examples or their demo state.
macro_rules! component_heading {
    (($heading:expr, $($rest:tt)*)) => {
        $heading
    };
}

macro_rules! component_preview_section {
    (($heading:expr, $body:expr $(,)?), $cx:expr) => {
        if crate::control::include_section($heading, $cx) {
            return preview_wrapper($body, $cx);
        }
    };
    (($heading:expr, $description:literal, $body:expr $(,)?), $cx:expr) => {
        if crate::control::include_section($heading, $cx) {
            return preview_wrapper($body, $cx);
        }
    };
}

macro_rules! component_preview_specimen_section {
    (($heading:expr, $body:expr $(,)?), $cx:expr) => {
        if crate::control::include_section($heading, $cx) {
            let body = $body;
            if crate::control::specimen_matched($cx) {
                return preview_wrapper(body, $cx);
            }
        }
    };
    (($heading:expr, $description:literal, $body:expr $(,)?), $cx:expr) => {
        if crate::control::include_section($heading, $cx) {
            let body = $body;
            if crate::control::specimen_matched($cx) {
                return preview_wrapper(body, $cx);
            }
        }
    };
}

macro_rules! component_doc_page {
    (
        $title:expr,
        $description:expr,
        $import_line:expr,
        vec![$($section:tt),* $(,)?],
        $cx:expr $(,)?
    ) => {
        if crate::control::preview_only($cx) {
            if crate::control::has_specimen($cx) {
                $(component_preview_specimen_section!($section, $cx);)*
            } else {
                let exact = crate::control::exact_preview_heading(
                    &[$(component_heading!($section)),*], $cx,
                );
                $(
                    if exact.is_none_or(|name| name == component_heading!($section)) {
                        component_preview_section!($section, $cx);
                    }
                )*
            }
            gpui::div().into_any_element()
        } else {
            crate::pages::component_doc_page(
                $title,
                $description,
                $import_line,
                vec![$(component_doc_section!($section)),*],
                $cx,
            )
        }
    };
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

/// Typical HeroUI demo field width (`w-[256px]` / `w-64` / `max-w-xs`).
///
/// Fields in this port `max_w(320)` but hug their placeholder or value unless
/// a parent gives them a definite width. Gallery examples that are not the
/// dedicated `full_width` specimen sit in this column so they read as a form
/// control rather than a collapsed chip.
pub(super) const DEMO_FIELD_W: f32 = 256.;

/// v3's Alert "Usage" copy, held apart from the demo so the literal keeps its
/// single spaces: rustfmt joins a `\` line continuation without dropping the
/// indentation that followed it.
pub(super) const ALERT_USAGE_DESCRIPTION: &str = concat!(
    "Check out our latest updates including dark mode support ",
    "and improved accessibility features.",
);

/// v3's Card "Usage" copy. See [`ALERT_USAGE_DESCRIPTION`].
pub(super) const CARD_USAGE_DESCRIPTION: &str = concat!(
    "Visit the Acme Creator Hub to sign up today and start earning ",
    "credits from your fans and followers.",
);

pub(super) fn row(children: Vec<AnyElement>) -> AnyElement {
    gpui::div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .children(children)
        .into_any_element()
}

/// Wrapping specimen row.
pub(super) fn spec_row(children: Vec<AnyElement>) -> AnyElement {
    gpui::div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .children(children)
        .into_any_element()
}

/// Stacked example components, left-aligned as one centered group.
///
/// The column hugs its content -- the widest child sets its width -- so the
/// preview frame centers the whole group, and `items_start` lines every
/// narrower child up with that widest one instead of centring each on its own
/// axis ('Accept the terms' and 'Subscribe to updates' share a left edge).
/// Components hug their content in a demo; full_width examples opt back in
/// explicitly. Field examples that need a definite width use field_col /
/// demo_field instead of stretching this helper.
pub(super) fn col(children: Vec<AnyElement>) -> AnyElement {
    gpui::div()
        .flex()
        .flex_col()
        .items_start()
        .justify_center()
        .gap(px(12.))
        .children(children)
        .into_any_element()
}

/// Column whose children fill the preview's width.
///
/// Overlay demos need it. A modal, alert dialog or drawer panel is
/// `absolute inset-0` inside its frame, and [`col`] aligns its children to the
/// start, so a frame holding only a trigger hugs that trigger and the panel
/// fills a sliver of it -- the dialog came out about 30px wide with its heading
/// broken one character per line.
pub(super) fn stretch_col(children: Vec<AnyElement>) -> AnyElement {
    gpui::div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(12.))
        .children(children)
        .into_any_element()
}

/// Column that stretches its children across v3's `w-full max-w-xl` example
/// frame. A `w-full` component -- Alert, Toast, Skeleton -- resolves its width
/// against its container, so a hug-content column like [`col`] leaves it at its
/// content width and the example demonstrates the opposite of the rule.
pub(super) fn wide_col(children: Vec<AnyElement>) -> AnyElement {
    gpui::div()
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(576.))
        .gap(px(16.))
        .children(children)
        .into_any_element()
}

/// Column that stretches children to [`DEMO_FIELD_W`]. Use for Input, Select,
/// ComboBox, Autocomplete, TextArea, SearchField, Date/Time and similar
/// specimens — not for `full_width` examples, which must fill the frame.
pub(super) fn field_col(children: Vec<AnyElement>) -> AnyElement {
    gpui::div()
        .flex()
        .flex_col()
        .w(px(DEMO_FIELD_W))
        .gap(px(12.))
        .children(children)
        .into_any_element()
}

/// One control that should occupy the demo field width inside a mixed column
/// (a field beside a `para`, a spinner, or a toggle).
pub(super) fn demo_field(el: impl IntoElement) -> AnyElement {
    gpui::div()
        .w(px(DEMO_FIELD_W))
        .flex()
        .flex_col()
        .child(el)
        .into_any_element()
}

pub(super) fn fixed_demo(width: f32, el: impl IntoElement) -> AnyElement {
    gpui::div().w(px(width)).child(el).into_any_element()
}

/// A labelled specimen — the caption HeroUI puts under each variant.
pub(super) fn spec(label: &str, el: impl IntoElement, cx: &gpui::App) -> AnyElement {
    let muted = cx.colors().muted;
    gpui::div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .child(el)
        .child(
            gpui::div()
                .text_size(px(11.))
                .text_color(muted)
                .child(label.to_owned()),
        )
        .into_any_element()
}

/// Regular 16/24 Inter paragraphs. At 2x the pinned macOS and WASM
/// line boxes place the baseline one physical pixel below the CSS text.
/// Offset the text block without changing its flow or the scroll viewport.
#[derive(gpui::IntoElement)]
struct BodyCopy(gpui::Div);

impl RenderOnce for BodyCopy {
    fn render(self, window: &mut gpui::Window, _cx: &mut gpui::App) -> impl IntoElement {
        self.0
            .font_family(crate::app::BODY_FONT)
            .text_size(px(16.))
            .line_height(px(24.))
            .when(
                cfg!(any(target_os = "macos", target_arch = "wasm32"))
                    && (window.scale_factor() - 2.).abs() < f32::EPSILON,
                |el| el.relative().top(px(-0.5)),
            )
    }
}

/// Keeps one gallery example addressable without adding a driver-only prop to
/// the public component. An unmatched key contributes an empty body, allowing
/// the preview macro to continue looking in later sections.
pub(super) fn specimen_body(key: &str, body: AnyElement, cx: &gpui::App) -> AnyElement {
    if crate::control::specimen_wanted(key, cx) {
        body
    } else {
        gpui::div().into_any_element()
    }
}

/// Collects an iterator of elements into a `Vec<AnyElement>`.
pub(super) trait IntoVecEls {
    fn els(self) -> Vec<AnyElement>;
}

impl<I> IntoVecEls for I
where
    I: IntoIterator,
    I::Item: IntoElement,
{
    fn els(self) -> Vec<AnyElement> {
        self.into_iter()
            .map(IntoElement::into_any_element)
            .collect()
    }
}

pub(super) fn el_id(s: String) -> gpui::ElementId {
    gpui::ElementId::Name(s.into())
}

/// The nth of the thousand users v3's virtualization examples list, as
/// `(name, email)`. Same two twenty-name lists, so the rows read the same.
pub(super) fn virtual_user(i: usize) -> (String, String) {
    pub(super) const FIRST: [&str; 20] = [
        "Emma",
        "Liam",
        "Olivia",
        "Noah",
        "Ava",
        "James",
        "Sophia",
        "Oliver",
        "Isabella",
        "Lucas",
        "Mia",
        "Ethan",
        "Charlotte",
        "Mason",
        "Amelia",
        "Logan",
        "Harper",
        "Alexander",
        "Ella",
        "Benjamin",
    ];
    pub(super) const LAST: [&str; 20] = [
        "Smith",
        "Johnson",
        "Williams",
        "Brown",
        "Jones",
        "Garcia",
        "Miller",
        "Davis",
        "Rodriguez",
        "Martinez",
        "Anderson",
        "Taylor",
        "Thomas",
        "Jackson",
        "White",
        "Harris",
        "Clark",
        "Lewis",
        "Robinson",
        "Walker",
    ];
    let first = FIRST[i % FIRST.len()];
    let last = LAST[(i / FIRST.len()) % LAST.len()];
    (
        format!("{first} {last}"),
        format!("{}.{}@acme.com", first.to_lowercase(), last.to_lowercase()),
    )
}

/// The same thousand names as keyed picker items: the key is the stable
/// `user-N` id, the label the visible name.
pub(super) fn virtual_picker_items() -> Vec<h::PickerItem> {
    (0..1000)
        .map(|i| h::PickerItem::new(format!("user-{i}"), virtual_user(i).0))
        .collect()
}

/// `languages()` as keyed items, for the Autocomplete and ComboBox demos: the
/// slug is the stable key the selection, `disabledKeys` and the form value
/// address, the display name the label the filtering, input text and
/// rendering use.
pub(super) fn language_items() -> Vec<h::PickerItem> {
    languages()
        .into_iter()
        .map(|label| h::PickerItem::new(label.to_lowercase(), label))
        .collect()
}

/// v3's US-state list, shared by the Select, ComboBox and Autocomplete
/// "Usage" demos.
pub(super) fn state_items() -> Vec<h::PickerItem> {
    [
        ("florida", "Florida"),
        ("delaware", "Delaware"),
        ("california", "California"),
        ("texas", "Texas"),
        ("new-york", "New York"),
        ("washington", "Washington"),
    ]
    .into_iter()
    .map(|(key, label)| h::PickerItem::new(key, label))
    .collect()
}

/// v3's ComboBox "Usage" animal list.
pub(super) fn animal_items() -> Vec<h::PickerItem> {
    [
        ("aardvark", "Aardvark"),
        ("cat", "Cat"),
        ("dog", "Dog"),
        ("kangaroo", "Kangaroo"),
        ("panda", "Panda"),
        ("snake", "Snake"),
    ]
    .into_iter()
    .map(|(key, label)| h::PickerItem::new(key, label))
    .collect()
}

/// Named colours, for the `Select::item_leading` demo: a colour-picking select
/// is the case v3 composes a swatch per row for.
pub(super) fn swatch_picker_items() -> Vec<h::PickerItem> {
    [
        ("rose", "Rose"),
        ("amber", "Amber"),
        ("teal", "Teal"),
        ("violet", "Violet"),
    ]
    .into_iter()
    .map(|(key, label)| h::PickerItem::new(key, label))
    .collect()
}

/// The swatch each [`swatch_picker_items`] key paints.
pub(super) fn swatch_colour(key: &str) -> gpui::Hsla {
    match key {
        "rose" => herogpui_core::oklch(0.65, 0.2, 15.),
        "amber" => herogpui_core::oklch(0.8, 0.16, 75.),
        "teal" => herogpui_core::oklch(0.7, 0.12, 190.),
        _ => herogpui_core::oklch(0.6, 0.2, 295.),
    }
}

/// A two-line-capable layout label, for the `Select::padding_y` demo.
pub(super) fn layout_picker_items() -> Vec<h::PickerItem> {
    [
        ("side", "Side by side with the preview pane"),
        ("stack", "Stacked above the preview pane"),
    ]
    .into_iter()
    .map(|(key, label)| h::PickerItem::new(key, label))
    .collect()
}

/// A thousand list rows, for the virtualization demos.
pub(super) fn virtual_users() -> Vec<h::ListBoxItem> {
    (0..1000)
        .map(|i| {
            let (name, email) = virtual_user(i);
            h::ListBoxItem::new(format!("user-{i}"), name).description(email)
        })
        .collect()
}

/// The same thousand users, but every third row carries a description and a
/// section header lands every hundred -- rows of three different heights, which
/// is what `estimated_row_height` virtualizes.
pub(super) fn virtual_users_described() -> Vec<h::ListBoxItem> {
    let mut items = Vec::with_capacity(1010);
    for i in 0..1000 {
        if i % 100 == 0 {
            items.push(h::ListBoxItem::section(format!("Batch {}", i / 100 + 1)));
        }
        let (name, email) = virtual_user(i);
        let item = h::ListBoxItem::new(format!("user-{i}"), name);
        items.push(if i % 3 == 0 {
            item.description(email)
        } else {
            item
        });
    }
    items
}

/// The `ToastViewport` mount every application needs once.
pub(super) const TOAST_SETUP: &str = r#"// Once, in the shell: a viewport beside the page content.
let page = div().child("Page content");
let shell = div()
    .child(page)
    .child(
        ToastViewport::new()
            .placement(ToastPlacement::BottomEnd)
            .max_visible_toasts(2),
    );

// Anywhere, afterwards:
Toast::new("Saved")
    .description("Your changes are live.")
    .variant(Color::Success)
    .closable(true)
    .push(Some(Duration::from_secs(4)), cx);"#;

#[cfg(test)]
pub(crate) fn toast_setup_block() -> &'static str {
    TOAST_SETUP
}

pub(super) fn set_popover_open(
    usage: &mut bool,
    flags: &mut HashMap<&'static str, bool>,
    key: &'static str,
    open: bool,
) {
    if key == "po-usage" {
        *usage = open;
    } else {
        flags.insert(key, open);
    }
}

/// Shared status line for the caller-controlled overlays.
pub(super) fn overlay_status(key: &'static str, open: bool, cx: &gpui::App) -> impl IntoElement {
    gpui::div()
        .flex()
        .items_center()
        .gap(px(3.))
        .text_size(px(12.))
        .line_height(px(16.))
        .child(
            h::a11y::static_text(el_id(format!("{key}-status")), "Status:", cx)
                .text_color(cx.colors().muted),
        )
        .child(
            h::a11y::static_text(
                el_id(format!("{key}-value")),
                if open { "open" } else { "closed" },
                cx,
            )
            .font_family(crate::app::MONO_FONT)
            .font_weight(gpui::FontWeight::MEDIUM),
        )
}

/// Backdrop and placement examples share a wrapping trigger strip.
fn overlay_row(children: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    gpui::div()
        .flex()
        .flex_wrap()
        .max_w_full()
        .gap(px(16.))
        .children(children)
        .into_any_element()
}

/// One overlay demo: the trigger, and the panel it opens.
///
/// Every caller's panel is a window overlay — Modal, Drawer and AlertDialog
/// anchor to the viewport and defer, so the panel is not `absolute inset-0`
/// inside this frame and the frame needs no height reservation: an open
/// panel never reflows the page. Each demo owns its own open flag -- v3's
/// pages show one variant per example, so a shared flag would open all of
/// them at once.
pub(super) fn overlay_demo(
    key: &'static str,
    label: &str,
    panel: AnyElement,
    cx: &mut Context<'_, Gallery>,
) -> AnyElement {
    overlay_frame(key, label, panel, true, cx)
}

fn overlay_frame(
    key: &'static str,
    label: &str,
    panel: AnyElement,
    stretch: bool,
    cx: &mut Context<'_, Gallery>,
) -> AnyElement {
    if !crate::control::specimen_wanted(key, cx) {
        return gpui::div().into_any_element();
    }
    gpui::div()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .when(stretch, |frame| frame.w_full())
        .child(
            h::Button::new(el_id(format!("{key}-open")))
                .label(label.to_owned())
                .variant(Variant::Secondary)
                .on_press(cx.listener(move |this, _, _, cx| {
                    this.set_demo_flag(key, true);
                    cx.notify();
                })),
        )
        .child(panel)
        .into_any_element()
}

/// The demo palette used by the color pages.
pub(super) fn palette() -> Vec<h::PickerColor> {
    [
        "#0085F5", "#17C964", "#F5A524", "#F31260", "#7828C8", "#0E8AAA", "#71717A", "#18181B",
    ]
    .into_iter()
    .filter_map(h::PickerColor::from_hex)
    .collect()
}

mod buttons;
mod collections;
mod colors;
mod controls;
mod data_display;
mod date_and_time;
mod feedback;
mod forms;
mod layout;
mod media;
mod navigation;
mod overlays;
mod pickers;
mod sheet;
mod typography;
mod utilities;

// ---------------------------------------------------------------------------
// small shared bits
// ---------------------------------------------------------------------------

/// gpui svgs never inherit `text_color`, so demo icons set it explicitly.
pub(super) fn icon(path: &'static str, cx: &gpui::App) -> AnyElement {
    gpui::svg()
        .size(px(16.))
        .path(path)
        .text_color(cx.colors().foreground)
        .into_any_element()
}

/// One stable custom image source for the Avatar "Custom Image Component"
/// demo: the loader `Arc` is built once, so the avatar's per-source keyed
/// state and its `on_load` keep their identity across frames.
pub(super) fn sample_avatar_source() -> gpui::ImageSource {
    type AvatarLoader = std::sync::Arc<
        dyn Fn(
                &mut gpui::Window,
                &mut gpui::App,
            )
                -> Option<Result<std::sync::Arc<gpui::RenderImage>, gpui::ImageCacheError>>
            + Send
            + Sync,
    >;
    static LOADER: std::sync::OnceLock<AvatarLoader> = std::sync::OnceLock::new();
    let loader: &AvatarLoader = LOADER.get_or_init(|| {
        let image = std::sync::Arc::new(gpui::Image::from_bytes(
            gpui::ImageFormat::Png,
            include_bytes!("../../../assets/herogpui/sample.png").to_vec(),
        ));
        std::sync::Arc::new(move |window: &mut gpui::Window, cx: &mut gpui::App| {
            image.clone().use_render_image(window, cx).map(Ok)
        })
    });
    gpui::ImageSource::Custom(loader.clone())
}

/// A neutral block used as the child of badge demos.
/// The anchor every v3 Badge example uses: an `Avatar` with initials behind
/// the badge. Upstream loads three CDN portraits and falls back to
/// `JD`/`AB`/`CD`; the gallery makes no network calls, so the fallback shows.
pub(super) fn avatar_box(id: impl Into<gpui::ElementId>, name: &'static str) -> AnyElement {
    h::Avatar::new(id).name(name).into_any_element()
}

pub(super) fn languages() -> Vec<SharedString> {
    vec![
        "Rust".into(),
        "TypeScript".into(),
        "Python".into(),
        "Go".into(),
        "Swift".into(),
        "Kotlin".into(),
    ]
}

pub(super) fn title_case(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod example_quality {
    use super::*;

    const SRC: &str = concat!(
        include_str!("mod.rs"),
        include_str!("buttons.rs"),
        include_str!("collections.rs"),
        include_str!("colors.rs"),
        include_str!("controls.rs"),
        include_str!("data_display.rs"),
        include_str!("date_and_time.rs"),
        include_str!("feedback.rs"),
        include_str!("forms.rs"),
        include_str!("layout.rs"),
        include_str!("media.rs"),
        include_str!("navigation.rs"),
        include_str!("overlays.rs"),
        include_str!("pickers.rs"),
        include_str!("typography.rs"),
        include_str!("utilities.rs"),
    );

    fn page_fn<'a>(src: &'a str, name: &str) -> &'a str {
        let needle = format!("    pub fn page_{name}(");
        let start = src
            .find(&needle)
            .unwrap_or_else(|| panic!("missing page_{name}"));
        let rest = &src[start..];
        let next = rest
            .get(needle.len()..)
            .and_then(|rest| rest.find("\n    pub fn page_"))
            .map_or(rest.len(), |i| needle.len() + i);
        &rest[..next]
    }

    fn section_entries(src: &str) -> Vec<(String, usize)> {
        let lines: Vec<&str> = src.split_inclusive('\n').collect();
        let mut entries = Vec::new();
        let mut offset = 0;
        for (index, raw_line) in lines.iter().enumerate() {
            let line = raw_line.trim_end_matches(['\n', '\r']);
            let title = if line.starts_with("                (\"") {
                line.get(18..)
                    .and_then(|rest| rest.find('\"').map(|end| rest[..end].to_owned()))
            } else if line == "                (" {
                lines.get(index + 1).and_then(|next| {
                    let next = next.trim_end_matches(['\n', '\r']);
                    next.strip_prefix("                    \"")
                        .and_then(|rest| rest.find('\"').map(|end| rest[..end].to_owned()))
                })
            } else {
                None
            };
            if let Some(title) = title {
                entries.push((title, offset));
            }
            offset += raw_line.len();
        }
        entries
    }

    fn section_titles(src: &str) -> Vec<String> {
        section_entries(src)
            .into_iter()
            .map(|(title, _)| title)
            .collect()
    }

    fn section_body<'a>(src: &'a str, title: &str) -> &'a str {
        let entries = section_entries(src);
        let (index, (_, start)) = entries
            .iter()
            .enumerate()
            .find(|(_, (entry, _))| entry.eq_ignore_ascii_case(title))
            .unwrap_or_else(|| panic!("missing section {title}"));
        let end = entries
            .get(index + 1)
            .map_or(src.len(), |(_, offset)| *offset);
        &src[*start..end]
    }

    #[test]
    fn demo_field_width_matches_heroui_w256() {
        assert!((DEMO_FIELD_W - 256.0).abs() < f32::EPSILON);
    }

    #[test]
    fn primary_examples_lead_with_usage() {
        for name in [
            "select",
            "autocomplete",
            "combo_box",
            "slider",
            "date_field",
            "alert_dialog",
            "dropdown",
            "popover",
        ] {
            let page = page_fn(SRC, name);
            assert_eq!(
                section_titles(page).first().map(String::as_str),
                Some("Usage"),
                "page_{name} should open with Usage"
            );
        }
    }

    #[test]
    fn disclosure_render_function_uses_live_component_state() {
        let page = page_fn(SRC, "disclosure");
        let usage = section_body(page, "Usage");
        assert!(usage.contains(".max_w(px(448.))"));
        assert!(usage.contains(".sx(|el| el.w_full().min_w(px(0.)).text_center())"));
        assert_eq!(
            &section_titles(page)[..3],
            &["Usage", "Controlled", "Render Function"]
        );
        let render = section_body(page, "Render Function");
        assert!(render.contains("let render_expanded = self.demo_flag("));
        assert!(render.contains(".is_expanded(render_expanded)"));
        assert!(render.contains(".content(|state|"));
        assert!(render.contains("state.is_expanded"));
        assert!(render.contains("state.is_disabled"));
        assert!(render.contains(".on_expanded_change("));
    }

    #[test]
    fn close_button_follows_pinned_examples_and_exposes_render_state() {
        let page = page_fn(SRC, "close_button");
        assert_eq!(
            &section_titles(page)[..3],
            &["Usage", "Interactive", "With Custom Icon"]
        );
        let custom_icon = section_body(page, "With Custom Icon");
        assert_eq!(custom_icon.matches(".icon(").count(), 1);

        let render = section_body(page, "Render Function");
        assert!(render.contains(".content(move |state|"));
        for field in [
            "state.is_hovered",
            "state.is_pressed",
            "state.is_focused",
            "state.is_disabled",
        ] {
            assert!(render.contains(field), "missing render state {field}");
        }
        assert!(!render.contains("para("));
    }

    #[test]
    fn hover_customisation_examples_enable_the_interaction_they_demonstrate() {
        let dropdown = section_body(page_fn(SRC, "dropdown"), "Row Hover");
        assert!(dropdown.contains("h::Dropdown::uncontrolled("));
        assert!(dropdown.contains(".row_hover_bg("));

        for (page, title, fill) in [
            ("tag_group", "Hover Colour", ".hover_bg("),
            ("table", "Row Hover", ".row_hover_bg("),
        ] {
            let body = section_body(page_fn(SRC, page), title);
            assert!(
                body.contains(".selection_mode(SelectionMode::Single)"),
                "{page} {title}: hover styling requires interactive rows"
            );
            assert!(body.contains(fill));
            assert!(
                !body.contains(".selected_keys("),
                "keep selection uncontrolled"
            );
        }
    }

    #[test]
    fn range_calendar_unavailable_dates_uses_explicit_pinned_ranges() {
        let page = page_fn(SRC, "range_calendar");
        let unavailable = section_body(page, "Unavailable Dates");
        for (title, start) in [
            ("Unavailable Dates", 6),
            ("Allows Non-Contiguous Ranges", 1),
        ] {
            let example = section_body(page, title);
            assert!(example.contains("h::days_from_civil(&date) - h::days_from_civil(&today)"));
            assert!(example.contains("matches!(offset, 2..=5 | 12..=13)"));
            assert!(example.contains(&format!("h::add_days(&today, {start})")));
            assert!(example.contains("h::add_days(&today, 9)"));
            assert_eq!(
                example.contains(".allows_non_contiguous_ranges(true)"),
                start == 1
            );
        }
        assert!(unavailable.contains(".first_day_of_week(h::Weekday::Mon)"));
        assert!(unavailable.contains("Some days are unavailable"));
        assert!(!unavailable.contains("weekday_index"));
    }

    #[test]
    fn calendar_examples_match_the_pinned_dates_and_anchor_limit() {
        let single = page_fn(SRC, "calendar");
        let range = page_fn(SRC, "range_calendar");
        assert!(section_body(single, "Default Value").contains("h::Date::new(2025, 2, 14)"));
        let default = section_body(range, "Default Value");
        assert!(default.contains("h::Date::new(2025, 2, 3)"));
        assert!(default.contains("h::Date::new(2025, 2, 12)"));
        assert!(default.contains(".first_day_of_week(h::Weekday::Mon)"));
        let anchor = section_body(range, "Anchor-Based Unavailable Dates");
        assert!(anchor.contains(".min_value(today)"));
        assert!(
            anchor.contains("(h::days_from_civil(&date) - h::days_from_civil(&start)).abs() > 7")
        );
        for page in [single, range] {
            assert!(section_body(page, "Week View").contains("VisibleDuration::Weeks(1)"));
            assert!(section_body(page, "Day View").contains("VisibleDuration::Days(5)"));
            for heading in ["Week View", "Day View"] {
                let view = section_body(page, heading);
                assert!(view.contains("duration_view("));
                assert!(view.contains(".visible_duration(duration)"));
                assert!(!view.contains("PageBehavior::Single"));
            }
            assert!(section_body(page, "Min and Max Dates")
                .contains("add_months(today.year, today.month, 3)"));
        }
    }

    #[test]
    fn calendar_first_day_example_demonstrates_the_regional_override() {
        let page = page_fn(SRC, "calendar");
        let first_day = section_body(page, "First day of week");
        assert!(first_day.contains(".first_day_of_week(h::Weekday::Mon)"));
    }

    #[test]
    fn gallery_sections_are_preserved_while_reordering() {
        for (name, count) in [
            ("select", 29),
            ("autocomplete", 23),
            ("combo_box", 31),
            ("slider", 22),
            ("date_field", 16),
            ("alert_dialog", 13),
            ("dropdown", 26),
            ("popover", 6),
            ("number_field", 18),
            ("text_area", 6),
            ("date_range_picker", 11),
            ("list_box", 20),
            ("tag_group", 17),
            ("meter", 6),
            ("progress_bar", 7),
        ] {
            assert_eq!(
                section_titles(page_fn(SRC, name)).len(),
                count,
                "page_{name} section count changed"
            );
        }
    }

    #[test]
    fn custom_control_examples_exercise_content_and_layout_hooks() {
        let select = section_body(page_fn(SRC, "select"), "Icon-only Options");
        assert!(select.contains(".item_content("));
        assert!(select.contains(".panel_gap("));
        assert!(select.contains(".panel_min_width("));
        let fit = section_body(page_fn(SRC, "select"), "Intrinsic Panel Width");
        assert!(fit.contains(".fit_panel_width(true)"));
        let tooltip = section_body(page_fn(SRC, "tooltip"), "Presenter Boundary");
        assert!(tooltip.contains(".presenter_mode(h::TooltipPresenterMode::SeparateWindow)"));
        assert!(tooltip.contains(".exclude_from_capture(true)"));
        let swatch = section_body(page_fn(SRC, "color_swatch_picker"), "Single-row Palette");
        assert!(swatch.contains(".sx("));
        assert!(swatch.contains(".flex_nowrap()"));
        assert!(swatch.contains(".gap("));
    }

    #[test]
    fn requested_specimen_dimensions_match_pinned_demos() {
        let number = section_body(page_fn(SRC, "number_field"), "Usage");
        assert!(number.contains("field_col("), "NumberField basic width");
        assert!(
            number.contains(".full_width(true)"),
            "NumberField fills max-w-64"
        );
        assert!(number.contains(".default_value(1024.)"), "NumberField seed");
        assert!(number.contains(".min_value(0.)"), "NumberField minimum");
        assert!(number.contains(".name(\"width\")"), "NumberField form name");

        let list_box = section_body(page_fn(SRC, "list_box"), "Usage");
        assert!(list_box.contains(".w(px(220.))"), "ListBox basic width");

        let text_area = section_body(page_fn(SRC, "text_area"), "Usage");
        let text_area_compact = text_area.split_whitespace().collect::<String>();
        assert!(
            text_area_compact.contains("fixed_demo(384."),
            "TextArea basic width"
        );
        assert!(
            text_area.contains(".full_width()"),
            "TextArea fills its width"
        );
        assert!(
            text_area_compact.contains(".height(px(128.))"),
            "TextArea basic height"
        );
        assert!(
            text_area.contains("placeholder(\"Share a quick project update...\")"),
            "TextArea basic placeholder"
        );

        let date_range = section_body(page_fn(SRC, "date_range_picker"), "Usage");
        assert!(
            date_range.contains(".w(px(320.))"),
            "DateRangePicker basic width"
        );

        let slider = section_body(page_fn(SRC, "slider"), "Usage");
        assert!(slider.contains(".w(px(320.))"), "Slider basic width");

        let meter = section_body(page_fn(SRC, "meter"), "Usage");
        assert!(meter.contains(".w(px(256.))"), "Meter basic width");
        let progress = section_body(page_fn(SRC, "progress_bar"), "Usage");
        assert!(progress.contains(".w(px(256.))"), "ProgressBar basic width");
    }

    #[test]
    fn bounded_scale_demos_keep_pinned_widths() {
        let slider = page_fn(SRC, "slider");
        for title in [
            "Usage",
            "Format options",
            "Range Slider Anatomy",
            "Controlled Value",
            "Custom Value Formatting",
            "Custom Output Display",
            "Range",
            "Range Slider",
            "Basic Usage",
            "Disabled",
            "Disabled Thumb",
            "Form Example",
            "Step & disabled",
        ] {
            let body = section_body(slider, title);
            let compact = body.split_whitespace().collect::<String>();
            assert!(
                compact.contains("fixed_demo(320.") || compact.contains(".w(px(320.))"),
                "Slider {title} should stay at the pinned 320px width"
            );
        }
        let vertical = section_body(slider, "Vertical");
        assert!(!vertical
            .split_whitespace()
            .collect::<String>()
            .contains("fixed_demo(320."));

        for name in ["meter", "progress_bar"] {
            let page = page_fn(SRC, name);
            for title in section_titles(page) {
                let body = section_body(page, &title);
                let compact = body.split_whitespace().collect::<String>();
                if name == "progress_bar" && title == "Custom Value Scale" {
                    assert!(compact.contains("ProgressScale{bar,options}"));
                    assert!(compact.contains(".w(px(208.))"));
                    assert_eq!(compact.matches("NumberField::new(").count(), 3);
                    assert!(compact.contains("Select::new("));
                    continue;
                }
                assert!(
                    compact.contains("fixed_demo(256.") || compact.contains(".w(px(256.))"),
                    "{name} {title} should stay at the pinned 256px width"
                );
            }
        }
    }

    #[test]
    fn explanatory_copy_precedes_the_live_specimen_as_section_metadata() {
        for (name, title, marker) in [
            ("slider", "Range Slider Anatomy", "fixed_demo("),
            ("slider", "Custom Output Display", ".w(px(320.))"),
            ("slider", "Disabled Thumb", "fixed_demo("),
            ("slider", "Form Example", "fixed_demo("),
            ("calendar", "Cell Indicators", "h::Calendar::new"),
            ("calendar", "Constraints", "h::Calendar::new"),
            ("date_field", "Granularity", "h::Granularity::Day"),
            ("date_range_picker", "Format Options", "specimen_body("),
            (
                "date_range_picker",
                "Custom Indicator",
                "h::DateRangePicker::new",
            ),
            ("list_box", "Disallow Empty Selection", "gpui::div()"),
            ("list_box", "Escape Key Behavior", "gpui::div()"),
            ("list_box", "Virtualization", "gpui::div()"),
            ("list_box", "Custom Check Icon", "list_panel("),
            ("tag_group", "Escape Key Behavior", "h::TagGroup::new"),
            ("autocomplete", "Virtualization", "gpui::div()"),
            ("autocomplete", "Asynchronous Filtering", "field_col(vec!["),
            ("autocomplete", "Custom Value", "h::Autocomplete::new"),
            ("combo_box", "Virtualization", "demo_field("),
            ("combo_box", "Asynchronous Loading", "field_col(vec!["),
            ("combo_box", "Custom Filtering", "h::ComboBox::new"),
            ("select", "Virtualization", "demo_field("),
            ("select", "Asynchronous Loading", "field_col(vec!["),
        ] {
            let section = section_body(page_fn(SRC, name), title);
            let after_heading = &section[section.find("\",").unwrap() + 2..];
            let marker = after_heading
                .find(marker)
                .unwrap_or_else(|| panic!("{name} {title} missing {marker}"));
            assert!(
                after_heading.trim_start().starts_with('"'),
                "{name} {title} should declare explanatory copy as section metadata"
            );
            assert!(
                after_heading.find("para(").is_none_or(|para| marker < para),
                "{name} {title} should not render explanatory copy inside its live specimen"
            );
        }
    }

    #[test]
    fn textarea_examples_match_tagged_widths_and_keep_labels_clickable() {
        let page = page_fn(SRC, "text_area");
        for (section, width) in [
            ("Variants", 280),
            ("Full Width", 400),
            ("Controlled", 384),
            ("Rows and Resizing", 384),
        ] {
            let body = section_body(page, section);
            assert!(
                body.contains(&format!(".w(px({width}.)).max_w_full()")),
                "{section}"
            );
        }
        let rows = section_body(page, "Rows and Resizing");
        assert_eq!(rows.matches(".label_for(").count(), 2);
        assert!(rows.contains(".rows(3)") && rows.contains(".rows(6)"));
        assert!(section_body(page, "In Surface").contains(".w_full()"));
    }

    #[test]
    fn field_examples_use_demo_width_column() {
        for name in [
            "input",
            "text_field",
            "search_field",
            "input_group",
            "select",
            "combo_box",
            "autocomplete",
            "date_field",
            "time_field",
            "color_field",
        ] {
            let page = page_fn(SRC, name);
            assert!(
                page.contains("field_col(") || page.contains("demo_field("),
                "page_{name} should group field examples at DEMO_FIELD_W"
            );
        }
    }

    #[test]
    fn color_controls_use_distinct_axes_and_independent_palettes() {
        let area = section_body(page_fn(SRC, "color_area"), "Color Space & Channels");
        for control in ["ca-space", "ca-x", "ca-y", "ca-plane"] {
            assert!(area.contains(control));
        }
        assert!(area.contains("**ch != other"));
        assert!(area.contains("this.area_color = *next"));
        let picker = page_fn(SRC, "color_swatch_picker");
        let sizes = section_body(picker, "Sizes");
        assert!(sizes.contains("SizeXl::ALL"));
        assert!(sizes.contains("csp-{sz:?}"));
        assert!(!sizes.contains(".value("));
        assert!(section_body(picker, "Controlled").contains(".value(controlled)"));
    }

    #[test]
    fn scroll_shadow_examples_show_the_pinned_size_and_both_axes() {
        let page = page_fn(SRC, "scroll_shadow");
        assert!(section_body(page, "Shadow Size").contains(".size(px(80.))"));
        assert!(section_body(page, "With Card").contains(".max_h(px(300.))"));
        let status = section_body(page, "Visibility Change");
        assert!(status.contains(".on_visibility_change("));
        for axis in ["Vertical", "Horizontal"] {
            assert!(status.contains(axis));
        }
        assert!(section_body(page, "Custom Styles").contains(".size(px(48.))"));
    }

    #[test]
    fn chip_matrix_includes_every_size_and_keeps_narrow_cells_reachable() {
        let chip = page_fn(SRC, "chip");
        let matrix = section_body(chip, "Variants");
        for size in ["Size::Lg", "Size::Md", "Size::Sm"] {
            assert!(matrix.contains(size));
        }
        for color in ["Accent", "Default", "Success", "Warning", "Danger"] {
            assert!(matrix.contains(&format!("Color::{color}")));
        }
        assert!(matrix.contains("ChipVariant::ALL"));
        assert!(matrix.contains(".overflow_scroll()"));
        assert!(matrix.contains(".max_w_full()"));
        let palette = section_body(chip, "Vibrant Palette");
        assert!(palette.contains("with_vibrant_palette(vibrant)"));
        assert!(palette.contains("ChipVariant::ALL"));
        assert!(palette.contains(".overflow_scroll()"));
        assert!(section_body(chip, "Statuses").contains("Deprecated"));
        assert!(section_body(chip, "With Icons").contains("ChevronDown"));
    }

    #[test]
    fn full_width_button_examples_fill_a_bounded_column() {
        for (name, width, groups) in [
            ("button", 400, 2),
            ("button_group", 400, 2),
            ("toggle_button", 448, 2),
        ] {
            let full = section_body(page_fn(SRC, name), "Full Width");
            assert!(full.contains(".w_full()"));
            assert!(full.contains(&format!(".max_w(px({width}.))")));
            assert_eq!(full.matches(".full_width(true)").count(), groups);
            assert!(
                !full.contains("col(vec!"),
                "an intrinsic column collapses {name}"
            );
        }
    }

    #[test]
    fn full_width_examples_supply_a_definite_parent_width() {
        for name in [
            "input",
            "text_area",
            "text_field",
            "search_field",
            "input_group",
            "date_field",
            "number_field",
            "select",
            "combo_box",
            "autocomplete",
        ] {
            let page = page_fn(SRC, name);
            let full_width = section_body(page, "Full Width");
            assert!(full_width.contains(".full_width"));
            assert!(
                (name == "autocomplete"
                    && full_width
                        .split_whitespace()
                        .collect::<String>()
                        .contains("picker_surface(380.,"))
                    || full_width.contains(".w(px(400.))")
                    || full_width
                        .split_whitespace()
                        .collect::<String>()
                        .contains("fixed_demo(400.,"),
                "{name} needs a width to fill"
            );
            assert!(!full_width.contains("field_col("));
        }
    }

    #[test]
    fn select_like_examples_carry_placeholders_and_values() {
        let input = page_fn(SRC, "input");
        assert!(
            input.contains("placeholder(\"Enter your name\")"),
            "{input}"
        );
        assert!(input.contains("placeholder(\"Primary input\")"));
        assert!(input.contains("placeholder(\"Full width input\")"));

        let area = page_fn(SRC, "text_area");
        assert!(area.contains("placeholder(\"Primary textarea\")"));
        assert!(area.contains("placeholder(\"Share a quick project update...\")"));

        let select = page_fn(SRC, "select");
        assert!(section_body(select, "With Clear Button")
            .contains(".default_value(Some(\"california\".into()))"));
        assert!(
            section_body(select, "Multiple Select").contains(".placeholder(\"Select countries\")")
        );
        let combo = page_fn(SRC, "combo_box");
        let default = section_body(combo, "Default Selected Key");
        assert!(default.contains("demo_text(\"cb-default-key\", \"Cat\""));
        assert!(default.contains(".default_value([\"cat\"])"));
        assert!(section_body(combo, "Form Value").contains("ComboBoxFormValue::Text"));
        assert!(section_body(combo, "Form Value").contains("picker_form(form, \"cb-form-submit\")"));
        let ac = page_fn(SRC, "autocomplete");
        assert!(section_body(ac, "Virtualization").contains("placeholder(\"Select a user\")"));
        assert!(section_body(ac, "Virtualization").contains(".row_height(px(50.))"));
        assert!(section_body(ac, "Custom Value").contains("default_value([\"usd\"])"));

        let search = page_fn(SRC, "search_field");
        assert!(search.contains("placeholder(\"Search...\")"));

        let groups = page_fn(SRC, "input_group");
        assert!(groups.contains("placeholder(\"name@email.com\")"));
    }

    #[test]
    fn picker_examples_keep_controlled_and_uncontrolled_values_separate() {
        let autocomplete = page_fn(SRC, "autocomplete");
        assert!(autocomplete.contains("demo_text(\"ac-controlled\", \"\", cx)"));
        let combo_box = page_fn(SRC, "combo_box");
        assert!(section_body(combo_box, "Controlled").contains(".selected_key(cb_picked.clone())"));
        assert!(!section_body(combo_box, "Controlled").contains(".input_value("));
        assert!(section_body(combo_box, "Controlled Input Value")
            .contains(".input_value(cb_typed.clone())"));
        let select = page_fn(SRC, "select");
        assert!(select.contains("h::Select::new(\"sel-main\", state_items())"));
        assert!(!section_body(select, "Usage").contains("default_value("));
    }

    #[test]
    fn list_box_selection_modes_match_pinned_examples() {
        let page = page_fn(SRC, "list_box");
        let fixed = section_body(page, "Virtualization");
        assert!(fixed.contains(".row_height(px(50.))"));
        assert!(!fixed.contains("estimated_row_height"));
        assert!(
            section_body(page, "Variable Row Heights").contains(".estimated_row_height(px(44.))")
        );
        assert!(section_body(page, "Controlled").contains(".indicator(custom_check)"));
        assert!(section_body(page, "Custom Check Icon").contains(".indicator(custom_check)"));
        let modes = section_body(page, "Scrollbar Modes");
        for name in ["HeroUI thin", "Browser default", "Hidden", "Zebra"] {
            assert!(modes.contains(name));
        }
        assert!(modes.contains(".overflow_y_scroll()"));
        assert!(modes.contains(".track_scroll(handle)"));
        assert!(modes.contains(".max_h(px(208.))"));
        assert!(section_body(page, "With Disabled Items")
            .contains(".selection_mode(SelectionMode::None)"));
        assert!(
            section_body(page, "Controlled").contains(".selection_mode(SelectionMode::Multiple)")
        );
        assert!(section_body(page, "Custom Check Icon")
            .contains(".selection_mode(SelectionMode::Multiple)"));
    }

    #[test]
    fn button_group_examples_show_the_inherited_and_overridden_states() {
        let page = page_fn(SRC, "button_group");
        for heading in ["Variants", "Sizes", "Danger Soft", "Without Separator"] {
            let section = section_body(page, heading);
            for label in ["First", "Second", "Third"] {
                assert!(
                    section.contains(&format!(r#".label("{label}")"#)),
                    "{heading}"
                );
            }
            assert_eq!(
                section.contains(".separators(true)"),
                heading != "Without Separator"
            );
        }
        let disabled = section_body(page, "Disabled State");
        assert!(disabled.contains(".is_disabled(true)"));
        let compact = disabled.split_whitespace().collect::<String>();
        assert!(compact.contains(r#"third.is_disabled(false).label("Third(enabled)")"#));
        assert!(disabled.contains(r#""Third (enabled)""#));
        assert!(disabled.contains(r#"third.label("Third")"#));
    }

    #[test]
    fn card_variants_show_all_four_prominence_levels_in_order() {
        let variants = section_body(page_fn(SRC, "card"), "Variants");
        let mut remaining = variants;
        for variant in ["Transparent", "Default", "Secondary", "Tertiary"] {
            remaining = remaining
                .split_once(&format!("h::CardVariant::{variant}"))
                .unwrap()
                .1;
        }
        assert!(variants.contains(".w(px(320.))"));
        assert!(variants.contains(".gap(px(16.))"));
        assert!(!variants.contains(".radius("));
        assert!(!variants.contains("CardFooter"));
    }

    #[test]
    fn faq_layout_keeps_each_category_independent() {
        let faq = section_body(page_fn(SRC, "accordion"), "FAQ Layout");
        assert_eq!(faq.matches("h::AccordionItem::new(").count(), 5);
        assert_eq!(
            faq.matches(".variant(h::AccordionVariant::Surface)")
                .count(),
            3
        );
        for id in ["acc-faq-general", "acc-faq-licensing", "acc-faq-support"] {
            assert_eq!(faq.matches(&format!(r#".id("{id}")"#)).count(), 1);
        }
    }

    #[test]
    fn surface_examples_own_their_spacing_and_transparent_border() {
        let page = page_fn(SRC, "surface");
        for heading in ["Usage", "Variants"] {
            let body = section_body(page, heading);
            for token in [
                ".padding(px(24.))",
                ".gap(px(12.))",
                ".rounded(px(24.))",
                ".line_height(px(20.))",
                ".line_height(px(24.))",
            ] {
                assert!(body.contains(token), "{heading} needs {token}");
            }
        }
        let variants = section_body(page, "Variants");
        for name in ["Default", "Secondary", "Tertiary", "Transparent"] {
            assert!(variants.contains(&format!(r#"("{name}", h::SurfaceVariant::{name}"#)));
        }
        assert!(variants.contains("variant == h::SurfaceVariant::Transparent"));
        assert_eq!(variants.matches(".border_1()").count(), 1);
    }

    #[test]
    fn tag_group_demos_use_keys_from_their_own_collections() {
        let page = page_fn(SRC, "tag_group");
        let disabled = section_body(page, "Disabled");
        assert_eq!(disabled.matches(".is_disabled(true)").count(), 2);
        assert!(disabled.contains(r#".disabled_keys([SharedString::from("travel")])"#));
        assert!(section_body(page, "Transitions").contains(r#"SharedString::from("design")"#));
        for (heading, id) in [
            ("Controlled", "tg-controlled"),
            ("With Error Message", "tg-error"),
        ] {
            let body = section_body(page, heading);
            assert!(body.contains(".selected_keys("));
            assert!(body.contains(&format!(r#"set_demo_selection("{id}","#)));
        }
        assert!(section_body(page, "With Error Message").contains(".when(amenities.is_empty()"));
    }

    #[test]
    fn tag_group_remove_example_includes_default_and_custom_content() {
        let body = section_body(page_fn(SRC, "tag_group"), "With Remove Button");
        assert!(body.contains("Default Remove Button"));
        assert!(body.contains("Custom Remove Button"));
        assert!(body.contains(".remove_content("));
        assert_eq!(body.matches(".on_remove(").count(), 2);
        assert!(body.contains("tg-removed-categories"));
        assert!(body.contains("tg-removed-frameworks"));
        assert!(!body.contains("this.tags.retain"));
        let page = page_fn(SRC, "tag_group");
        let members = section_body(page, "With List Data");
        assert!(members.contains(".on_remove(") && members.contains(".on_selection_change("));
        assert!(members.contains("!keys.contains(*key)"));
        assert!(!section_body(page, "Selection Modes").contains(".default_selected_keys("));
        assert!(section_body(page, "With Error Message").contains(".error_message("));
    }

    #[test]
    fn specimen_rows_are_center_aligned_and_captions_are_compact() {
        let row = SRC
            .split("fn row(")
            .nth(1)
            .and_then(|rest| rest.split("fn spec_row").next())
            .expect("row helper");
        assert!(row.contains(".items_center()"));
        assert!(!row.contains(".items_start()"));
        let spec_row = SRC
            .split("fn spec_row(")
            .nth(1)
            .and_then(|rest| rest.split("fn col(").next())
            .expect("spec_row helper");
        assert!(spec_row.contains(".items_center()"));
        assert!(!spec_row.contains(".items_start()"));

        // Overlay frames stretch to the preview's width so an open panel can
        // fill it; a closed trigger must still sit centered, not top-left.
        let overlay_frame = SRC
            .split("fn overlay_demo(")
            .nth(1)
            .and_then(|rest| rest.split("fn palette(").next())
            .expect("overlay demo frame");
        assert!(overlay_frame.contains(".items_center()"));
        assert!(overlay_frame.contains(".w_full()"));
        assert!(!overlay_frame.contains(".items_start()"));

        let avatar = page_fn(SRC, "avatar");
        for caption in [
            "Initials from a name",
            "No name at all",
            "Broken src, delayed fallback",
            "Custom fallback content",
            "Fallback color override",
        ] {
            assert!(!avatar.contains(caption), "stale Avatar caption: {caption}");
        }
        assert!(avatar.contains("\"Initials\""));
        assert!(avatar.contains("\"No name\""));

        let calendar = page_fn(SRC, "calendar");
        assert!(!calendar.contains("Grid: August 2026; heading:"));
        assert!(calendar.contains("\"Same month\""));
        assert!(calendar.contains("\"Heading offset\""));
    }

    #[test]
    fn stacked_examples_left_align_within_the_centered_preview() {
        let col = SRC
            .split("fn col(")
            .nth(1)
            .and_then(|rest| rest.split("fn stretch_col(").next())
            .expect("col helper");
        assert!(col.contains(".items_start()"), "col left-aligns its stack");
        assert!(
            !col.contains(".items_center()"),
            "col must not recentre narrower children on their own axis"
        );
    }

    #[test]
    fn backdrop_examples_wrap_intrinsic_triggers_in_pinned_order() {
        for name in ["alert_dialog", "drawer", "modal"] {
            let section = section_body(page_fn(SRC, name), "Backdrop Variants");
            assert!(section.contains("overlay_row("), "{name}");
            assert!(section.contains("Backdrop::ALL"), "{name}");
            assert!(section.contains("overlay_frame("), "{name}");
        }
        let sheet = section_body(include_str!("sheet.rs"), "Backdrop Variants");
        assert!(sheet.contains("overlay_row("));
        assert!(sheet.contains(".variant(Variant::Secondary)"));
        assert!(sheet.contains(".close_child("));
        assert!(sheet.find("sheet-opaque").unwrap() < sheet.find("sheet-blur").unwrap());
        assert!(sheet.find("sheet-blur").unwrap() < sheet.find("sheet-transparent").unwrap());
    }

    #[test]
    fn overlay_height_is_gated_for_every_overlay_page() {
        // Modal, Drawer, AlertDialog and Popover panels are deferred overlays
        // anchored to the trigger or viewport: an open one must not reserve
        // in-flow height and push the rest of the page down.
        for name in ["alert_dialog", "drawer", "modal", "popover"] {
            let page = page_fn(SRC, name);
            assert!(
                !page.contains("overlay_min_h("),
                "page_{name} must not reserve overlay height"
            );
            assert!(
                !page.contains(".min_h(px("),
                "page_{name} has an unconditional overlay min-height"
            );
        }

        // `overlay_demo` frames every window-overlay demo on those pages.
        let demo = SRC
            .split("fn overlay_demo(")
            .nth(1)
            .and_then(|rest| rest.split("fn palette(").next())
            .expect("overlay_demo helper");
        assert!(!demo.contains("overlay_min_h"));
        assert!(!demo.contains("min_h"));
    }

    #[test]
    fn time_field_examples_separate_system_and_explicit_hour_cycles() {
        let page = page_fn(SRC, "time_field");
        let usage = section_body(page, "Usage");
        assert!(usage.contains("system region or browser language"));
        assert!(usage.contains("segment order, separators, padding"));
        assert!(!usage.contains(".hour_cycle("));
        assert!(section_body(page, "24-hour").contains(".hour_cycle(h::HourCycle::H24)"));
        assert!(
            section_body(page, "12-hour with seconds").contains(".hour_cycle(h::HourCycle::H12)")
        );
        let leading = section_body(page, "Forced Leading Zeros");
        assert_eq!(leading.matches(".hour_cycle(h::HourCycle::H12)").count(), 2);
        assert_eq!(leading.matches(".show_seconds(true)").count(), 2);
        assert_eq!(
            leading.matches(".should_force_leading_zeros(true)").count(),
            1
        );
        assert!(leading.contains("this prop only forces the hour to two digits"));
    }

    #[test]
    fn date_field_examples_demonstrate_system_format_and_forced_padding() {
        let page = page_fn(SRC, "date_field");
        let leading = section_body(page, "Forced Leading Zeros");
        assert_eq!(
            leading
                .matches(".granularity(h::Granularity::Second)")
                .count(),
            2
        );
        assert_eq!(leading.matches(".hour_cycle(h::HourCycle::H12)").count(), 2);
        assert_eq!(
            leading.matches(".should_force_leading_zeros(true)").count(),
            1
        );
        assert!(leading.contains("system locale controls date and time segment order, separators"));

        let date_picker = section_body(page_fn(SRC, "date_picker"), "Format Options");
        assert!(date_picker.contains("operating system's regional date order"));
        assert!(date_picker.contains("submitted value stay"));
        assert!(!date_picker.contains("needs CLDR data"));

        let range_picker = section_body(page_fn(SRC, "date_range_picker"), "Format Options");
        assert!(range_picker.contains("operating system's regional date order"));
        assert!(range_picker.contains("submitted values"));
        assert!(!range_picker.contains("needs CLDR data"));
    }

    #[test]
    fn date_field_specimens_are_addressable_without_rendering_siblings() {
        let page = page_fn(SRC, "date_field");
        for key in [
            "df-usage",
            "df-box",
            "df-gran-day",
            "df-gran-hour",
            "df-gran-minute",
            "df-gran-second",
            "df-gran-12h",
            "df-leading-locale",
            "df-leading-forced",
            "df-primary",
            "df-secondary",
            "df-dis",
            "df-invalid",
            "df-ctl",
            "df-form",
        ] {
            assert!(
                page.contains(key),
                "DateField gallery must claim stable specimen key {key}"
            );
        }
        assert!(
            page.contains("specimen_wanted(key, cx)")
                && page.contains("specimen_body(key,")
                && page.contains("set_demo_text_value(\"df-unit\""),
            "granularity preview must wrap each requested key"
        );
        assert!(
            section_body(page, "Variants")
                .matches("specimen_body(")
                .count()
                == 2,
            "variant preview must wrap each DateField variant"
        );
    }

    #[test]
    fn international_calendars_follow_the_hindi_single_month_examples() {
        for (route, label) in [("calendar", "Event date"), ("range_calendar", "Trip dates")] {
            let body = section_body(page_fn(SRC, route), "International Calendars");
            assert_eq!(body.matches("specimen_body(").count(), 1);
            assert!(body.contains(&format!(r#".aria_label("{label}")"#)));
            assert!(body.contains(r#".locale("hi-IN-u-ca-indian")"#));
            assert!(body.contains(".year_picker(true)"));
            assert!(body.contains(".first_day_of_week(h::Weekday::Sun)"));
            assert!(!body.contains(".visible_duration("));
            assert_eq!(body.contains(".default_value(today)"), route == "calendar");
        }
    }

    #[test]
    fn calendar_specimens_are_addressable_without_rendering_siblings() {
        let page = page_fn(SRC, "calendar");
        for key in [
            "cal-hindi",
            "cal-indian",
            "cal-hebrew",
            "cal-usage",
            "cal-default",
            "cal-controlled",
            "cal-minmax",
            "cal-unavailable",
            "cal-weeks",
            "cal-multiple",
            "cal-focused",
            "cal-indicators",
            "cal-nav",
            "cal-real",
            "cal-constraints",
            "cal-first-day",
            "cal-disabled",
            "cal-readonly",
            "cal-months",
            "cal-week-view",
            "cal-day-view",
            "cal-year-picker",
            "cal-heading-anchor",
            "cal-heading-offset",
        ] {
            assert!(
                page.contains(key),
                "Calendar gallery must claim stable specimen key {key}"
            );
        }
        assert_eq!(
            section_body(page, "Calendar Systems")
                .matches("specimen_body(")
                .count(),
            2,
            "international calendar preview must filter each locale"
        );
        assert_eq!(
            section_body(page, "Heading Offset")
                .matches("specimen_body(")
                .count(),
            2,
            "heading offset preview must filter each heading variant"
        );
    }

    #[test]
    fn picker_render_examples_keep_the_field_and_calendar() {
        for name in ["date_picker", "date_range_picker"] {
            let page = page_fn(SRC, name);
            let (_, examples) = page.split_once("\"Render Function\"").unwrap();
            let (render, international) =
                examples.split_once("\"International Calendar\"").unwrap();
            assert!(render.contains("root.debug_selector"));
            assert!(!render.contains(".content(") && !render.contains(".is_open("));
            assert!(international.contains("hi-IN-u-ca-indian"));
            for binding in if name == "date_picker" {
                &[".name(\"date\")"][..]
            } else {
                &[".start_name(\"startDate\")", ".end_name(\"endDate\")"][..]
            } {
                assert!(render.contains(binding), "{name} missing {binding}");
            }
        }
    }

    #[test]
    fn remaining_date_time_specimens_are_addressable_without_rendering_siblings() {
        let date_picker = page_fn(SRC, "date_picker");
        for key in [
            "dp-indian",
            "dp-disabled",
            "dp-controlled",
            "dp-invalid",
            "dp-format",
            "dp-form",
            "dp-indicator",
            "dp-render-props",
            "dp-usage",
        ] {
            assert!(
                date_picker.contains(key),
                "DatePicker gallery must claim stable specimen key {key}"
            );
        }

        let date_range_picker = page_fn(SRC, "date_range_picker");
        for key in [
            "drp-input-container",
            "drp-indian",
            "drp-disabled",
            "drp-controlled",
            "drp-invalid",
            "drp-format",
            "drp-form",
            "drp-indicator",
            "drp-render-props",
            "drp-usage",
        ] {
            assert!(
                date_range_picker.contains(key),
                "DateRangePicker gallery must claim stable specimen key {key}"
            );
        }

        let range_calendar = page_fn(SRC, "range_calendar");
        for key in [
            "rc-hindi",
            "rc-indian",
            "rc-disabled",
            "rc-dots",
            "rc-year",
            "rc-heading-anchor",
            "rc-heading-offset",
            "rc-default",
            "rc-controlled",
            "rc-minmax",
            "rc-unavailable",
            "rc-anchor",
            "rc-noncontig",
            "rc-weeks",
            "rc-week-view",
            "rc-day-view",
            "rc-months",
            "rc-readonly",
            "rc-invalid",
            "rc-focused",
            "rc-real",
            "rc-usage",
        ] {
            assert!(
                range_calendar.contains(key),
                "RangeCalendar gallery must claim stable specimen key {key}"
            );
        }
        assert_eq!(
            section_body(range_calendar, "Heading Offset")
                .matches("specimen_body(")
                .count(),
            2,
            "range heading offset preview must filter each heading variant"
        );

        let time_field = page_fn(SRC, "time_field");
        for key in [
            "tmf-24-hour",
            "tmf-12-hour-seconds",
            "tmf-leading-locale",
            "tmf-leading-forced",
            "tmf-usage",
            "tmf-custom-box",
            "tmf-icon",
            "tmf-surface",
            "tmf-desc",
            "tmf-req",
            "tmf-dis",
            "tmf-full",
            "tmf-invalid",
            "tmf-ctl",
            "tmf-validate",
            "tmf-form",
        ] {
            assert!(
                time_field.contains(key),
                "TimeField gallery must claim stable specimen key {key}"
            );
        }
        assert_eq!(
            section_body(time_field, "Forced Leading Zeros")
                .matches("specimen_body(")
                .count(),
            2,
            "time leading-zero preview must filter each padding variant"
        );
    }

    #[test]
    fn popover_live_slots_track_each_demo_open_state() {
        let popover = page_fn(SRC, "popover");
        let usage = section_body(popover, "Usage");
        assert!(usage.contains("is_open"));

        let arrow = section_body(popover, "With Arrow");
        assert!(arrow.contains("po_arrow_open"));
        assert!(arrow.contains("po_arrow_custom_open"));
        assert!(!arrow.contains("po_arrow_open || po_arrow_custom_open"));

        let interactive = section_body(popover, "Interactive Content");
        assert!(interactive.contains("po_interactive_open"));

        let placement = section_body(popover, "Placement");
        assert!(placement.contains("let open = self.demo_overlay(id)"));
        assert!(!placement.contains("placement_open"));

        let render = section_body(popover, "Render Function");
        assert!(render.contains("po_render_open"));

        let custom = section_body(popover, "Custom Styles");
        assert!(custom.contains("po_custom_styles_open"));
    }

    #[test]
    fn popover_height_tracks_each_demo_state() {
        let popover = page_fn(SRC, "popover");
        assert!(popover.contains("po_arrow_open"));
        assert!(popover.contains("po_interactive_open"));
        assert!(popover.contains("let open = self.demo_overlay(id)"));
        assert!(popover.contains(".is_open("));
        assert!(popover.contains(".on_open_change(cx.listener"));
        assert!(!popover.contains(".default_open(self.overlays_open)"));
        for (title, control_count) in [
            ("Usage", 1),
            ("With Arrow", 2),
            ("Interactive Content", 1),
            ("Placement", 1),
            ("Render Function", 1),
            ("Custom Styles", 1),
        ] {
            let section = section_body(popover, title);
            assert_eq!(
                section.matches(".is_open(").count(),
                control_count,
                "{title} must pass each controlled open value to Popover"
            );
            assert_eq!(
                section.matches(".on_open_change(cx.listener").count(),
                control_count,
                "{title} must report each controlled open change"
            );
            assert_eq!(
                section.matches("set_popover_open(").count(),
                control_count,
                "{title} must feed every controlled open callback back into gallery state"
            );
        }
    }

    #[test]
    fn popover_sections_match_pinned_docs_order() {
        assert_eq!(
            section_titles(page_fn(SRC, "popover")),
            [
                "Usage",
                "With Arrow",
                "Interactive Content",
                "Placement",
                "Render Function",
                "Custom Styles",
            ]
        );
    }

    #[test]
    fn popover_missing_dom_apis_are_recorded_honestly() {
        let popover = page_fn(SRC, "popover");
        let render = section_body(popover, "Render Function");
        assert!(render.contains("no content or state render callback"));
        assert!(!render.contains(".render("));

        let custom = section_body(popover, "Custom Styles");
        for builder in [
            ".panel_width(px(166.))",
            ".padding(px(0.))",
            ".radius(px(12.))",
            ".aria_label(\"Details\")",
            ".w_full()",
            ".overflow_hidden()",
            ".rounded(px(12.))",
            ".border_color(custom_border)",
            ".bg(custom_surface)",
            ".shadow(custom_shadow)",
            ".font_family(crate::app::MONO_FONT)",
        ] {
            assert!(
                custom.contains(builder),
                "Custom Styles should use {builder}"
            );
        }
        assert!(!custom.contains("className"));
    }

    #[test]
    fn popover_controls_have_unique_ids_and_stable_triggers() {
        let popover = page_fn(SRC, "popover");
        for title in ["Render Function", "Custom Styles"] {
            let demo = section_body(popover, title);
            assert!(
                !demo.contains(".pr("),
                "extra padding moves the {title} anchor"
            );
        }
        let placement = section_body(popover, "Placement");
        assert!(placement.contains(".grid_cols(3)"));
        assert!(placement.contains("Click buttons"));
        assert!(placement.contains(".panel_width(px(width))"));
        assert!(placement.contains(".whitespace_nowrap()"));
        assert!(placement.contains(".child(h::PopoverArrow::new())"));
        let arrows = section_body(popover, "With Arrow");
        assert!(arrows.contains(".aria_label(\"More options\")"));
        assert!(arrows.contains(".offset(px(10.))"));
        assert!(!arrows.contains(".mt("), "the panel owns the heading gap");
        let owner_ids = [
            "po-arrow",
            "po-arrow-custom",
            "po-interactive",
            "po-pl-top",
            "po-pl-bottom",
            "po-pl-left",
            "po-pl-right",
            "po-render-function",
            "po-custom-styles",
        ];
        let unique_ids: HashSet<_> = owner_ids.into_iter().collect();
        assert_eq!(unique_ids.len(), owner_ids.len());
        let explicit_owner_ids = [
            "po-arrow",
            "po-arrow-custom",
            "po-interactive",
            "po-render-function",
            "po-custom-styles",
        ];
        for id in explicit_owner_ids {
            assert_eq!(
                popover.matches(&format!(".id(\"{id}\")")).count(),
                1,
                "Popover owner id {id} must be explicit and unique"
            );
        }
        assert!(!section_body(popover, "Usage").contains(".id("));
        let placement = section_body(popover, "Placement");
        for id in ["po-pl-top", "po-pl-bottom", "po-pl-left", "po-pl-right"] {
            assert!(
                placement.contains(&format!("(\"{id}\", ")),
                "Placement must include owner id {id}"
            );
        }

        for trigger in [
            "po-trigger",
            "po-arrow-trigger",
            "po-arrow-custom-trigger",
            "po-render-function-trigger",
            "po-custom-styles-trigger",
        ] {
            assert_eq!(
                popover
                    .matches(&format!("h::Button::new(\"{trigger}\")"))
                    .count(),
                1,
                "trigger id {trigger} must be stable in the source"
            );
        }
        assert_eq!(
            placement
                .matches("el_id(format!(\"{id}-trigger\"))")
                .count(),
            1
        );
        assert_eq!(placement.matches(".id(id)").count(), 1);
        assert_eq!(popover.matches("h::Popover::new(").count(), 7);
    }

    #[derive(Default)]
    struct PopoverControlledState {
        usage: bool,
        flags: HashMap<&'static str, bool>,
    }

    impl PopoverControlledState {
        fn on_open_change(&mut self, key: &'static str, open: bool) {
            set_popover_open(&mut self.usage, &mut self.flags, key, open);
        }

        fn is_open(&self, key: &str) -> bool {
            if key == "po-usage" {
                self.usage
            } else {
                self.flags.get(key).copied().unwrap_or(false)
            }
        }
    }

    #[test]
    fn popover_usage_controlled_state_round_trips_open_and_close() {
        let mut state = PopoverControlledState::default();
        state.on_open_change("po-usage", true);
        assert!(state.is_open("po-usage"));
        state.on_open_change("po-usage", false);
        assert!(!state.is_open("po-usage"));
    }

    #[test]
    fn popover_with_arrow_controlled_state_round_trips_each_trigger() {
        let mut state = PopoverControlledState::default();
        for key in ["po-arrow", "po-arrow-custom"] {
            state.on_open_change(key, true);
            assert!(state.is_open(key), "{key} must open independently");
            state.on_open_change(key, false);
            assert!(!state.is_open(key), "{key} must close independently");
        }
        assert_eq!(state.flags.len(), 2);
    }

    #[test]
    fn popover_interactive_content_controlled_state_round_trips_open_and_close() {
        let mut state = PopoverControlledState::default();
        state.on_open_change("po-interactive", true);
        assert!(state.is_open("po-interactive"));
        state.on_open_change("po-interactive", false);
        assert!(!state.is_open("po-interactive"));
    }

    #[test]
    fn popover_placement_controlled_state_round_trips_each_position() {
        let mut state = PopoverControlledState::default();
        for key in ["po-pl-top", "po-pl-bottom", "po-pl-left", "po-pl-right"] {
            state.on_open_change(key, true);
            assert!(state.is_open(key), "{key} must open independently");
            state.on_open_change(key, false);
            assert!(!state.is_open(key), "{key} must close independently");
        }
        assert_eq!(state.flags.len(), 4);
    }

    #[test]
    fn popover_render_function_controlled_state_round_trips_open_and_close() {
        let mut state = PopoverControlledState::default();
        state.on_open_change("po-render-function", true);
        assert!(state.is_open("po-render-function"));
        state.on_open_change("po-render-function", false);
        assert!(!state.is_open("po-render-function"));
    }

    #[test]
    fn popover_custom_styles_controlled_state_round_trips_open_and_close() {
        let mut state = PopoverControlledState::default();
        state.on_open_change("po-custom-styles", true);
        assert!(state.is_open("po-custom-styles"));
        state.on_open_change("po-custom-styles", false);
        assert!(!state.is_open("po-custom-styles"));
    }

    // `example_frame_with_code` centres its demo child, so the hug-content
    // [`col`] leaves a `w-full` Table at its intrinsic width, where each flex
    // row resolves its own column boundaries and the body drifts off the header.
    #[test]
    fn table_examples_give_the_w_full_table_the_frame_width() {
        let page = page_fn(SRC, "table");
        let titles = section_titles(page);
        assert!(!titles.is_empty(), "the Table page lists its examples");
        for title in titles {
            let body = section_body(page, &title);
            let bare = body
                .match_indices("col(")
                .filter(|(at, _)| {
                    body[..*at]
                        .chars()
                        .next_back()
                        .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
                })
                .count();
            assert_eq!(
                bare, 0,
                "the {title} example must not wrap a `w-full` Table in the \
                 hug-content `col`: centred in the frame it keeps its intrinsic \
                 width and the body columns drift off their header"
            );
            assert!(
                body.contains("stretch_col("),
                "the {title} example should give the `w-full` Table the preview frame's width"
            );
        }
    }
}
