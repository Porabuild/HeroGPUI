//! `HEROGPUI_CONTROL=<file>` — drive the running gallery from a file.
//!
//! Publish each complete UTF-8 request by atomic replacement, using a new `seq`:
//!
//! ```text
//! seq=1
//! page=Select
//! section=Usage
//! theme=light
//! overlays=0
//! reset=1
//! preview=component
//! motion=reduce
//! specimen=btn-v-DangerSoft
//! input=move:120,300 down:120,300 wait:200 up:120,300 key:tab type:hi exit
//! state=1
//! ```
//!
//! `input` runs after the requested view draws: space-separated `move`,
//! `drag` (move with the left button held), `down`, `up`, `click` (each
//! `:x,y` in window points), `scroll:x,y,dy`, `scroll-x:x,y,dx`, `key:<keystroke>`,
//! `type:<text>` (`_` types a space), `exit` (pointer leaves the window) and
//! `wait:<ms>`. They are dispatched through `Window::dispatch_event`, so
//! hover, press and keyboard modality follow real input; the ack follows the
//! frame drawn after the last step.
//!
//! `move`, `down`, `up` and `click` also take `@<id>` in place of `x,y`, and
//! `scroll`/`scroll-x` take `@<id>,<delta>`. The id is resolved against the
//! controls painted in the most recent frame (see `resolve_id`) and the
//! action lands on the center of that control's bounds. An id that matches no
//! control, or more than one, is reported in `.error`, never acknowledged.
//!
//! `state=1` writes `<control-stem>.state.json` (see `state_json`) after the
//! acknowledged frame, before the `.ack` file appears.
//!
//! `section`, `theme` and `overlays` default to all sections, light and closed.
//! An absent `page`, `preview` or `motion` preserves that setting. `reset=1`
//! replaces the gallery root so old demo callbacks cannot mutate its replacement.
//! The sequence is written to the sibling `.ack` file only after the requested
//! view draws. Rejected requests write `seq` and `error` to the sibling `.error`
//! file. An acknowledgement proves a frame, not that animations have settled.
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use gpui::{App, AsyncApp, ElementId, Global, Window, WindowHandle};
use herogpui_components::a11y::observer::{Observer, PaintedControl};
use herogpui_theme::ActiveTheme;

use crate::app::Gallery;
use crate::pages::Page;

#[cfg(all(target_os = "macos", feature = "native-capture"))]
pub mod fixed_clock;

/// Use the same local time as the pinned HeroUI fixture for recorded
/// TimeField examples. This never advances or freezes the animation clock.
pub(crate) struct CaptureTime(pub herogpui_components::Time);
impl Global for CaptureTime {}

/// Deterministic calendar reference date used when `HEROGPUI_CONTROL` /
/// web capture installs fixed reference timing (`2025-12-25`).
pub const REFERENCE_TODAY: herogpui_components::Date = herogpui_components::Date {
    year: 2025,
    month: 12,
    day: 25,
};

pub(crate) struct CaptureDate(pub herogpui_components::Date);
impl Global for CaptureDate {}

pub fn use_reference_date(cx: &mut App) {
    cx.set_global(CaptureDate(REFERENCE_TODAY));
}

pub(crate) fn gallery_today(cx: &App) -> herogpui_components::Date {
    cx.try_global::<CaptureDate>()
        .map_or_else(herogpui_components::Date::today, |date| date.0)
}

pub fn use_reference_time(cx: &mut App) {
    cx.set_global(CaptureTime(herogpui_components::Time::new(12, 0)));
    use_reference_date(cx);
}

/// The section filter and the matches observed while rendering it.
#[derive(Default)]
pub struct SectionFilter {
    sections: Vec<String>,
    matched: Rc<RefCell<Vec<bool>>>,
}

impl Global for SectionFilter {}

#[derive(Default)]
pub struct PreviewOnly(pub bool);

impl Global for PreviewOnly {}

/// Omit only the gallery's decorative dot layer for comparisons with the
/// solid-background React stage. The live example and theme are unchanged.
pub(crate) struct PlainStage;
impl Global for PlainStage {}

pub fn use_plain_stage(cx: &mut App) {
    cx.set_global(PlainStage);
}

/// Optional stable key for one live example inside a component preview.
///
/// A page must explicitly claim the key while building its example. The
/// rendered-frame acknowledgement stays pending when the key is unknown, so a
/// typo cannot silently capture a neighboring specimen.
#[derive(Default)]
pub struct SpecimenFilter {
    key: Option<String>,
    matched: Rc<Cell<bool>>,
}

impl Global for SpecimenFilter {}

/// `HEROGPUI_SECTION` seeds it; the control file replaces it.
pub fn init_section_filter(cx: &mut App) {
    let raw = std::env::var("HEROGPUI_SECTION").unwrap_or_default();
    set_section_filter(&raw, cx);
}

pub fn set_section_filter(raw: &str, cx: &mut App) {
    let sections = parse_sections(raw);
    install_sections(sections, cx);
}

fn install_sections(sections: Vec<String>, cx: &mut App) {
    cx.set_global(SectionFilter {
        matched: Rc::new(RefCell::new(vec![false; sections.len()])),
        sections,
    });
}

/// The web host reuses a window across examples. Leave notifications alone on
/// a repeat message. Return true when the old preview unmounts.
#[cfg(any(target_family = "wasm", test))]
pub fn switch_preview(
    gallery: &mut Gallery,
    page: Option<Page>,
    section: &str,
    cx: &mut App,
) -> bool {
    let sections = parse_sections(section);
    let page = page.unwrap_or(gallery.page);
    let changed = gallery.page != page
        || cx
            .try_global::<SectionFilter>()
            .is_none_or(|filter| filter.sections != sections);
    if changed {
        gallery.reset_demo_toasts();
        gallery.picker_loads.clear();
        gallery.order_submission = None;
        gallery.color_submission = None;
        gallery.search_submission = None;
        gallery.prompt_submission = None;
        gallery.table_load = None;
        gallery.table_batches = 1;
        herogpui_components::clear_toasts(cx);
        herogpui_components::pause_toasts(false, cx);
        crate::app::reset_toast_closed(cx);
    }
    install_sections(sections, cx);
    gallery.set_initial_page(page);
    changed
}

pub fn set_preview_only(preview: bool, cx: &mut App) {
    cx.set_global(PreviewOnly(preview));
}

pub fn init_specimen_filter(cx: &mut App) {
    let key = std::env::var("HEROGPUI_SPECIMEN").ok();
    set_specimen_filter(key.as_deref(), cx);
}

pub fn set_specimen_filter(key: Option<&str>, cx: &mut App) {
    // Links created before the Hindi examples still identify the original
    // English specimens by key. Only remap their former exact section.
    if cx
        .try_global::<SectionFilter>()
        .is_some_and(|filter| filter.sections.as_slice() == ["international calendars"])
    {
        match key {
            Some("cal-indian" | "cal-hebrew") => set_section_filter("Calendar Systems", cx),
            Some("rc-indian") => set_section_filter("Range Alignment in the Indian Calendar", cx),
            _ => {}
        }
    }
    cx.set_global(SpecimenFilter {
        key: key.filter(|key| !key.is_empty()).map(str::to_owned),
        matched: Rc::new(Cell::new(false)),
    });
}

pub fn has_specimen(cx: &App) -> bool {
    cx.try_global::<SpecimenFilter>()
        .is_some_and(|filter| filter.key.is_some())
}

pub(crate) fn specimen_matched(cx: &App) -> bool {
    cx.try_global::<SpecimenFilter>()
        .is_some_and(|filter| filter.matched.get())
}

/// Claims one example for the active driver request.
pub(crate) fn specimen_wanted(key: &str, cx: &App) -> bool {
    let Some(filter) = cx.try_global::<SpecimenFilter>() else {
        return true;
    };
    match filter.key.as_deref() {
        None => true,
        Some(target) if target == key => {
            filter.matched.set(true);
            true
        }
        Some(_) => false,
    }
}

pub fn preview_only(cx: &App) -> bool {
    cx.try_global::<PreviewOnly>()
        .is_some_and(|preview| preview.0)
}

/// Whether a driver request's overlay switch asks for open: `"1"` or `true`.
/// Every other value -- absent, `"0"`, a typo -- reads closed. The native
/// control file rejects unknown spellings instead (see `choice`), but a query
/// string cannot report an error back to its reader, so the web bootstrap
/// ignores unknown values here, consistently with how an unknown `?theme=`
/// falls back to light.
pub fn overlays_requested(value: Option<&str>) -> bool {
    matches!(value, Some("1" | "true"))
}

fn parse_sections(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

/// A single preview should prefer the requested heading over an earlier
/// substring match. Keep partial and multi-section filters for the drivers.
pub(crate) fn exact_preview_heading<'a>(headings: &[&'a str], cx: &App) -> Option<&'a str> {
    let [requested] = cx.global::<SectionFilter>().sections.as_slice() else {
        return None;
    };
    headings
        .iter()
        .copied()
        .find(|heading| heading.eq_ignore_ascii_case(requested))
}

/// Whether `heading` survives the current filter.
pub fn section_wanted(heading: &str, cx: &App) -> bool {
    let filter = cx.global::<SectionFilter>();
    let lower = heading.to_lowercase();
    filter.sections.is_empty()
        || filter
            .sections
            .iter()
            .any(|section| lower.contains(section))
}

/// Records a section only when the caller includes it in the rendered view.
pub(crate) fn include_section(heading: &str, cx: &App) -> bool {
    #[cfg(test)]
    {
        if sweep_hooks::recording() {
            sweep_hooks::push_heading(heading);
            return false;
        }
        if let Some(exact) = sweep_hooks::exact() {
            let hit = heading == exact;
            if hit {
                sweep_hooks::set_exact_hit();
            }
            return hit;
        }
    }
    if !section_wanted(heading, cx) {
        return false;
    }
    let filter = cx.global::<SectionFilter>();
    let lower = heading.to_lowercase();
    let mut matched = filter.matched.borrow_mut();
    for (index, section) in filter.sections.iter().enumerate() {
        if lower.contains(section) {
            matched[index] = true;
        }
    }
    true
}

/// Test-only hooks for the interaction sweep (`interaction_sweep`): heading
/// recording while a page enumerates its sections, and an exact-heading
/// matcher independent of the driver’s partial and comma-separated filters.
/// `interaction_sweep` is compiled into the lib's test target only, so in
/// the bin's test build the recording/exact entry points have no caller.
#[cfg(test)]
pub(crate) mod sweep_hooks {
    use std::cell::{Cell, RefCell};

    thread_local! {
        /// `Some` while recording: every `include_section` call appends its
        /// heading here and reports `false` so no section renders.
        static HEADINGS: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
        /// Exact heading the next preview mount must render, if any.
        static EXACT: RefCell<Option<String>> = const { RefCell::new(None) };
        /// Set once an `include_section` call matched `EXACT`.
        static EXACT_HIT: Cell<bool> = const { Cell::new(false) };
    }

    pub(crate) fn recording() -> bool {
        HEADINGS.with(|headings| headings.borrow().is_some())
    }

    pub(crate) fn start_recording() {
        HEADINGS.with(|headings| *headings.borrow_mut() = Some(Vec::new()));
    }

    pub(crate) fn push_heading(heading: &str) {
        HEADINGS.with(|headings| {
            if let Some(recorded) = headings.borrow_mut().as_mut() {
                recorded.push(heading.to_owned());
            }
        });
    }

    /// Ends recording and returns the headings in render order.
    pub(crate) fn take_headings() -> Vec<String> {
        HEADINGS.with(|headings| headings.borrow_mut().take().unwrap_or_default())
    }

    pub(crate) fn set_exact(heading: Option<&str>) {
        EXACT.with(|exact| {
            *exact.borrow_mut() = heading.map(str::to_owned);
        });
        EXACT_HIT.with(|hit| hit.set(false));
    }

    pub(crate) fn exact() -> Option<String> {
        EXACT.with(|exact| exact.borrow().clone())
    }

    pub(crate) fn set_exact_hit() {
        EXACT_HIT.with(|hit| hit.set(true));
    }

    pub(crate) fn exact_hit() -> bool {
        EXACT_HIT.with(|hit| hit.get())
    }
}

/// Shared with the poller; only a render can schedule its completion.
#[derive(Clone, Default)]
pub(crate) struct FrameAck(Rc<Cell<Option<bool>>>);

impl FrameAck {
    pub(crate) fn rendered(self, window: &Window, cx: &App) {
        let filter = cx.global::<SectionFilter>();
        let matched = filter.matched.clone();
        matched.borrow_mut().fill(false);
        let specimen = cx.try_global::<SpecimenFilter>().map(|filter| {
            filter.matched.set(false);
            (filter.key.is_some(), filter.matched.clone())
        });
        // In gpui-pre 0.3.3 callbacks run before the next draw. Scheduling
        // here, inside Gallery::render, places this after the current draw
        // and presentation; scheduling it from apply would be too early.
        window.on_next_frame(move |_, _| {
            let sections_match = matched.borrow().iter().all(|matched| *matched);
            let specimen_match =
                specimen.is_none_or(|(required, matched)| !required || matched.get());
            self.0.set(Some(sections_match && specimen_match));
        });
    }
}

/// One synthetic input step of an `input=` request, in window coordinates.
///
/// The steps go through `Window::dispatch_event` -- the path platform input
/// takes -- so hover, press, focus and keyboard modality behave as they do
/// for real input, on hosts where no posted-input driver exists.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    Move(gpui::Point<gpui::Pixels>),
    Drag(gpui::Point<gpui::Pixels>),
    Down(gpui::Point<gpui::Pixels>),
    Up(gpui::Point<gpui::Pixels>),
    Click(gpui::Point<gpui::Pixels>),
    Scroll(gpui::Point<gpui::Pixels>, gpui::Point<gpui::Pixels>),
    Key(String),
    Type(String),
    Exit,
    Wait(u64),
    /// An action at the center of the painted control named by `@<id>` or a
    /// semantic `@role=...&name=...` selector.
    ById(IdAction, Target),
}

/// What an `@` step names: an element id, or an accessible role and name.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Target {
    Id(String),
    Select(Selector),
}

impl From<&str> for Target {
    fn from(id: &str) -> Self {
        Self::Id(id.to_owned())
    }
}

/// A semantic selector, `role=<Role>&name=<Name>[&nth=<n>][&within=<id>]`.
///
/// Fields are joined by `&` (never whitespace or comma, so it survives the
/// whitespace-separated step list and the `@sel,delta` scroll form). In a
/// value, `_` is a space and `%XX` is a literal byte (`%5F` for `_`, `%26`
/// for `&`, `%2C` for `,`, `%25` for `%`). `role` and `name` compare exactly
/// and case-sensitively with the dump's `role` and `name`; `within` is an
/// element id that must appear among the control's named path segments;
/// `nth` is 1-based among the remaining matches in paint order.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Selector {
    role: Option<String>,
    name: Option<String>,
    nth: Option<usize>,
    within: Option<String>,
}

fn decode_value(raw: &str) -> Result<String, String> {
    let mut bytes = Vec::new();
    let mut input = raw.bytes();
    while let Some(byte) = input.next() {
        match byte {
            b'_' => bytes.push(b' '),
            b'%' => {
                let hex: Vec<u8> = input.by_ref().take(2).collect();
                let text = std::str::from_utf8(&hex).unwrap_or("");
                let value = (hex.len() == 2)
                    .then(|| u8::from_str_radix(text, 16).ok())
                    .flatten()
                    .ok_or_else(|| format!("bad %-escape in {raw}"))?;
                bytes.push(value);
            }
            other => bytes.push(other),
        }
    }
    String::from_utf8(bytes).map_err(|_| format!("not UTF-8 after decoding: {raw}"))
}

fn encode_value(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            ' ' => out.push('_'),
            '_' | '%' | '&' | ',' | '@' | '=' => out.push_str(&format!("%{:02X}", ch as u32)),
            c if c.is_whitespace() || c.is_control() => {
                let mut buf = [0u8; 4];
                for byte in c.encode_utf8(&mut buf).bytes() {
                    out.push_str(&format!("%{byte:02X}"));
                }
            }
            c => out.push(c),
        }
    }
    out
}

impl Selector {
    fn parse(text: &str) -> Result<Self, String> {
        let mut selector = Self::default();
        for part in text.split('&') {
            let (key, value) = part
                .split_once('=')
                .ok_or_else(|| format!("expected key=value in selector: {part}"))?;
            let value = decode_value(value)?;
            if value.is_empty() {
                return Err(format!("selector {key}= needs a value"));
            }
            let duplicate = || format!("selector repeats {key}");
            match key {
                "role" => selector.role.replace(value).map(|_| duplicate()),
                "name" => selector.name.replace(value).map(|_| duplicate()),
                "within" => selector.within.replace(value).map(|_| duplicate()),
                "nth" => {
                    let n: usize = value
                        .parse()
                        .ok()
                        .filter(|n| *n >= 1)
                        .ok_or_else(|| format!("nth is a 1-based number: {value}"))?;
                    selector.nth.replace(n).map(|_| duplicate())
                }
                _ => {
                    return Err(format!(
                        "unknown selector key {key} (role, name, nth, within)"
                    ))
                }
            }
            .map_or(Ok(()), Err)?;
        }
        if selector.role.is_none() && selector.name.is_none() {
            return Err("a selector needs role= or name=".to_owned());
        }
        if selector.within.as_deref() == Some("") {
            return Err("within= needs an id".to_owned());
        }
        Ok(selector)
    }

    /// Whether `control` satisfies role, name and within (not nth).
    fn matches(&self, control: &PaintedControl) -> bool {
        !control.bounds.is_empty()
            && self
                .role
                .as_deref()
                .is_none_or(|role| role_of(control) == role)
            && self
                .name
                .as_deref()
                .is_none_or(|name| control.node.label() == Some(name))
            && self
                .within
                .as_deref()
                .is_none_or(|within| named_path(&control.path).iter().any(|s| s == within))
    }

    /// The `@...` text a driver pastes after `click:`.
    fn render(&self) -> String {
        let mut parts = Vec::new();
        if let Some(role) = &self.role {
            parts.push(format!("role={}", encode_value(role)));
        }
        if let Some(name) = &self.name {
            parts.push(format!("name={}", encode_value(name)));
        }
        if let Some(within) = &self.within {
            parts.push(format!("within={}", encode_value(within)));
        }
        if let Some(nth) = self.nth {
            parts.push(format!("nth={nth}"));
        }
        format!("@{}", parts.join("&"))
    }
}

fn role_of(control: &PaintedControl) -> String {
    if control.is_separator {
        "Separator".to_owned()
    } else {
        format!("{:?}", control.node.role())
    }
}

/// The pointer action of an `@<id>` step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum IdAction {
    Move,
    Down,
    Up,
    Click,
    /// Scroll by this delta.
    Scroll(gpui::Point<gpui::Pixels>),
}

fn parse_id(arg: &str) -> Result<Option<Target>, String> {
    match arg.strip_prefix('@') {
        None => Ok(None),
        Some("") => Err("expected an id or selector after @".to_owned()),
        Some(text) if text.contains('=') => Ok(Some(Target::Select(Selector::parse(text)?))),
        Some(id) => Ok(Some(Target::Id(id.to_owned()))),
    }
}

fn parse_point(value: &str) -> Result<gpui::Point<gpui::Pixels>, String> {
    let (x, y) = value
        .split_once(',')
        .ok_or_else(|| format!("expected x,y: {value}"))?;
    let coordinate = |raw: &str| {
        raw.trim()
            .parse::<f32>()
            .map_err(|_| format!("bad coordinate: {raw}"))
    };
    Ok(gpui::point(
        gpui::px(coordinate(x)?),
        gpui::px(coordinate(y)?),
    ))
}

fn parse_steps(raw: &str) -> Result<Vec<Step>, String> {
    raw.split_whitespace()
        .map(|token| {
            let (verb, arg) = token.split_once(':').unwrap_or((token, ""));
            let by_id = |action| parse_id(arg).map(|id| id.map(|id| Step::ById(action, id)));
            if let Some(step) = match verb {
                "move" => by_id(IdAction::Move)?,
                "down" => by_id(IdAction::Down)?,
                "up" => by_id(IdAction::Up)?,
                "click" => by_id(IdAction::Click)?,
                _ => None,
            } {
                return Ok(step);
            }
            Ok(match verb {
                "move" => Step::Move(parse_point(arg)?),
                "drag" => Step::Drag(parse_point(arg)?),
                "down" => Step::Down(parse_point(arg)?),
                "up" => Step::Up(parse_point(arg)?),
                "click" => Step::Click(parse_point(arg)?),
                "scroll" | "scroll-x" => {
                    let (at, delta) = arg
                        .rsplit_once(',')
                        .ok_or_else(|| format!("expected x,y,delta: {arg}"))?;
                    let amount = delta
                        .parse::<f32>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .ok_or_else(|| format!("bad delta: {delta}"))?;
                    let (dx, dy) = if verb == "scroll-x" {
                        (amount, 0.)
                    } else {
                        (0., amount)
                    };
                    let delta = gpui::point(gpui::px(dx), gpui::px(dy));
                    match parse_id(at)? {
                        Some(id) => Step::ById(IdAction::Scroll(delta), id),
                        None => Step::Scroll(parse_point(at)?, delta),
                    }
                }
                "key" if !arg.is_empty() => Step::Key(arg.to_owned()),
                "type" if !arg.is_empty() => Step::Type(arg.replace('_', " ")),
                "exit" => Step::Exit,
                "wait" => Step::Wait(arg.parse().map_err(|_| format!("bad wait: {arg}"))?),
                _ => return Err(format!("unknown input step: {token}")),
            })
        })
        .collect()
}

pub(crate) fn dispatch_step(step: &Step, window: &mut Window, cx: &mut App) -> Result<(), String> {
    use gpui::{
        Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent,
        MouseUpEvent, PlatformInput, ScrollDelta, ScrollEvent,
    };
    let modifiers = Modifiers::default();
    let down = |position| {
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers,
            click_count: 1,
            first_mouse: false,
        })
    };
    let up = |position| {
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers,
            click_count: 1,
        })
    };
    let moved = |position, pressed_button| {
        PlatformInput::MouseMove(MouseMoveEvent {
            position,
            pressed_button,
            modifiers,
        })
    };
    match step {
        Step::Move(at) => {
            window.dispatch_event(moved(*at, None), cx);
        }
        Step::Drag(at) => {
            window.dispatch_event(moved(*at, Some(MouseButton::Left)), cx);
        }
        Step::Down(at) => {
            window.dispatch_event(down(*at), cx);
        }
        Step::Up(at) => {
            window.dispatch_event(up(*at), cx);
        }
        Step::Click(at) => {
            window.dispatch_event(moved(*at, None), cx);
            window.dispatch_event(down(*at), cx);
            window.dispatch_event(up(*at), cx);
        }
        Step::Scroll(at, delta) => {
            window.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position: *at,
                    delta: ScrollDelta::Pixels(*delta),
                    ..Default::default()
                }),
                cx,
            );
        }
        Step::Key(key) => {
            let keystroke = Keystroke::parse_with_os(key, cx.platform_info().os)
                .map_err(|error| format!("bad key {key}: {error:?}"))?;
            window.dispatch_keystroke(keystroke.clone(), cx);
            window.dispatch_event(PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }), cx);
        }
        Step::Type(text) => {
            for ch in text.chars() {
                let key = if ch == ' ' {
                    "space".to_owned()
                } else {
                    ch.to_string()
                };
                let mut keystroke = Keystroke::parse_with_os(&key, cx.platform_info().os)
                    .map_err(|error| format!("bad character {ch}: {error:?}"))?;
                keystroke.key_char = Some(ch.to_string());
                window.dispatch_keystroke(keystroke, cx);
            }
        }
        Step::Exit => {
            window.dispatch_event(
                PlatformInput::MouseExited(MouseExitEvent {
                    position: window.mouse_position(),
                    pressed_button: None,
                    modifiers,
                }),
                cx,
            );
        }
        Step::Wait(_) => {}
        Step::ById(action, target) => {
            let at = SEEN.with_borrow(|frame| resolve_target(frame, target))?;
            let step = match action {
                IdAction::Move => Step::Move(at),
                IdAction::Down => Step::Down(at),
                IdAction::Up => Step::Up(at),
                IdAction::Click => Step::Click(at),
                IdAction::Scroll(delta) => Step::Scroll(at, *delta),
            };
            return dispatch_step(&step, window, cx);
        }
    }
    Ok(())
}

thread_local! {
    /// The controls painted in the most recent frame, replaced by the
    /// observer after every draw. Only filled while a control file is active.
    static SEEN: RefCell<Vec<PaintedControl>> = const { RefCell::new(Vec::new()) };
}

fn remember_frame(controls: Vec<PaintedControl>, _: &Window) {
    SEEN.set(controls);
}

/// The element-id segments a driver can name: string ids, with or without an
/// integer or child suffix. View, focus-handle, integer and code-location
/// segments are internal and never match, and neither are the `module::Type`
/// names components give their own root element.
fn named_path(path: &[ElementId]) -> Vec<String> {
    path.iter()
        .filter(|segment| {
            matches!(
                segment,
                ElementId::Name(_) | ElementId::NamedInteger(..) | ElementId::NamedChild(..)
            )
        })
        .map(ToString::to_string)
        .filter(|name| !name.contains("::"))
        .collect()
}

/// Whether `wanted` names the control at `path`.
///
/// The control's own id is the last named segment of its path, so `@trigger`
/// matches a control whose last named segment is exactly `trigger` and never
/// its descendants. `@a/b` matches when the path's named segments end with
/// `a`, `b`, which tells apart repeated helpers that share a leaf id.
fn id_matches(path: &[ElementId], wanted: &str) -> bool {
    let named = named_path(path);
    if named.last().is_some_and(|last| last == wanted) {
        return true;
    }
    let wanted: Vec<&str> = wanted.split('/').collect();
    named.len() >= wanted.len()
        && named[named.len() - wanted.len()..]
            .iter()
            .zip(&wanted)
            .all(|(have, want)| have == want)
}

fn display_path(path: &[ElementId]) -> String {
    named_path(path).join("/")
}

/// Resolves `@<id>` against a painted frame to the center of its bounds.
///
/// Exactly one control must match; zero or several is an error naming up to
/// ten candidates.
pub(crate) fn resolve_id(
    controls: &[PaintedControl],
    id: &str,
) -> Result<gpui::Point<gpui::Pixels>, String> {
    const LISTED: usize = 10;
    let hits: Vec<&PaintedControl> = controls
        .iter()
        .filter(|control| !control.bounds.is_empty() && id_matches(&control.path, id))
        .collect();
    match hits.as_slice() {
        [one] => Ok(one.bounds.center()),
        [] => {
            let needle = id.to_lowercase();
            let mut near: Vec<String> = controls
                .iter()
                .map(|control| display_path(&control.path))
                .filter(|path| !path.is_empty() && path.to_lowercase().contains(&needle))
                .collect();
            near.dedup();
            near.truncate(LISTED);
            Err(if near.is_empty() {
                format!(
                    "no painted control matches @{id} ({} painted)",
                    controls.len()
                )
            } else {
                format!(
                    "no painted control matches @{id}; similar: {}",
                    near.join(", ")
                )
            })
        }
        many => {
            let listed: Vec<String> = many
                .iter()
                .take(LISTED)
                .map(|control| display_path(&control.path))
                .collect();
            Err(format!(
                "@{id} matches {} controls; qualify it as a/b: {}{}",
                many.len(),
                listed.join(", "),
                if many.len() > LISTED { ", ..." } else { "" }
            ))
        }
    }
}

/// Resolves an `@` target of either kind to the center of its bounds.
pub(crate) fn resolve_target(
    controls: &[PaintedControl],
    target: &Target,
) -> Result<gpui::Point<gpui::Pixels>, String> {
    match target {
        Target::Id(id) => resolve_id(controls, id),
        Target::Select(selector) => resolve_selector(controls, selector),
    }
}

/// Resolves a semantic selector. Exactly one control must match (after `nth`,
/// when given); zero or several is an error listing up to ten candidates with
/// role and name, never a guess.
pub(crate) fn resolve_selector(
    controls: &[PaintedControl],
    selector: &Selector,
) -> Result<gpui::Point<gpui::Pixels>, String> {
    const LISTED: usize = 10;
    let wanted = selector.render();
    let hits: Vec<&PaintedControl> = controls.iter().filter(|c| selector.matches(c)).collect();
    let describe = |list: &[&PaintedControl]| {
        list.iter()
            .take(LISTED)
            .map(|c| {
                let mut text = format!("{} | {}", role_of(c), c.node.label().unwrap_or(""));
                if let Some(path) = Some(display_path(&c.path)).filter(|p| !p.is_empty()) {
                    text.push_str(&format!(" ({path})"));
                }
                text
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    if let Some(n) = selector.nth {
        return match hits.get(n - 1) {
            Some(control) => Ok(control.bounds.center()),
            None => Err(format!(
                "{wanted}: nth={n} but only {} controls match{}",
                hits.len(),
                if hits.is_empty() {
                    String::new()
                } else {
                    format!(": {}", describe(&hits))
                }
            )),
        };
    }
    match hits.as_slice() {
        [one] => Ok(one.bounds.center()),
        [] => {
            // Show controls sharing the role or the name as near misses.
            let near: Vec<&PaintedControl> = controls
                .iter()
                .filter(|c| {
                    !c.bounds.is_empty()
                        && (selector.role.as_deref().is_some_and(|r| role_of(c) == r)
                            || selector
                                .name
                                .as_deref()
                                .is_some_and(|n| c.node.label() == Some(n)))
                })
                .collect();
            Err(if near.is_empty() {
                format!(
                    "no painted control matches {wanted} ({} painted)",
                    controls.len()
                )
            } else {
                format!(
                    "no painted control matches {wanted}; same role or name: {}",
                    describe(&near)
                )
            })
        }
        many => Err(format!(
            "{wanted} matches {} controls; add nth=<n> or within=<id>: {}{}",
            many.len(),
            describe(many),
            if many.len() > LISTED { "; ..." } else { "" }
        )),
    }
}

/// The stable `@...` selector for each painted control, in order: role and
/// name, plus `nth` when other controls share both. `None` for hidden ones.
fn selectors_for(controls: &[PaintedControl]) -> Vec<Option<String>> {
    controls
        .iter()
        .map(|control| {
            if control.bounds.is_empty() {
                return None;
            }
            let mut selector = Selector {
                role: Some(role_of(control)),
                name: control
                    .node
                    .label()
                    .filter(|n| !n.is_empty())
                    .map(str::to_owned),
                ..Selector::default()
            };
            let twins: Vec<&PaintedControl> =
                controls.iter().filter(|c| selector.matches(c)).collect();
            if twins.len() > 1 {
                selector.nth = twins
                    .iter()
                    .position(|c| std::ptr::eq(*c, control))
                    .map(|i| i + 1);
            }
            Some(selector.render())
        })
        .collect()
}

/// The index of the control holding keyboard focus. A list and its active
/// option share a handle; prefer the option.
fn focused_control(controls: &[PaintedControl], window: &Window) -> Option<usize> {
    controls
        .iter()
        .enumerate()
        .filter(|(_, control)| {
            control
                .focus
                .as_ref()
                .and_then(|weak| weak.upgrade())
                .is_some_and(|focus| focus.is_focused(window))
        })
        .min_by_key(|(_, control)| control.node.role() != gpui::accesskit::Role::ListBoxOption)
        .map(|(index, _)| index)
}

/// The `state=1` dump. Schema (`gallery.md` documents it for drivers):
/// `seq`, `page`, `section` (comma-joined filters), `theme`, `focused` (the
/// focused control's id path, or null) and `controls`, each with `path` (named
/// element-id segments), `id` (the last one, what `@id` matches), `role`,
/// `name`, `selector` (stable `@role=..&name=..[&nth=n]`, entity-number free), `bounds` (`[x, y, width, height]` in window points), `focused`,
/// and, when set, `description`, `value`, `disabled`, `readonly`, `required`,
/// `invalid`, `expanded`, `selected`, `toggled`, `haspopup`, `valuenow`,
/// `valuemin`, `valuemax`.
pub(crate) fn state_json(
    seq: &str,
    page: &str,
    section: &str,
    theme: &str,
    controls: &[PaintedControl],
    window: &Window,
) -> serde_json::Value {
    use serde_json::{json, Value};
    let focused = focused_control(controls, window);
    let selectors = selectors_for(controls);
    let rows: Vec<Value> = controls
        .iter()
        .enumerate()
        .map(|(index, control)| {
            let n = &control.node;
            let b = control.bounds;
            let path = named_path(&control.path);
            let mut row = json!({
                "id": path.last(),
                "path": path,
                "role": if control.is_separator { "Separator".to_owned() } else { format!("{:?}", n.role()) },
                "name": n.label(),
                "selector": selectors[index],
                "bounds": [f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height)],
                "focused": focused == Some(index),
                "description": n.description(),
                "value": n.value(),
                "disabled": n.is_disabled().then_some(true),
                "readonly": n.is_read_only().then_some(true),
                "required": n.is_required().then_some(true),
                "invalid": n.invalid().map(|v| format!("{v:?}").to_lowercase()),
                "expanded": n.is_expanded(),
                "selected": n.is_selected(),
                "toggled": n.toggled().map(|v| format!("{v:?}").to_lowercase()),
                "haspopup": n.has_popup().map(|v| format!("{v:?}").to_lowercase()),
                "valuenow": n.numeric_value(),
                "valuemin": n.min_numeric_value(),
                "valuemax": n.max_numeric_value(),
            });
            if let Value::Object(map) = &mut row {
                map.retain(|_, value| !value.is_null());
            }
            row
        })
        .collect();
    json!({
        "seq": seq,
        "page": page,
        "section": section,
        "theme": theme,
        "focused": focused.map(|index| named_path(&controls[index].path)),
        "controls": rows,
    })
}

#[derive(Debug)]
pub(crate) struct Request {
    seq: String,
    page: Option<Page>,
    section: String,
    dark: bool,
    overlays: bool,
    reset: bool,
    preview: Option<bool>,
    reduce_motion: Option<bool>,
    specimen: Option<String>,
    input: Vec<Step>,
    /// Write `<control-stem>.state.json` after the acknowledged frame.
    state: bool,
    /// Only `seq` and `input`: the steps continue the current view (an open
    /// menu, a typed value) instead of re-applying page, section and overlays.
    input_only: bool,
}

impl Request {
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let mut request = Self {
            seq: String::new(),
            page: None,
            section: String::new(),
            dark: false,
            overlays: false,
            reset: false,
            preview: None,
            reduce_motion: None,
            specimen: None,
            input: Vec::new(),
            state: false,
            input_only: false,
        };
        let mut seen = HashSet::new();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let (key, value) = line.split_once('=').ok_or("expected key=value")?;
            let (key, value) = (key.trim(), value.trim());
            if !seen.insert(key) {
                return Err(format!("duplicate key: {key}"));
            }
            match key {
                "seq" => request.seq = value.to_owned(),
                "page" => {
                    request.page = Some(
                        crate::page_named(value).ok_or_else(|| format!("unknown page: {value}"))?,
                    );
                }
                "section" => request.section = value.to_owned(),
                "theme" => request.dark = choice(value, "light", "dark", key)?,
                "overlays" => request.overlays = choice(value, "0", "1", key)?,
                "reset" => request.reset = choice(value, "0", "1", key)?,
                "preview" => request.preview = Some(choice(value, "gallery", "component", key)?),
                "motion" => request.reduce_motion = Some(choice(value, "full", "reduce", key)?),
                "specimen" => {
                    if value.is_empty() {
                        return Err("specimen must be nonempty".to_owned());
                    }
                    request.specimen = Some(value.to_owned());
                }
                "input" => request.input = parse_steps(value)?,
                "state" => request.state = choice(value, "0", "1", key)?,
                _ => return Err(format!("unknown key: {key}")),
            }
        }
        if request.seq.is_empty() {
            return Err("seq must be nonempty".to_owned());
        }
        if request.specimen.is_some() && request.preview != Some(true) {
            return Err("specimen requires preview=component".to_owned());
        }
        request.input_only = seen
            .iter()
            .all(|key| matches!(*key, "seq" | "input" | "state"));
        Ok(request)
    }
}

fn choice(value: &str, no: &str, yes: &str, key: &str) -> Result<bool, String> {
    match value {
        value if value == no => Ok(false),
        value if value == yes => Ok(true),
        _ => Err(format!("{key} must be {no} or {yes}")),
    }
}

/// A sibling temporary file keeps readers from seeing a partial sequence.
fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let mut name = path.as_os_str().to_owned();
    name.push(format!(
        ".{}-{}.tmp",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    let temporary = PathBuf::from(name);
    // Close the temporary file before renaming it, including on Windows.
    let result = {
        let mut file = std::fs::File::create_new(&temporary)?;
        file.write_all(text.as_bytes())
            .and_then(|()| file.sync_all())
    };
    let result = result.and_then(|()| std::fs::rename(&temporary, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result
}

fn report_error(path: &Path, text: &str, message: &str) {
    let seq = text
        .lines()
        .find_map(|line| {
            let (key, value) = line.trim_start_matches('\u{feff}').split_once('=')?;
            (key.trim() == "seq").then(|| value.trim())
        })
        .unwrap_or("");
    if let Err(error) = write_atomic(path, &format!("seq={seq}\nerror={message}\n")) {
        eprintln!("gallery control could not report {message}: {error}");
    }
}

// An occluded macOS window can stop receiving display-link callbacks.
// Drive its normal GPUI scene and frame callbacks, including during input
// pauses. Read the scene back through the platform Metal renderer.
#[cfg(all(target_os = "macos", feature = "native-capture"))]
pub fn capture_ms() -> Option<u64> {
    std::env::var("HEROGPUI_CAPTURE_MS").ok()?.parse().ok()
}

#[cfg(not(all(target_os = "macos", feature = "native-capture")))]
pub fn capture_ms() -> Option<u64> {
    None
}

#[cfg(all(target_os = "macos", feature = "native-capture"))]
struct FrameTrace {
    start: std::time::Instant,
    step: usize,
    bytes: usize,
    frames: Vec<(usize, u128, image::RgbaImage)>,
}

#[cfg(all(target_os = "macos", feature = "native-capture"))]
impl FrameTrace {
    fn new() -> Self {
        Self {
            start: std::time::Instant::now(),
            step: 0,
            bytes: 0,
            frames: Vec::new(),
        }
    }

    fn push(&mut self, time: u128, frame: image::RgbaImage) -> Result<(), String> {
        // Encode after settling so PNG compression never stalls a transition.
        self.bytes += frame.len();
        if self.bytes > 512 * 1024 * 1024 {
            return Err(
                "frame trace exceeds 512 MiB; shorten the input or reduce --window-size".into(),
            );
        }
        self.frames.push((self.step, time, frame));
        Ok(())
    }

    fn save(self, path: &Path) -> Result<(), String> {
        let dir = path.with_extension("frames");
        std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
        let mut index = String::from("frame,step,elapsed_us\n");
        for (i, (step, time, frame)) in self.frames.into_iter().enumerate() {
            let name = format!("{i:04}.png");
            frame.save(dir.join(&name)).map_err(|e| e.to_string())?;
            index.push_str(&format!("{name},{step},{time}\n"));
        }
        write_atomic(&dir.join("frames.csv"), &index).map_err(|e| e.to_string())
    }
}

#[cfg(all(target_os = "macos", feature = "native-capture"))]
async fn drive_frames(
    cx: &mut AsyncApp,
    handle: WindowHandle<Gallery>,
    ms: u64,
    output: Option<&Path>,
    mut trace: Option<&mut FrameTrace>,
) -> Result<(), String> {
    let started = std::time::Instant::now();
    let duration = Duration::from_millis(ms);
    loop {
        let done = started.elapsed() >= duration;
        gpui::AppContext::update_window(cx, handle.into(), |_, window, cx| {
            window.simulate_next_frame(cx);
            window.draw(cx).clear(cx);
            if trace.is_some() || (done && output.is_some()) {
                let time = trace.as_ref().map(|t| t.start.elapsed().as_micros());
                let image = window.render_to_image().map_err(|e| e.to_string())?;
                if let Some(path) = output.filter(|_| done) {
                    image
                        .save(path.with_extension("png"))
                        .map_err(|e| e.to_string())?;
                    write_atomic(
                        &path.with_extension("scale"),
                        &window.scale_factor().to_string(),
                    )
                    .map_err(|e| e.to_string())?;
                }
                if let (Some(trace), Some(time)) = (trace.as_deref_mut(), time) {
                    trace.push(time, image)?;
                }
            }
            Ok::<_, String>(())
        })
        .map_err(|e| e.to_string())??;
        if done {
            return Ok(());
        }
        cx.background_executor()
            .timer(
                duration
                    .saturating_sub(started.elapsed())
                    .min(Duration::from_millis(16)),
            )
            .await;
    }
}

/// Starts the poll loop, if `HEROGPUI_CONTROL` names a file.
pub fn spawn(window: WindowHandle<Gallery>, cx: &mut App) {
    let Ok(path) = std::env::var("HEROGPUI_CONTROL") else {
        return;
    };
    let path = PathBuf::from(path);
    let ack = path.with_extension("ack");
    let error = path.with_extension("error");
    let capture = capture_ms();
    if capture.is_some()
        && (path == path.with_extension("png") || path == path.with_extension("scale"))
    {
        eprintln!("capture control file cannot use .png or .scale");
        return;
    }
    if path == ack || path == error {
        eprintln!("HEROGPUI_CONTROL must use a different extension from .ack and .error");
        return;
    }
    // Record the painted controls so `@id` steps and `state=1` can use them.
    // Installed only here: without a control file nothing is observed. A
    // redraw publishes the first frame, which was drawn before this ran.
    cx.set_global(Observer(remember_frame));
    let _ = window.update(cx, |_, _, cx| cx.notify());
    let state_path = path.with_extension("state.json");
    cx.spawn(async move |cx: &mut AsyncApp| {
        let mut last = String::new();
        let mut pending: Option<(String, FrameAck, Vec<Step>, bool)> = None;
        #[cfg(all(target_os = "macos", feature = "native-capture"))]
        let mut trace = None;
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(if capture.is_some() {
                    5
                } else {
                    120
                }))
                .await;
            if cx.update(|cx| window.entity(cx).is_err()) {
                break;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if text != last {
                last = text.clone();
                pending = None;
                match Request::parse(&text) {
                    Ok(mut request) => {
                        #[cfg(all(target_os = "macos", feature = "native-capture"))]
                        {
                            trace = (capture.is_some()
                                && std::env::var("HEROGPUI_CAPTURE_FRAMES").as_deref() == Ok("1"))
                            .then(FrameTrace::new);
                        }
                        let completion = FrameAck::default();
                        let seq = request.seq.clone();
                        let input = std::mem::take(&mut request.input);
                        let want_state = request.state;
                        if request.input_only {
                            completion.0.set(Some(true));
                        } else if !cx.update(|cx| apply(request, window, completion.clone(), cx)) {
                            break;
                        }
                        pending = Some((seq, completion, input, want_state));
                    }
                    Err(message) => report_error(&error, &text, &message),
                }
            }
            if let Some((seq, completion, input, want_state)) = &mut pending {
                #[cfg(all(target_os = "macos", feature = "native-capture"))]
                if capture.is_some() && completion.0.get().is_none() {
                    if let Err(message) = drive_frames(cx, window, 0, None, trace.as_mut()).await {
                        report_error(&error, &text, &message);
                        pending = None;
                    }
                    continue;
                }
                if let Some(matched) = completion.0.get() {
                    if !matched {
                        report_error(&error, &text, "section did not match the requested page");
                        pending = None;
                    } else if !input.is_empty() {
                        // Each step gets its own frames, so a hover style or
                        // a press animation is drawn between steps exactly as
                        // it would be between two real events.
                        let mut failed = None;
                        for step in std::mem::take(input) {
                            let pause = match step {
                                Step::Wait(ms) => ms,
                                _ => 48,
                            };
                            // `update_window`, not `WindowHandle::update`: the
                            // latter leases the gallery root for the whole
                            // dispatch, and any listener that updates it would
                            // then panic on a double lease.
                            let dispatched = gpui::AppContext::update_window(
                                cx,
                                window.into(),
                                |_, window, cx| dispatch_step(&step, window, cx),
                            );
                            match dispatched {
                                Ok(Ok(())) => {}
                                Ok(Err(message)) => {
                                    failed = Some(message);
                                    break;
                                }
                                Err(_) => return,
                            }
                            #[cfg(all(target_os = "macos", feature = "native-capture"))]
                            if capture.is_some() {
                                if let Some(trace) = &mut trace {
                                    trace.step += 1;
                                }
                                if let Err(message) =
                                    drive_frames(cx, window, pause, None, trace.as_mut()).await
                                {
                                    failed = Some(message);
                                    break;
                                }
                                continue;
                            }
                            cx.background_executor()
                                .timer(Duration::from_millis(pause))
                                .await;
                        }
                        if let Some(message) = failed {
                            report_error(&error, &text, &message);
                            pending = None;
                            continue;
                        }
                        let after = FrameAck::default();
                        let armed = window.update(cx, |gallery, _, cx| {
                            gallery.control_frame = Some(after.clone());
                            cx.notify();
                        });
                        if armed.is_err() {
                            return;
                        }
                        *completion = after;
                    } else {
                        #[cfg(all(target_os = "macos", feature = "native-capture"))]
                        if let Some(ms) = capture {
                            let result =
                                drive_frames(cx, window, ms, Some(&path), trace.as_mut()).await;
                            if let Err(message) = result.and_then(|_| {
                                trace.take().map_or(Ok(()), |trace| trace.save(&path))
                            }) {
                                report_error(&error, &text, &message);
                                pending = None;
                                continue;
                            }
                        }
                        if *want_state {
                            let dump = window.update(cx, |gallery, window, cx| {
                                let section = cx.global::<SectionFilter>().sections.join(",");
                                SEEN.with_borrow(|controls| {
                                    state_json(
                                        seq,
                                        gallery.page.title(),
                                        &section,
                                        &cx.theme().id,
                                        controls,
                                        window,
                                    )
                                })
                            });
                            let Ok(dump) = dump else { return };
                            let json = serde_json::to_string_pretty(&dump).unwrap_or_default();
                            if let Err(message) = write_atomic(&state_path, &json) {
                                report_error(&error, &text, &message.to_string());
                                pending = None;
                                continue;
                            }
                        }
                        if let Err(error) = write_atomic(&ack, seq) {
                            eprintln!("gallery control could not acknowledge {seq}: {error}");
                        } else {
                            pending = None;
                        }
                    }
                }
            }
        }
    })
    .detach();
}

pub(crate) fn apply(
    request: Request,
    window: WindowHandle<Gallery>,
    completion: FrameAck,
    cx: &mut App,
) -> bool {
    window
        .update(cx, |gallery, window, cx| {
            let page = request.page.unwrap_or(gallery.page);
            set_section_filter(&request.section, cx);
            set_specimen_filter(request.specimen.as_deref(), cx);
            // `theme=` names a base theme, not an appearance: a capture that
            // asks for `light` must not keep a light preset the navbar picker
            // left active.
            let base = if request.dark { "dark" } else { "light" };
            if cx.theme().id != base {
                let _ = herogpui_theme::use_theme(base, cx);
            }
            if let Some(preview) = request.preview {
                set_preview_only(preview, cx);
            }
            if let Some(reduce) = request.reduce_motion {
                cx.set_reduce_motion(reduce);
            }
            if request.reset {
                window.blur(cx);
                herogpui_components::extend::set_focus_visible(false, cx);
                gallery.reset_demo_toasts();
                gallery.picker_loads.clear();
                gallery.order_submission = None;
                gallery.color_submission = None;
                gallery.search_submission = None;
                gallery.prompt_submission = None;
                gallery.table_load = None;
                Gallery::reset_shared_demo_state(cx);
                window.replace_root(cx, |_, cx| {
                    let mut fresh = Gallery::new(cx);
                    fresh.set_initial_page(page);
                    fresh.set_overlays_open(request.overlays);
                    fresh.control_frame = Some(completion);
                    fresh
                });
            } else {
                gallery.set_initial_page(page);
                gallery.set_overlays_open(request.overlays);
                gallery.control_frame = Some(completion);
                cx.notify();
            }
        })
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{prelude::*, Focusable, TestAppContext};
    use herogpui_theme::ThemeProvider;

    #[test]
    fn scroll_steps_preserve_axis_and_direction() {
        let at = parse_point("20,50").unwrap();
        assert_eq!(
            parse_steps("scroll:20,50,-30 scroll-x:20,50,40").unwrap(),
            vec![
                Step::Scroll(at, parse_point("0,-30").unwrap()),
                Step::Scroll(at, parse_point("40,0").unwrap())
            ]
        );
        for bad in ["scroll-x:20,50", "scroll-x:20,50,NaN", "scroll:20,50,inf"] {
            assert!(parse_steps(bad).is_err());
        }
    }

    #[test]
    fn id_steps_parse_beside_coordinate_steps() {
        let at = parse_point("20,50").unwrap();
        assert_eq!(
            parse_steps("click:@trigger move:@a/b down:@x up:@x click:3,4 scroll:@list,-30 scroll-x:@list,40")
                .unwrap(),
            vec![
                Step::ById(IdAction::Click, "trigger".into()),
                Step::ById(IdAction::Move, "a/b".into()),
                Step::ById(IdAction::Down, "x".into()),
                Step::ById(IdAction::Up, "x".into()),
                Step::Click(parse_point("3,4").unwrap()),
                Step::ById(IdAction::Scroll(parse_point("0,-30").unwrap()), "list".into()),
                Step::ById(IdAction::Scroll(parse_point("40,0").unwrap()), "list".into()),
            ]
        );
        assert_eq!(parse_steps("move:20,50").unwrap(), vec![Step::Move(at)]);
        for bad in ["click:@", "scroll:@list", "scroll:@list,NaN", "scroll:@,5"] {
            assert!(parse_steps(bad).is_err(), "{bad:?} must fail");
        }
        let request = Request::parse("seq=1\ninput=click:@x\nstate=1").unwrap();
        assert!(request.state && request.input_only);
        assert!(Request::parse("seq=1\nstate=yes").is_err());
    }

    fn fake_control(path: &[&str], x: f32, y: f32, w: f32, h: f32) -> PaintedControl {
        PaintedControl {
            path: path
                .iter()
                .map(|name| match name.split_once('#') {
                    Some((name, n)) => ElementId::NamedInteger(
                        gpui::SharedString::from(name.to_owned()),
                        n.parse().unwrap(),
                    ),
                    None => ElementId::Name(gpui::SharedString::from(name.to_owned())),
                })
                .collect(),
            bounds: gpui::Bounds {
                origin: gpui::point(gpui::px(x), gpui::px(y)),
                size: gpui::size(gpui::px(w), gpui::px(h)),
            },
            node: gpui::accesskit::Node::new(gpui::accesskit::Role::Button),
            is_separator: false,
            focus: None,
        }
    }

    #[test]
    fn id_resolution_requires_exactly_one_painted_match() {
        let mut controls = vec![
            // A container and its descendants: the id names the last segment only.
            fake_control(&["root", "combo", "trigger"], 100., 200., 40., 20.),
            fake_control(&["root", "combo", "trigger", "icon"], 100., 200., 10., 10.),
            // A component's own type-name root is not an id a driver can name.
            fake_control(&["pkg::Widget", "typed"], 7., 7., 2., 2.),
            fake_control(&["root", "menu#3", "item"], 0., 0., 10., 10.),
            fake_control(&["root", "menu#4", "item"], 0., 50., 10., 10.),
            // Hidden: zero bounds never count as a candidate.
            fake_control(&["root", "ghost"], 0., 0., 0., 0.),
        ];
        // One match: the center of its bounds.
        assert_eq!(
            resolve_id(&controls, "trigger").unwrap(),
            gpui::point(gpui::px(120.), gpui::px(210.))
        );
        // A qualified suffix, including an integer-suffixed segment.
        assert_eq!(
            resolve_id(&controls, "menu-4/item").unwrap(),
            gpui::point(gpui::px(5.), gpui::px(55.))
        );
        assert_eq!(
            resolve_id(&controls, "combo/trigger").unwrap(),
            gpui::point(gpui::px(120.), gpui::px(210.))
        );
        // Zero matches name similar ids, or the count painted.
        let none = resolve_id(&controls, "trig").unwrap_err();
        assert!(none.contains("no painted control matches @trig"), "{none}");
        assert!(none.contains("root/combo/trigger"), "{none}");
        let unknown = resolve_id(&controls, "zzz").unwrap_err();
        assert!(unknown.contains("6 painted"), "{unknown}");
        assert!(resolve_id(&controls, "pkg::Widget").is_err());
        assert_eq!(
            resolve_id(&controls, "typed").unwrap(),
            gpui::point(gpui::px(8.), gpui::px(8.))
        );
        let ghost = resolve_id(&controls, "ghost").unwrap_err();
        assert!(ghost.contains("no painted control"), "{ghost}");
        // Many matches are an error, never a guess, and list at most ten.
        let many = resolve_id(&controls, "item").unwrap_err();
        assert!(many.contains("matches 2 controls"), "{many}");
        for i in 0..12 {
            controls.push(fake_control(&["row", "cell"], 0., i as f32, 4., 4.));
        }
        let many = resolve_id(&controls, "cell").unwrap_err();
        assert!(many.contains("matches 12 controls"), "{many}");
        assert_eq!(many.matches("row/cell").count(), 10, "{many}");
        assert!(many.ends_with(", ..."), "{many}");
        // Internal segment kinds never match.
        assert!(resolve_id(&controls, "view-1").is_err());
    }

    fn labeled(path: &[&str], role: gpui::accesskit::Role, name: &str, y: f32) -> PaintedControl {
        let mut control = fake_control(path, 0., y, 10., 10.);
        let mut node = gpui::accesskit::Node::new(role);
        node.set_label(name);
        control.node = node;
        control
    }

    #[test]
    fn selector_steps_parse_and_round_trip() {
        use gpui::accesskit::Role;
        let steps = parse_steps(
            "click:@role=Button&name=Show_suggestions scroll:@role=List&nth=2,-30 click:@name=Cat",
        )
        .unwrap();
        assert_eq!(
            steps[0],
            Step::ById(
                IdAction::Click,
                Target::Select(Selector {
                    role: Some("Button".into()),
                    name: Some("Show suggestions".into()),
                    ..Selector::default()
                })
            )
        );
        assert!(matches!(
            &steps[1],
            Step::ById(
                IdAction::Scroll(_),
                Target::Select(Selector { nth: Some(2), .. })
            )
        ));
        assert!(matches!(&steps[2], Step::ById(_, Target::Select(_))));
        // Escapes survive a render/parse round trip.
        let tricky = labeled(&["a"], Role::Button, "a_b&c,d 100%", 0.);
        let rendered = selectors_for(&[tricky])[0].clone().unwrap();
        assert_eq!(rendered, "@role=Button&name=a%5Fb%26c%2Cd_100%25");
        let Target::Select(parsed) = parse_id(&rendered).unwrap().unwrap() else {
            panic!("not a selector")
        };
        assert_eq!(parsed.name.as_deref(), Some("a_b&c,d 100%"));
        for bad in [
            "click:@role=",
            "click:@role=Button&role=Link",
            "click:@nth=2",
            "click:@name=x&nth=0",
            "click:@name=x&bogus=1",
            "click:@name=x&within=",
            "click:@name=%zz",
            "click:@name",
        ] {
            let result = parse_steps(bad);
            // A bare `@name` is an id, not a selector.
            if bad == "click:@name" {
                assert!(result.is_ok());
            } else {
                assert!(result.is_err(), "{bad:?} must fail");
            }
        }
    }

    #[test]
    fn selector_resolution_requires_exactly_one_match() {
        use gpui::accesskit::Role;
        let controls = vec![
            labeled(
                &["root", "combo", "trigger"],
                Role::Button,
                "Show suggestions",
                10.,
            ),
            labeled(&["root", "list", "opt"], Role::ListBoxOption, "Cat", 40.),
            labeled(&["root", "list", "opt"], Role::ListBoxOption, "Dog", 60.),
            labeled(&["root", "a", "close"], Role::Button, "Close", 80.),
            labeled(&["root", "b", "close"], Role::Button, "Close", 100.),
        ];
        let select = |text: &str| match parse_id(text).unwrap().unwrap() {
            Target::Select(selector) => resolve_selector(&controls, &selector),
            Target::Id(_) => panic!("not a selector"),
        };
        let at = |y: f32| gpui::point(gpui::px(5.), gpui::px(y + 5.));
        assert_eq!(
            select("@role=Button&name=Show_suggestions").unwrap(),
            at(10.)
        );
        assert_eq!(select("@name=Cat").unwrap(), at(40.));
        assert_eq!(select("@role=ListBoxOption&name=Dog").unwrap(), at(60.));
        // Ambiguity is an error listing role and name, until disambiguated.
        let many = select("@role=Button&name=Close").unwrap_err();
        assert!(many.contains("matches 2 controls"), "{many}");
        assert!(many.contains("Button | Close"), "{many}");
        let many = select("@role=ListBoxOption").unwrap_err();
        assert!(
            many.contains("ListBoxOption | Cat") && many.contains("ListBoxOption | Dog"),
            "{many}"
        );
        assert_eq!(select("@role=Button&name=Close&nth=2").unwrap(), at(100.));
        assert_eq!(select("@name=Close&within=a").unwrap(), at(80.));
        let out = select("@role=Button&name=Close&nth=3").unwrap_err();
        assert!(out.contains("only 2 controls"), "{out}");
        // No match names controls sharing the role or the name.
        let none = select("@role=Button&name=Hide").unwrap_err();
        assert!(
            none.contains("no painted control matches") && none.contains("Button | Close"),
            "{none}"
        );
        let nothing = select("@role=Slider").unwrap_err();
        assert!(nothing.contains("5 painted"), "{nothing}");
        // Matching is exact and case-sensitive.
        assert!(select("@name=cat").is_err());
        // The dump's selector resolves back to its own control.
        for (index, selector) in selectors_for(&controls).into_iter().enumerate() {
            let selector = selector.unwrap();
            assert_eq!(
                select(&selector).unwrap(),
                controls[index].bounds.center(),
                "{selector}"
            );
        }
        let selectors: Vec<String> = selectors_for(&controls).into_iter().flatten().collect();
        assert_eq!(selectors[0], "@role=Button&name=Show_suggestions");
        assert_eq!(selectors[3], "@role=Button&name=Close&nth=1");
        assert_eq!(selectors[4], "@role=Button&name=Close&nth=2");
    }

    #[gpui::test]
    fn observer_does_not_change_the_painted_scene(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let mut visual = gpui::VisualTestContext::from_window(window.into(), cx);
        let scene = |visual: &mut gpui::VisualTestContext| {
            visual.update(|window, cx| {
                // A new frame from the gallery root, as a request would cause.
                window.refresh();
                window.draw(cx).clear(cx);
                format!(
                    "{:?}|{:?}",
                    window.painted_quads(),
                    window.painted_underlines()
                )
            })
        };
        for _ in 0..3 {
            scene(&mut visual);
        }
        let without = scene(&mut visual);
        visual.update(|_, cx| cx.set_global(Observer(remember_frame)));
        for _ in 0..3 {
            scene(&mut visual);
        }
        let with = scene(&mut visual);
        assert!(
            without.contains("Quad"),
            "the scene must contain painted quads"
        );
        assert_eq!(without, with, "installing the observer changed what paints");
        // And the observer did record the page's controls.
        assert!(SEEN.with_borrow(|controls| !controls.is_empty()));
    }

    fn open_gallery(cx: &mut TestAppContext) -> WindowHandle<Gallery> {
        cx.update(|cx| {
            ThemeProvider::init(cx);
            set_section_filter("", cx);
            set_specimen_filter(None, cx);
            set_preview_only(true, cx);
            cx.set_reduce_motion(true);
        });
        cx.add_window(|_, cx| {
            let mut gallery = Gallery::new(cx);
            gallery.set_initial_page(Page::Button);
            gallery
        })
    }

    #[gpui::test]
    fn plain_stage_is_opt_in_and_survives_gallery_replacement(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        cx.update(|cx| {
            assert!(cx.try_global::<PlainStage>().is_none());
            use_plain_stage(cx);
            let request = Request::parse("seq=stage\npage=Button\nsection=Usage\nreset=1").unwrap();
            assert!(apply(request, window, FrameAck::default(), cx));
            assert!(cx.try_global::<PlainStage>().is_some());
        });
    }

    #[gpui::test]
    fn reference_time_survives_gallery_replacement(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        cx.update(|cx| {
            assert!(cx.try_global::<CaptureTime>().is_none());
            use_reference_time(cx);
            let request =
                Request::parse("seq=clock\npage=Time Field\nsection=Disabled State\nreset=1")
                    .unwrap();
            assert!(apply(request, window, FrameAck::default(), cx));
            window.entity(cx).unwrap().read_with(cx, |gallery, cx| {
                assert_eq!(gallery.demo_now(cx), herogpui_components::Time::new(12, 0));
                assert_eq!(gallery.demo_today(cx), REFERENCE_TODAY);
            });
        });
    }

    #[test]
    fn requests_validate_before_they_can_change_the_gallery() {
        let request = Request::parse("\u{feff} seq = one\r\npage=Select\r\nsection=Usage\nreset=1\npreview=component\nmotion=reduce\ntheme=dark\noverlays=1").unwrap();
        assert_eq!(request.seq, "one");
        assert_eq!(request.page, Some(Page::Select));
        assert_eq!(request.section, "Usage");
        assert!(request.dark && request.overlays && request.reset);
        assert_eq!(request.preview, Some(true));
        assert_eq!(request.reduce_motion, Some(true));
        assert_eq!(request.specimen, None);
        let specimen = Request::parse(
            "seq=specimen\npage=Button\nsection=Variants\npreview=component\nspecimen=btn-v-DangerSoft",
        )
        .unwrap();
        assert_eq!(specimen.specimen.as_deref(), Some("btn-v-DangerSoft"));
        let defaults = Request::parse("seq=2").unwrap();
        assert!(
            defaults.page.is_none()
                && defaults.preview.is_none()
                && defaults.reduce_motion.is_none()
        );
        assert!(!defaults.dark && !defaults.overlays && !defaults.reset);
        assert!(defaults.section.is_empty());
        for invalid in [
            "",
            "seq=",
            "seq=1\npage=not a page",
            "seq=1\ntheme=purple",
            "seq=1\noverlays=2",
            "seq=1\nreset=yes",
            "seq=1\nmotion=off",
            "seq=1\npreview=unknown",
            "seq=1\nspecimen=btn-usage",
            "seq=1\npreview=gallery\nspecimen=btn-usage",
            "seq=1\npreview=component\nspecimen=",
            "seq=1\npage=Button\npage=Select",
            "seq=1\nunknown=1",
            "seq=1\nbroken line",
            "seq=1\nseq=2",
        ] {
            assert!(Request::parse(invalid).is_err(), "{invalid:?} must fail");
        }
    }

    #[test]
    fn overlay_switch_reads_only_explicit_open_values() {
        assert!(overlays_requested(Some("1")));
        assert!(overlays_requested(Some("true")));
        for closed in [
            None,
            Some(""),
            Some("0"),
            Some("false"),
            Some("yes"),
            Some(" open "),
        ] {
            assert!(!overlays_requested(closed), "{closed:?} must read closed");
        }
    }

    #[gpui::test]
    fn calendar_preview_preserves_legacy_international_specimens(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        for (page, key) in [
            ("Calendar", "cal-hindi"),
            ("Calendar", "cal-indian"),
            ("Calendar", "cal-hebrew"),
            ("Range Calendar", "rc-indian"),
            ("Range Calendar", "rc-hindi"),
        ] {
            let completion = FrameAck::default();
            cx.update(|cx| {
                let request = Request::parse(&format!(
                    "seq=legacy\npage={page}\nsection=International Calendars\npreview=component\nspecimen={key}"
                )).unwrap();
                assert!(apply(request, window, completion.clone(), cx));
                cx.update_window(window.into(), |_, window, cx| {
                    window.draw(cx).clear(cx);
                    window.simulate_next_frame(cx);
                }).unwrap();
            });
            assert_eq!(completion.0.get(), Some(true), "{page}/{key}");
        }
    }

    #[gpui::test]
    fn preview_prefers_exact_heading_and_keeps_partial_filter_support(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let mut visual = gpui::VisualTestContext::from_window(window.into(), cx);
        for (section, has_steps) in [
            ("Range with Steps and Marks", true),
            ("range", false),
            ("Range with Steps", true),
        ] {
            let completion = FrameAck::default();
            cx.update(|cx| {
                let request = Request::parse(&format!(
                    "seq=test\npage=Slider\nsection={section}\npreview=component"
                ))
                .unwrap();
                assert!(apply(request, window, completion.clone(), cx));
                cx.update_window(window.into(), |_, window, cx| {
                    window.draw(cx).clear(cx);
                    window.simulate_next_frame(cx);
                })
                .unwrap();
            });
            assert_eq!(completion.0.get(), Some(true), "{section}");
            assert_eq!(
                visual.debug_bounds("slider-step-0").is_some(),
                has_steps,
                "{section}"
            );
        }
    }

    #[gpui::test]
    fn acknowledgements_require_the_requested_render_and_a_later_frame(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        for (page, section, preview, expected) in [
            ("Button", "Usage", "component", true),
            ("Select", "Usage", "component", true),
            ("Modal", "Usage", "component", true),
            ("Button", "missing section", "component", false),
            ("Button", "Usage,missing section", "component", false),
            ("Button", "Usage,API Reference", "gallery", true),
            // The 0.13 extension page and sections render a frame.
            ("Icons", "All icons", "gallery", true),
            ("Icons", "Stroke width", "gallery", true),
            ("List Box", "Large Tree View", "gallery", true),
            ("Table", "Frozen Columns", "component", true),
            ("Separator", "Collapsible Panels", "gallery", true),
            (
                "Button",
                "Element Composition & Callbacks",
                "gallery",
                false,
            ),
        ] {
            let completion = FrameAck::default();
            cx.update(|cx| {
                let request = Request::parse(&format!(
                    "seq=test\npage={page}\nsection={section}\npreview={preview}"
                ))
                .unwrap();
                assert!(apply(request, window, completion.clone(), cx));
                cx.update_window(window.into(), |_, window, cx| {
                    window.simulate_next_frame(cx);
                    assert_eq!(
                        completion.0.get(),
                        None,
                        "apply cannot acknowledge before rendering"
                    );
                    window.draw(cx).clear(cx);
                    assert_eq!(
                        completion.0.get(),
                        None,
                        "render must finish before acknowledgement"
                    );
                    window.simulate_next_frame(cx);
                    assert_eq!(completion.0.get(), Some(expected), "{page}: {section}");
                })
                .unwrap();
            });
        }

        for (page, section, specimen, expected) in [
            ("Button", "Variants", "btn-v-DangerSoft", true),
            ("Button", "Outline Variant", "btn-outline-variant", true),
            ("Button", "Outline Variant", "btn-v-Outline", false),
            ("Button", "", "btn-v-DangerSoft", true),
            ("Button", "Variants", "btn-v-does-not-exist", false),
            ("Select", "Usage", "sel-main", true),
            ("Select", "Placement", "sel-placement-top", true),
            (
                "Select",
                "Long Values & Option Focus",
                "sel-long-values",
                true,
            ),
            ("Select", "With Clear Button", "sel-clear", true),
            ("Select", "Disabled", "sel-disabled", true),
            ("Select", "Variants", "sel-variant-Secondary", true),
            (
                "Select",
                "Controlled Multiple",
                "sel-controlled-multiple",
                true,
            ),
            ("Autocomplete", "Usage", "ac-main", true),
            ("Autocomplete", "Placement", "ac-placement-top", true),
            ("Autocomplete", "Variants", "ac-variant-Secondary", true),
            (
                "Autocomplete",
                "Controlled Open State",
                "ac-controlled-open",
                true,
            ),
            ("Combo Box", "Usage", "cb-main", true),
            ("Combo Box", "Placement", "cb-placement-top", true),
            ("Combo Box", "Controlled", "cb-controlled", true),
            ("Combo Box", "Value Render Props", "cb-value-render", true),
            ("Number Field", "Usage", "nf-main", true),
            ("Number Field", "Variants", "nf-variant-Secondary", true),
            ("Number Field", "Validation", "nf-validation", true),
            ("Text Field", "Usage", "tf-main", true),
            ("Text Field", "Validation", "tf-validation", true),
            ("Text Field", "Render Props", "tf-render-props", true),
            ("Input", "Usage", "in-main", true),
            ("Input", "Variants", "in-variant-Secondary", true),
            ("Text Area", "Usage", "ta-main", true),
            ("Text Area", "Variants", "ta-variant-Secondary", true),
            ("Input Group", "Usage", "ig-main", true),
            ("Input Group", "Variants", "ig-variant-Secondary", true),
            ("Input Group", "Password Toggle", "ig-password-toggle", true),
            ("Input Group", "Validation", "ig-validation", true),
            ("Input OTP", "Usage", "otp-main", true),
            ("Input OTP", "Filled & Active", "otp-filled-active", true),
            ("Input OTP", "Variants", "otp-variant-Secondary", true),
            ("Input OTP", "On Complete", "otp-on-complete", true),
            ("Search Field", "Usage", "sf-main", true),
            ("Search Field", "Variants", "sf-variant-Secondary", true),
            ("Search Field", "Validation", "sf-validation", true),
            ("Checkbox", "Usage", "cb-main", true),
            ("Checkbox", "Variants", "cb-variant-Secondary", true),
            ("Checkbox", "Invalid", "cb-invalid", true),
            ("Checkbox Group", "Usage", "cbg-main", true),
            ("Checkbox Group", "Controlled", "cbg-controlled", true),
            ("Checkbox Group", "Validation", "cbg-validation", true),
            ("Radio Group", "Usage", "rg-main", true),
            ("Radio Group", "Variants", "rg-variant-Secondary", true),
            ("Radio Group", "Disabled", "rg-disabled", true),
            ("Switch", "Usage", "sw-main", true),
            ("Switch", "Sizes", "sw-size-Md", true),
            ("Switch", "With Icons", "sw-icon-selected", true),
            ("Switch", "With Icons", "sw-icon-volume", true),
            ("Switch", "Disabled", "sw-disabled-off", true),
            ("Switch", "Without Label", "sw-without-label-on", true),
            ("Switch", "Form Integration", "sw-form", true),
            ("Alert", "Usage", "alert-main", true),
            ("Alert", "Colors", "alert-color-Danger", true),
            ("Alert", "Closable", "alert-closable", true),
            ("Meter", "Usage", "meter-main", true),
            ("Meter", "Colors", "meter-color-Success", true),
            ("Meter", "Sizes", "meter-size-Lg", true),
            ("Progress Bar", "Usage", "progress-main", true),
            (
                "Progress Bar",
                "Indeterminate",
                "progress-indeterminate",
                true,
            ),
            ("Progress Circle", "Usage", "progress-circle-main", true),
            (
                "Progress Circle",
                "Indeterminate",
                "progress-circle-indeterminate",
                true,
            ),
            ("Skeleton", "Usage", "skeleton-main", true),
            (
                "Skeleton",
                "Animation Types",
                "skeleton-animation-Pulse",
                true,
            ),
            ("Spinner", "Usage", "spinner-main", true),
            ("Spinner", "Sizes", "spinner-size-Md", true),
            ("Alert Dialog", "Controlled State", "ad-controlled", true),
            ("Alert Dialog", "Controlled State", "ad-overlay-state", true),
            ("Alert Dialog", "Sizes", "ad-size-md", true),
            ("Alert Dialog", "Statuses", "ad-st-danger", true),
            ("Alert Dialog", "Statuses", "ad-st-warning", true),
            ("Alert Dialog", "Statuses", "ad-st-success", true),
            ("Alert Dialog", "Statuses", "ad-st-accent", true),
            ("Alert Dialog", "Custom Backdrop", "ad-custom-bd", true),
            ("Alert Dialog", "Placements", "ad-pl-top", true),
            ("Alert Dialog", "Placements", "ad-pl-bottom", true),
            ("Alert Dialog", "Dismiss Behavior", "ad-dismiss", true),
            ("Alert Dialog", "Dismiss Behavior", "ad-keyboard", true),
            ("Modal", "Dismiss Behavior", "md-no-dismiss", true),
            ("Modal", "Dismiss Behavior", "md-keyboard", true),
            ("Drawer", "Placement", "dr-left", true),
            ("Drawer", "Placement", "dr-right", true),
            ("Drawer", "Placement", "dr-top", true),
            ("Drawer", "Placement", "dr-bottom", true),
            ("Drawer", "Controlled State", "dr-controlled", true),
            ("Drawer", "Controlled State", "dr-overlay-state", true),
            ("Modal", "Sizes", "md-size-lg", true),
            ("Modal", "Placement", "md-place-top", true),
            ("Modal", "Placement", "md-place-bottom", true),
            ("Modal", "Scroll Behavior", "md-scroll-inside", true),
            ("Modal", "Scroll Behavior", "md-scroll-outside", true),
            ("Modal", "Scroll Behavior", "md-scroll-unknown", false),
            ("Modal", "Controlled State", "md-controlled", true),
            ("Modal", "Controlled State", "md-overlay-state", true),
            ("Modal", "Controlled State", "md-does-not-exist", false),
            ("Popover", "Placement", "po-pl-top", true),
            ("Popover", "Placement", "po-pl-bottom", true),
            ("Popover", "Placement", "po-pl-left", true),
            ("Popover", "Placement", "po-pl-right", true),
            ("Tooltip", "Placement", "tt-placement", true),
            ("Accordion", "Usage", "acc-main", true),
            ("Accordion", "Multiple Expanded", "acc-multiple", true),
            ("Accordion", "Disabled State", "acc-disabled", true),
            ("Breadcrumbs", "Usage", "bc-main", true),
            ("Breadcrumbs", "Separators", "bc-separators", true),
            ("Disclosure", "Usage", "dis-main", true),
            ("Disclosure", "Controlled", "dis-controlled", true),
            ("Disclosure", "Disabled Group", "dis-disabled", true),
            ("Link", "Usage", "link-main", true),
            ("Link", "Render Function", "link-render-props", true),
            ("Pagination", "Usage", "pagination-main", true),
            (
                "Pagination",
                "Disabled Links",
                "pagination-disabled-links",
                true,
            ),
            (
                "Pagination",
                "Render Props",
                "pagination-render-props",
                true,
            ),
            ("Tabs", "Usage", "tabs-main", true),
            ("Tabs", "Overflow", "tabs-overflow", true),
            ("Tabs", "Secondary Variant", "tabs-secondary", true),
            ("Badge", "Usage", "badge-main", true),
            ("Badge", "Variants", "badge-variant-Soft", true),
            ("Badge", "Colors", "badge-color-Danger", true),
            ("Chip", "Usage", "chip-main", true),
            ("Chip", "Statuses", "chip-statuses", true),
            ("Chip", "Sizes", "chip-sizes", true),
            ("Card", "Usage", "card-main", true),
            ("Card", "Variants", "card-variants", true),
            ("Card", "With Form", "card-form", true),
            ("Avatar", "Usage", "avatar-main", true),
            ("Avatar", "Fallback Content", "avatar-fallback", true),
            ("Avatar", "Variants", "avatar-variants", true),
            ("Dropdown", "Usage", "dd-main", true),
            (
                "Dropdown",
                "Controlled Open State",
                "dd-controlled-open",
                true,
            ),
            ("Dropdown", "With Submenus", "dd-submenus", true),
            ("Dropdown", "Long Press Trigger", "dd-long-press", true),
            (
                "Dropdown",
                "With Multiple Selection",
                "dd-multiple-selection",
                true,
            ),
            ("List Box", "Usage", "lb-main", true),
            ("List Box", "Virtualization", "lb-virtualization", true),
            ("List Box", "Variable Row Heights", "lb-variable", true),
            ("List Box", "Controlled", "lb-controlled", true),
            (
                "List Box",
                "Multiple selection",
                "lb-multiple-selection",
                true,
            ),
            ("Tag Group", "Usage", "tg-main", true),
            ("Tag Group", "Selection Modes", "tg-selection-modes", true),
            ("Tag Group", "With Remove Button", "tg-remove-button", true),
            ("Tag Group", "Variants", "tg-variants", true),
            ("Color Area", "Usage", "ca-main", true),
            (
                "Color Area",
                "Color Space & Channels",
                "ca-color-channels",
                true,
            ),
            ("Color Area", "Disabled", "ca-disabled", true),
            ("Color Field", "Usage", "cf-main", true),
            ("Color Field", "Variants", "cf-variants", true),
            ("Color Field", "Validation", "cf-validation", true),
            ("Color Picker", "Usage", "cp-main", true),
            ("Color Picker", "Open / Placement", "cp-open", true),
            ("Color Picker", "With Fields", "cp-fields", true),
            ("Color Picker", "With Sliders", "cp-sliders", true),
            ("Color Slider", "Usage", "cs-main", true),
            ("Color Slider", "Vertical", "cs-vertical", true),
            ("Color Slider", "Channels", "cs-channels", true),
            ("Color Swatch", "Usage", "csw-main", true),
            ("Color Swatch", "Shapes", "csw-shapes", true),
            ("Color Swatch Picker", "Usage", "csp-main", true),
            (
                "Color Swatch Picker",
                "Disabled Item",
                "csp-disabled-item",
                true,
            ),
            (
                "Color Swatch Picker",
                "Custom Indicator",
                "csp-indicator",
                true,
            ),
            ("Button Group", "Usage", "bgroup-usage", true),
            ("Button Group", "Variants", "bgroup-v-Outline", true),
            ("Button Group", "Danger Soft", "bgroup-v-DangerSoft", true),
            ("Button Group", "Sizes", "bgroup-size-Lg", true),
            ("Date Field", "Granularity", "df-gran-day", true),
            ("Date Field", "Granularity", "df-gran-hour", true),
            ("Date Field", "Granularity", "df-gran-minute", true),
            ("Date Field", "Granularity", "df-gran-second", true),
            ("Date Field", "Granularity", "df-gran-12h", true),
            ("Date Field", "Granularity", "df-gran-other", false),
            ("Close Button", "Usage", "close-usage", true),
            ("Toggle Button", "Controlled", "toggle-controlled", true),
            ("Toggle Button", "Sizes", "toggle-size-Lg", true),
            (
                "Toggle Button",
                "Orientation",
                "toggle-orientation-vertical",
                true,
            ),
        ] {
            let completion = FrameAck::default();
            cx.update(|cx| {
                let request = Request::parse(&format!(
                    "seq=specimen\npage={page}\nsection={section}\npreview=component\nspecimen={specimen}"
                ))
                .unwrap();
                assert!(apply(request, window, completion.clone(), cx));
                cx.update_window(window.into(), |_, window, cx| {
                    window.draw(cx).clear(cx);
                    window.simulate_next_frame(cx);
                    assert_eq!(completion.0.get(), Some(expected), "{page}/{specimen}");
                })
                .unwrap();
            });
        }
    }

    #[gpui::test]
    fn overlay_requests_construct_open_examples_and_stay_quiet_without_one(
        cx: &mut TestAppContext,
    ) {
        let window = open_gallery(cx);
        // Positive: the Modal "Controlled State" specimen constructed under
        // `overlays=1` starts open -- the same selection the native
        // `HEROGPUI_OPEN_OVERLAYS` seeds `Gallery::new` with, and the state a
        // `?overlays=1` deep link reaches on the web.
        let completion = FrameAck::default();
        cx.update(|cx| {
            let request = Request::parse(
                "seq=open\npage=Modal\nsection=Controlled State\npreview=component\nspecimen=md-controlled\noverlays=1",
            )
            .unwrap();
            assert!(apply(request, window, completion.clone(), cx));
            window
                .entity(cx)
                .unwrap()
                .read_with(cx, |gallery, _| {
                    assert!(gallery.overlays_open && gallery.modal_open);
                    assert!(gallery.demo_overlay("md-controlled"));
                });
        });
        cx.update_window(window.into(), |_, window, cx| {
            window.draw(cx).clear(cx);
            window.simulate_next_frame(cx);
            assert_eq!(
                completion.0.get(),
                Some(true),
                "the open specimen must acknowledge"
            );
        })
        .unwrap();
        // Negative: an example without an overlay accepts the same switch
        // without an error -- nothing opens because nothing overlay-shaped is
        // constructed, and the request acknowledges like any other.
        let completion = FrameAck::default();
        cx.update(|cx| {
            let request = Request::parse(
                "seq=plain\npage=Button\nsection=Usage\npreview=component\nspecimen=btn-usage\noverlays=1",
            )
            .unwrap();
            assert!(apply(request, window, completion.clone(), cx));
        });
        cx.update_window(window.into(), |_, window, cx| {
            window.draw(cx).clear(cx);
            window.simulate_next_frame(cx);
            assert_eq!(
                completion.0.get(),
                Some(true),
                "the switch must be ignored, not rejected"
            );
        })
        .unwrap();
        window.entity(cx).unwrap().read_with(cx, |gallery, _| {
            assert!(gallery.overlays_open);
            assert_eq!(gallery.button_clicks, 0);
        });
    }

    #[gpui::test]
    fn preview_table_load_survives_repeats_but_stops_when_unmounted(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let gallery = window.entity(cx).unwrap();
        gallery.update(cx, |gallery, cx| {
            assert!(switch_preview(
                gallery,
                Some(Page::Table),
                "Async Loading",
                cx
            ));
            gallery.table_batches = 2;
            gallery.table_load = Some(cx.spawn(async |_, _| std::future::pending().await));
            assert!(!switch_preview(gallery, None, "Async Loading", cx));
            assert_eq!(gallery.table_batches, 2);
            assert!(gallery.table_load.is_some());
            assert!(switch_preview(gallery, None, "Usage", cx));
            assert_eq!(gallery.table_batches, 1);
            assert!(gallery.table_load.is_none());
        });
    }

    #[gpui::test]
    fn toast_observer_does_not_inflate_measured_height(cx: &mut TestAppContext) {
        use herogpui_components::{a11y::observer::Observer, Toast};
        let window = open_gallery(cx);
        let id = cx.update(|cx| {
            cx.set_global(Observer(|_, _| {}));
            Toast::new("Event created")
                .description("Event has been created")
                .push(Some(Duration::ZERO), cx)
        });
        let key: &'static str = Box::leak(format!("toast-slot-{id}").into_boxed_str());
        let mut visual = gpui::VisualTestContext::from_window(window.into(), cx);
        for _ in 0..6 {
            visual.update(|window, cx| window.draw(cx).clear(cx));
        }
        // Two 20px text lines plus the 12px top and bottom padding.
        assert_eq!(visual.debug_bounds(key).unwrap().size.height, gpui::px(64.));
    }

    #[gpui::test]
    fn toast_placements_survive_rerenders_and_reset_on_navigation(cx: &mut TestAppContext) {
        use herogpui_components::{Toast, ToastPlacement};
        let window = open_gallery(cx);
        window.entity(cx).unwrap().update(cx, |gallery, cx| {
            switch_preview(gallery, Some(Page::Toast), "Placements", cx);
            let top = gallery.demo_toast_queue("top", ToastPlacement::Top, 3, false, cx);
            let bottom = gallery.demo_toast_queue("bottom", ToastPlacement::Bottom, 3, false, cx);
            Toast::new("Top").push_to(&top, None, cx);
            Toast::new("Bottom").push_to(&bottom, None, cx);
            switch_preview(gallery, None, "Placements", cx);
            let same = gallery.demo_toast_queue("top", ToastPlacement::Top, 3, false, cx);
            assert_eq!(same.read(cx).toasts()[0].title.as_ref(), "Top");
            assert_eq!(bottom.read(cx).toasts()[0].title.as_ref(), "Bottom");
            assert!(gallery.toasts.read(cx).toasts().is_empty());
            switch_preview(gallery, None, "Usage", cx);
            let fresh = gallery.demo_toast_queue("top", ToastPlacement::Top, 3, false, cx);
            assert!(fresh.read(cx).toasts().is_empty());
            Toast::new("Local").push_to(&fresh, None, cx);
            gallery.set_initial_page(Page::Button);
            gallery.set_initial_page(Page::Toast);
            let returned = gallery.demo_toast_queue("top", ToastPlacement::Top, 3, false, cx);
            assert!(returned.read(cx).toasts().is_empty());
        });
    }

    #[gpui::test]
    fn preview_notifications_belong_to_their_page_and_section(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        window.entity(cx).unwrap().update(cx, |gallery, cx| {
            switch_preview(gallery, Some(Page::Avatar), "Custom Image Component", cx);
            herogpui_components::Toast::new("Loaded").push(None, cx);
            switch_preview(gallery, None, "Custom Image Component", cx);
            assert_eq!(gallery.toasts.read(cx).visible_toasts(10).len(), 1);
            switch_preview(gallery, None, "Usage", cx);
            assert!(gallery.toasts.read(cx).visible_toasts(10).is_empty());
            herogpui_components::Toast::new("Loaded").push(None, cx);
            switch_preview(gallery, Some(Page::Button), "Usage", cx);
            assert!(gallery.toasts.read(cx).visible_toasts(10).is_empty());
        });
    }

    #[gpui::test]
    fn toast_history_tracks_dismissals_and_keeps_only_the_latest_five(cx: &mut TestAppContext) {
        cx.update(|cx| {
            use crate::app::{
                record_toast_closed, reset_toast_closed, toast_history, toasts_closed,
            };
            for title in ["A", "B", "C", "D", "E", "F"] {
                let id = herogpui_components::Toast::new(title)
                    .on_close(move |cx| record_toast_closed(title, cx))
                    .push(Some(Duration::ZERO), cx);
                herogpui_components::dismiss_toast(id, cx);
                herogpui_components::dismiss_toast(id, cx);
            }
            assert_eq!(toasts_closed(cx), 6);
            let messages: Vec<_> = toast_history(cx).iter().map(|entry| entry.0).collect();
            assert_eq!(messages, ["F", "E", "D", "C", "B"]);
            reset_toast_closed(cx);
            assert!(toast_history(cx).is_empty());
            assert_eq!(toasts_closed(cx), 0);
        });
    }

    #[gpui::test]
    fn resetting_replaces_the_root_and_retires_its_demo_state(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let old = window.entity(cx).unwrap();
        let input = old.read_with(cx, |gallery, _| gallery.input_name.clone());
        let expanded = old.update(cx, |gallery, cx| {
            gallery.button_clicks = 42;
            gallery.modal_open = true;
            gallery.set_demo_flag("example", true);
            gallery
                .input_name
                .update(cx, |input, _| input.set_value("old value"));
            gallery.demo_toast_queue(
                "expanded",
                herogpui_components::ToastPlacement::Bottom,
                3,
                true,
                cx,
            )
        });
        let completion = FrameAck::default();
        cx.update(|cx| {
            crate::app::bump_toast_closed(cx);
            for title in ["First", "Second"] {
                herogpui_components::Toast::new(title).push_to(&expanded, Some(Duration::ZERO), cx);
            }
            herogpui_components::Toast::new("Old toast").push(None, cx);
            herogpui_components::Toast::new("Another old toast").push(None, cx);
            herogpui_components::extend::set_focus_visible(true, cx);
            window
                .update(cx, |gallery, window, cx| {
                    assert_eq!(gallery.toasts.read(cx).visible_toasts(10).len(), 2);
                    window.focus(&input.read(cx).focus_handle(cx), cx);
                })
                .unwrap();
            cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))
                .unwrap();
            assert!(
                expanded.read(cx).is_expanded(),
                "component previews must render the toast region"
            );
            let request = Request::parse("seq=reset\npage=Select\nsection=Usage\nreset=1").unwrap();
            assert!(apply(request, window, completion.clone(), cx));
        });
        let fresh = window.entity(cx).unwrap();
        assert_ne!(old.entity_id(), fresh.entity_id());
        fresh.read_with(cx, |gallery, cx| {
            assert_eq!(gallery.page, Page::Select);
            assert_eq!(gallery.button_clicks, 0);
            assert!(!gallery.modal_open && gallery.demo_flags.is_empty());
            assert_ne!(input.entity_id(), gallery.input_name.entity_id());
            assert!(gallery.input_name.read(cx).value().is_empty());
            assert_eq!(crate::app::toasts_closed(cx), 0);
            assert!(gallery.toasts.read(cx).visible_toasts(10).is_empty());
            assert!(!herogpui_components::extend::focus_visible(cx));
        });
        // Even a late callback which keeps the old owner alive cannot change
        // the replacement. A field-only reset would share that owner.
        old.update(cx, |gallery, _| gallery.button_clicks += 1);
        assert_eq!(fresh.read_with(cx, |gallery, _| gallery.button_clicks), 0);
        cx.update(|cx| {
            cx.update_window(window.into(), |_, window, cx| {
                assert!(!input.read(cx).focus_handle(cx).is_focused(window));
                window.draw(cx).clear(cx);
                window.simulate_next_frame(cx);
            })
            .unwrap();
        });
        assert_eq!(completion.0.get(), Some(true));
    }

    #[gpui::test]
    fn reset_cancels_pending_toast_work_even_if_the_old_root_is_retained(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let old = window.entity(cx).unwrap();
        let completed = Rc::new(Cell::new(false));
        old.update(cx, |gallery, cx| {
            let completed = completed.clone();
            let executor = cx.background_executor().clone();
            let (_, task) = herogpui_components::Toast::promise_task(
                async move {
                    executor.timer(Duration::from_millis(1500)).await;
                    completed.set(true);
                    Ok("Old upload completed".into())
                },
                "Uploading…",
                cx,
            );
            gallery.track_toast_promise(task);
            assert_eq!(gallery.toasts.read(cx).visible_toasts(10).len(), 1);
        });
        cx.run_until_parked();
        cx.update(|cx| {
            assert!(apply(
                Request::parse("seq=reset\nreset=1").unwrap(),
                window,
                FrameAck::default(),
                cx,
            ));
        });
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        assert!(!completed.get(), "reset must cancel the old future itself");
        old.read_with(cx, |gallery, cx| {
            assert!(gallery.toast_promises.is_empty());
            assert!(gallery.toasts.read(cx).visible_toasts(10).is_empty());
        });
    }

    #[test]
    fn result_replacement_preserves_the_previous_file_on_failure() {
        let directory = std::env::temp_dir().join(format!(
            "herogpui-control-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&directory).unwrap();
        let ack = directory.join("control.ack");
        write_atomic(&ack, "previous-sequence").unwrap();
        write_atomic(&ack, "next").unwrap();
        assert_eq!(std::fs::read_to_string(&ack).unwrap(), "next");
        let blocked = directory.join("blocked");
        std::fs::create_dir(&blocked).unwrap();
        let prior = blocked.join("keep");
        std::fs::write(&prior, "keep").unwrap();
        assert!(write_atomic(&blocked, "new").is_err());
        assert_eq!(std::fs::read_to_string(&prior).unwrap(), "keep");
        assert_eq!(
            std::fs::read_dir(&directory).unwrap().count(),
            2,
            "failed temporary output must be removed"
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[gpui::test]
    fn input_examples_keep_separate_input_owners(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let mut missing = Vec::new();
        for (page, sections, first, second, initial) in [
            (
                "Color Field",
                "Controlled,Hex value",
                "cf-ctl",
                "cf-hex",
                "#0085F5",
            ),
            (
                "Text Field",
                "Usage,Error Message",
                "tf-usage",
                "tf-error",
                "",
            ),
            (
                "Combo Box",
                "Usage,Custom Value",
                "cb-usage",
                "cb-custom-value",
                "",
            ),
        ] {
            cx.update(|cx| {
                assert!(apply(
                    Request::parse(&format!(
                        "seq=inputs\npage={page}\nsection={sections}\nreset=1\npreview=gallery"
                    ))
                    .unwrap(),
                    window,
                    FrameAck::default(),
                    cx,
                ));
                cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))
                    .unwrap();
            });
            let gallery = window.entity(cx).unwrap();
            let owners = gallery.read_with(cx, |gallery, _| {
                gallery
                    .demo_text
                    .get(first)
                    .zip(gallery.demo_text.get(second))
                    .map(|(first, second)| (first.clone(), second.clone()))
            });
            let Some((first, second)) = owners else {
                missing.push(page);
                continue;
            };
            assert_ne!(first.entity_id(), second.entity_id(), "{page}");
            cx.update_window(window.into(), |_, window, cx| {
                window.focus(&first.read(cx).focus_handle(cx), cx);
                window.draw(cx).clear(cx);
            })
            .unwrap();
            cx.simulate_input(window.into(), "P");
            assert_ne!(
                first.read_with(cx, |input, _| input.value().to_owned()),
                initial,
                "{page}"
            );
            assert_eq!(
                second.read_with(cx, |input, _| input.value().to_owned()),
                initial,
                "{page}"
            );
            if page == "Combo Box" {
                gallery.read_with(cx, |gallery, cx| {
                    let allows_custom = &gallery.demo_text["cb-custom"];
                    assert_ne!(allows_custom.entity_id(), first.entity_id());
                    assert_ne!(allows_custom.entity_id(), second.entity_id());
                    assert_eq!(allows_custom.read(cx).value(), "");
                    assert!(gallery.demo_flag("cb-usage-open", false));
                    assert!(!gallery.demo_flag("cb-custom-open", false));
                });
            }
        }
        assert!(
            missing.is_empty(),
            "examples missing separate input owners: {missing:?}"
        );
    }

    #[gpui::test]
    fn date_examples_have_distinct_persistent_state(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let cases: &[(&str, &[&str])] = &[
            (
                "Calendar",
                &[
                    "cal-usage",
                    "cal-constraints",
                    "cal-first-day",
                    "cal-disabled",
                    "cal-readonly",
                    "cal-months",
                    "cal-week-view",
                    "cal-day-view",
                    "cal-year-picker",
                ],
            ),
            ("Date Range Picker", &["drp-controlled", "drp-usage"]),
            (
                "Date Field",
                &[
                    "df-usage",
                    "df-gran-day",
                    "df-dis",
                    "df-dis-empty",
                    "df-req",
                    "df-req-start",
                    "df-invalid",
                    "df-invalid-future",
                    "df-ctl",
                    "df-form",
                ],
            ),
            (
                "Time Field",
                &[
                    "tmf-24-hour",
                    "tmf-12-hour-seconds",
                    "tmf-usage",
                    "tmf-dis",
                    "tmf-dis-empty",
                    "tmf-desc",
                    "tmf-desc-end",
                    "tmf-full",
                    "tmf-full-icons",
                ],
            ),
        ];
        let mut missing = Vec::new();
        for (page, keys) in cases {
            cx.update(|cx| {
                assert!(apply(
                    Request::parse(&format!("seq=dates\npage={page}\nreset=1\npreview=gallery"))
                        .unwrap(),
                    window,
                    FrameAck::default(),
                    cx,
                ));
                cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))
                    .unwrap();
            });
            let gallery = window.entity(cx).unwrap();
            let read_ids = |gallery: &Gallery| -> Vec<_> {
                keys.iter()
                    .map(|key| match *page {
                        "Calendar" => gallery
                            .demo_calendar
                            .get(key)
                            .map(|state| state.entity_id()),
                        "Date Range Picker" => {
                            gallery.demo_range.get(key).map(|state| state.entity_id())
                        }
                        "Date Field" => gallery.demo_text.get(key).map(|state| state.entity_id()),
                        "Time Field" => gallery.demo_time.get(key).map(|state| state.entity_id()),
                        _ => unreachable!(),
                    })
                    .collect()
            };
            let before = gallery.read_with(cx, |gallery, _| read_ids(gallery));
            for (key, id) in keys.iter().zip(&before) {
                if id.is_none() {
                    missing.push(format!("{page}/{key}"));
                }
            }
            let distinct: HashSet<_> = before.iter().flatten().collect();
            assert_eq!(distinct.len(), before.iter().flatten().count(), "{page}");
            cx.update_window(window.into(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })
            .unwrap();
            assert_eq!(
                before,
                gallery.read_with(cx, |gallery, _| read_ids(gallery)),
                "{page}"
            );
        }
        assert!(
            missing.is_empty(),
            "examples missing distinct owners: {missing:?}"
        );
    }

    /// The navbar picker lists v3's two bases and every preset, switches the
    /// live theme when an option is chosen with the pointer and keyboard, and
    /// a control request's `theme=` still lands on the base theme it names.
    #[gpui::test]
    fn theme_picker_switches_presets_and_control_restores_the_base(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let ids = crate::app::theme_choices();
        assert_eq!(
            ids,
            ["light", "dark", "ocean", "forest", "midnight", "rose"]
        );
        cx.update(|cx| {
            let registered = ThemeProvider::get(cx).theme_ids();
            for id in &ids {
                assert!(registered.contains(id), "{id} is not registered");
            }
            assert_eq!(cx.theme().id.as_ref(), "light");
            set_preview_only(false, cx);
        });

        // Drive the real navbar Select: open it, type ahead to "Midnight", choose.
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        let picker = vcx.debug_bounds("theme-picker").expect("navbar picker");
        vcx.simulate_click(picker.center(), gpui::Modifiers::none());
        vcx.run_until_parked();
        vcx.simulate_keystrokes("m enter");
        vcx.run_until_parked();
        vcx.update(|_, cx| {
            assert_eq!(cx.theme().id.as_ref(), "midnight");
            assert!(cx.is_dark_theme());
        });

        // Re-registering (a `reset=1` builds a fresh Gallery) keeps the choice.
        vcx.update(|_, cx| {
            crate::app::register_theme_presets(cx);
            assert_eq!(cx.theme().id.as_ref(), "midnight");
        });

        // `theme=dark` from a dark preset still selects the base dark theme,
        // and `theme=light` the base light one.
        for (request, expected) in [("theme=dark", "dark"), ("theme=light", "light")] {
            cx.update(|cx| {
                let request =
                    Request::parse(&format!("seq={expected}\npage=Button\n{request}")).unwrap();
                assert!(apply(request, window, FrameAck::default(), cx));
                assert_eq!(cx.theme().id.as_ref(), expected);
            });
        }

        // An unknown id leaves the active theme alone.
        cx.update(|cx| {
            crate::app::select_theme("purple", cx);
            assert_eq!(cx.theme().id.as_ref(), "light");
        });
    }

    #[gpui::test]
    fn preview_copy_buttons_use_current_content(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        for (page, title, key) in [
            (Page::Toast, "Setup", None),
            (Page::InputGroup, "Copy Button Suffix", Some("ig-copy")),
            (
                Page::InputGroup,
                "Icon Prefix and Copy Button",
                Some("ig-key"),
            ),
        ] {
            window
                .update(&mut vcx, |gallery, _, cx| {
                    switch_preview(gallery, Some(page), title, cx);
                    cx.notify();
                })
                .unwrap();
            vcx.run_until_parked();
            if let Some(key) = key {
                vcx.simulate_keystrokes("tab");
                vcx.simulate_input(key);
                vcx.run_until_parked();
            }
            vcx.simulate_keystrokes("tab enter");
            // GPUI dispatches keyboard clicks on release.
            let os = vcx.cx.read(|app| app.platform_info().os);
            vcx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse_with_os("enter", os).unwrap(),
            });
            vcx.run_until_parked();
            window
                .update(&mut vcx, |gallery, _, cx| {
                    let text = cx.read_from_clipboard().and_then(|item| item.text());
                    if let Some(key) = key {
                        let state = gallery.demo_text[key].read(cx);
                        assert!(state.value().contains(key), "{title}");
                        assert_eq!(text.as_deref(), Some(state.value()), "{title}");
                    } else {
                        assert_eq!(
                            text.as_deref(),
                            Some(crate::pages::components::toast_setup_block())
                        );
                    }
                })
                .unwrap();
        }
    }

    #[gpui::test]
    fn brand_color_requires_valid_input_and_clears_after_submission(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        window
            .update(&mut vcx, |gallery, _, cx| {
                switch_preview(gallery, Some(Page::ColorField), "Form Example", cx);
                cx.notify();
            })
            .unwrap();
        vcx.run_until_parked();
        vcx.simulate_keystrokes("tab enter");
        vcx.run_until_parked();
        let check = |vcx: &mut gpui::VisualTestContext, pending: bool, text: &str| {
            window
                .update(vcx, |g, _, cx| {
                    assert_eq!(g.demo_text["cf-form"].read(cx).value(), text);
                    assert_eq!(g.color_submission.is_some(), pending);
                })
                .unwrap();
        };
        check(&mut vcx, false, "");
        vcx.simulate_input("#0485F7");
        vcx.run_until_parked();
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        check(&mut vcx, true, "#0485F7");
        vcx.executor().advance_clock(Duration::from_millis(1500));
        vcx.run_until_parked();
        check(&mut vcx, false, "");
    }

    #[gpui::test]
    fn controlled_calendar_presets_keep_selection_and_navigation_separate(cx: &mut TestAppContext) {
        use herogpui_components::Date;
        let window = open_gallery(cx);
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        for (page, panel) in [
            (Page::Calendar, "cal-controlled-panel"),
            (Page::RangeCalendar, "rc-controlled-panel"),
        ] {
            window
                .update(&mut vcx, |gallery, _, cx| {
                    switch_preview(gallery, Some(page), "Controlled", cx);
                    cx.notify();
                })
                .unwrap();
            vcx.run_until_parked();
            let click = |vcx: &mut gpui::VisualTestContext, top: bool, fraction: f32| {
                let bounds = vcx.debug_bounds(panel).unwrap();
                let y = if top {
                    bounds.top() + gpui::px(16.)
                } else {
                    bounds.bottom() - gpui::px(16.)
                };
                vcx.simulate_click(
                    gpui::point(bounds.left() + bounds.size.width * fraction, y),
                    gpui::Modifiers::none(),
                );
                vcx.run_until_parked();
            };
            let check = |vcx: &mut gpui::VisualTestContext, selected: bool| {
                window
                    .update(vcx, |gallery, _, cx| {
                        if page == Page::Calendar {
                            assert_eq!(
                                gallery.demo_calendar["cal-controlled"].read(cx).selected,
                                selected.then(|| Date::new(2025, 12, 25))
                            );
                        } else {
                            let state = gallery.demo_range["rc-controlled"].read(cx);
                            assert_eq!(state.start, selected.then(|| Date::new(2025, 12, 20)));
                            assert_eq!(state.end, selected.then(|| Date::new(2025, 12, 31)));
                        }
                    })
                    .unwrap();
            };
            check(&mut vcx, false);
            click(&mut vcx, false, 0.5);
            check(&mut vcx, true);
            if page == Page::RangeCalendar {
                click(&mut vcx, true, 0.15);
                check(&mut vcx, true);
                window
                    .update(&mut vcx, |gallery, _, _| {
                        assert_eq!(gallery.controlled_range_focus, Date::today());
                    })
                    .unwrap();
            }
            click(&mut vcx, false, 0.88);
            check(&mut vcx, false);
        }
    }

    #[gpui::test]
    fn appointment_form_submits_today_and_resets_the_calendar(cx: &mut TestAppContext) {
        use herogpui_components::{add_days, Date};
        let window = open_gallery(cx);
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        window
            .update(&mut vcx, |gallery, _, cx| {
                switch_preview(gallery, Some(Page::DatePicker), "Form Example", cx);
                cx.notify();
            })
            .unwrap();
        vcx.run_until_parked();
        let today = Date::today();
        for date in [None, Some(add_days(&today, -1)), Some(today)] {
            window
                .update(&mut vcx, |gallery, _, cx| {
                    gallery.demo_calendar["dp-form"].update(cx, |calendar, cx| {
                        calendar.selected = date;
                        calendar.selected_dates = date.into_iter().collect();
                        cx.notify();
                    });
                    cx.notify();
                })
                .unwrap();
            vcx.run_until_parked();
            let submit = vcx.debug_bounds("appointment-submit").unwrap();
            vcx.simulate_click(submit.center(), gpui::Modifiers::none());
            vcx.run_until_parked();
            window
                .update(&mut vcx, |gallery, _, _| {
                    assert_eq!(
                        gallery.appointment_submission.is_some(),
                        date == Some(today)
                    );
                })
                .unwrap();
        }
        vcx.executor().advance_clock(Duration::from_millis(1200));
        vcx.run_until_parked();
        window
            .update(&mut vcx, |gallery, _, cx| {
                assert!(gallery.appointment_submission.is_none());
                let calendar = gallery.demo_calendar["dp-form"].read(cx);
                assert!(calendar.selected.is_none() && calendar.selected_dates.is_empty());
            })
            .unwrap();
    }

    #[gpui::test]
    fn trip_form_checks_both_dates_and_clears_after_submission(cx: &mut TestAppContext) {
        use herogpui_components::{add_days, Date};
        let window = open_gallery(cx);
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        window
            .update(&mut vcx, |gallery, _, cx| {
                switch_preview(gallery, Some(Page::DateRangePicker), "Form Example", cx);
                cx.notify();
            })
            .unwrap();
        vcx.run_until_parked();
        let today = Date::today();
        let state = window
            .update(&mut vcx, |g, _, _| g.demo_range["drp-form"].clone())
            .unwrap();
        let pending = |vcx: &mut gpui::VisualTestContext| {
            window
                .update(vcx, |g, _, _| g.trip_submission.is_some())
                .unwrap()
        };
        for (start, end, valid) in [
            (0, None, false),
            (-1, Some(1), false),
            (2, Some(1), false),
            (0, Some(4), true),
        ] {
            window
                .update(&mut vcx, |_, _, cx| {
                    state.update(cx, |range, cx| {
                        range.start = Some(add_days(&today, start));
                        range.end = end.map(|n| add_days(&today, n));
                        cx.notify();
                    });
                    cx.notify();
                })
                .unwrap();
            vcx.run_until_parked();
            let submit = vcx.debug_bounds("trip-submit").unwrap();
            vcx.simulate_click(submit.center(), gpui::Modifiers::none());
            vcx.run_until_parked();
            assert_eq!(pending(&mut vcx), valid, "range {start}..{end:?}");
        }
        vcx.executor().advance_clock(Duration::from_millis(1000));
        let submit = vcx.debug_bounds("trip-submit").unwrap();
        vcx.simulate_click(submit.center(), gpui::Modifiers::none());
        vcx.run_until_parked();
        assert!(pending(&mut vcx));
        vcx.executor().advance_clock(Duration::from_millis(200));
        vcx.run_until_parked();
        assert!(!pending(&mut vcx));
        window
            .update(&mut vcx, |_, _, cx| {
                let range = state.read(cx);
                assert_eq!((range.start, range.end), (None, None));
            })
            .unwrap();
    }

    #[gpui::test]
    fn prompt_submission_ignores_blank_text_and_clears_after_one_second(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        window
            .update(&mut vcx, |gallery, _, cx| {
                switch_preview(gallery, Some(Page::InputGroup), "With TextArea", cx);
                cx.notify();
            })
            .unwrap();
        vcx.run_until_parked();
        let check = |vcx: &mut gpui::VisualTestContext, pending: bool, text: &str| {
            window
                .update(vcx, |g, _, cx| {
                    assert_eq!(g.prompt_submission.is_some(), pending);
                    assert_eq!(g.demo_text["ig-area"].read(cx).value(), text);
                })
                .unwrap();
        };
        let button = vcx.debug_bounds("prompt-send").unwrap();
        let editor = vcx.debug_bounds("prompt-editor").unwrap();
        for (value, pending) in [("  ", false), ("hello", true)] {
            vcx.simulate_click(editor.center(), gpui::Modifiers::none());
            vcx.run_until_parked();
            vcx.simulate_input(value);
            vcx.run_until_parked();
            check(&mut vcx, false, if pending { "  hello" } else { "  " });
            vcx.simulate_click(button.center(), gpui::Modifiers::none());
            vcx.run_until_parked();
            check(&mut vcx, pending, if pending { "  hello" } else { "  " });
        }
        vcx.executor().advance_clock(Duration::from_millis(900));
        vcx.run_until_parked();
        check(&mut vcx, true, "  hello");
        vcx.executor().advance_clock(Duration::from_millis(100));
        vcx.run_until_parked();
        check(&mut vcx, false, "");
    }

    #[gpui::test]
    fn search_form_submits_once_and_resets_the_live_editor(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        window
            .update(&mut vcx, |gallery, _, cx| {
                switch_preview(gallery, Some(Page::SearchField), "Form Example", cx);
                cx.notify();
            })
            .unwrap();
        vcx.run_until_parked();
        vcx.simulate_keystrokes("tab");
        vcx.simulate_input("ab");
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        let check = |vcx: &mut gpui::VisualTestContext, pending: bool, text: &str| {
            window
                .update(vcx, |g, _, cx| {
                    assert_eq!(g.demo_text["sf-form"].read(cx).value(), text);
                    assert_eq!(g.search_submission.is_some(), pending);
                })
                .unwrap();
        };
        check(&mut vcx, false, "ab");
        vcx.simulate_input("c");
        vcx.run_until_parked();
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        check(&mut vcx, true, "abc");
        vcx.executor().advance_clock(Duration::from_millis(1000));
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(500));
        vcx.run_until_parked();
        check(&mut vcx, false, "");
    }

    #[gpui::test]
    fn search_shortcut_focus_and_escape_are_scoped_to_the_demo(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        window
            .update(&mut vcx, |gallery, _, cx| {
                switch_preview(
                    gallery,
                    Some(Page::SearchField),
                    "With Keyboard Shortcut",
                    cx,
                );
                cx.notify();
            })
            .unwrap();
        vcx.run_until_parked();
        let state = window
            .update(&mut vcx, |g, _, _| g.demo_text["sf-shortcut"].clone())
            .unwrap();
        let focused = |vcx: &mut gpui::VisualTestContext| {
            vcx.update(|w, cx| state.read(cx).focus_handle(cx).is_focused(w))
        };
        vcx.simulate_keystrokes("shift-s");
        vcx.run_until_parked();
        assert!(focused(&mut vcx));
        vcx.simulate_input("query");
        vcx.simulate_keystrokes("escape");
        vcx.run_until_parked();
        assert!(!focused(&mut vcx));
        vcx.update(|_, cx| assert_eq!(state.read(cx).value(), "query"));
        window
            .update(&mut vcx, |gallery, _, cx| {
                switch_preview(gallery, None, "Usage", cx);
                cx.notify();
            })
            .unwrap();
        vcx.run_until_parked();
        vcx.simulate_keystrokes("shift-s");
        vcx.run_until_parked();
        assert!(!focused(&mut vcx));
    }

    /// The CommandPalette demo opens from Cmd/Ctrl-K on any page, filters the
    /// page list by typing, and navigates on Enter.
    #[gpui::test]
    fn command_palette_shortcut_opens_and_navigates(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("gallery-command-palette-panel").is_none());
        vcx.simulate_keystrokes("secondary-k");
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert!(
            vcx.debug_bounds("gallery-command-palette-panel").is_some(),
            "the shortcut opens the palette"
        );
        vcx.simulate_input("toolbar");
        vcx.run_until_parked();
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        window
            .update(cx, |gallery, _, _| {
                assert_eq!(gallery.page, Page::Toolbar);
                assert!(!gallery.command_palette_open);
                assert_eq!(gallery.command_palette_last.as_ref(), "page:Toolbar");
            })
            .unwrap();
    }

    #[gpui::test]
    fn demo_calendar_and_range_seed_from_reference_date(cx: &mut TestAppContext) {
        let window = open_gallery(cx);
        cx.update(use_reference_date);
        window
            .update(cx, |gallery, _, cx| {
                let cal = gallery.demo_calendar("ref-cal", cx);
                let range = gallery.demo_range("ref-range", cx);
                let cal_state = cal.read(cx);
                let range_state = range.read(cx);
                assert_eq!(
                    (
                        cal_state.view_year,
                        cal_state.view_month,
                        cal_state.view_day
                    ),
                    (2025, 12, 25)
                );
                assert_eq!(
                    (
                        range_state.view_year,
                        range_state.view_month,
                        range_state.view_day,
                    ),
                    (2025, 12, 25)
                );
            })
            .unwrap();
    }
}
