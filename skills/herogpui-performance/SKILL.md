---
name: herogpui-performance
description: "Keep HeroGPUI and GPUI apps cheap to redraw, and prove speedups before keeping them. Use when adding or reviewing an animation, spinner, skeleton, progress indicator or caret; when code in render() formats, parses or highlights; when an idle GPUI window uses CPU; when changing CI caches or test steps in the HeroGPUI repository; or when asked to optimise, profile or benchmark. Keywords: GPUI performance, idle CPU, request_animation_frame, Animation repeat, with_max_fps, TimedTransformation, re-render, benchmark."
metadata:
  author: herogpui
  source: https://github.com/Porabuild/HeroGPUI/blob/master/skills/herogpui-performance/SKILL.md
---

# HeroGPUI performance

HeroGPUI components are `RenderOnce` builders. They have no view of their own, so
anything that asks for a new frame renders the **whole enclosing view** again.
Most avoidable cost is a cheap-looking line that runs on every one of those
renders.

Working in the HeroGPUI repository itself? Also read
`docs/agents/performance.md`: it names the check behind each rule.

## Endless animations

A repeating `gpui::Animation` renders the enclosing view at the display's refresh
rate for as long as it is on screen, even in an app nobody is touching. On a
360 Hz display this kept most of a CPU core busy.

| What moves | Use |
| --- | --- |
| A spinning or pulsing svg | `Svg::with_timed_transformation(TimedTransformation::rotation(period, Transformation::default()).with_max_fps(80.))`. GPUI moves the painted sprite; nothing renders. |
| A hard edge (progress sweep) | `Animation::new(period).repeat_synced().with_steps(n)`, 80 steps a second |
| A fade or soft gradient | The same, 40 steps a second |
| A blink that must start when it appears | `.repeat().with_steps(n)`, with every keyframe stop on a step |

- Prefer steps to `.with_max_fps(..)` on an `Animation`. A frame cap gives each
  element its own timer; the timers drift apart and each renders the view. Steps
  on the shared clock fall together, so ten skeletons cost the same as one.
- A frame waits for its timer and then for the next display refresh, so 60 a
  second can show as 30 on a 60 Hz screen. Use 80 or 40.
- Synced animations and timed transformations share the app's clock, so equal
  periods run in step and may start partway through a cycle. Timed
  transformations work only on `svg()`, not on a `div()`.
- Do not wrap an element that cannot move in an animation. It still asks for
  frames.
- Keep the reduced-motion branch: `ActiveTheme::reduce_motion(cx)`.
- One-shot transitions end by themselves and need no cap.

## Work inside `render`

`render` runs on every hover, key press and animation frame. Build once and reuse:

- **ICU formatters.** Constructing a date or number formatter costs far more than
  using it. Hold one per grid, list or locale, never one per cell.
- **Parsing, formatting and syntax highlighting.** Cache the result by its input.
- **Caches need a bound.** Key by everything the output depends on, and say why
  the map stops growing. If the inputs are user data, evict.

## Prove it

1. Reproduce the cost first. If a benchmark does not show it, drop the idea.
2. Build with `--release`. Keep the old binary and alternate old and new runs, at
   least five each, on a quiet machine.
3. Record CPU time and peak memory as well as elapsed time. For an idle window,
   compare process CPU time per second, with the window **active**: GPUI limits an
   inactive one to 30 frames a second, which hides the cost. Do not open test
   windows on the user's screen or take their focus: on Windows, start the app on
   a separate desktop (`CreateDesktopW`) with `CREATE_NO_WINDOW`. It still renders
   there.
4. Change one thing at a time. Keep it only if the gain is larger than the spread
   between runs; otherwise undo it and say so.
5. Compare old and new output on the same input.
6. Add a test that counts work, not time. Counting renders or cache builds is
   deterministic; a time limit is flaky. Run the test against the old code and see
   it fail. Give that copy its own target directory, or cargo may reuse the new
   build and the test passes.

`Window::simulate_next_frame(cx)` returns how many display-rate callbacks a test
window queued. For a view with only stepped or scene-level motion it returns 0.
