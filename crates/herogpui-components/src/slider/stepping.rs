use super::*;

pub(super) fn live_form_state() -> Rc<RefCell<crate::form::LiveFormFieldState>> {
    Rc::new(RefCell::new(crate::form::LiveFormFieldState {
        commit_validation: None,
        reset_validation: None,
        value: crate::form::FormValue::Number(0.0),
        is_invalid: false,
        is_successful: true,
        focus: None,
        restore: None,
    }))
}

pub(super) fn sync_form_value(
    state: &Rc<RefCell<crate::form::LiveFormFieldState>>,
    value: f32,
    is_successful: bool,
) {
    let mut state = state.borrow_mut();
    state.value = crate::form::FormValue::Number(f64::from(value));
    state.is_successful = is_successful;
    state.is_invalid = false;
}

pub(super) fn sync_form_values(
    single: &Rc<RefCell<crate::form::LiveFormFieldState>>,
    thumbs_state: &Rc<RefCell<Vec<Rc<RefCell<crate::form::LiveFormFieldState>>>>>,
    values: &[f32],
    is_disabled: bool,
    disabled_keys: &std::collections::HashSet<usize>,
) {
    if let Some(value) = values.first().copied() {
        sync_form_value(single, value, !is_disabled && !disabled_keys.contains(&0));
    }
    let mut states = thumbs_state.borrow_mut();
    if states.len() < values.len() {
        states.resize_with(values.len(), live_form_state);
    }
    for (index, value) in values.iter().copied().enumerate() {
        sync_form_value(
            &states[index],
            value,
            !is_disabled && !disabled_keys.contains(&index),
        );
    }
}

pub(super) fn normalize_values(values: &[f32], min: f32, max: f32, step: f32) -> Vec<f32> {
    let mut previous = min;
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let upper = values.get(index + 1).copied().unwrap_or(max).min(max);
            let normalized = snap_to_step(*value, previous, upper.max(previous), step);
            previous = normalized;
            normalized
        })
        .collect()
}

/// Compute decimal steps without cumulative addition drift or an off-step endpoint.
pub(super) fn step_values(min: f32, max: f32, step: f32) -> Vec<f32> {
    if !min.is_finite() || !max.is_finite() || max < min || !step.is_finite() || step <= 0. {
        return Vec::new();
    }
    let intervals = (max - min) / step;
    let count = (intervals + f32::EPSILON * intervals.max(1.) * 4.).floor() + 1.;
    if !(1. ..=1000.).contains(&count) {
        return Vec::new();
    }
    let precision = decimal_places(min).max(decimal_places(step));
    let scale = 10_f64.powi(precision);
    (0..count as usize)
        .map(|index| {
            let raw = f64::from(min) + index as f64 * f64::from(step);
            (((raw * scale).round() / scale) as f32).min(max)
        })
        .collect()
}

pub(super) fn decimal_places(value: f32) -> i32 {
    let value = value.to_string();
    let (coefficient, exponent) = value
        .split_once(['e', 'E'])
        .map_or((value.as_str(), 0), |(coefficient, exponent)| {
            (coefficient, exponent.parse::<i32>().unwrap_or(0))
        });
    let fraction = coefficient
        .split_once('.')
        .map_or(0, |(_, digits)| digits.len() as i32);
    (fraction - exponent).max(0)
}

/// Everything a drag needs to turn a pointer position into a value.
pub(super) struct DragTarget {
    pub(super) rtl: bool,
    pub(super) min: f32,
    pub(super) span: f32,
    pub(super) step: f32,
    pub(super) steps: std::sync::Arc<[f32]>,
    /// The current thumb set. With more than one, the nearest moves.
    pub(super) thumbs: Vec<f32>,
    /// Which thumbs may follow the pointer — `Slider.Thumb.isDisabled`'s
    /// index set, resolved per position.
    pub(super) enabled: Vec<bool>,
}

#[derive(Clone, Copy)]
pub(super) struct ThumbDragAnchor {
    pub(super) start_fraction: f32,
    pub(super) start_value: f32,
    pub(super) start_position: gpui::Point<gpui::Pixels>,
}

#[derive(Default)]
pub(super) struct DragState {
    pub(super) active: Option<usize>,
    pub(super) values: Vec<f32>,
    pub(super) thumb_anchor: Option<ThumbDragAnchor>,
}

/// Where a thumb write lands: the range or single-thumb mode, the uncontrolled
/// copy of each, and both change callbacks.
#[derive(Clone, Copy)]
pub(super) struct ThumbSinks<'a> {
    pub(super) range_mode: bool,
    pub(super) range_own: &'a Option<gpui::Entity<Vec<f32>>>,
    pub(super) on_change: &'a Option<OnChange>,
    pub(super) on_change_all: &'a Option<OnChangeAll>,
    pub(super) own: &'a Option<gpui::Entity<f32>>,
}

/// Writes one thumb's value through the uncontrolled copy and both callbacks.
///
/// The pointer path reaches this through `value_from_pointer`, which turns a position
/// into a value first; the keyboard already has the value.
pub(super) fn set_thumb(
    index: usize,
    value: f32,
    thumbs: &[f32],
    sinks: ThumbSinks<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<f32> {
    let ThumbSinks {
        range_mode,
        range_own,
        on_change,
        on_change_all,
        own,
    } = sinks;
    if range_mode {
        let mut next = thumbs.to_vec();
        if let Some(slot) = next.get_mut(index) {
            let min = index
                .checked_sub(1)
                .and_then(|i| thumbs.get(i))
                .copied()
                .unwrap_or(f32::NEG_INFINITY);
            let max = thumbs.get(index + 1).copied().unwrap_or(f32::INFINITY);
            *slot = value.clamp(min, max);
        }
        if next
            .iter()
            .zip(thumbs)
            .any(|(next, current)| next.to_bits() != current.to_bits())
        {
            if let Some(own) = range_own {
                own.update(cx, |current, cx| {
                    *current = next.clone();
                    cx.notify();
                });
            }
            if let Some(cb) = on_change_all {
                cb(&next, window, cx);
            }
        }
        return next;
    }
    if thumbs
        .first()
        .is_some_and(|current| current.to_bits() == value.to_bits())
    {
        return vec![value];
    }
    if let Some(held) = own {
        held.update(cx, |v, cx| {
            *v = value;
            cx.notify();
        });
    }
    if let Some(cb) = on_change {
        cb(&value, window, cx);
    }
    vec![value]
}

pub(super) fn value_from_drag(
    slot: &gpui::Entity<Bounds<f32>>,
    pos: gpui::Point<gpui::Pixels>,
    anchor: Option<ThumbDragAnchor>,
    vertical: bool,
    target: &DragTarget,
    cx: &App,
) -> Option<f32> {
    let b = *slot.read(cx);
    let extent = if vertical {
        b.size.height
    } else {
        b.size.width
    };
    if extent <= 0.0 || !target.span.is_finite() || target.span <= 0.0 {
        return None;
    }
    let frac = match anchor {
        Some(anchor) => {
            let delta_px = if vertical {
                f32::from(anchor.start_position.y) - f32::from(pos.y)
            } else {
                let dx = f32::from(pos.x) - f32::from(anchor.start_position.x);
                if target.rtl {
                    -dx
                } else {
                    dx
                }
            };
            if delta_px == 0.0 {
                return Some(anchor.start_value);
            }
            (anchor.start_fraction + delta_px / extent).clamp(0.0, 1.0)
        }
        None => {
            let frac = axis_fraction(pos, b, vertical);
            if target.rtl {
                1. - frac
            } else {
                frac
            }
        }
    };
    let raw = target.min + frac * target.span;
    Some(snap_value(
        raw,
        target.min,
        target.min + target.span,
        target.step,
        &target.steps,
    ))
}

pub(super) fn nearest_thumb(thumbs: &[f32], enabled: &[bool], value: f32) -> Option<usize> {
    thumbs
        .iter()
        .enumerate()
        .min_by(|(a_i, a), (b_i, b)| {
            (**a - value)
                .abs()
                .total_cmp(&(**b - value).abs())
                .then_with(|| b_i.cmp(a_i))
        })
        .map(|(i, _)| i)
        .filter(|index| enabled.get(*index).copied().unwrap_or(true))
}

pub(super) fn snap_value(value: f32, min: f32, max: f32, step: f32, points: &[f32]) -> f32 {
    points
        .iter()
        .copied()
        .min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs()))
        .unwrap_or_else(|| snap_to_step(value, min, max, step))
}

pub(super) fn snap_to_step(value: f32, min: f32, max: f32, step: f32) -> f32 {
    let min64 = f64::from(min);
    let max64 = f64::from(max);
    let step64 = f64::from(step);
    let val64 = f64::from(value);
    if !min64.is_finite()
        || !max64.is_finite()
        || min64 > max64
        || !step64.is_finite()
        || step64 < 0.0
        || !val64.is_finite()
    {
        return value;
    }
    if step64 == 0.0 {
        return val64.clamp(min64, max64) as f32;
    }
    let intervals = (val64 - min64) / step64;
    if !intervals.is_finite() {
        return val64.clamp(min64, max64) as f32;
    }
    let mut snapped = intervals.round() * step64 + min64;
    if !snapped.is_finite() {
        return val64.clamp(min64, max64) as f32;
    }
    if snapped < min64 {
        snapped = min64;
    } else if snapped > max64 {
        let floor_steps = ((max64 - min64) / step64).floor();
        let capped = min64 + floor_steps * step64;
        snapped = if capped.is_finite() && capped >= min64 {
            capped
        } else {
            max64
        };
    }
    let rounded = round_to_step_precision(snapped, min, step);
    if !rounded.is_finite() {
        return val64.clamp(min64, max64) as f32;
    }
    rounded.clamp(min64, max64) as f32
}

pub(super) fn round_to_step_precision(value: f64, min: f32, step: f32) -> f64 {
    let precision = decimal_places(min).max(decimal_places(step));
    if precision <= 0 {
        return value;
    }
    let scale = 10_f64.powi(precision);
    let scaled = value * scale;
    if !scale.is_finite() || !scaled.is_finite() {
        return value;
    }
    scaled.round() / scale
}

pub(super) fn step_discrete_value(steps: &[f32], current: f32, forward: bool) -> f32 {
    if forward {
        steps
            .iter()
            .copied()
            .find(|value| *value > current)
            .unwrap_or(current)
    } else {
        steps
            .iter()
            .copied()
            .rev()
            .find(|value| *value < current)
            .unwrap_or(current)
    }
}

/// `data-fill-start`: whether the fill's low end sits at the range's start,
/// which paints the track's start border accent. A single thumb fills from
/// the low end as soon as its value is above min; a range fills from its
/// outermost thumbs, so it starts at the very beginning only when one of
/// them rests on min.
pub(super) fn fill_reaches_start(thumb_count: usize, fill_from: f32, fill_to: f32) -> bool {
    if thumb_count > 1 {
        fill_from == 0.0
    } else {
        fill_to > 0.0
    }
}

/// `data-fill-end`: whether the fill's high end sits at the range's end,
/// which paints the track's end border accent.
pub(super) fn fill_reaches_end(fill_to: f32) -> bool {
    fill_to >= 1.0
}

#[derive(Clone)]
pub(super) struct SliderCommitContext {
    pub(super) range_mode: bool,
    pub(super) range_own: Option<gpui::Entity<Vec<f32>>>,
    pub(super) own: Option<gpui::Entity<f32>>,
    pub(super) on_change: Option<OnChange>,
    pub(super) on_change_all: Option<OnChangeAll>,
    pub(super) on_change_end: Option<OnChange>,
    pub(super) on_change_end_all: Option<OnChangeAll>,
    pub(super) form_state: Rc<RefCell<crate::form::LiveFormFieldState>>,
    pub(super) form_thumb_states: Rc<RefCell<Vec<Rc<RefCell<crate::form::LiveFormFieldState>>>>>,
    pub(super) disabled_keys: std::collections::HashSet<usize>,
    pub(super) is_disabled: bool,
}

impl SliderCommitContext {
    pub(super) fn commit_thumb(
        &self,
        index: usize,
        next: f32,
        current_thumbs: &[f32],
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<f32> {
        let next_values = set_thumb(
            index,
            next,
            current_thumbs,
            ThumbSinks {
                range_mode: self.range_mode,
                range_own: &self.range_own,
                on_change: &self.on_change,
                on_change_all: &self.on_change_all,
                own: &self.own,
            },
            window,
            cx,
        );
        sync_form_values(
            &self.form_state,
            &self.form_thumb_states,
            &next_values,
            self.is_disabled,
            &self.disabled_keys,
        );
        if self.range_mode {
            if let Some(callback) = &self.on_change_end_all {
                callback(&next_values, window, cx);
            }
        } else if let Some(callback) = &self.on_change_end {
            callback(&next_values[0], window, cx);
        }
        next_values
    }
}

/// An accessibility action with its payload.
#[derive(Clone, Copy)]
pub(super) struct SliderA11yAction<'a> {
    pub(super) action: crate::a11y::Action,
    pub(super) data: Option<&'a crate::a11y::ActionData>,
}

/// The value scale a slider snaps to: its range, its step, and the discrete
/// step set when one is declared.
#[derive(Clone, Copy)]
pub(super) struct SliderScale<'a> {
    pub(super) min: f32,
    pub(super) max: f32,
    pub(super) step: f32,
    pub(super) steps: &'a [f32],
}

pub(super) fn apply_slider_a11y_action(
    request: SliderA11yAction<'_>,
    index: usize,
    scale: SliderScale<'_>,
    pending_thumbs: &Rc<RefCell<Vec<f32>>>,
    commit: &SliderCommitContext,
    window: &mut Window,
    cx: &mut App,
) {
    let SliderA11yAction { action, data } = request;
    let SliderScale {
        min,
        max,
        step,
        steps,
    } = scale;
    let current_thumbs: Vec<f32> = if commit.range_mode {
        commit.range_own.as_ref().map_or_else(
            || pending_thumbs.borrow().clone(),
            |entity| {
                entity
                    .read(cx)
                    .iter()
                    .copied()
                    .map(|v| snap_value(v, min, max, step, steps))
                    .collect()
            },
        )
    } else {
        commit.own.as_ref().map_or_else(
            || pending_thumbs.borrow().clone(),
            |entity| vec![snap_value(*entity.read(cx), min, max, step, steps)],
        )
    };
    let Some(&live_current) = current_thumbs.get(index) else {
        return;
    };
    let Some(next) = resolve_slider_a11y_action(action, data, min, max, step, steps, live_current)
    else {
        return;
    };
    let next_values = commit.commit_thumb(index, next, &current_thumbs, window, cx);
    *pending_thumbs.borrow_mut() = next_values;
}

pub(super) fn resolve_slider_a11y_action(
    action: crate::a11y::Action,
    data: Option<&crate::a11y::ActionData>,
    min: f32,
    max: f32,
    step: f32,
    steps: &[f32],
    current: f32,
) -> Option<f32> {
    if !min.is_finite()
        || !max.is_finite()
        || min > max
        || !step.is_finite()
        || step < 0.0
        || !current.is_finite()
    {
        return None;
    }
    let min64 = f64::from(min);
    let max64 = f64::from(max);
    let delta64 = if step == 0.0 {
        (max64 - min64) / 100.0
    } else {
        f64::from(step)
    };
    let raw = match action {
        crate::a11y::Action::SetValue => {
            let Some(crate::a11y::ActionData::NumericValue(value)) = data else {
                return None;
            };
            if !value.is_finite() {
                return None;
            }
            value.clamp(min64, max64) as f32
        }
        crate::a11y::Action::Increment if !steps.is_empty() => {
            step_discrete_value(steps, current, true)
        }
        crate::a11y::Action::Decrement if !steps.is_empty() => {
            step_discrete_value(steps, current, false)
        }
        crate::a11y::Action::Increment => {
            let next = (f64::from(current) + delta64).clamp(min64, max64);
            if !next.is_finite() {
                return None;
            }
            next as f32
        }
        crate::a11y::Action::Decrement => {
            let next = (f64::from(current) - delta64).clamp(min64, max64);
            if !next.is_finite() {
                return None;
            }
            next as f32
        }
        _ => return None,
    };
    let snapped = snap_value(raw, min, max, step, steps);
    snapped.is_finite().then_some(snapped)
}

/// Where the pointer sits along the slider's own axis, as a 0..1 fraction of
/// the track.
///
/// The axis decides *both* halves of the sum, which is what the earlier version
/// got wrong: it returned `-y` for a vertical slider and left the caller
/// subtracting `origin.x` and dividing by `width`, so a vertical track (18px
/// wide, y growing downward) produced a negative numerator and every press and
/// every drag clamped to the minimum. A vertical slider is also inverted -- its
/// zero end is at the *bottom* -- so the fraction is measured up from the
/// track's bottom edge.
pub(super) fn axis_fraction(
    pos: gpui::Point<gpui::Pixels>,
    bounds: Bounds<f32>,
    vertical: bool,
) -> f32 {
    let (reach, extent) = if vertical {
        (
            bounds.origin.y + bounds.size.height - f32::from(pos.y),
            bounds.size.height,
        )
    } else {
        (f32::from(pos.x) - bounds.origin.x, bounds.size.width)
    };
    if extent <= 0.0 {
        return 0.0;
    }
    (reach / extent).clamp(0.0, 1.0)
}
