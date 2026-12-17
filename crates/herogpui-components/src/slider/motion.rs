use super::*;

pub(super) const SLIDER_THUMB_TRANSITION_MS: u64 = 250;

#[derive(Clone)]
pub(super) struct SliderThumbMotion {
    pub(super) target: f32,
    pub(super) generation: usize,
    pub(super) from: f32,
    pub(super) scale: Rc<std::cell::Cell<f32>>,
}

pub(super) struct SliderThumbMotionFrame {
    pub(super) id: gpui::ElementId,
    pub(super) generation: usize,
    pub(super) from: f32,
    pub(super) to: f32,
    pub(super) scale: Rc<std::cell::Cell<f32>>,
    pub(super) animate: bool,
}

impl SliderThumbMotionFrame {
    pub(super) fn render(self, inner: gpui::Div, vertical: bool) -> gpui::AnyElement {
        let apply_scale = move |inner: gpui::Div, scale: f32| {
            if vertical {
                inner.w(px(16. * scale)).h(px(24. * scale))
            } else {
                inner.w(px(24. * scale)).h(px(16. * scale))
            }
        };
        if !self.animate {
            self.scale.set(self.to);
            return apply_scale(inner, self.to).into_any_element();
        }

        let scale = self.scale;
        let from = self.from;
        let to = self.to;
        inner
            .with_animation(
                element_id::indexed(&self.id, "scale", self.generation),
                gpui::Animation::new(std::time::Duration::from_millis(SLIDER_THUMB_TRANSITION_MS))
                    .with_easing(|t| crate::anim::Curve::Out.at(t)),
                move |inner, delta| {
                    let next = from + (to - from) * delta;
                    scale.set(next);
                    apply_scale(inner, next)
                },
            )
            .into_any_element()
    }
}

pub(super) fn slider_thumb_motion(
    id: &gpui::ElementId,
    index: usize,
    target: f32,
    window: &mut Window,
    cx: &mut App,
) -> SliderThumbMotionFrame {
    let motion_id = element_id::indexed(id, "thumb-motion", index);
    let state = element_id::own_state(window, cx, &motion_id, |_, _| SliderThumbMotion {
        target,
        generation: 0,
        from: target,
        scale: Rc::new(std::cell::Cell::new(target)),
    });
    let mut current = state.read(cx).clone();
    if (current.target - target).abs() > f32::EPSILON {
        current.from = current.scale.get();
        current.target = target;
        current.generation = current.generation.wrapping_add(1);
        state.update(cx, |stored, _| *stored = current.clone());
    }
    SliderThumbMotionFrame {
        id: motion_id,
        generation: current.generation,
        from: current.from,
        to: target,
        scale: current.scale,
        animate: current.generation != 0
            && (current.from - target).abs() > f32::EPSILON
            && !ActiveTheme::reduce_motion(cx),
    }
}
