use super::*;

/// The character Enter inserts in a multi-line field.
pub(super) const NEWLINE: char = '\n';

/// Everything the multi-line body needs to draw itself.
pub(super) struct MultilineBody<'a> {
    pub(super) value: &'a str,
    pub(super) cursor: usize,
    pub(super) selection: Option<(usize, usize)>,
    pub(super) focused: bool,
    /// The caret's element id, height and colour.
    pub(super) caret: (gpui::ElementId, Pixels, gpui::Hsla),
    pub(super) selection_bg: gpui::Hsla,
    /// Where each paragraph was painted, filled in during layout so a click can
    /// be measured against the text it actually landed on.
    pub(super) paragraphs: Entity<Vec<gpui::Bounds<Pixels>>>,
}

/// One paragraph per newline, each wrapping, with the caret and selection
/// placed inside the paragraph they fall in.
///
/// gpui does wrap text — the default `WhiteSpace::Normal` — so a real
/// multi-line surface only needed the newlines split out and the caret located
/// within them. The single-line field opts out with `whitespace_nowrap`.
pub(super) fn multiline_body(b: MultilineBody<'_>, cx: &App) -> gpui::AnyElement {
    let (caret_id, caret_h, caret_color) = b.caret;
    let mut col = gpui::div().flex().flex_col().items_start().w_full();
    // Char offset each line starts at, so the cursor and selection — which are
    // offsets into the whole value — can be mapped into it.
    let mut start = 0usize;
    let lines: Vec<&str> = b.value.split('\n').collect();
    let last = lines.len().saturating_sub(1);
    for (i, line) in lines.iter().enumerate() {
        let len = line.chars().count();
        let end = start + len;
        // `min_w_0` on the text spans is what lets each wrap inside the field
        // instead of pushing the row wider than its box.
        let mut para = gpui::div()
            .flex()
            .flex_wrap()
            .items_center()
            .w_full()
            .min_w_0();

        // A zero-size probe at the head of the paragraph: `canvas` is the only
        // element told its own bounds, and a click in a wrapped paragraph has
        // to be measured against where that paragraph was actually laid out.
        para = para.child(
            gpui::canvas(
                {
                    let sink = b.paragraphs.clone();
                    move |bounds: gpui::Bounds<Pixels>, _window, cx| {
                        sink.update(cx, |slots, _| {
                            if slots.len() <= i {
                                slots.resize(i + 1, gpui::Bounds::default());
                            }
                            slots[i] = bounds;
                        });
                        bounds
                    }
                },
                |_, _, _, _| {},
            )
            .w_full()
            .h(px(0.))
            .flex_shrink_0(),
        );

        // The selection, clipped to this line.
        let local_sel = b.selection.and_then(|(lo, hi)| {
            let lo = lo.max(start);
            let hi = hi.min(end);
            (lo < hi).then_some((lo - start, hi - start))
        });

        if let Some((lo, hi)) = local_sel {
            let before: String = line.chars().take(lo).collect();
            let selected: String = line.chars().skip(lo).take(hi - lo).collect();
            let after: String = line.chars().skip(hi).collect();
            para = para
                .child(gpui::div().min_w_0().child(before))
                .child(
                    gpui::div()
                        .min_w_0()
                        .px(px(1.))
                        .rounded(px(4.))
                        .bg(b.selection_bg)
                        .child(selected),
                )
                .child(gpui::div().min_w_0().child(after));
        } else if b.selection.is_none() && b.cursor >= start && b.cursor <= end {
            let at = b.cursor - start;
            let before: String = line.chars().take(at).collect();
            let after: String = line.chars().skip(at).collect();
            para = para.child(gpui::div().min_w_0().child(before));
            if b.focused {
                para = para.child(crate::anim::caret_blink(
                    gpui::div()
                        .w(px(1.5))
                        .h(caret_h)
                        .bg(caret_color)
                        .flex_shrink_0(),
                    caret_id.clone(),
                    cx,
                ));
            }
            para = para.child(gpui::div().min_w_0().child(after));
        } else {
            para = para.child(gpui::div().w_full().min_w_0().child(line.to_string()));
        }

        col = col.child(para);
        // +1 for the newline the split consumed, except after the last line.
        start = end + usize::from(i < last);
    }
    col.into_any_element()
}

fn apply_textarea_style(
    target: &mut herogpui_theme::TextFieldStyle,
    ta: &herogpui_theme::TextAreaStyle,
) {
    use herogpui_theme::ComponentStyle as _;
    let mut overlay = herogpui_theme::TextFieldStyle::default();
    overlay.variant = ta.variant;
    overlay.padding_x = ta.padding_x;
    overlay.text_size = ta.text_size;
    overlay.radius = ta.radius;
    overlay.is_bare = ta.is_bare;
    overlay.focus_ring = ta.focus_ring;
    overlay.background = ta.background;
    overlay.foreground = ta.foreground;
    overlay.placeholder = ta.placeholder;
    target.refine(&overlay);
}

pub(crate) fn resolve_field_theme(
    is_textarea: bool,
    recipes: &[SharedString],
    cx: &App,
) -> herogpui_theme::TextFieldStyle {
    if is_textarea {
        let mut merged = cx.theme().components.text_field.defaults.clone();
        let ta = cx
            .theme()
            .components
            .textarea
            .resolve_named("textarea", recipes);
        apply_textarea_style(&mut merged, &ta);
        merged
    } else {
        cx.theme()
            .components
            .text_field
            .resolve_named("text_field", recipes)
    }
}

pub(crate) fn refine_field_theme_named(
    is_textarea: bool,
    target: &mut herogpui_theme::TextFieldStyle,
    recipes: &[SharedString],
    cx: &App,
) {
    if recipes.is_empty() {
        return;
    }
    if is_textarea {
        let mut ta = herogpui_theme::TextAreaStyle::default();
        cx.theme()
            .components
            .textarea
            .refine_named("textarea", &mut ta, recipes);
        apply_textarea_style(target, &ta);
    } else {
        cx.theme()
            .components
            .text_field
            .refine_named("text_field", target, recipes);
    }
}

impl RenderOnce for Input {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // One structured id per rendered field, and every part of the field
        // hangs off it. The state entity is what makes it unique, and
        // `named_usize` keeps it as structure, so a part's name can never
        // fold into the base the way a formatted `"input-{n}-part"` string
        // can.
        let base_id =
            gpui::ElementId::named_usize("input", self.state.entity_id().as_u64() as usize);
        // `validationBehavior` travels with the name, on the state.
        if let Some(behavior) = self.validation_behavior {
            let state = self.state.clone();
            if state.read(cx).validation_behavior() != behavior {
                state.update(cx, |s, _| s.set_validation_behavior(behavior));
            }
        }
        // `focus_once` takes `cx` mutably, so it has to run before the theme
        // tokens are borrowed.
        // `value` / `defaultValue` seed the state once, before anything reads
        // it. `value` is v3's controlled spelling, so it outranks the
        // uncontrolled seed; the state owns the text afterwards, and
        // `InputState::set_value` is the imperative update.
        let seed = self.value.clone().or(self.default_value.clone());
        if let Some(text) = seed {
            let state = self.state.clone();
            crate::util::seed_once(
                window,
                cx,
                element_id::scoped(&base_id, "default"),
                move |cx| {
                    state.update(cx, |s, cx| {
                        s.set_value(text.to_string());
                        cx.notify();
                    });
                },
            );
        }
        // `name` lives on the state so the form can find it. Only write when
        // it differs, so this does not loop through `notify`.
        if self.state.read(cx).name() != self.name {
            let name = self.name.clone();
            self.state.update(cx, |s, _| s.set_name(name));
        }
        let is_successful = !self.is_disabled;
        if self.state.read(cx).is_successful() != is_successful {
            self.state
                .update(cx, |s, _| s.set_successful(is_successful));
        }
        // The read-only mirror: the form's constraint-validation bar reads
        // the rendered flag, the way it reads `name` and the resolved
        // validity off this state.
        if self.state.read(cx).is_read_only() != self.is_read_only {
            let read_only = self.is_read_only;
            self.state.update(cx, |s, _| s.set_read_only(read_only));
        }
        // v3 order: the controlled flag, then server errors, then `validate`,
        // with `errorMessage` as the fallback. Resolved here, ahead of the
        // theme borrow, because the write below needs `&mut cx`. The server
        // slot is two sources: the messages the `Form`'s `validationErrors`
        // record routed into this state by name, then the field's own
        // `validationErrors` prop.
        let value_now = self.state.read(cx).value().to_owned();
        let mut server_errors = self.state.read(cx).routed_errors().to_vec();
        server_errors.extend(self.validation_errors.iter().cloned());
        let validate_result = self.validate.as_ref().and_then(|f| f(&value_now));
        let mut validity = crate::validation::resolve(
            self.is_invalid,
            &server_errors,
            validate_result.clone(),
            self.error_message.clone(),
        );
        // The commit-gated half of the same resolution: `validate` and the
        // HTML5 attributes only, with the controlled flag, server messages
        // and `errorMessage` left out — those stay live in every mode.
        let mut pending = crate::validation::resolve(false, &[], validate_result, None);
        // v3's native validation enforces the HTML5 attribute constraints too:
        // a `minLength`/`pattern`/`min`/`max`/`step` violation is a field error
        // even when the controlled flags and `validate` say nothing, and a
        // native form must block on it. The merge touches only the flag — the
        // message slot stays untouched, so no error line appears.
        if !self.validity(&value_now).is_valid() {
            validity.is_invalid = true;
            pending.is_invalid = true;
        }
        // The form reads this back through `FormField::text`; written only
        // when it differs, so the write cannot notify-re-render forever
        // (`set_name` guards its state write the same way).
        let validity_state = self.state.clone();
        if validity_state.read(cx).validity() != &validity {
            validity_state.update(cx, |s, _| s.set_validity(validity.clone()));
        }
        if validity_state.read(cx).pending() != &pending {
            validity_state.update(cx, |s, _| s.set_pending(pending.clone()));
        }
        let focus_handle = self.state.read(cx).focus_handle.clone();
        if self.auto_focus {
            crate::util::focus_once(
                window,
                cx,
                element_id::scoped(&base_id, "autofocus"),
                &focus_handle,
            );
        }
        // Where the text starts, remembered from the last frame: a `canvas` is
        // the only element that is told its own bounds, and a click has to be
        // measured against something. `use_keyed_state` takes `cx` mutably, so
        // it precedes the theme.
        let text_origin =
            element_id::keyed_state(window, cx, &base_id, "text-origin", |_, _| None::<Pixels>);
        // The same trick for a wrapped body, one entry per paragraph.
        let paragraph_bounds =
            element_id::keyed_state(window, cx, &base_id, "paragraphs", |_, _| {
                Vec::<gpui::Bounds<Pixels>>::new()
            });
        let resize = (self.use_textarea_theme && self.textarea_resizable).then(|| {
            element_id::keyed_state(window, cx, &base_id, "textarea-resize", |_, _| {
                crate::textarea::Resize::default()
            })
        });
        // The font the field draws with, captured here: at event time the text
        // style stack is empty and the shaping would use the wrong face.
        // A `font_family` refinement on the box below is pushed onto the
        // window's text-style stack only while that element prepaints, which
        // is after this `render` has already built the tree — verified against
        // pinned gpui-pre 0.3.3 (`Window::text_style` folds
        // `text_style_stack`, pushed in `with_text_style`). So the family is
        // threaded into the captured font explicitly.
        let mut text_font = window.text_style().font();
        if self.tabular_numbers {
            text_font.features = crate::util::tabular_font_features();
        }
        let disabled_opacity = cx.layout().disabled_opacity;
        let focused = focus_handle.is_focused(window);
        // v3 commits a field's validation on blur — but only when the value
        // changed since focus, mirroring the native `change` event — and on
        // submit, which `FormField::commit` reaches for every field. Until a
        // commit the gated half stays internal: `pending` still feeds a
        // `Form`'s blocked decision through `validity`, but the field paints
        // only the live sources plus the last committed snapshot. `left_focus`
        // returns the value the field held at focus on the one render focus
        // has just left.
        if let Some(arrival) = crate::validation::left_focus(
            element_id::scoped(&base_id, "left-focus"),
            focused,
            &value_now,
            window,
            cx,
        ) {
            if arrival != value_now {
                self.state.update(cx, |state, _| state.commit_display());
            }
        }
        // What the field paints. `Allow` (= React Aria's `aria` behavior)
        // shows every source live, validate included, with no commit at
        // all. `Native` keeps the controlled flag, the server messages and
        // `errorMessage` live, but the validate/HTML5 half is the committed
        // `displayed` snapshot — edits after a commit leave it untouched
        // until the next commit.
        let display_validity = match &self.display_override {
            Some(overridden) => overridden.clone(),
            None => crate::validation::display_validity(
                self.state.read(cx).validation_behavior(),
                &validity,
                self.is_invalid,
                &server_errors,
                self.state.read(cx).displayed(),
                self.error_message.clone(),
            ),
        };
        if !focused && self.state.read(cx).marked.is_some() {
            self.state.update(cx, |state, _| state.marked = None);
        }
        // The shared hover tween below borrows the app mutably; own the theme
        // snapshot so the remaining field labels and clear affordance can use
        // the same resolved tokens after the animation is installed.
        let colors = cx.colors().clone();
        let field_theme = if let Some(mut outer) = self.group_theme {
            refine_field_theme_named(self.use_textarea_theme, &mut outer, &self.recipes, cx);
            outer
        } else {
            resolve_field_theme(self.use_textarea_theme, &self.recipes, cx)
        };
        if !self.variant_is_set {
            if let Some(variant) = field_theme.variant {
                self.variant = variant;
            }
        }
        if !self.is_bare_is_set {
            if let Some(is_bare) = field_theme.is_bare {
                self.is_bare = is_bare;
            }
        }
        if self.focus_ring.is_none() {
            self.focus_ring = field_theme.focus_ring;
        }
        self.height = self.height.or(field_theme.height);
        self.padding_x = self.padding_x.or(field_theme.padding_x);
        self.radius = self.radius.or(field_theme.radius);
        let theme_background = field_theme.background.map(|color| color.resolve(&colors));
        let theme_foreground = field_theme.foreground.map(|color| color.resolve(&colors));
        let theme_placeholder = field_theme
            .placeholder
            .map_or(colors.muted, |color| color.resolve(&colors));
        let accent = colors.accent;
        let field_focus = crate::util::FieldFocus {
            is_focused: focused,
            is_focus_within: focus_handle.contains_focused(window, cx),
            is_focus_visible: focused && crate::util::focus_visible(cx),
        };

        // v3's field children-as-a-function: the caller builds the parts from the
        // focus state, so the field's own stack is skipped entirely.
        if let Some(render) = self.field_content.clone() {
            return render(InputFieldRenderState {
                focus: field_focus,
                is_disabled: self.is_disabled,
                is_invalid: display_validity.is_invalid,
                is_read_only: self.is_read_only,
                is_required: self.is_required,
                value: value_now.into(),
            });
        }
        if let Some(render) = self.content.clone() {
            return render(field_focus);
        }

        // HeroUI uses text-base below sm and text-sm from sm up. The
        // single-line input adds 8px padding above and below the line.
        // Fixed-height owners such as NumberField supply their own height.
        let (h, text, line_height) = crate::util::field_value_metrics(window);
        let h = self.height.unwrap_or(h);
        let text = self.text_size.or(field_theme.text_size).unwrap_or(text);
        let family = crate::util::field_value_family(window, text, &self.font_family);
        if let Some(family) = &family {
            text_font.family = family.clone();
        }

        let is_invalid = display_validity.is_invalid;
        let show_focus_ring = self.focus_ring.unwrap_or(true);
        let _border_color = if is_invalid {
            colors.danger.color
        } else if focused {
            colors.focus
        } else {
            colors.border
        };
        let multiline = self.multiline;
        // `.textarea` is `py-2` over a `min-height: 38px`; `rows` raises
        // that floor. Without this the field ignored `rows`, so every
        // TextArea came out one line tall inside a taller wrapper.
        let multiline_h = self.min_h.unwrap_or(px(38.));
        let multiline_h = resize
            .as_ref()
            .and_then(|state| state.read(cx).height)
            .or_else(|| {
                self.rows
                    .map(|rows| crate::textarea::rows_height(rows, line_height))
            })
            .unwrap_or(multiline_h)
            .max(multiline_h);
        // The field box is the `<input>` (or `<textarea>`) upstream renders:
        // its role follows `type`, except that a multi-line field is a
        // `<textarea>`, whose role is the multiline one. The name and the
        // description come from the field anatomy, joined the way
        // `useField` joins the description and error ids.
        let a11y_role = if multiline {
            crate::a11y::Role::MultilineTextInput
        } else {
            self.input_type.a11y_role()
        };
        // The accessible value must match the painted text. Keep the raw
        // value in the model for validation and change callbacks only.
        let value = displayed_value(self.state.read(cx), self.input_type.masks());
        let a11y_name = crate::a11y::Name::field(
            self.a11y_label.as_ref().or(self.label.as_ref()),
            self.description.as_ref(),
            &display_validity,
        );
        // The box and shared field chrome use the same resolved radius.
        let radius = self.radius.unwrap_or_else(|| crate::util::field_radius(cx));
        let mut field = gpui::div()
            .id(base_id.clone())
            .map(|el| {
                crate::a11y::observe(el, cx, Some(&focus_handle), |el| {
                    el.a11y_named(a11y_role, &a11y_name)
                        .a11y_state(ControlState {
                            disabled: self.is_disabled,
                            invalid: is_invalid,
                            required: self.is_required,
                            read_only: self.is_read_only,
                            ..ControlState::default()
                        })
                        .a11y_text(&value, self.placeholder.as_ref())
                })
            })
            .flex()
            // Multi-line: the text starts at the top, the box grows downward
            // with the content, and the width is fixed so lines can wrap.
            .map(|f| {
                if multiline {
                    f.items_start()
                        .min_h(multiline_h)
                        .py(px(8.))
                        .w_full()
                        .overflow_hidden()
                } else {
                    f.items_center().h(h)
                }
            })
            .gap(px(8.))
            // `.input-group__input` keeps `px-3` except on a side that touches
            // an addon, which carries the padding instead.
            .map(|f| {
                // Only the group owner's override reaches a grouped field;
                // the public `Input::padding_x` keeps its documented
                // grouped-ignored behavior, and unset means `px-3`.
                let padding_x = self.group_padding_x.unwrap_or(px(12.));
                match self.in_group {
                    None => f.px(px(12.)),
                    Some((prefix, suffix)) => f
                        .flex_1()
                        .pl(if prefix { px(0.) } else { padding_x })
                        .pr(if suffix { px(0.) } else { padding_x }),
                }
            })
            // `Input::padding_x` replaces the standalone `px-3`; a grouped
            // field keeps the addon rules above.
            .when_some(
                self.padding_x.filter(|_| self.in_group.is_none()),
                |f, padding_x| f.px(padding_x),
            )
            .text_size(text)
            .line_height(line_height)
            .when(self.tabular_numbers, |f| {
                f.font_features(crate::util::tabular_font_features())
            })
            .when_some(family, |f, family| f.font_family(family))
            // A grouped input is the transparent middle of the shared
            // `.input-group` shell. HeroUI's `.input-group__input` is
            // `rounded-none`; letting the inner field keep its field radius
            // makes custom fills and focus overlays expose a second set of
            // corners inside the group's single rounded outline.
            .when(self.in_group.is_none(), |f| f.rounded(radius))
            .when(!self.is_disabled, |e| {
                e.cursor(gpui::CursorStyle::IBeam)
                    .track_focus(&focus_handle)
                    .key_context("Input")
                    // A click puts the caret where it landed, and a drag with
                    // the button down selects -- what a text field does, and
                    // what this one did not: the caret stayed wherever the
                    // value had left it, so the middle of a word was
                    // unreachable with the mouse.
                    .on_mouse_down(gpui::MouseButton::Left, {
                        let fh = focus_handle.clone();
                        let st = self.state.clone();
                        let origin = text_origin.clone();
                        let font = text_font.clone();
                        let masks = self.input_type.masks();
                        let multiline = self.multiline;
                        let paras = paragraph_bounds.clone();
                        // Hit testing follows the text row advance, not the caret glyph height.
                        let line_h = line_height;
                        let size = text;
                        move |ev: &gpui::MouseDownEvent, window, cx| {
                            window.focus(&fh, cx);
                            let shown = displayed_value(st.read(cx), masks);
                            let at = if multiline {
                                let boxes = paras.read(cx).clone();
                                let Some(at) = char_at_point(
                                    &shown,
                                    ev.position,
                                    &boxes,
                                    &font,
                                    size,
                                    line_h,
                                    window,
                                ) else {
                                    return;
                                };
                                at
                            } else {
                                let Some(left) = *origin.read(cx) else {
                                    return;
                                };
                                char_at_x(&shown, ev.position.x - left, &font, size, window)
                            };
                            st.update(cx, |s, cx| {
                                s.marked = None;
                                s.cursor = at;
                                s.anchor = None;
                                // A double click takes the word under the
                                // pointer and a triple click the lot, the way
                                // every other text field does.
                                match ev.click_count {
                                    2 => {
                                        s.anchor = Some(word_target(&s.value, at, false));
                                        s.cursor = word_target(&s.value, at, true);
                                    }
                                    n if n >= 3 => select_all(s),
                                    _ => {}
                                }
                                cx.notify();
                            });
                        }
                    })
                    .on_mouse_move({
                        let st = self.state.clone();
                        let origin = text_origin.clone();
                        let font = text_font.clone();
                        let masks = self.input_type.masks();
                        let multiline = self.multiline;
                        let paras = paragraph_bounds.clone();
                        // Hit test wrapped rows at the same leading as the painted text.
                        let line_h = line_height;
                        let size = text;
                        move |ev: &gpui::MouseMoveEvent, window, cx| {
                            if ev.pressed_button != Some(gpui::MouseButton::Left) {
                                return;
                            }
                            let shown = displayed_value(st.read(cx), masks);
                            let at = if multiline {
                                let boxes = paras.read(cx).clone();
                                let Some(at) = char_at_point(
                                    &shown,
                                    ev.position,
                                    &boxes,
                                    &font,
                                    size,
                                    line_h,
                                    window,
                                ) else {
                                    return;
                                };
                                at
                            } else {
                                let Some(left) = *origin.read(cx) else {
                                    return;
                                };
                                char_at_x(&shown, ev.position.x - left, &font, size, window)
                            };
                            st.update(cx, |s, cx| {
                                if s.anchor.is_none() {
                                    s.anchor = Some(s.cursor);
                                }
                                s.marked = None;
                                s.cursor = at;
                                cx.notify();
                            });
                        }
                    })
            })
            // `status-disabled` is `--disabled-opacity`, which the theme owns.
            // Inside a group that dims its own box the field skips the second
            // coat; on its own (or a field disabled beside an enabled group)
            // it still dims itself.
            .when(self.is_disabled && !self.group_dim, |e| {
                e.opacity(disabled_opacity)
            });

        // The multi-line field's ring, parked until its content is in place;
        // see the chrome call below.
        let mut carrier_ring = None;
        // HeroUI's invalid-field-ring uses outline-1 outside the box until
        // focus replaces it with the danger ring. A layout border would
        // shift the text and increase a multi-line field's natural height.
        let invalid_outline = || crate::util::invalid_field_outline(radius, colors.danger.color);

        // Inside an `InputGroup` the group is the field: v3's
        // `.input-group__input` is `rounded-none border-0 bg-transparent
        // shadow-none`.
        // `is_bare` takes the same exit: one chrome call site, skipped by
        // either reason.
        if self.in_group.is_none() && !self.is_bare {
            // Both spellings of the field take the same overlay ring. The
            // single-line box does not clip, so the ring is its own child;
            // the multi-line box clips its wrapped text (`overflow_hidden`
            // above) and would cut a child ring, so its ring hangs on the
            // non-clipping carrier added once the content is in place.
            let ring = crate::util::field_ring_color(is_invalid, focused, show_focus_ring, cx);
            // Keep the invalid outline out of the layout border.
            field = crate::util::apply_field_chrome_ringless(
                field,
                self.variant,
                false,
                focused,
                show_focus_ring,
                Some(radius),
                cx,
            );
            if self.is_disabled && !self.group_dim && !multiline && disabled_opacity < 1. {
                field = crate::util::exterior_field_shadow(field, radius);
            }
            let transition = crate::anim::input_ring_transition(&base_id, ring, radius, window, cx);
            // The tagged outline remains visible over the shadow while
            // the focused field changes from valid to invalid.
            let outlined = is_invalid && (ring.is_none() || transition.is_some());
            // During a transition the animated layer owns the entire ring.
            let ring = ring.filter(|_| transition.is_none());
            if multiline {
                carrier_ring = Some((ring, outlined, transition));
            } else {
                field = crate::util::with_field_ring_overlay(field, ring, radius, cx)
                    .children(transition)
                    .when(outlined, |el| el.child(invalid_outline()));
            }

            if !self.is_disabled && !is_invalid && !focused && theme_background.is_none() {
                let idle_bg = match self.variant {
                    FieldVariant::Primary => colors.field.background,
                    FieldVariant::Secondary => colors.default.color,
                };
                let hover_bg = match self.variant {
                    FieldVariant::Primary => colors.field.hover(),
                    // `.input--secondary` uses the default-hover endpoint.
                    FieldVariant::Secondary => colors.default.hover(),
                };
                let hover_border = colors.field.border_hover();
                // Keep the editable Input as the stable behavior owner while
                // the listener-free visual fill follows HeroUI's 150ms
                // ease-smooth transition. The border endpoint is immediate,
                // and custom theme backgrounds retain their caller-owned fill.
                field = crate::anim::hover_fade(
                    field,
                    element_id::scoped(&base_id, "hover-fade"),
                    crate::anim::HoverFadeSpec::new((idle_bg, hover_bg))
                        .hover_border(Some(hover_border))
                        .duration_ms(150)
                        .easing(crate::anim::HoverFadeEasing::EaseSmooth),
                    |fill| fill.rounded(radius),
                    window,
                    cx,
                );
            }
            if let Some(background) = theme_background {
                field = field.bg(background);
            }
        }
        if let Some(foreground) = theme_foreground {
            field = field.text_color(foreground);
        }

        // -- text content -----------------------------------------------------
        let st = self.state.read(cx);
        let cursor = st.cursor;
        let is_empty = value.is_empty();
        // IME marked text lives inside `value`, so a composition already
        // makes the field non-empty; the explicit check keeps the placeholder
        // from ever painting under marked text.
        let empty_for_display = is_empty && st.marked.is_none();
        let selection = st.selection();

        // A multi-line field lays its lines out top-down and lets each one
        // wrap; a single-line one is a centred, non-wrapping row.
        let mut row = if self.multiline {
            gpui::div()
                .flex()
                .flex_col()
                .items_start()
                .w_full()
                .min_w_0()
                .flex_1()
        } else {
            let origin = text_origin.clone();
            gpui::div()
                .flex()
                .items_center()
                .min_w_0()
                .flex_1()
                // A zero-width item at the head of the row: its bounds are the
                // text's left edge, which is what a click is measured against.
                // Only `canvas` is told its own bounds.
                .child(
                    gpui::canvas(
                        move |bounds, _window, cx| {
                            let left = bounds.origin.x;
                            if *origin.read(cx) != Some(left) {
                                origin.update(cx, |v, _| *v = Some(left));
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .w(px(0.))
                    .h(px(0.))
                    .flex_shrink_0(),
                )
        };

        if empty_for_display && focused && self.placeholder.is_some() {
            // HTML keeps the placeholder painted while the empty field holds
            // focus, the caret blinking at the start before the first glyph.
            // The caret overlays the text's left edge instead of joining the
            // flow, so the placeholder sits at the same x focused or not —
            // and it is the same caret element the text path uses, so the
            // blink continues seamlessly once typing replaces it.
            row = row.child(
                gpui::div()
                    .relative()
                    .w_full()
                    .min_w_0()
                    .child(
                        gpui::div()
                            .w_full()
                            .min_w_0()
                            // Headless probe: the placeholder's own bounds,
                            // so a test can prove it holds its x when focus
                            // toggles and vanishes once typing starts.
                            .debug_selector(|| "input-placeholder".to_owned())
                            .text_color(theme_placeholder)
                            .truncate()
                            .child(self.placeholder.clone().unwrap().to_string()),
                    )
                    .child(
                        gpui::div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .flex()
                            .items_center()
                            .child(crate::anim::caret_blink(
                                gpui::div()
                                    .w(px(1.5))
                                    .h(text * 1.3)
                                    .bg(accent.color)
                                    .flex_shrink_0(),
                                element_id::scoped(&base_id, "caret"),
                                cx,
                            )),
                    ),
            );
        } else if self.multiline && !(empty_for_display && !focused && self.placeholder.is_some()) {
            // One wrapping paragraph per newline, with the caret and any
            // selection placed inside the line they fall in.
            let caret_id = element_id::scoped(&base_id, "caret");
            row = row.child(multiline_body(
                MultilineBody {
                    paragraphs: paragraph_bounds.clone(),
                    value: &value,
                    cursor,
                    selection,
                    focused,
                    caret: (caret_id, text * 1.3, accent.color),
                    selection_bg: accent.with_alpha(0.24),
                },
                cx,
            ));
        } else if empty_for_display && !focused && self.placeholder.is_some() {
            row = row.child(
                gpui::div()
                    // Headless probe: see the focused branch above.
                    .debug_selector(|| "input-placeholder".to_owned())
                    .text_color(theme_placeholder)
                    .truncate()
                    .child(self.placeholder.clone().unwrap().to_string()),
            );
        } else if let Some((lo, hi)) = selection {
            // Selected range — three spans.
            let before: String = value.chars().take(lo).collect();
            let selected: String = value.chars().skip(lo).take(hi - lo).collect();
            let after: String = value.chars().skip(hi).collect();
            let sel_bg = accent.with_alpha(0.24);
            row = row.child(
                gpui::div()
                    .flex()
                    .items_center()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .child(before)
                    .child(
                        gpui::div()
                            .px(px(1.))
                            .py(px(1.))
                            .rounded(px(4.))
                            .bg(sel_bg)
                            .child(selected),
                    )
                    .child(after),
            );
        } else {
            let before: String = value.chars().take(cursor).collect();
            let after: String = value.chars().skip(cursor).collect();
            row = row.child(
                gpui::div()
                    .flex()
                    .items_center()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .child(before)
                    .when(focused, |r| {
                        // v3's `@keyframes caret-blink`.
                        r.child(crate::anim::caret_blink(
                            gpui::div()
                                .w(px(1.5))
                                .h(text * 1.3)
                                .bg(accent.color)
                                .flex_shrink_0(),
                            element_id::scoped(&base_id, "caret"),
                            cx,
                        ))
                    })
                    .child(after),
            );
        }

        // The builder inputs an accepted edit re-resolves the stored validity
        // from (see `refresh_stored_validity`): this field's own sources,
        // never the routed slot the edit suppresses, plus the HTML5 attribute
        // check render merges into the flag.
        let edit_is_invalid = self.is_invalid;
        let edit_validation_errors = self.validation_errors.clone();
        let edit_validate = self.validate.clone();
        let edit_error_message = self.error_message.clone();
        let native_validity = {
            let input_type = self.input_type;
            let min_length = self.min_length;
            let min = self.min;
            let max = self.max;
            let step = self.step;
            let pattern = self.pattern.clone();
            move |value: &str| {
                validate_value(
                    value,
                    input_type,
                    min_length,
                    min,
                    max,
                    step,
                    pattern.as_deref(),
                )
                .is_valid()
            }
        };

        let edit_state = self.state.clone();
        let on_change = self.on_change.clone();
        let platform_native_validity = native_validity.clone();
        let platform_error_message = edit_error_message.clone();
        let platform_validate = edit_validate.clone();
        let platform_validation_errors = edit_validation_errors.clone();
        let edit_callback: TextCallback = crate::util::shared(move |value, window, cx| {
            edit_state.update(cx, |s, _| s.clear_routed_errors());
            refresh_stored_validity(
                &edit_state,
                edit_is_invalid,
                &platform_validation_errors,
                platform_validate.as_ref(),
                platform_error_message.clone(),
                &platform_native_validity,
                cx,
            );
            if let Some(callback) = &on_change {
                callback(value, window, cx);
            }
        });
        let platform_state = self.state.clone();
        let platform_edit = edit_callback.clone();
        let platform_focus = focus_handle.clone();
        let platform_font = text_font;
        let platform_paragraphs = paragraph_bounds;
        let platform_type = self.input_type;
        let platform_max = self.max_length;
        let platform_multiline = self.multiline;
        let platform_disabled = self.is_disabled;
        if !multiline {
            let mut offset = if self.font_family.is_none() {
                crate::util::field_text_offset(window, text)
            } else {
                px(0.)
            };
            // NumberField uses a grid. Its 40px mobile editor starts at
            // the top of the 36px clipped track, unlike a centred flex row.
            if self.tabular_numbers && h == px(36.) && line_height == px(24.) && text == px(16.) {
                offset += px(2.);
            }
            row = row.top(offset);
        }
        row = row.relative().child(
            gpui::canvas(
                |_, _, _| {},
                move |bounds, _, window, cx| {
                    if !platform_disabled {
                        window.handle_input(
                            &platform_focus,
                            PlatformTextInput {
                                state: platform_state.clone(),
                                on_edit: platform_edit.clone(),
                                input_type: platform_type,
                                max_length: platform_max,
                                multiline: platform_multiline,
                                bounds,
                                font: platform_font.clone(),
                                text_left: *text_origin.read(cx),
                                font_size: text,
                                line_height,
                                paragraphs: platform_paragraphs.clone(),
                            },
                            cx,
                        );
                    }
                },
            )
            .absolute()
            .size_full(),
        );

        field = field.children(self.start_content);
        field = field.child(row);
        // isClearable — show X when has value and not disabled/readonly
        if self.is_clearable && !is_empty && !self.is_disabled && !self.is_read_only {
            let clear_focus_handle = self.state.read(cx).clear_focus_handle.clone();
            let clear_content = match self.clear_content {
                Some(content) => content,
                None => gpui::svg()
                    .size(px(12.))
                    .path(crate::icons::CLOSE)
                    .text_color(colors.muted)
                    .into_any_element(),
            };
            let clear_state = self.state.clone();
            let clear_on_change = self.on_change.clone();
            let on_clear = self.on_clear.clone();
            let clear_validation_errors = edit_validation_errors;
            let clear_validate = edit_validate.clone();
            let clear_error_message = edit_error_message;
            let clear_native = native_validity.clone();
            // `.search-field__clear-button` *is* a `CloseButton`, and
            // `.close-button:hover` fills `bg-default-hover` -- not a
            // hand-mixed wash.
            let clear_hover_bg = self.clear_hover_bg.unwrap_or(colors.default.hover());
            let clear_box = px(20.);
            let clear_radius = crate::util::small_radius(cx);
            let clear_selector = format!("input-clear-{}", self.state.entity_id().as_u64());
            let input_focus_after_clear = focus_handle.clone();
            let input_focus_handle = focus_handle.clone();
            let clear_key = if matches!(self.input_type, InputType::Search) {
                crate::i18n::UiString::ClearSearch
            } else {
                crate::i18n::UiString::ClearInput
            };
            let clear_name = crate::a11y::Name::labelled(crate::i18n::ui_string(clear_key, cx));
            let mut clear = gpui::div()
                .id(element_id::scoped(&base_id, "clear"))
                .map(|el| {
                    crate::a11y::observe(el, cx, Some(&clear_focus_handle), |el| {
                        el.a11y_named(crate::a11y::Role::Button, &clear_name)
                    })
                })
                .debug_selector(move || clear_selector)
                .flex()
                .items_center()
                .justify_center()
                .size(clear_box)
                .p(px(4.))
                .rounded(clear_radius)
                .cursor(crate::util::interactive_cursor(cx))
                .text_color(colors.muted)
                .hover(move |s| s.bg(clear_hover_bg))
                .active({
                    // GPUI 0.2.2 has no div transform; use the same centred
                    // geometry as CloseButton's scale(0.93). The active style
                    // is an instant swap, including under reduced motion.
                    const PRESS_SCALE: f32 = 0.93;
                    let inset = px(f32::from(clear_box) * (1.0 - PRESS_SCALE) / 2.0);
                    let pressed = px(f32::from(clear_box) * PRESS_SCALE);
                    let radius = px(f32::from(clear_radius) * PRESS_SCALE);
                    move |s| {
                        s.h(pressed)
                            .w(pressed)
                            .mt(inset)
                            .mb(inset)
                            .ml(inset)
                            .mr(inset)
                            .rounded(radius)
                    }
                })
                // Pinned `useSearchField` `excludeFromTabOrder: true` (the
                // InputState-owned handle is not a tab stop) and
                // `preventFocusOnPress: true`. Pointer presses keep focus on
                // the input. Keys on the button must not bubble into the
                // field except Tab, which still walks to the next stop.
                .track_focus(&clear_focus_handle)
                .on_key_down(|event, _, cx| {
                    if event.keystroke.key != "tab" {
                        cx.stop_propagation();
                    }
                })
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    window.focus(&input_focus_handle, cx);
                    window.prevent_default();
                })
                .on_click(move |_, window, cx| {
                    window.focus(&input_focus_after_clear, cx);
                    clear_state.update(cx, |s, cx| {
                        s.value.clear();
                        s.marked = None;
                        s.cursor = 0;
                        s.anchor = None;
                        // The clear affordance is a user modification:
                        // it suppresses the routed server errors too.
                        s.clear_routed_errors();
                        cx.notify();
                    });
                    // The emptied value is the mirror's too, before any
                    // callback can observe the field: a synchronous
                    // submit inside `on_change` must not be blocked by
                    // the routed error this click just answered.
                    refresh_stored_validity(
                        &clear_state,
                        edit_is_invalid,
                        &clear_validation_errors,
                        clear_validate.as_ref(),
                        clear_error_message.clone(),
                        &clear_native,
                        cx,
                    );
                    if let Some(cb) = &clear_on_change {
                        cb("", window, cx);
                    }
                    if let Some(cb) = &on_clear {
                        cb(window, cx);
                    }
                })
                .child(clear_content);
            // The clear affordance both carries `clear_radius` and takes the
            // focus, so the overlay ring goes straight on it and tracks the
            // same corner. Only the button migrates: the field around it
            // clips its children in the multi-line case and stays on shadows.
            clear = crate::util::ring_overlay_if_focused(
                clear,
                &clear_focus_handle,
                true,
                clear_radius,
                Vec::new(),
                window,
                cx,
            );
            field = field.child(clear);
        }
        field = field.children(self.end_content);
        if let Some(resize) = resize.filter(|_| !self.is_disabled) {
            field = field
                .relative()
                .child(crate::textarea::resize_grip(resize, colors.muted));
        }

        // -- editing ----------------------------------------------------------
        let state_entity = self.state.clone();
        let on_submit = self.on_submit.clone();
        let on_clear = self.on_clear.clone();
        let clear_on_escape = self.clear_on_escape;
        let is_read_only = self.is_read_only;
        let is_disabled = self.is_disabled;
        field = field.on_key_down(move |ev: &KeyDownEvent, window, cx| {
            if is_disabled {
                return;
            }
            let key: &str = &ev.keystroke.key;
            if crate::util::key_enables_focus_visible(key) {
                crate::util::set_focus_visible(true, cx);
            }
            let mods = ev.keystroke.modifiers;
            if state_entity.read(cx).marked.is_some() && !matches!(key, "escape" | "tab") {
                cx.stop_propagation();
                return;
            }
            let input_type = self.input_type;
            let max_length = self.max_length;
            let multiline = self.multiline;
            let owns_key = (!mods.control
                && !mods.alt
                && !mods.platform
                && (matches!(key, "backspace" | "delete" | "left" | "right")
                    || multiline && matches!(key, "up" | "down" | "home" | "end" | "enter")))
                || (mods.control || mods.platform)
                    && !mods.alt
                    && matches!(key, "a" | "left" | "right");
            if owns_key {
                cx.stop_propagation();
            }
            if owns_key || key == "escape" {
                state_entity.update(cx, |state, _| state.marked = None);
            }
            let mut changed = false;
            let mut cleared = false;
            let mut submit = false;

            if key == "a" && (mods.control || mods.platform) {
                // Ctrl+A / Cmd+A : select all
                if !mods.alt {
                    state_entity.update(cx, |s, cx| {
                        select_all(s);
                        cx.notify();
                    });
                }
            } else if mods.control || mods.alt || mods.platform {
                let cmd = mods.control || mods.platform;
                if !is_read_only && cmd && key == "v" {
                    if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        changed = state_entity.update(cx, |s, cx| {
                            let mut inserted = false;
                            for ch in text.chars() {
                                if state_accepts(s, ch, input_type, max_length) {
                                    insert_char(s, ch);
                                    inserted = true;
                                }
                            }
                            if inserted {
                                cx.notify();
                            }
                            inserted
                        });
                    }
                } else if cmd && (key == "c" || key == "x") {
                    // Paste was here without a copy: a field you can paste into
                    // and not copy out of is half a clipboard. A masked field
                    // is the exception: browsers refuse copy and cut on
                    // `type="password"` (the value never reaches the clipboard
                    // and cut deletes nothing), and so does this.
                    if input_type.masks() {
                        return;
                    }
                    let selected = {
                        let st = state_entity.read(cx);
                        slice_selection(&st.value, st.selection())
                    };
                    if let Some(text) = selected {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                        if key == "x" && !is_read_only {
                            state_entity.update(cx, |s, cx| {
                                delete_selection(s);
                                cx.notify();
                            });
                            changed = true;
                        }
                    }
                } else if cmd && (key == "left" || key == "right") {
                    // Ctrl+arrow is word-wise motion; a password field is the
                    // one place it would leak the shape of the value, and it
                    // does not there either, since the glyphs are dots.
                    state_entity.update(cx, |s, cx| {
                        move_word(s, key == "right", mods.shift);
                        cx.notify();
                    });
                }
            } else {
                let shift = mods.shift;
                match key {
                    "backspace" => {
                        if is_read_only {
                            return;
                        }
                        changed = state_entity.update(cx, |s, cx| {
                            let deleted = backspace(s);
                            if deleted {
                                cx.notify();
                            }
                            deleted
                        });
                    }
                    "delete" => {
                        if is_read_only {
                            return;
                        }
                        changed = state_entity.update(cx, |s, cx| {
                            let deleted = delete(s);
                            if deleted {
                                cx.notify();
                            }
                            deleted
                        });
                    }
                    "left" => state_entity.update(cx, |s, cx| {
                        move_left(s, shift);
                        cx.notify();
                    }),
                    "right" => state_entity.update(cx, |s, cx| {
                        move_right(s, shift);
                        cx.notify();
                    }),
                    // Home and End are the *line's* ends in a multi-line field,
                    // the way a `<textarea>` has it; only a single-line field
                    // has one line to run to.
                    "home" => state_entity.update(cx, |s, cx| {
                        if multiline {
                            before_move(s, shift);
                            s.cursor = line_bounds(&s.value, s.cursor).0;
                        } else {
                            move_home(s, shift);
                        }
                        cx.notify();
                    }),
                    "end" => state_entity.update(cx, |s, cx| {
                        if multiline {
                            before_move(s, shift);
                            s.cursor = line_bounds(&s.value, s.cursor).1;
                        } else {
                            move_end(s, shift);
                        }
                        cx.notify();
                    }),
                    // Vertical motion only means something with lines to move
                    // between; a single-line field leaves up and down to
                    // whatever is around it (a combo box reads them).
                    "up" | "down" if multiline => state_entity.update(cx, |s, cx| {
                        move_vertical(s, key == "down", shift);
                        cx.notify();
                    }),
                    // A multi-line field takes Enter as a newline, the way a
                    // `<textarea>` does; a single-line one submits.
                    "enter" if multiline => {
                        cx.stop_propagation();
                        if is_read_only {
                            return;
                        }
                        changed = state_entity.update(cx, |s, cx| {
                            let inserted = state_accepts(s, NEWLINE, input_type, max_length);
                            if inserted {
                                insert_char(s, NEWLINE);
                                cx.notify();
                            }
                            inserted
                        });
                    }
                    "enter" => submit = true,
                    "escape" => {
                        let had_value = !state_entity.read(cx).is_empty();
                        state_entity.update(cx, |s, cx| {
                            s.anchor = None;
                            if clear_on_escape && !is_read_only {
                                s.value.clear();
                                s.cursor = 0;
                            }
                            cx.notify();
                        });
                        if clear_on_escape && !is_read_only && had_value {
                            changed = true;
                            cleared = true;
                        }
                    }
                    _ => {}
                }
            }

            if changed {
                if mods.control || mods.platform {
                    cx.stop_propagation();
                }
                state_entity.update(cx, |state, _| state.marked = None);
                let value = state_entity.read(cx).value().to_owned();
                edit_callback(&value, window, cx);
            }
            if cleared {
                if let Some(cb) = &on_clear {
                    cb(window, cx);
                }
            }
            if submit {
                if let Some(cb) = &on_submit {
                    {
                        let v = state_entity.read(cx).value().to_owned();
                        cb(&v, window, cx);
                    }
                    // A field with its own `onSubmit` owns Enter, the way a
                    // native input whose keydown handler handles the key
                    // stops the form's implicit submission: the keystroke
                    // must not also bubble into the enclosing `Form`. A
                    // field without `onSubmit` swallows nothing — its Enter
                    // bubbling is exactly how a plain field submits its
                    // form.
                    cx.stop_propagation();
                }
            }
        });

        // The `sx` slot refines whatever root this render returns. Inside a
        // group the field row *is* the whole component (the wrapper below is
        // skipped), so it lands there; standalone it lands on the
        // label-to-error column at the tail, and the row keeps its own paint.
        let field = if self.in_group.is_some() {
            crate::util::apply_sx(field, self.sx.as_deref())
        } else {
            field
        };
        let field = if self.is_disabled {
            field
        } else {
            crate::util::record_focus_bounds(field, &focus_handle, window, cx)
        };

        // The anchor follows the field row, as RAC's `triggerRef` reads
        // `groupRef.current || inputRef.current`. Wrapping here keeps the
        // label, description, error and value rows outside the measured
        // bounds while preserving their existing rendering order.
        let field_element: gpui::AnyElement = if let Some((anchor, selector)) = self.field_anchor {
            let selector_text = selector.to_string();
            crate::popover::PopoverTriggerMeasure::new(
                field.debug_selector(move || selector_text),
                anchor,
            )
            .into_any_element()
        } else {
            field.into_any_element()
        };

        // The multi-line box clips its wrapped text, so its focus ring rides
        // `util::field_ring_carrier`. The measured anchor bounds stay on the
        // field row inside it.
        let field_element: gpui::AnyElement = match carrier_ring {
            Some((ring, outlined, transition)) => {
                crate::util::field_ring_carrier(field_element, ring, radius, cx)
                    .children(transition)
                    .when(outlined, |el| el.child(invalid_outline()))
                    .into_any_element()
            }
            None => field_element,
        };

        // Inside a group the surrounding component owns the label, the
        // description and the error slot -- v3's `InputGroup.Input` is the input
        // and nothing else. Returning the wrapper here would drop a whole
        // labelled column into the group's row.
        if self.in_group.is_some() {
            return field_element;
        }

        // -- wrapper with label / description / error --------------------------
        let mut el = gpui::div().flex().flex_col().gap(px(4.));
        if self.full_width {
            el = el.w_full();
        } else {
            el = el.max_w(px(320.));
        }
        if let Some(label) = self.label {
            el = el.child(
                crate::field::Label::new(label)
                    .is_required(self.is_required)
                    .is_invalid(is_invalid)
                    .is_disabled(self.is_disabled)
                    .label_for(element_id::scoped(&base_id, "label"), focus_handle),
            );
        }
        el = el.child(field_element);
        // A conditional Description/FieldError swap unmounts the old
        // component. Only a persistent error slot animates closed. Keeping
        // its empty panel during a swap would displace the description.
        let error =
            (!display_validity.messages.is_empty()).then(|| display_validity.joined().into());
        if let Some(desc) = self.description.filter(|_| error.is_none()) {
            el = el.child(
                gpui::div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(colors.muted)
                    .child(desc.to_string()),
            );
        } else if let Some(error) = crate::anim::field_error_panel(&base_id, error, window, cx) {
            el = el.child(error);
        }

        el = crate::util::apply_sx(el, self.sx.as_deref());
        el.into_any_element()
    }
}
