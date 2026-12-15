//! HeroGPUI Gallery — living documentation for the HeroGPUI component
//! library, mirroring heroui.com/docs.

mod app;
mod assets;
mod control;
mod highlight;
mod pages;

use gpui::{prelude::*, px, size, App, Bounds, TitlebarOptions, WindowBounds, WindowOptions};
use herogpui_theme::ThemeProvider;

use crate::app::Gallery;
use crate::pages::Page;

/// The page whose nav title is `name`, if there is one.
pub fn page_named(name: &str) -> Option<Page> {
    herogpui_gallery_pages::all_pages()
        .into_iter()
        .find(|p| section_title(*p) == name)
}

fn initial_page() -> Page {
    std::env::var("HEROGPUI_PAGE")
        .ok()
        .and_then(|arg| page_named(&arg))
        .unwrap_or(Page::Introduction)
}

/// Flat list of every page for CLI lookup.
mod herogpui_gallery_pages {
    pub fn all_pages() -> Vec<crate::pages::Page> {
        use crate::pages::{nav_sections, Page};
        let mut out = Vec::new();
        for s in nav_sections() {
            for p in &s.items {
                out.push(*p);
            }
        }
        let _ = std::marker::PhantomData::<Page>;
        out
    }
}

fn section_title(p: Page) -> String {
    // match on the enum's Debug-ish title used by nav (e.g. "Date Picker")
    p.title().to_owned()
}

fn initial_theme() -> herogpui_theme::Theme {
    match std::env::var("HEROGPUI_THEME").as_deref() {
        Ok("dark") => herogpui_theme::Theme::dark(),
        _ => herogpui_theme::Theme::light(),
    }
}

/// Whether an `HEROGPUI_REDUCE_MOTION` value asks for reduced motion: set and
/// not `0` or `false`.
///
/// The library reads no environment variable (GPUI surfaces no OS
/// `prefers-reduced-motion` either), so the gallery maps this one onto
/// `set_reduce_motion` itself, the way an app maps its own settings.
fn reduce_motion_requested(value: Option<&str>) -> bool {
    value.is_some_and(|v| v != "0" && !v.eq_ignore_ascii_case("false"))
}

/// Keeps the `HEROGPUI_THEME_DIR` watcher alive for the life of the app.
struct ThemeDirWatch(#[allow(dead_code)] herogpui_theme::ThemeWatcher);

impl gpui::Global for ThemeDirWatch {}

/// `HEROGPUI_THEME_DIR=<dir>`: registers every theme file there, activates
/// the first, and reloads edits live (`herogpui-theme`'s `watch` feature), so
/// a theme can be tuned against every gallery page without a rebuild.
fn watch_theme_dir(cx: &mut App) {
    let Ok(dir) = std::env::var("HEROGPUI_THEME_DIR") else {
        return;
    };
    match herogpui_theme::load_themes_dir(&dir, cx) {
        Ok(ids) => {
            if let Some(first) = ids.first() {
                let _ = herogpui_theme::use_theme(first.clone(), cx);
            }
        }
        Err(err) => eprintln!("HEROGPUI_THEME_DIR: {err}"),
    }
    match herogpui_theme::watch_themes_dir(
        &dir,
        |reload, _| {
            for err in &reload.errors {
                eprintln!("HEROGPUI_THEME_DIR: {err}");
            }
        },
        cx,
    ) {
        Ok(watcher) => cx.set_global(ThemeDirWatch(watcher)),
        Err(err) => eprintln!("HEROGPUI_THEME_DIR: {err}"),
    }
}

fn setup(cx: &mut App, theme: herogpui_theme::Theme, reduce_motion: bool) -> (f32, f32) {
    // Use the same faces as the canvas for matching text advances,
    // line wraps and intrinsic control sizes. Register only in GPUI.
    #[cfg(target_os = "macos")]
    cx.text_system()
        .add_fonts(vec![
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/Inter-Regular.ttf").as_slice(),
            ),
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/Inter-Medium.ttf").as_slice(),
            ),
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/Inter-Semibold.ttf").as_slice(),
            ),
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/Inter-Tight.ttf").as_slice(),
            ),
            std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Bold.ttf").as_slice()),
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").as_slice(),
            ),
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/NotoSansDevanagari-Regular.ttf").as_slice(),
            ),
        ])
        .expect("bundled gallery fonts must load");
    ThemeProvider::init_with(theme, cx);
    if reduce_motion {
        herogpui_theme::set_reduce_motion(true, cx);
    }
    if control::capture_ms().is_some() {
        control::use_reference_time(cx);
    }
    if std::env::var("HEROGPUI_STAGE").as_deref() == Ok("plain") {
        control::use_plain_stage(cx);
    }
    control::init_section_filter(cx);
    control::init_specimen_filter(cx);
    control::set_preview_only(
        std::env::var("HEROGPUI_PREVIEW").as_deref() == Ok("component"),
        cx,
    );

    // `HEROGPUI_WINDOW_SIZE=1200x2000` opens the window at that size.
    // A capture is one PrintWindow of the whole window, so a taller
    // window is more of a page per screenshot -- and a window created
    // oversized keeps its size where a *resize* of a visible one is
    // clamped to the monitor.
    let (w, h) = std::env::var("HEROGPUI_WINDOW_SIZE")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once(['x', 'X'])?;
            Some((w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?))
        })
        .unwrap_or((1280., 820.));
    (w, h)
}

/// One JSON line naming the source tree this binary was built from, so a
/// driver can refuse an image built in a different checkout.
fn build_info() -> String {
    serde_json::json!({
        "source_dir": env!("CARGO_MANIFEST_DIR"),
        "version": env!("CARGO_PKG_VERSION"),
        "debug_assertions": cfg!(debug_assertions),
    })
    .to_string()
}

fn main() {
    // Answer before any platform or window initialization.
    if std::env::args().skip(1).any(|arg| arg == "--build-info") {
        println!("{}", build_info());
        return;
    }
    let page = initial_page();
    let theme = initial_theme();
    let reduce_motion =
        reduce_motion_requested(std::env::var("HEROGPUI_REDUCE_MOTION").ok().as_deref());

    #[cfg(all(target_os = "macos", feature = "native-capture"))]
    if let Ok(fps) = std::env::var("HEROGPUI_CAPTURE_FPS") {
        let fps = fps.parse::<u32>().expect("integer capture rate");
        control::fixed_clock::run(fps, page, |cx| setup(cx, theme, reduce_motion))
            .expect("fixed-clock Metal capture");
        return;
    }

    gpui_platform::application()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            let (w, h) = setup(cx, theme, reduce_motion);
            watch_theme_dir(cx);
            // Centring clamps to the display, which is exactly what a taller
            // window is trying to escape, so an explicit size gets explicit
            // bounds parked at the top-left.
            let bounds = if std::env::var("HEROGPUI_WINDOW_SIZE").is_ok() {
                Bounds {
                    origin: gpui::point(px(0.), px(0.)),
                    size: size(px(w), px(h)),
                }
            } else {
                Bounds::centered(None, size(px(w), px(h)), cx)
            };
            let start_page = page;
            // `HEROGPUI_UNFOCUSED=1` opens the window without taking focus, so
            // the screenshot and smoke scripts do not interrupt whatever you are
            // doing. The window still renders, which is what those scripts need;
            // only the activation is skipped.
            let unfocused = std::env::var("HEROGPUI_UNFOCUSED").is_ok_and(|v| v == "1");
            cx.spawn(async move |cx: &mut gpui::AsyncApp| {
                let window = cx
                    .open_window(
                        WindowOptions {
                            window_bounds: Some(WindowBounds::Windowed(bounds)),
                            focus: !unfocused,
                            show: control::capture_ms().is_none(),
                            titlebar: control::capture_ms().is_none().then_some(TitlebarOptions {
                                title: Some("HeroGPUI — Gallery".into()),
                                ..Default::default()
                            }),
                            ..Default::default()
                        },
                        move |_, cx| {
                            cx.new(move |cx| {
                                let mut g = Gallery::new(cx);
                                g.set_initial_page(start_page);
                                g
                            })
                        },
                    )
                    .await
                    .unwrap();
                cx.update(|cx| {
                    // `HEROGPUI_CONTROL=<file>` lets one process serve a whole batch of
                    // checks: the page, section, specimen, theme and overlay state all
                    // come from that file while the app runs.
                    control::spawn(window, cx);

                    // Activating raises the window and takes the focus, which is the
                    // one thing `HEROGPUI_UNFOCUSED=1` is asked not to do: a capture run
                    // would interrupt whatever the user is doing, once per page.
                    if !unfocused {
                        cx.activate(true);
                    }
                });
            })
            .detach();
        });
}

#[cfg(test)]
mod tests {
    use super::{build_info, reduce_motion_requested};

    #[test]
    fn build_info_names_this_source_tree() {
        let info: serde_json::Value = serde_json::from_str(&build_info()).unwrap();
        let dir = std::path::Path::new(info["source_dir"].as_str().unwrap());
        assert!(dir.join("src").join("main.rs").is_file());
        assert_eq!(info["version"], env!("CARGO_PKG_VERSION"));
        assert!(info["debug_assertions"].is_boolean());
    }

    #[test]
    fn the_reduce_motion_variable_keeps_its_0_12_meaning() {
        assert!(!reduce_motion_requested(None));
        assert!(!reduce_motion_requested(Some("0")));
        assert!(!reduce_motion_requested(Some("FALSE")));
        assert!(reduce_motion_requested(Some("1")));
        assert!(reduce_motion_requested(Some("true")));
        assert!(reduce_motion_requested(Some("")));
    }
}
