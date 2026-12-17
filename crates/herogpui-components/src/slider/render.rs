use super::motion::*;
use super::stepping::*;
use super::*;

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // `controlled` takes `cx` mutably, so it precedes the theme tokens.
        // Supplying `default_value` is what opts into the uncontrolled mode.
        let steps: std::sync::Arc<[f32]> = self
            .steps
            .iter()
            .copied()
            .filter(|value| *value >= self.min && *value <= self.max)
            .collect::<Vec<_>>()
            .into();
        let range_mode = self
            .values
            .as_ref()
            .is_some_and(|values| !values.is_empty())
            || self
                .default_values
                .as_ref()
                .is_some_and(|values| !values.is_empty());
        let (value, own) = if range_mode {
            (self.value, None)
        } else {
            crate::util::controlled(
                window,
                cx,
                element_id::scoped(&self.id, "value"),
                match self.default_value {
                    Some(_) => None,
                    None => Some(self.value),
                },
                self.default_value.unwrap_or(self.value),
            )
        };

        let (range_values, range_own) = if range_mode {
            let range_default = self
                .default_values
                .clone()
                .filter(|values| !values.is_empty())
                .unwrap_or_else(|| vec![self.default_value.unwrap_or(self.value)]);
            let range_controlled = self
                .values
                .clone()
                .filter(|values| !values.is_empty())
                .map(|values| normalize_values(&values, self.min, self.max, self.step));
            let range_default = normalize_values(&range_default, self.min, self.max, self.step);
            crate::util::controlled(
                window,
                cx,
                element_id::scoped(&self.id, "values"),
                range_controlled,
                range_default,
            )
        } else {
            (Vec::new(), None)
        };

        // One thumb or many: the single-value form is a set of one, so the rest
        // of the render does not branch. Computed before the keyed states
        // because the roving stop's starting position has to skip a disabled
        // thumb.
        let thumbs: Vec<f32> = if range_mode {
            range_values
                .into_iter()
                .map(|value| snap_value(value, self.min, self.max, self.step, &steps))
                .collect()
        } else {
            vec![value]
        };
        let form_defaults = element_id::keyed_state(
            window,
            cx,
            &self.id,
            "form-defaults",
            |_, _| None::<Vec<f32>>,
        );
        if form_defaults.read(cx).is_none() {
            let initial = thumbs.clone();
            form_defaults.update(cx, |slot, cx| {
                *slot = Some(initial);
                cx.notify();
            });
        }
        sync_form_values(
            &self.form_state,
            &self.form_thumb_states,
            &thumbs,
            self.is_disabled,
            &self.disabled_keys,
        );

        // Form reset is a live operation: the hidden range inputs in v3 read
        // the current thumb values, and reset restores the initial values. A
        // range registers one restore callback for the pair so its controlled
        // onChange callback fires exactly once per reset.
        let restore_defaults = form_defaults
            .read(cx)
            .clone()
            .unwrap_or_else(|| thumbs.clone());
        // Restore is stored on these fields. Weak references break that cycle,
        // including the range's first named thumb. Retain each thumb's identity
        // separately because registered FormFields can outlive the builder.
        let restore_form_state = Rc::downgrade(&self.form_state);
        let restore_thumb_states: Vec<_> = self
            .form_thumb_states
            .borrow()
            .iter()
            .map(Rc::downgrade)
            .collect();
        let restore_own = own.clone();
        let restore_range_own = range_own.clone();
        let restore_on_change = self.on_change.clone();
        let restore_on_change_all = self.on_change_all.clone();
        let restore_range_mode = range_mode;
        let restore_is_disabled = self.is_disabled;
        let restore_disabled_keys = self.disabled_keys.clone();
        let restore: std::sync::Arc<dyn Fn(&mut Window, &mut App)> =
            crate::util::shared(move |window, cx| {
                if restore_range_mode {
                    if let Some(own) = &restore_range_own {
                        own.update(cx, |current, cx| {
                            *current = restore_defaults.clone();
                            cx.notify();
                        });
                    }
                    if let Some(callback) = &restore_on_change_all {
                        callback(&restore_defaults, window, cx);
                    }
                } else if let Some(value) = restore_defaults.first().copied() {
                    if let Some(own) = &restore_own {
                        own.update(cx, |current, cx| {
                            *current = value;
                            cx.notify();
                        });
                    }
                    if let Some(callback) = &restore_on_change {
                        callback(&value, window, cx);
                    }
                }
                if let Some((state, value)) =
                    restore_form_state.upgrade().zip(restore_defaults.first())
                {
                    sync_form_value(
                        &state,
                        *value,
                        !restore_is_disabled && !restore_disabled_keys.contains(&0),
                    );
                }
                for (index, (state, value)) in restore_thumb_states
                    .iter()
                    .zip(&restore_defaults)
                    .enumerate()
                {
                    if let Some(state) = state.upgrade() {
                        sync_form_value(
                            &state,
                            *value,
                            !restore_is_disabled && !restore_disabled_keys.contains(&index),
                        );
                    }
                }
            });
        self.form_state.borrow_mut().restore = Some(restore.clone());
        let named_indices: Vec<usize> = self
            .names_for(thumbs.len())
            .into_iter()
            .enumerate()
            .filter_map(|(index, name)| {
                (name.is_some() && !self.disabled_keys.contains(&index)).then_some(index)
            })
            .collect();
        let restore = self.form_state.borrow().restore.clone();
        for (position, index) in named_indices.into_iter().enumerate() {
            let state = self.form_thumb_state(index);
            state.borrow_mut().restore = if position == 0 { restore.clone() } else { None };
        }
        // `Slider.Thumb.isDisabled` — which thumbs may move, by index. A
        // disabled thumb is never the pointer's target, is skipped by the
        // arrows and by the slider's own Tab cycle, and does not take the
        // focus ring.
        let thumb_enabled: Vec<bool> = (0..thumbs.len())
            .map(|i| !self.is_disabled && !self.disabled_keys.contains(&i))
            .collect();
        let any_enabled = thumb_enabled.iter().any(|&enabled| enabled);

        // The keyboard's own state: the handle that receives the keys and which
        // thumb they move. React Aria focuses one thumb at a time, so a range
        // slider needs to know which.
        let focus_handle = element_id::keyed_state(window, cx, &self.id, "focus", |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus_handle = focus_handle.read(cx).clone();
        // The roving stop starts on the first *enabled* thumb, the radio
        // group's rule for its single stop: a stop resting on a disabled
        // thumb would have nothing to answer the keys.
        let active_init = thumb_enabled
            .iter()
            .position(|&enabled| enabled)
            .unwrap_or(0);
        let active_thumb =
            element_id::keyed_state(window, cx, &self.id, "thumb", |_, _| active_init);
        let active_at = *active_thumb.read(cx);

        // The drag's state hangs off the window's keyed store, keyed by this
        // slider's own id -- the same shape the Table's column resize uses
        // (`{id}-resizing`). The press repaints the window, and a per-render
        // `Rc<Cell>` would be rebuilt fresh afterwards, which is the defect
        // this replaces: every `on_mouse_move` after the press read a new
        // `false` and no thumb ever moved. Keyed by the id means two sliders
        // on one page can never share a drag.
        let bounds_slot =
            element_id::keyed_state(window, cx, &self.id, "bounds", |_, _| Bounds::<f32> {
                origin: gpui::point(0., 0.),
                size: gpui::size(0., 0.),
            });
        let dragging = element_id::keyed_state(window, cx, &self.id, "dragging", |_, _| {
            DragState::default()
        });

        let sem = *cx.role(Color::Accent);
        let default = *cx.role(Color::Default);
        let colors = cx.colors().clone();
        let layout = cx.layout().clone();

        let to_fraction = |v: f32| {
            if self.max > self.min {
                ((v - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let fractions: Vec<f32> = thumbs.iter().copied().map(to_fraction).collect();
        // A multi-thumb slider fills between its outermost thumbs; a single one
        // fills from the low end.
        let (fill_from, fill_to) = if thumbs.len() > 1 {
            (
                fractions.iter().copied().fold(1.0f32, f32::min),
                fractions.iter().copied().fold(0.0f32, f32::max),
            )
        } else {
            (0.0, fractions[0])
        };

        // v3's track is 20px on its cross axis. Its thumb is a two-layer pill:
        // 28x20 around a 24x16 centre horizontally, transposed vertically.
        let track_cross = px(20.);
        let thumb_along = px(28.);
        // `Sm` is the additive compact rail: an 8px track with a single-layer
        // 14x14 round knob centered inside an 18px interactive hit box so the
        // overhanging handle always receives pointer input.
        let small = self.size == SliderSize::Sm;
        let (track_cross, thumb_along) = if small {
            (px(8.), px(14.))
        } else {
            (track_cross, thumb_along)
        };
        // The knob overhangs the 8px rail, so it centers on the cross axis by
        // half the overhang; `Md`'s thumb matches the rail and needs none.
        let thumb_cross = if small { px(14.) } else { track_cross };
        let hit_cross = if small { px(18.) } else { track_cross };
        let cross_overhang = (thumb_cross - track_cross) / 2.;
        let range_span = self.max - self.min;

        // `useSlider` names the whole control `role="group"`; only the thumb
        // inputs are sliders. The group carries the label, the thumbs carry
        // the value.
        let group_name = crate::a11y::Name::maybe(
            self.aria_label
                .clone()
                .or_else(|| self.label.clone().map(gpui::SharedString::from)),
        );
        // A horizontal slider fills its container, as v3's does; without a
        // width the label and value read-out collapse together instead of
        // sitting at opposite ends.
        // The accessibility calls come after the layout chain deliberately:
        // `design_audit.py` reads this wrapper's gap through a pattern
        // anchored on `gpui::div()` followed by its layout calls.
        let vertical = !self.orientation.is_horizontal();
        let show_output = self.show_value || self.output.is_some();
        let mut el = gpui::div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .when(!vertical, |e| e.w_full())
            .when(vertical, |e| e.gap(px(8.)))
            .when(vertical && (self.label.is_some() || show_output), |e| {
                e.items_center()
            })
            .when(self.is_disabled, |e| e.opacity(layout.disabled_opacity))
            .id(element_id::scoped(&self.id, "group"))
            .map(|el| {
                crate::a11y::observe(el, cx, None, |el| {
                    el.a11y_named(crate::a11y::Role::Group, &group_name)
                        .a11y_state(ControlState::disabled(self.is_disabled))
                })
            });

        // `.slider__output` is `text-sm font-medium tabular-nums`.
        // Horizontal captions share a row. In a vertical slider the value
        // sits above the track and the label below it.
        let caption = || {
            gpui::div()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(colors.foreground)
        };
        let output = show_output.then(|| {
            let formatted = format_value_labels(&thumbs, self.format.as_ref());
            let content = match &self.output {
                Some(render) => render(&thumbs, &formatted),
                None => gpui::div()
                    .child(default_output(&formatted))
                    .into_any_element(),
            };
            caption()
                .font_features(crate::util::tabular_font_features())
                .debug_selector(|| "slider-output".into())
                .child(content)
        });
        let label = self.label.clone().map(|label| {
            caption()
                .debug_selector(|| "slider-label".into())
                .child(label)
        });
        let bottom_label = if vertical {
            el = el.children(output);
            label
        } else {
            if label.is_some() || show_output {
                el = el.child(
                    gpui::div()
                        .flex()
                        .justify_between()
                        .child(label.unwrap_or_else(caption))
                        .children(output),
                );
            }
            None
        };

        let locale = crate::i18n::locale(cx);
        let rtl = !vertical && crate::i18n::is_rtl(&locale);
        let sx_radius = crate::util::sx_radius(self.sx.as_deref());
        let explicit_sx_corners = [
            sx_radius.top_left,
            sx_radius.top_right,
            sx_radius.bottom_left,
            sx_radius.bottom_right,
        ]
        .iter()
        .any(Option::is_some);
        let sx_corners = crate::util::fill_unspecified_corners(
            sx_radius,
            cx.theme()
                .components
                .slider
                .resolve_named("slider", &self.recipes)
                .radius,
        );
        let mut track = gpui::div()
            .relative()
            .flex()
            .items_center()
            .rounded(crate::util::small_radius(cx))
            .when(small, |t| t.rounded_full())
            .bg(default.color);
        track = if vertical {
            if small {
                track.w(track_cross).h_full()
            } else {
                track.w(track_cross).h(self.vertical_track_height)
            }
        } else {
            track.w_full().h(track_cross)
        };
        track = crate::util::round_sx_corners(track, &sx_corners);

        // v3's track keeps transparent 12px borders along the slider axis
        // (`border-x-[0.75rem]` horizontal, `border-y-[0.75rem]` vertical —
        // half the 24px inner thumb), so the full border box is the pointer
        // range while the fill and the thumb percentages resolve against the
        // content box that border leaves. The end borders turn accent when
        // the fill reaches that end (`data-fill-start`/`data-fill-end`).
        let axis_inset = px(12.);
        let axis_inset = if small { px(8.) } else { axis_inset };
        let fill_start = fill_reaches_start(thumbs.len(), fill_from, fill_to);
        let fill_end = fill_reaches_end(fill_to);
        let track_radius = crate::util::small_radius(cx);
        // Half the 8px rail rounds `Sm`'s end caps into a pill.
        let track_radius = if small {
            track_cross / 2.
        } else {
            track_radius
        };
        for (visible, at_start) in [(fill_start, true), (fill_end, false)] {
            if visible {
                track = track.child(fill_cap(
                    vertical,
                    if rtl { !at_start } else { at_start },
                    CapShape {
                        inset: axis_inset,
                        cross: track_cross,
                        radius: track_radius,
                        corners: &sx_corners,
                        explicit_sx_corners,
                    },
                    sem.color,
                ));
            }
        }

        // The box the fill and thumbs position against: the track inset by
        // 12px per axis edge, which is where the transparent border leaves
        // its background — the same containing block the browser gives v3's
        // percentage-positioned fill and thumb.
        let mut content = gpui::div().absolute();
        content = if vertical {
            content
                .top(axis_inset)
                .bottom(axis_inset)
                .left(px(0.))
                .right(px(0.))
        } else {
            content
                .left(axis_inset)
                .right(axis_inset)
                .top(px(0.))
                .bottom(px(0.))
        };

        // `.slider__fill` is `pointer-events-none absolute bg-accent`.
        let fill_span = (fill_to - fill_from).max(0.0);
        let mut fill_corners = sx_corners;
        // A cap owns the perimeter rounding; its join with a single-thumb
        // fill is internal. Keep range and no-corner-override styling intact.
        if !range_mode
            && [
                sx_corners.top_left,
                sx_corners.top_right,
                sx_corners.bottom_left,
                sx_corners.bottom_right,
            ]
            .iter()
            .any(Option::is_some)
        {
            if vertical {
                if fill_start {
                    fill_corners.bottom_left = Some(px(0.));
                    fill_corners.bottom_right = Some(px(0.));
                }
                if fill_end {
                    fill_corners.top_left = Some(px(0.));
                    fill_corners.top_right = Some(px(0.));
                }
            } else {
                if (fill_start && !rtl) || (fill_end && rtl) {
                    fill_corners.top_left = Some(px(0.));
                    fill_corners.bottom_left = Some(px(0.));
                }
                if (fill_end && !rtl) || (fill_start && rtl) {
                    fill_corners.top_right = Some(px(0.));
                    fill_corners.bottom_right = Some(px(0.));
                }
            }
        }
        content = content.child(
            gpui::div()
                .absolute()
                .bg(sem.color)
                .when(small, |f| f.rounded_full())
                .when(vertical, |f| {
                    f.bottom(gpui::relative(fill_from))
                        .w_full()
                        .h(gpui::relative(fill_span))
                })
                .when(!vertical, |f| {
                    f.left(gpui::relative(if rtl { 1. - fill_to } else { fill_from }))
                        .h_full()
                        .w(gpui::relative(fill_span))
                })
                .map(|f| crate::util::round_sx_corners(f, &fill_corners)),
        );

        // `.slider__steps` holds decorative `.slider__step` dots above the fill.
        if self.show_steps {
            for (index, value) in step_values(self.min, self.max, self.step)
                .into_iter()
                .enumerate()
            {
                let fraction = to_fraction(value);
                let filled = fraction >= fill_from && fraction <= fill_to;
                content = content.child(
                    gpui::div()
                        .absolute()
                        .size(px(3.))
                        .rounded_full()
                        .bg(if filled {
                            sem.foreground.alpha(0.25)
                        } else {
                            colors.muted.alpha(0.25)
                        })
                        .debug_selector(move || format!("slider-step-{index}"))
                        .when(vertical, |dot| {
                            dot.bottom(gpui::relative(fraction))
                                .mb(px(-1.5))
                                .left(track_cross / 2. - px(1.5))
                        })
                        .when(!vertical, |dot| {
                            dot.left(gpui::relative(if rtl { 1. - fraction } else { fraction }))
                                .ml(px(-1.5))
                                .top(track_cross / 2. - px(1.5))
                        }),
                );
            }
        }
        // `.slider__marks` and `.slider__mark` follow the usable track bounds.
        let mut marks = gpui::div()
            .grid()
            .grid_cols(1)
            .relative()
            .text_size(px(12.))
            .line_height(px(16.))
            .font_features(crate::util::tabular_font_features());
        let has_marks = self
            .marks
            .iter()
            .any(|mark| mark.value.is_finite() && mark.value >= self.min && mark.value <= self.max);
        for (index, mark) in self.marks.into_iter().enumerate() {
            if !mark.value.is_finite() || mark.value < self.min || mark.value > self.max {
                continue;
            }
            let fraction = to_fraction(mark.value);
            let filled = fraction >= fill_from && fraction <= fill_to;
            let children = if mark.children.is_empty() {
                vec![gpui::div()
                    .child(format_value_labels(&[mark.value], self.format.as_ref()).remove(0))
                    .into_any_element()]
            } else {
                mark.children
            };
            let mark = gpui::div()
                .relative()
                .col_start(1)
                .row_start(1)
                .flex()
                .debug_selector(move || format!("slider-mark-{index}"))
                .text_color(if filled {
                    colors.foreground
                } else {
                    colors.muted
                })
                .when(vertical, |mark| {
                    mark.top(gpui::relative(1. - fraction))
                        .h(px(0.))
                        .items_center()
                })
                .when(!vertical, |mark| {
                    mark.left(gpui::relative(if rtl { 1. - fraction } else { fraction }))
                        .w(px(0.))
                        .justify_center()
                })
                .child(
                    gpui::div()
                        .flex_shrink_0()
                        .relative()
                        .top(crate::util::field_text_offset(window, px(12.)))
                        .children(children),
                );
            let mark_id = element_id::indexed(&self.id, "mark-color", index);
            let target = if filled {
                colors.foreground
            } else {
                colors.muted
            };
            let mut color = crate::anim::Tween::keyed(&mark_id, "color", target, window, cx);
            let reduce = ActiveTheme::reduce_motion(cx);
            color.snap_if_reduced(reduce);
            marks = if color.animates(reduce) {
                let from = color.from();
                let live = color.value();
                marks.child(
                    mark.with_animation(
                        element_id::indexed(&mark_id, "transition", color.generation()),
                        gpui::Animation::new(std::time::Duration::from_millis(200))
                            .with_easing(|t| crate::anim::Curve::Smooth.at(t)),
                        move |mark, t| {
                            let next = herogpui_core::mix_oklab(from, target, t);
                            live.set(next);
                            mark.text_color(next)
                        },
                    ),
                )
            } else {
                color.settle();
                marks.child(mark)
            };
        }
        marks = if vertical {
            marks
                .grid_cols_max_content(1)
                .h(self.vertical_track_height - axis_inset * 2.)
                .my(axis_inset)
        } else {
            marks.min_h(px(16.)).mx(axis_inset)
        };

        // thumbs
        let dragging_at = dragging.read(cx).active;
        let reduce_motion = ActiveTheme::reduce_motion(cx);
        // `useSliderThumb` puts `aria-valuetext` on every thumb, filled with
        // `state.getThumbValueLabel(index)` — the same formatted string the
        // output row shows.
        let thumb_labels = format_value_labels(&thumbs, self.format.as_ref());
        // The corner the overlay focus ring has to stay concentric with, which
        // is whatever the branches below leave on the thumb wrapper: `Sm` is a
        // `rounded_full` pill, so its corner is half the cross axis; the other
        // sizes are a `small_radius` rounded rect; and a caller-rendered thumb
        // gets no rounding of its own. An `sx` radius override replaces all
        // three, and only its top-left is readable as one radius -- an
        // asymmetric override leaves the ring on the uniform corner.
        let thumb_radius = sx_corners.top_left.unwrap_or(match (&self.thumb, small) {
            (Some(_), _) => px(0.),
            (None, true) => thumb_cross / 2.,
            (None, false) => crate::util::small_radius(cx),
        });
        let commit_ctx = SliderCommitContext {
            range_mode,
            range_own: range_own.clone(),
            own: own.clone(),
            on_change: self.on_change.clone(),
            on_change_all: self.on_change_all.clone(),
            on_change_end: self.on_change_end.clone(),
            on_change_end_all: self.on_change_end_all.clone(),
            form_state: self.form_state.clone(),
            form_thumb_states: self.form_thumb_states.clone(),
            disabled_keys: self.disabled_keys.clone(),
            is_disabled: self.is_disabled,
        };
        let pending_a11y_thumbs = Rc::new(RefCell::new(thumbs.clone()));
        for (index, f) in fractions.iter().copied().enumerate() {
            // Each thumb is an `<input type="range">` upstream: role `slider`,
            // with the thumb's own clamped min/max, the step and the
            // orientation.
            let thumb_min = if range_mode && self.min <= self.max {
                index
                    .checked_sub(1)
                    .and_then(|i| thumbs.get(i))
                    .copied()
                    .unwrap_or(self.min)
            } else {
                self.min
            };
            let thumb_max = if range_mode && self.min <= self.max {
                thumbs.get(index + 1).copied().unwrap_or(self.max)
            } else {
                self.max
            };
            let thumb_range = crate::a11y::Range::new(
                slider_decimal(thumb_min),
                slider_decimal(thumb_max),
                slider_decimal(thumbs[index]),
            )
            .step(slider_decimal(self.step))
            .text(thumb_labels.get(index).cloned());
            let mut thumb_el = gpui::div()
                .id(element_id::indexed(&self.id, "thumb", index))
                .map(|el| {
                    crate::a11y::observe(
                        el,
                        cx,
                        (index == active_at.min(fractions.len().saturating_sub(1))
                            && thumb_enabled[index])
                            .then_some(&focus_handle),
                        |el| {
                            el.a11y_named(crate::a11y::Role::Slider, &group_name)
                                .a11y_state(ControlState::disabled(!thumb_enabled[index]))
                                .a11y_range(&thumb_range)
                                .a11y_orientation(self.orientation)
                        },
                    )
                })
                .absolute()
                .flex()
                .items_center()
                .justify_center()
                .when(vertical, |t| {
                    t.bottom(gpui::relative(f))
                        .mb(-thumb_along / 2.)
                        .w(thumb_cross)
                        .h(thumb_along)
                        .when(small, |t| t.left(-cross_overhang))
                })
                .when(!vertical, |t| {
                    t.left(gpui::relative(if rtl { 1. - f } else { f }))
                        .ml(-thumb_along / 2.)
                        .w(thumb_along)
                        .h(thumb_cross)
                        .when(small, |t| t.top(-cross_overhang))
                })
                .flex_shrink_0();
            if thumb_enabled[index] {
                let pending_thumbs = pending_a11y_thumbs.clone();
                let action_steps = steps.clone();
                let (min, max, step) = (self.min, self.max, self.step);
                for action in [
                    crate::a11y::Action::SetValue,
                    crate::a11y::Action::Increment,
                    crate::a11y::Action::Decrement,
                ] {
                    let pending_thumbs = pending_thumbs.clone();
                    let action_commit = commit_ctx.clone();
                    let action_steps = action_steps.clone();
                    thumb_el = thumb_el.a11y_action(action, move |data, window, cx| {
                        apply_slider_a11y_action(
                            SliderA11yAction { action, data },
                            index,
                            SliderScale {
                                min,
                                max,
                                step,
                                steps: &action_steps,
                            },
                            &pending_thumbs,
                            &action_commit,
                            window,
                            cx,
                        );
                    });
                }
                if range_span.is_finite() && range_span > 0.0 {
                    let thumb_drag_start = self.on_drag_start.clone();
                    let thumb_focus = focus_handle.clone();
                    let thumb_active = active_thumb.clone();
                    let thumb_dragging = dragging.clone();
                    let thumb_values = thumbs.clone();
                    thumb_el = thumb_el.on_mouse_down(
                        gpui::MouseButton::Left,
                        move |ev: &MouseDownEvent, window, cx| {
                            // Match React Aria `useSliderThumb` / `useSlider`: pressing
                            // directly on a thumb focuses it and begins dragging from its
                            // current value without jumping to the pointer coordinate.
                            cx.stop_propagation();
                            if let Some(cb) = &thumb_drag_start {
                                cb(window, cx);
                            }
                            window.focus(&thumb_focus, cx);
                            thumb_active.update(cx, |active, cx| {
                                if *active != index {
                                    *active = index;
                                    cx.notify();
                                }
                            });
                            thumb_dragging.update(cx, |drag, cx| {
                                drag.active = Some(index);
                                drag.thumb_anchor = Some(ThumbDragAnchor {
                                    start_fraction: f,
                                    start_value: thumb_values[index],
                                    start_position: ev.position,
                                });
                                drag.values = thumb_values.clone();
                                cx.notify();
                            });
                        },
                    );
                }
            }
            thumb_el = match &self.thumb {
                Some(render) => thumb_el.child(render(index, thumbs[index])),
                None if !small => {
                    let target_scale = if dragging_at == Some(index) && !reduce_motion {
                        0.9
                    } else {
                        1.0
                    };
                    let inner = gpui::div()
                        .rounded(crate::util::key_radius(cx))
                        .bg(sem.foreground)
                        .shadow(layout.field_shadow.clone())
                        .map(|inner| crate::util::round_sx_corners(inner, &sx_corners));
                    thumb_el
                        .rounded(crate::util::small_radius(cx))
                        .bg(sem.color)
                        .child(
                            slider_thumb_motion(&self.id, index, target_scale, window, cx)
                                .render(inner, vertical),
                        )
                }
                // `Sm` is a single-layer round knob in the foreground token;
                // there is no inner mark to nest.
                None => thumb_el.rounded_full().bg(colors.foreground),
            };
            thumb_el = crate::util::round_sx_corners(thumb_el, &sx_corners);
            // `.slider__thumb` takes `status-focused` -- the thumb the keys
            // move, while the slider holds a keyboard focus. A disabled thumb
            // never takes it: the roving stop skips disabled thumbs, and this
            // guard also covers a stop stranded by `disabled_keys` changing
            // between frames.
            if index == active_at.min(fractions.len().saturating_sub(1)) && thumb_enabled[index] {
                // The ring rides on `thumb_el` rather than on the scaled
                // inner mark: the wrapper is the element the roving focus
                // lands on, and it is the one whose corner `thumb_radius`
                // describes. The inner mark shrinks under a drag, so a ring
                // there would breathe with the press.
                thumb_el = crate::util::ring_overlay_if_focused(
                    thumb_el,
                    &focus_handle,
                    true,
                    thumb_radius,
                    Vec::new(),
                    window,
                    cx,
                );
            }
            content = content.child(thumb_el);
        }
        track = track.child(content);

        let mut interactive = if small {
            let container = gpui::div()
                .id(self.id.clone())
                .relative()
                .flex()
                .items_center()
                .justify_center();
            let container = if vertical {
                container.w(hit_cross).h(self.vertical_track_height)
            } else {
                container.w_full().h(hit_cross)
            };
            container.child(track)
        } else {
            track.id(self.id.clone())
        };

        if !self.is_disabled {
            interactive = crate::util::cursor_interactive(interactive, cx);
        }

        // bounds recorder
        let recorder_bounds = bounds_slot.clone();
        interactive = interactive.child(
            gpui::canvas(
                move |bounds: Bounds<gpui::Pixels>, _, cx| {
                    recorder_bounds.update(cx, |slot, _| {
                        *slot = Bounds {
                            origin: gpui::point(
                                f32::from(bounds.origin.x),
                                f32::from(bounds.origin.y),
                            ),
                            size: gpui::size(
                                f32::from(bounds.size.width),
                                f32::from(bounds.size.height),
                            ),
                        };
                    });
                    bounds
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );

        // v3 drives a slider from the keyboard: the arrows step it, Home and End
        // jump to the ends, and Page Up/Down move by a tenth of the range --
        // React Aria's page step. Without this the pointer was the only way to
        // move a value at all.
        if !self.is_disabled || dragging.read(cx).active.is_some() {
            let keys_thumbs = thumbs.clone();
            let key_commit = commit_ctx;
            let held_thumb = active_thumb.clone();
            let keys_enabled = thumb_enabled.clone();
            let (min, max) = (self.min, self.max);
            let snap_step = self.step;
            let step = if snap_step == 0.0 {
                (max - min) / 100.0
            } else {
                snap_step
            };
            let key_steps = steps.clone();
            // A tenth of the range, but never less than one step.
            let page = ((max - min) / 10.0).max(step);
            // A slider whose per-thumb disabled set covers every thumb leaves
            // the tab order, exactly as the group-wide flag does: the handle
            // exists but nothing tracks it, so Tab walks past the control.
            if any_enabled {
                interactive = interactive.track_focus(&focus_handle);
            }
            interactive =
                interactive
                    .key_context("Slider")
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        let key = match (rtl, key) {
                            (true, "left") => "right",
                            (true, "right") => "left",
                            _ => key,
                        };
                        let index = (*held_thumb.read(cx)).min(keys_thumbs.len().saturating_sub(1));
                        let current = keys_thumbs.get(index).copied().unwrap_or(min);
                        // Tab-like movement between the thumbs of a range slider:
                        // the roving stop advances to the next *enabled* thumb,
                        // so it never lands on a disabled one (AGENTS.md's "a
                        // disabled control must leave the tab order"). The scan
                        // is bounded, so an all-disabled set cannot spin.
                        if key == "tab" && keys_thumbs.len() > 1 {
                            let mut next_i = index;
                            for _ in 0..keys_thumbs.len() {
                                next_i = (next_i + 1) % keys_thumbs.len();
                                if keys_enabled[next_i] {
                                    break;
                                }
                            }
                            // `next_i == index` only when no other thumb is
                            // enabled; the stop stays where it is rather than
                            // landing on a disabled thumb.
                            if next_i != index {
                                held_thumb.update(cx, |v, cx| {
                                    *v = next_i;
                                    cx.notify();
                                });
                            }
                            return;
                        }
                        // A disabled thumb answers no key: v3 disables its input,
                        // so the arrows never move it.
                        if !keys_enabled.get(index).copied().unwrap_or(true) {
                            return;
                        }
                        if !min.is_finite() || !max.is_finite() || min > max {
                            return;
                        }
                        let next = match key {
                            "right" | "up" => current + step,
                            "left" | "down" => current - step,
                            "pageup" => current + page,
                            "pagedown" => current - page,
                            "home" => min,
                            "end" => max,
                            _ => return,
                        };
                        // Snapped and clamped the same way a drag is, so the two
                        // cannot land on different values.
                        let next = match key {
                            "right" | "up" if !key_steps.is_empty() => {
                                step_discrete_value(&key_steps, current, true)
                            }
                            "left" | "down" if !key_steps.is_empty() => {
                                step_discrete_value(&key_steps, current, false)
                            }
                            _ => snap_value(next, min, max, snap_step, &key_steps),
                        };
                        key_commit.commit_thumb(index, next, &keys_thumbs, window, cx);
                    });

            let target_down = DragTarget {
                rtl,
                min: self.min,
                span: range_span,
                step: self.step,
                steps: steps.clone(),
                thumbs: thumbs.clone(),
                enabled: thumb_enabled.clone(),
            };
            let on_change_down = self.on_change.clone();
            let all_down = self.on_change_all.clone();
            let focus_for_press = focus_handle.clone();
            let active_for_press = active_thumb;
            let own_down = own.clone();
            let range_own_down = range_own.clone();
            let form_state_down = self.form_state.clone();
            let form_thumb_states_down = self.form_thumb_states.clone();
            let form_disabled_keys_down = self.disabled_keys.clone();
            let form_is_disabled_down = self.is_disabled;
            let b_down = bounds_slot.clone();
            let d_down = dragging.clone();
            let on_drag_start = self.on_drag_start.clone();
            interactive = interactive.on_mouse_down(
                gpui::MouseButton::Left,
                move |ev: &MouseDownEvent, window, cx| {
                    let Some(value) =
                        value_from_drag(&b_down, ev.position, None, vertical, &target_down, cx)
                    else {
                        return;
                    };
                    let Some(index) =
                        nearest_thumb(&target_down.thumbs, &target_down.enabled, value)
                    else {
                        return;
                    };
                    if let Some(cb) = &on_drag_start {
                        cb(window, cx);
                    }
                    // React Aria focuses and activates the chosen thumb before
                    // it writes the track press, so the following keys and
                    // pointer moves keep that thumb's identity.
                    window.focus(&focus_for_press, cx);
                    active_for_press.update(cx, |active, cx| {
                        *active = index;
                        cx.notify();
                    });
                    let next = set_thumb(
                        index,
                        value,
                        &target_down.thumbs,
                        ThumbSinks {
                            range_mode,
                            range_own: &range_own_down,
                            on_change: &on_change_down,
                            on_change_all: &all_down,
                            own: &own_down,
                        },
                        window,
                        cx,
                    );
                    sync_form_values(
                        &form_state_down,
                        &form_thumb_states_down,
                        &next,
                        form_is_disabled_down,
                        &form_disabled_keys_down,
                    );
                    d_down.update(cx, |drag, cx| {
                        drag.active = Some(index);
                        drag.values = next;
                        drag.thumb_anchor = None;
                        cx.notify();
                    });
                },
            );

            let is_disabled_move = self.is_disabled;
            let target_move = DragTarget {
                rtl,
                min: self.min,
                span: range_span,
                step: self.step,
                steps,
                thumbs,
                enabled: thumb_enabled,
            };
            let on_change_move = self.on_change.clone();
            let all_move = self.on_change_all.clone();
            let own_move = own;
            let range_own_move = range_own;
            let form_state_move = self.form_state.clone();
            let form_thumb_states_move = self.form_thumb_states.clone();
            let form_disabled_keys_move = self.disabled_keys.clone();
            let form_is_disabled_move = self.is_disabled;
            let b_move = bounds_slot;
            let on_drag_end = self.on_drag_end.clone();
            let on_change_end = self.on_change_end.clone();
            let on_change_end_all = self.on_change_end_all.clone();
            interactive = interactive.child(
                gpui::canvas(
                    |bounds, _, _| bounds,
                    move |_, _, window, _| {
                        let d_move = dragging.clone();
                        window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                            if is_disabled_move
                                || phase != gpui::DispatchPhase::Capture
                                || ev.pressed_button != Some(gpui::MouseButton::Left)
                            {
                                return;
                            }
                            let (Some(index), thumb_anchor) = ({
                                let drag = d_move.read(cx);
                                (drag.active, drag.thumb_anchor)
                            }) else {
                                return;
                            };
                            let Some(value) = value_from_drag(
                                &b_move,
                                ev.position,
                                thumb_anchor,
                                vertical,
                                &target_move,
                                cx,
                            ) else {
                                return;
                            };
                            let values = d_move.read(cx).values.clone();
                            if values
                                .get(index)
                                .is_some_and(|current| current.to_bits() == value.to_bits())
                            {
                                return;
                            }
                            let next = set_thumb(
                                index,
                                value,
                                &values,
                                ThumbSinks {
                                    range_mode,
                                    range_own: &range_own_move,
                                    on_change: &on_change_move,
                                    on_change_all: &all_move,
                                    own: &own_move,
                                },
                                window,
                                cx,
                            );
                            sync_form_values(
                                &form_state_move,
                                &form_thumb_states_move,
                                &next,
                                form_is_disabled_move,
                                &form_disabled_keys_move,
                            );
                            d_move.update(cx, |drag, _| drag.values = next);
                        });

                        let d_up = dragging;
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                            if phase != gpui::DispatchPhase::Capture
                                || event.button != gpui::MouseButton::Left
                            {
                                return;
                            }
                            if d_up.read(cx).active.is_none()
                                && d_up.read(cx).thumb_anchor.is_none()
                            {
                                return;
                            }
                            let final_values = d_up.update(cx, |drag, cx| {
                                drag.thumb_anchor = None;
                                let values = drag.active.take().map(|_| drag.values.clone());
                                cx.notify();
                                values
                            });
                            if let Some(values) = final_values {
                                if range_mode {
                                    if let Some(cb) = &on_change_end_all {
                                        cb(&values, window, cx);
                                    }
                                } else if let Some(cb) = &on_change_end {
                                    cb(&values[0], window, cx);
                                }
                                if let Some(cb) = &on_drag_end {
                                    cb(window, cx);
                                }
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            );
        }

        if any_enabled {
            interactive = crate::util::record_focus_bounds(interactive, &focus_handle, window, cx);
        }
        el = if vertical && has_marks {
            el.child(
                gpui::div()
                    .flex()
                    .gap(px(8.))
                    .child(interactive)
                    .child(marks),
            )
        } else {
            el.child(interactive).when(has_marks, |el| el.child(marks))
        };
        el = crate::util::apply_sx(el.children(bottom_label), self.sx.as_deref());
        el
    }
}

/// The geometry of a fill cap: its length along the axis, the track's
/// thickness, the default radius and the caller's `sx` corners.
struct CapShape<'a> {
    inset: gpui::Pixels,
    cross: gpui::Pixels,
    radius: gpui::Pixels,
    corners: &'a gpui::Corners<Option<gpui::Pixels>>,
    explicit_sx_corners: bool,
}

/// Keep cap coverage at the axis inset while letting explicit corners resolve
/// against the track thickness rather than GPUI's narrower cap-strip box.
fn fill_cap(vertical: bool, at_start: bool, shape: CapShape<'_>, color: gpui::Hsla) -> gpui::Div {
    let CapShape {
        inset,
        cross,
        radius,
        corners,
        explicit_sx_corners: explicit,
    } = shape;
    // Paint a square-cap footprint under the clipped 12px axis strip. The
    // clip controls coverage; the larger paint box gives GPUI enough length
    // to preserve the full 10px radius instead of clamping it to 6px.
    let length = inset.max(cross);
    // `inset` is the cap's length along the slider axis, not its thickness.
    // Limiting an ordinary cap by it made the medium 20px rail use a 6px
    // radius (12px inset / 2), leaving the filled start visibly squarer than
    // the HeroUI rounded-xl track. The cross-axis half thickness is the
    // geometric limit; an explicit partial `sx` shape keeps the old 6px
    // fallback for its unspecified corners so the caller's corner remains
    // the only custom edge.
    let fallback = if explicit {
        radius.min(inset.min(cross) / 2.)
    } else {
        radius.min(cross / 2.)
    };
    let mut clip = gpui::div().absolute().overflow_hidden();
    let mut paint = gpui::div().absolute().bg(color);
    if vertical {
        clip = clip.left(px(0.)).right(px(0.)).h(inset);
        paint = paint.left(px(0.)).right(px(0.)).h(length);
        if at_start {
            let bottom_left = corners.bottom_left.unwrap_or(fallback);
            let bottom_right = corners.bottom_right.unwrap_or(fallback);
            clip = clip
                .bottom(px(0.))
                .rounded_bl(bottom_left)
                .rounded_br(bottom_right);
            paint = paint
                .bottom(px(0.))
                .rounded_bl(bottom_left)
                .rounded_br(bottom_right);
        } else {
            let top_left = corners.top_left.unwrap_or(fallback);
            let top_right = corners.top_right.unwrap_or(fallback);
            clip = clip.top(px(0.)).rounded_tl(top_left).rounded_tr(top_right);
            paint = paint.top(px(0.)).rounded_tl(top_left).rounded_tr(top_right);
        }
    } else {
        clip = clip.top(px(0.)).bottom(px(0.)).w(inset);
        paint = paint.top(px(0.)).bottom(px(0.)).w(length);
        if at_start {
            let top_left = corners.top_left.unwrap_or(fallback);
            let bottom_left = corners.bottom_left.unwrap_or(fallback);
            clip = clip
                .left(px(0.))
                .rounded_tl(top_left)
                .rounded_bl(bottom_left);
            paint = paint
                .left(px(0.))
                .rounded_tl(top_left)
                .rounded_bl(bottom_left);
        } else {
            let top_right = corners.top_right.unwrap_or(fallback);
            let bottom_right = corners.bottom_right.unwrap_or(fallback);
            clip = clip
                .right(px(0.))
                .rounded_tr(top_right)
                .rounded_br(bottom_right);
            paint = paint
                .right(px(0.))
                .rounded_tr(top_right)
                .rounded_br(bottom_right);
        }
    }
    clip.child(paint)
}
