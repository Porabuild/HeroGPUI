//! Media gallery pages.

use super::*;

impl Gallery {
    // Media
    // -----------------------------------------------------------------------

    pub fn page_avatar(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        component_doc_page!(
            "Avatar",
            crate::pages::Page::Avatar.description(),
            crate::pages::Page::Avatar.import_line(),
            vec![
                (
                    "Usage",
                    "Fallback text uses 14px/20px, 12px/16px for small and 16px/24px for large avatars.",
                    specimen_body("avatar-main", gpui::div()
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .children(vec![
                            h::Avatar::new("usage-avatar")
                                .src(sample_avatar_source())
                                .name("John Doe")
                                .into_any_element(),
                            h::Avatar::new("usage-avatar-2")
                                .src(sample_avatar_source())
                                .name("Blue")
                                .into_any_element(),
                            h::Avatar::new("usage-avatar-3")
                                .fallback("JR")
                                .into_any_element(),
                        ])
                        .into_any_element(), cx),
                ),
                (
                    "Sizes",
                    specimen_body("avatar-sizes", gpui::div().flex().items_center().gap(px(16.))
                        .children([(Size::Sm, "SM"), (Size::Md, "MD"), (Size::Lg, "LG")]
                            .into_iter().enumerate().map(|(i, (size, initials))| {
                                h::Avatar::new(("size-avatar", i)).size(size).fallback(initials)
                            }))
                        .into_any_element(), cx),
                ),
                (
                    "Colors",
                    specimen_body("avatar-colors", gpui::div().flex().items_center().gap(px(16.))
                        .children([
                            (Color::Default, "DF"), (Color::Accent, "AC"), (Color::Success, "SC"),
                            (Color::Warning, "WR"), (Color::Danger, "DG"),
                        ].into_iter().enumerate().map(|(i, (color, initials))| {
                            h::Avatar::new(("color-avatar", i)).color(color).fallback(initials)
                        }))
                        .into_any_element(), cx),
                ),
                (
                    "Variants",
                    specimen_body("avatar-variants", spec_row(
                        h::AvatarVariant::ALL
                            .iter()
                            .enumerate()
                            .map(|(i, v)| {
                                spec(
                                    v.label(),
                                    h::Avatar::new(("variant-avatar", i))
                                        .name("HG")
                                        .color(Color::Accent)
                                        .variant(*v),
                                    cx,
                                )
                            })
                            .collect()
                    ), cx),
                ),
                (
                    "Fallback Content",
                    specimen_body("avatar-fallback", spec_row(vec![
                        spec(
                            "Initials",
                            h::Avatar::new("initials-avatar").name("Jane Doe"),
                            cx,
                        ),
                        spec("No name", h::Avatar::new("unnamed-avatar"), cx),
                        // v3's own Fallback Content example drives a
                        // deliberately broken URL with
                        // `<Avatar.Fallback delayMs={600}>`; an unregistered
                        // asset path fails identically here (no network), and
                        // the initials replace the box once the delay elapses.
                        spec(
                            "Broken image",
                            h::Avatar::new("delay-avatar")
                                .name("NA")
                                .src("images/avatar-broken.png")
                                .delay_ms(600),
                            cx,
                        ),
                        spec(
                            "Custom fallback",
                            h::Avatar::new("icon-avatar")
                                .name("HG")
                                .fallback(icon(h::icons::HEART_FILL, cx)),
                            cx,
                        ),
                        spec(
                            "Fallback color",
                            h::Avatar::new("fb-color-avatar")
                                .name("HG")
                                .color(Color::Accent)
                                .variant(h::AvatarVariant::Soft)
                                .fallback_color(Color::Warning),
                            cx,
                        ),
                    ]), cx),
                ),
                (
                    "Custom Image Component", "A custom image source composes the same way: the loader below supplies the embedded sample image itself, and `on_load` fires once the image is ready and replaces the fallback.",
                    specimen_body("avatar-custom-image", col(vec![
                        spec(
                            "Custom loader",
                            h::Avatar::new("custom-loader-avatar")
                                .name("JD")
                                .src(sample_avatar_source())
                                .fallback("JD")
                                .on_load(|_, cx| {
                                    h::Toast::new("Avatar image loaded")
                                        .description("on_load fired once for the custom source.")
                                        .push(Some(std::time::Duration::from_secs(3)), cx);
                                }),
                            cx,
                        ),
                    ]), cx),
                ),
                (
                    "Styling Overrides",
                    "`radius(px)` replaces the default corner and `sx` squares just the top-left corner, on the fallback and the loaded image.",
                    specimen_body("avatar-styling", row(vec![h::Avatar::new("avatar-override")
                        .name("Jane Doe")
                        .radius(px(8.))
                        .sx(|el| el.rounded_tl(px(0.)))
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the overlap backdrop is stepped, 40 times a second, on the shared clock"
    )]
    pub fn page_avatar_group(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        const USERS: [&str; 5] = [
            "John Doe",
            "Kate Wilson",
            "Emily Chen",
            "Michael Brown",
            "Olivia Davis",
        ];
        // One avatar per user, with an id unique to the example it sits in.
        fn users(example: &'static str, take: usize) -> Vec<h::Avatar> {
            USERS
                .iter()
                .take(take)
                .enumerate()
                .map(|(i, name)| h::Avatar::new((example, i)).name(*name))
                .collect()
        }
        // The tagged backdrop moves by one complete 24px tile each cycle.
        fn overlap_group(
            id: &'static str,
            overlap: h::AvatarGroupOverlap,
            cx: &gpui::App,
        ) -> AnyElement {
            use gpui::AnimationExt as _;
            let colors = cx.colors();
            let danger = colors.danger.color;
            let base = herogpui_core::mix_oklab(colors.surface.background, danger, 0.06);
            // Tint opaque masks against the known backdrop. The web and
            // Metal renderers apply different gamma to low-alpha SVG fills.
            let stripes = gpui::div()
                .absolute()
                .left(px(-24.))
                .top(px(-24.))
                .w(px(288.))
                .h(px(120.))
                .children(
                    [
                        ("herogpui/icons/group-stripes-light.svg", 0.12),
                        ("herogpui/icons/group-stripes.svg", 0.28),
                    ]
                    .into_iter()
                    .map(|(path, strength)| {
                        gpui::svg()
                            .absolute()
                            .inset_0()
                            .size_full()
                            .path(path)
                            .text_color(base.blend(danger.opacity(strength)))
                    }),
                );
            let backdrop = if cx.reduce_motion() {
                stripes.into_any_element()
            } else {
                let scroll = gpui::Animation::new(std::time::Duration::from_millis(2800))
                    .repeat_synced()
                    .with_steps(112);
                stripes
                    .with_animation((id, 5usize), scroll, |tile, progress| {
                        let offset = px(24. * (progress - 1.));
                        tile.left(offset).top(offset)
                    })
                    .into_any_element()
            };
            gpui::div()
                .relative()
                .overflow_hidden()
                .rounded(px(12.))
                .p(px(24.))
                .bg(base)
                .child(backdrop)
                .child(
                    h::AvatarGroup::new(id)
                        .overlap(overlap)
                        .size(Size::Lg)
                        .children(
                            ["JD", "AB", "EC", "SM"]
                                .into_iter()
                                .enumerate()
                                .map(|(i, initials)| h::Avatar::new((id, i)).fallback(initials)),
                        )
                        .count(h::AvatarGroupCount::new((id, 4usize)).child("+2")),
                )
                .into_any_element()
        }
        let colors = cx.colors();
        component_doc_page!(
            "AvatarGroup",
            crate::pages::Page::AvatarGroup.description(),
            crate::pages::Page::AvatarGroup.import_line(),
            vec![
                (
                    "Usage",
                    specimen_body("avatar-group-main", row(vec![h::AvatarGroup::new("ag-basic")
                        .children(
                            ["John Doe", "Kate Wilson", "Emily Chen", "Michael Brown"]
                                .iter()
                                .enumerate()
                                .map(|(i, name)| {
                                    h::Avatar::new(("ag-basic-user", i))
                                        .src(sample_avatar_source())
                                        .name(*name)
                                })
                                .collect::<Vec<_>>(),
                        )
                        .into_any_element()]), cx),
                ),
                (
                    "Max",
                    specimen_body("avatar-group-max", row(vec![h::AvatarGroup::new("ag-max")
                        .max(3)
                        .children(users("ag-max-user", 5))
                        .into_any_element()]), cx),
                ),
                (
                    "With Count",
                    specimen_body("avatar-group-count", row(vec![h::AvatarGroup::new("ag-count")
                        .size(Size::Sm)
                        .children(users("ag-count-user", 3))
                        .count(h::AvatarGroupCount::new("ag-count-total").child(format!("+{}", 12 - 3)))
                        .into_any_element()]), cx),
                ),
                (
                    "Sizes",
                    specimen_body("avatar-group-sizes",
                        gpui::div().flex().flex_col().items_center().gap(px(24.))
                            .children([
                                ("Small", Size::Sm, "ag-size-sm", "ag-size-sm-user"),
                                ("Medium (default)", Size::Md, "ag-size-md", "ag-size-md-user"),
                                ("Large", Size::Lg, "ag-size-lg", "ag-size-lg-user"),
                            ].into_iter().map(|(label, size, id, user_id)| {
                                gpui::div().flex().flex_col().items_center().gap(px(8.))
                                    .child(gpui::div().text_size(px(14.)).line_height(px(20.))
                                        .text_color(colors.muted).child(label))
                                    .child(h::AvatarGroup::new(id).size(size).children(users(user_id, 4)))
                            })).into_any_element(), cx),
                ),
                (
                    "Grid",
                    specimen_body("avatar-group-grid", row(vec![h::AvatarGroup::new("ag-grid")
                        .is_grid(true)
                        .max(5)
                        .children(users("ag-grid-user", 5))
                        .into_any_element()]), cx),
                ),
                (
                    "Overlap", "Clip reveals the stripes through the seam between fallback fills. Ring paints a 2px outline in the page background color. Images and custom geometry can still require a solid seam.",
                    specimen_body("avatar-group-overlap",
                        gpui::div().flex().flex_col().items_start().gap(px(24.))
                            .children([
                                ("clip", "ag-overlap-clip", h::AvatarGroupOverlap::Clip),
                                ("ring", "ag-overlap-ring", h::AvatarGroupOverlap::Ring),
                            ].into_iter().map(|(label, id, overlap)| {
                                gpui::div().flex().flex_col().gap(px(8.))
                                    .child(gpui::div().text_size(px(14.)).line_height(px(20.))
                                        .text_color(colors.muted).child(label))
                                    .child(overlap_group(id, overlap, cx))
                            })).into_any_element(), cx),
                ),
                (
                    "Custom Styles", "`overlap_distance` and `seam` stand in for the `--avatar-group-overlap` and `--avatar-group-seam` custom properties.",
                    specimen_body("avatar-group-custom-styles", row(vec![gpui::div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .rounded_full()
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.surface.background)
                        .py(px(4.))
                        .pl(px(4.))
                        .pr(px(12.))
                        .shadow_sm()
                        .child(
                            h::AvatarGroup::new("ag-custom")
                                .overlap(h::AvatarGroupOverlap::Clip)
                                .size(Size::Sm)
                                .overlap_distance(px(11.2))
                                .seam(px(2.))
                                .children(users("ag-custom-user", 3))
                                .child(
                                    h::Avatar::new("ag-custom-icon")
                                        .fallback(icon("herogpui/icons/person.svg", cx)),
                                )
                                .count(h::AvatarGroupCount::new("ag-custom-count").child("+3")),
                        )
                        .child(
                            gpui::div()
                                .text_size(px(14.))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(colors.foreground)
                                .child("Assignees"),
                        )
                        .into_any_element()]), cx),
                ),
            ],
            cx,
        )
    }

    // -----------------------------------------------------------------------
}
