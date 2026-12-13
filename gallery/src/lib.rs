//! HeroGPUI Gallery — living documentation for the HeroGPUI component
//! library, mirroring heroui.com/docs.
//!
//! Exposed as a library, in addition to this package's native `main.rs`
//! binary, so the wasm web crate (`crates/herogpui-web`) can reuse the same
//! `Gallery` shell, pages and demo state rather than reimplementing them.
//! Everything platform-specific (reading `HEROGPUI_*` environment variables
//! versus a URL query string, opening a native window versus a web canvas)
//! stays out of this crate, in each entry point's own binary.

#[doc(hidden)]
pub use herogpui_components::a11y::observer;
pub mod app;
pub mod assets;
pub mod control;
mod highlight;
#[cfg(test)]
mod interaction_sweep;
pub mod pages;
#[cfg(test)]
mod snippet_check;

use crate::pages::Page;

/// The page whose nav title is `name`, if there is one.
pub fn page_named(name: &str) -> Option<Page> {
    herogpui_gallery_pages::all_pages()
        .into_iter()
        .find(|p| section_title(*p) == name)
}

/// The page whose website slug is `slug`, if there is one (e.g.
/// `"date-picker"` for the nav title `"Date Picker"`).
///
/// A slug is the nav title split at word boundaries, lowercased with every non-alphanumeric run
/// collapsed to a single `-` and edge separators trimmed -- the same scheme
/// the documentation generator (`web/scripts/lib/rust.mjs` `slugify`) uses
/// for component URLs, so the website's `?story=` values resolve here
/// without a hand-maintained mapping.
pub fn page_from_slug(slug: &str) -> Option<Page> {
    // Preserve links made before camel-case titles were split.
    if slug == "avatargroup" {
        return Some(Page::AvatarGroup);
    }
    herogpui_gallery_pages::all_pages()
        .into_iter()
        .find(|p| slug_of_title(p.title()) == slug)
}

/// Mirror the documentation generator's slugify in web/scripts/lib/rust.mjs.
/// Split before a capital following a lowercase letter or digit, and at the
/// last capital of an acronym when a lowercase word follows.
fn slug_of_title(title: &str) -> String {
    let mut slug = String::with_capacity(title.len());
    let bytes = title.as_bytes();
    for (i, &ch) in bytes.iter().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            continue;
        }
        if !slug.is_empty() {
            let prev = bytes[i - 1];
            if !prev.is_ascii_alphanumeric()
                || (ch.is_ascii_uppercase()
                    && (!prev.is_ascii_uppercase()
                        || bytes.get(i + 1).is_some_and(u8::is_ascii_lowercase)))
            {
                slug.push('-');
            }
        }
        slug.push(char::from(ch.to_ascii_lowercase()));
    }
    slug
}

#[test]
fn story_links_resolve_mixed_case_titles_and_acronyms() {
    assert_eq!(page_from_slug("avatar-group"), Some(Page::AvatarGroup));
    assert_eq!(page_from_slug("avatargroup"), Some(Page::AvatarGroup));
    assert_eq!(page_from_slug("input-otp"), Some(Page::InputOtp));
    assert_eq!(page_from_slug("label-messages"), Some(Page::FieldSlots));
    assert_eq!(slug_of_title("URLField 2FA"), "url-field-2-fa");
    assert_eq!(page_from_slug("missing-story"), None);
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

/// Deliver a semantic click through the same platform input path as the gallery driver.
pub fn activate_at(at: gpui::Point<gpui::Pixels>, window: &mut gpui::Window, cx: &mut gpui::App) {
    control::dispatch_step(&control::Step::Click(at), window, cx)
        .expect("click is an infallible input step");
}
