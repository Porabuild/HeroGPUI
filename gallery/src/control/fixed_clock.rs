//! Metal capture with a GPUI test dispatcher. Only the control-file poll and
//! PNG encoding use wall time. The renderer sees the same hidden native window
//! and bundled assets as the real-time driver.

use super::*;
use gpui::{px, size, AppContext, Bounds, VisualTestAppContext, WindowBounds, WindowOptions};
use std::sync::Arc;

struct Recorder {
    app: VisualTestAppContext,
    window: WindowHandle<Gallery>,
    fps: u32,
}

impl Recorder {
    fn render(&mut self) -> Result<(), String> {
        self.app.run_until_parked();
        self.app
            .update_window(self.window.into(), |_, window, cx| {
                window.simulate_next_frame(cx);
                window.draw(cx).clear(cx);
            })
            .map_err(|e| e.to_string())
    }

    // Compute each timestamp from its index. Repeatedly adding a rounded
    // duration drifts across frame boundaries even in short transitions.
    fn timestamp(&self, index: usize) -> Duration {
        Duration::from_nanos(index as u64 * 1_000_000_000 / u64::from(self.fps))
    }

    fn ticks(&self, ms: u64) -> u64 {
        ms.saturating_mul(u64::from(self.fps)).div_ceil(1000)
    }

    fn frame(&mut self, trace: &mut FrameTrace, event: Option<&Step>) -> Result<(), String> {
        let index = trace.frames.len();
        let time = self.timestamp(index);
        if index > 0 {
            self.app.advance_clock(time - self.timestamp(index - 1));
        }
        if let Some(step) = event {
            self.app
                .update_window(self.window.into(), |_, window, cx| {
                    dispatch_step(step, window, cx)
                })
                .map_err(|e| e.to_string())??;
        }
        self.render()?;
        let image = self
            .app
            .capture_screenshot(self.window.into())
            .map_err(|e| e.to_string())?;
        trace.push(time.as_micros(), image)
    }

    fn capture(&mut self, mut request: Request, path: &Path, settle: u64) -> Result<(), String> {
        let steps = std::mem::take(&mut request.input);
        if !request.input_only {
            let ack = FrameAck::default();
            if !self
                .app
                .update(|cx| apply(request, self.window, ack.clone(), cx))
            {
                return Err("gallery closed".into());
            }
            // Pump mount and the acknowledgement callback without advancing
            // time. Entry motion is still at t=0 in the first recorded frame.
            for _ in 0..3 {
                self.render()?;
                if ack.0.get().is_some() {
                    break;
                }
            }
            if ack.0.get() != Some(true) {
                return Err("unmatched or unrendered section or specimen".into());
            }
        }
        let mut trace = FrameTrace::new();
        self.frame(&mut trace, None)?;
        for step in steps {
            trace.step += 1;
            match step {
                Step::Wait(ms) => {
                    for _ in 0..self.ticks(ms).max(1) {
                        self.frame(&mut trace, None)?;
                    }
                }
                action => self.frame(&mut trace, Some(&action))?,
            }
        }
        for _ in 0..self.ticks(settle) {
            self.frame(&mut trace, None)?;
        }
        let scale = self
            .app
            .update_window(self.window.into(), |_, window, _| window.scale_factor())
            .map_err(|e| e.to_string())?;
        let last = trace.frames.len() - 1;
        trace.save(path)?;
        std::fs::copy(
            path.with_extension("frames").join(format!("{last:04}.png")),
            path.with_extension("png"),
        )
        .map_err(|e| e.to_string())?;
        write_atomic(&path.with_extension("scale"), &scale.to_string()).map_err(|e| e.to_string())
    }
}

/// Serve requests using the real platform on the macOS main thread.
pub fn run(fps: u32, page: Page, setup: impl FnOnce(&mut App) -> (f32, f32)) -> Result<(), String> {
    if !(1..=240).contains(&fps) {
        return Err("capture fps must be 1..=240".into());
    }
    let path = PathBuf::from(std::env::var("HEROGPUI_CONTROL").map_err(|e| e.to_string())?);
    let settle = capture_ms().ok_or("missing settle duration")?;
    let mut app = VisualTestAppContext::with_asset_source(
        gpui_platform::current_platform(false),
        Arc::new(crate::assets::Assets),
    );
    let (w, h) = app.update(setup);
    let open = app.update(|cx| {
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: gpui::point(px(0.), px(0.)),
                    size: size(px(w), px(h)),
                })),
                focus: false,
                show: false,
                titlebar: None,
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|cx| {
                    let mut gallery = Gallery::new(cx);
                    gallery.set_initial_page(page);
                    gallery
                })
            },
        )
    });
    app.run_until_parked();
    let window = app
        .foreground_executor
        .block_on(open)
        .map_err(|e| e.to_string())?;
    let mut recorder = Recorder { app, window, fps };
    let mut previous = String::new();
    loop {
        std::thread::sleep(Duration::from_millis(5));
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if text == previous {
            continue;
        }
        previous = text;
        let result = Request::parse(&previous).and_then(|request| {
            let seq = request.seq.clone();
            recorder.capture(request, &path, settle)?;
            write_atomic(&path.with_extension("ack"), &seq).map_err(|e| e.to_string())
        });
        if let Err(message) = result {
            report_error(&path.with_extension("error"), &previous, &message);
        }
    }
}
