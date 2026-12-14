//! Gallery asset source — embeds the HeroGPUI chrome icons and sample image,
//! then falls back to [`HeroGpuiAssets`] for the Lucide `IconName` set.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};
use herogpui_components::HeroGpuiAssets;

pub struct Assets;

macro_rules! assets {
    ($($name:literal => $file:literal),* $(,)?) => {
        const EMBEDDED: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/", $file)))),*
        ];

        impl AssetSource for Assets {
            fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
                match EMBEDDED.iter().find(|(p, _)| *p == path) {
                    Some((_, data)) => Ok(Some(Cow::Borrowed(*data))),
                    // The Lucide set (`IconName`) is embedded in the
                    // components crate; the gallery serves it from there
                    // rather than keeping a second copy of every file.
                    None => HeroGpuiAssets.load(path),
                }
            }

            fn list(&self, path: &str) -> Result<Vec<SharedString>> {
                let mut assets: Vec<SharedString> = EMBEDDED
                    .iter()
                    .filter(|(p, _)| p.starts_with(path))
                    .map(|(p, _)| SharedString::from(*p))
                    .collect();
                for asset in HeroGpuiAssets.list(path)? {
                    if !assets.contains(&asset) {
                        assets.push(asset);
                    }
                }
                Ok(assets)
            }
        }
    };
}

assets! {
    "herogpui/icons/checkbox-plus.svg" => "herogpui/icons/checkbox-plus.svg",
    "herogpui/icons/checkbox-heart.svg" => "herogpui/icons/checkbox-heart.svg",
    "herogpui/icons/worker-pencil.svg" => "herogpui/icons/worker-pencil.svg",
    "herogpui/icons/worker-eye.svg" => "herogpui/icons/worker-eye.svg",
    "herogpui/icons/worker-copy.svg" => "herogpui/icons/worker-copy.svg",
    "herogpui/icons/search-database.svg" => "herogpui/icons/search-database.svg",
    "herogpui/icons/accordion-arrows-rotate-left.svg" => "herogpui/icons/accordion-arrows-rotate-left.svg",
    "herogpui/icons/accordion-box.svg" => "herogpui/icons/accordion-box.svg",
    "herogpui/icons/accordion-chevrons-down.svg" => "herogpui/icons/accordion-chevrons-down.svg",
    "herogpui/icons/accordion-circle-chevron-down.svg" => "herogpui/icons/accordion-circle-chevron-down.svg",
    "herogpui/icons/accordion-credit-card.svg" => "herogpui/icons/accordion-credit-card.svg",
    "herogpui/icons/accordion-planet-earth.svg" => "herogpui/icons/accordion-planet-earth.svg",
    "herogpui/icons/accordion-receipt.svg" => "herogpui/icons/accordion-receipt.svg",
    "herogpui/icons/accordion-shopping-bag.svg" => "herogpui/icons/accordion-shopping-bag.svg",
    "herogpui/icons/accordion-chevron-down.svg" => "herogpui/icons/accordion-chevron-down.svg",
    "herogpui/icons/accordion-chevron-up.svg" => "herogpui/icons/accordion-chevron-up.svg",
    "herogpui/icons/accordion-minus.svg" => "herogpui/icons/accordion-minus.svg",
    "herogpui/icons/accordion-plus.svg" => "herogpui/icons/accordion-plus.svg",
    "herogpui/icons/search-clear.svg" => "herogpui/icons/search-clear.svg",
    "herogpui/icons/tray.svg" => "herogpui/icons/tray.svg",
    "herogpui/icons/tag-square-article.svg" => "herogpui/icons/tag-square-article.svg",
    "herogpui/icons/tag-rocket.svg" => "herogpui/icons/tag-rocket.svg",
    "herogpui/icons/tag-circle-xmark-fill.svg" => "herogpui/icons/tag-circle-xmark-fill.svg",
    "herogpui/icons/input-eye.svg" => "herogpui/icons/input-eye.svg",
    "herogpui/icons/input-eye-slash.svg" => "herogpui/icons/input-eye-slash.svg",
    "herogpui/icons/input-copy.svg" => "herogpui/icons/input-copy.svg",
    "herogpui/icons/switch-power.svg" => "herogpui/icons/switch-power.svg",
    "herogpui/icons/switch-check.svg" => "herogpui/icons/switch-check.svg",
    "herogpui/icons/switch-moon.svg" => "herogpui/icons/switch-moon.svg",
    "herogpui/icons/switch-sun.svg" => "herogpui/icons/switch-sun.svg",
    "herogpui/icons/switch-microphone.svg" => "herogpui/icons/switch-microphone.svg",
    "herogpui/icons/switch-microphone-slash.svg" => "herogpui/icons/switch-microphone-slash.svg",
    "herogpui/icons/switch-bell-slash.svg" => "herogpui/icons/switch-bell-slash.svg",
    "herogpui/icons/switch-bell-fill.svg" => "herogpui/icons/switch-bell-fill.svg",
    "herogpui/icons/switch-volume-fill.svg" => "herogpui/icons/switch-volume-fill.svg",
    "herogpui/icons/switch-volume-slash-fill.svg" => "herogpui/icons/switch-volume-slash-fill.svg",
    "herogpui/icons/form-check.svg" => "herogpui/icons/form-check.svg",
    "herogpui/icons/check.svg" => "herogpui/icons/check.svg",
    "herogpui/icons/calendar.svg" => "herogpui/icons/calendar.svg",
    "herogpui/icons/chevron_down.svg" => "herogpui/icons/chevron_down.svg",
    "herogpui/icons/chevron_up.svg" => "herogpui/icons/chevron_up.svg",
    "herogpui/icons/chevron_left.svg" => "herogpui/icons/chevron_left.svg",
    "herogpui/icons/chevron_right.svg" => "herogpui/icons/chevron_right.svg",
    "herogpui/icons/close.svg" => "herogpui/icons/close.svg",
    "herogpui/icons/search.svg" => "herogpui/icons/search.svg",
    "herogpui/icons/moon.svg" => "herogpui/icons/moon.svg",
    "herogpui/icons/sun.svg" => "herogpui/icons/sun.svg",
    "herogpui/icons/dots_vertical.svg" => "herogpui/icons/dots_vertical.svg",
    "herogpui/icons/prompt-arrow-up.svg" => "herogpui/icons/prompt-arrow-up.svg",
    "herogpui/icons/prompt-at.svg" => "herogpui/icons/prompt-at.svg",
    "herogpui/icons/prompt-microphone.svg" => "herogpui/icons/prompt-microphone.svg",
    "herogpui/icons/prompt-plug-connection.svg" => "herogpui/icons/prompt-plug-connection.svg",
    "herogpui/icons/pagination-left.svg" => "herogpui/icons/pagination-left.svg",
    "herogpui/icons/pagination-right.svg" => "herogpui/icons/pagination-right.svg",
    "herogpui/icons/plus.svg" => "herogpui/icons/plus.svg",
    "herogpui/icons/minus.svg" => "herogpui/icons/minus.svg",
    "herogpui/icons/eye.svg" => "herogpui/icons/eye.svg",
    "herogpui/icons/eye_off.svg" => "herogpui/icons/eye_off.svg",
    "herogpui/icons/copy.svg" => "herogpui/icons/copy.svg",
    "herogpui/icons/external_link.svg" => "herogpui/icons/external_link.svg",
    "herogpui/icons/arrow_left.svg" => "herogpui/icons/arrow_left.svg",
    "herogpui/icons/arrow_right.svg" => "herogpui/icons/arrow_right.svg",
    "herogpui/icons/ellipsis.svg" => "herogpui/icons/ellipsis.svg",
    "herogpui/icons/mail.svg" => "herogpui/icons/mail.svg",
    "herogpui/icons/key.svg" => "herogpui/icons/key.svg",
    "herogpui/icons/globe.svg" => "herogpui/icons/globe.svg",
    "herogpui/icons/bell.svg" => "herogpui/icons/bell.svg",
    "herogpui/icons/person.svg" => "herogpui/icons/person.svg",
    "herogpui/icons/group-stripes-light.svg" => "herogpui/icons/group-stripes-light.svg",
    "herogpui/icons/group-stripes.svg" => "herogpui/icons/group-stripes.svg",
    "herogpui/icons/toggle-bold.svg" => "herogpui/icons/toggle-bold.svg",
    "herogpui/icons/toggle-italic.svg" => "herogpui/icons/toggle-italic.svg",
    "herogpui/icons/toggle-underline.svg" => "herogpui/icons/toggle-underline.svg",
    "herogpui/icons/toggle-strikethrough.svg" => "herogpui/icons/toggle-strikethrough.svg",
    "herogpui/icons/toggle-text-align-left.svg" => "herogpui/icons/toggle-text-align-left.svg",
    "herogpui/icons/toggle-text-align-center.svg" => "herogpui/icons/toggle-text-align-center.svg",
    "herogpui/icons/toggle-text-align-right.svg" => "herogpui/icons/toggle-text-align-right.svg",
    "herogpui/icons/group-code-fork.svg" => "herogpui/icons/group-code-fork.svg",
    "herogpui/icons/group-qr-code.svg" => "herogpui/icons/group-qr-code.svg",
    "herogpui/icons/group-star.svg" => "herogpui/icons/group-star.svg",
    "herogpui/icons/group-pin.svg" => "herogpui/icons/group-pin.svg",
    "herogpui/icons/group-thumbs-up.svg" => "herogpui/icons/group-thumbs-up.svg",
    "herogpui/icons/group-thumbs-down.svg" => "herogpui/icons/group-thumbs-down.svg",
    "herogpui/icons/group-picture.svg" => "herogpui/icons/group-picture.svg",
    "herogpui/icons/group-video.svg" => "herogpui/icons/group-video.svg",
    "herogpui/icons/group-text-align-justify.svg" => "herogpui/icons/group-text-align-justify.svg",
    "herogpui/icons/group-chevron-left.svg" => "herogpui/icons/group-chevron-left.svg",
    "herogpui/icons/group-chevron-right.svg" => "herogpui/icons/group-chevron-right.svg",
    "herogpui/icons/paperclip.svg" => "herogpui/icons/paperclip.svg",
    "herogpui/icons/social-google.svg" => "herogpui/icons/social-google.svg",
    "herogpui/icons/social-logo-apple.svg" => "herogpui/icons/social-logo-apple.svg",
    "herogpui/icons/social-github.svg" => "herogpui/icons/social-github.svg",
    "herogpui/icons/toggle-heart.svg" => "herogpui/icons/toggle-heart.svg",
    "herogpui/icons/toggle-heart-fill.svg" => "herogpui/icons/toggle-heart-fill.svg",
    "herogpui/icons/toggle-bookmark.svg" => "herogpui/icons/toggle-bookmark.svg",
    "herogpui/icons/heart.svg" => "herogpui/icons/heart.svg",
    "herogpui/icons/heart_fill.svg" => "herogpui/icons/heart_fill.svg",
    "herogpui/icons/close_circle.svg" => "herogpui/icons/close_circle.svg",
    "herogpui/icons/trash.svg" => "herogpui/icons/trash.svg",
    "herogpui/icons/gear.svg" => "herogpui/icons/gear.svg",
    "herogpui/icons/spinner.svg" => "herogpui/icons/spinner.svg",
    "herogpui/icons/loader_2.svg" => "herogpui/icons/loader_2.svg",
    "herogpui/icons/tooltip_arrow.svg" => "herogpui/icons/tooltip_arrow.svg",
    "herogpui/icons/alert_triangle.svg" => "herogpui/icons/alert_triangle.svg",
    "herogpui/icons/info_circle.svg" => "herogpui/icons/info_circle.svg",
    "herogpui/icons/check_circle.svg" => "herogpui/icons/check_circle.svg",
    "herogpui/icons/circle_exclamation.svg" => "herogpui/icons/circle_exclamation.svg",
    "herogpui/icons/warning_triangle.svg" => "herogpui/icons/warning_triangle.svg",
    "herogpui/sample.png" => "herogpui/sample.png",
    "herogpui/qr-code-native.png" => "herogpui/qr-code-native.png",
}
