# Native-surface capture driver (macOS and Windows)

`.shots/native_capture.py` builds the gallery with the opt-in
`native-capture` feature. GPUI draws a hidden, untitled macOS window using
the current display scale and reads the scene back through its Metal renderer.
This captures the application content even when WindowServer would throttle
or stop frames. It does not photograph the desktop or the window chrome.
Normal gallery builds retain the regular window and display-link behavior.

```sh
python3 .shots/native_capture.py --page Button --section Usage \
    --preview component --specimen btn-usage \
    --theme light --theme dark \
    --out-template 'docs/parity/evidence/native-button-usage/native-usage-{theme}.png'
```

Use macOS or Windows, Python 3.11 or newer and the workspace Rust toolchain.
`--skip-build` requires the matching profile and feature set. One gallery
process handles all theme steps. The driver resolves the binary from the
manifest and Cargo metadata, publishes each request by atomic replacement
and waits for the matching case-sensitive sequence. A rejected request,
missing frame, invalid scale or blank image fails the run. Temporary files
and the child are cleaned up on exit.

For idle Metal component previews the driver dispatches a synthetic pointer
move outside the preview followed by an exit. This prevents the desktop
pointer location from highlighting a table row during capture. Explicit
input and frame traces keep their requested sequence.

## Capture methods

- `--method metal` (default) drives GPUI frame callbacks during input waits
  and the settle interval. After the requested view draws, the gallery saves
  the PNG and scale beside its private control file before acknowledging.
  This method requires no Screen Recording permission. It exercises the
  actual application renderer but cannot verify compositor effects.
- `--method window` requests the visible window (unfocused by default) by child PID with
  CGWindowList and runs `screencapture -l<id> -x -o`. Use this to inspect
  window chrome. This method needs Screen Recording permission on the host
  terminal or app and a presenting window. The driver checks the aspect
  ratio against the window bounds. An occluded window may stop acknowledging.

### Windows: `--method printwindow`

The default on Windows. The driver runs `.shots/rebuild.ps1` (skip with
`--skip-build`), validates the per-checkout launcher with
`Assert-GalleryLauncher` (`--allow-stale` as in the PowerShell drivers),
launches it unfocused with `CreateNoWindow`, parks the window at -32000,-32000
and, after the same seq/ack handshake, reads the window with
`PrintWindow(hwnd, hdc, PW_RENDERFULLCONTENT)`. The non-client frame is cropped
so the PNG is the client area in physical pixels; `dpr` is the window DPI / 96.
`--input` coordinates are window points, as on macOS. `--foreground`,
`--expect-focus`, `--frames`, `--fps` and `--release` are rejected. The JSON
carries the same fields as macOS plus `capture.platform` and
`capture.baseline_key`; `baseline_key()` / `comparable()` in the driver keep
Windows and macOS captures from being pixel-compared with each other.

### Check keyboard focus in the foreground

Use `--foreground` only with permission to interrupt typing. Add
`--expect-focus AX_ROLE NAME` to require the foreground app and the
unique descendant reporting `AXFocused` with that role and name both
before and after the window capture. The driver
uses the AX client to read focus without moving it. This requires
Accessibility permission as well as window capture permission. The JSON
records the observed role and name plus the application-level
`AXFocusedUIElement` role, which may be `AXWindow`. A foreground request alone supplies
no proof that focus arrived.

```sh
python3 .shots/native_capture.py --method window --foreground \
    --page Table --section Sorting --preview component --plain-stage \
    --window-size 1024x681 --motion reduce --reset 1 \
    --input 'wait:300 click:127,226 wait:200 key:enter wait:200 key:down wait:300 move:-1,-1 exit' --expect-focus AXRow 'Emily Davis' \
    --out-template target/table-row.png
```

### Trace a transition

```sh
python3 .shots/native_capture.py --page Button --section Usage \
    --preview component --motion full --window-size 640x420 \
    --input 'move:320,210 down:320,210 wait:120 up:320,210' \
    --frames --settle-ms 320 --ack-timeout-ms 30000 \
    --out-template 'target/button-{theme}.png'
```

`--frames` saves every frame drawn by the Metal driver, including the
initial request, input waits and settle period. The sibling `.frames`
directory must be new. Its `frames.csv` records a filename, input step
(zero for initial layout, one per input token including waits, then the
last step during settling) and elapsed microseconds since the request.
The driver verifies the last frame against the final PNG.

Add `--fps 60` or `--fps 120` to the example for a fixed GPUI clock
(macOS Metal only, `--frames` required, 1–240 Hz). The first frame shows
the mounted example at time zero before input. Each action advances one
tick. Each wait advances the requested duration rounded up to whole
ticks, with a minimum of one. Settling rounds up with no minimum. CSV
timestamps use the frame index times 1,000,000 divided by the rate,
rounded down to microseconds. The driver rejects missing or extra frames
and timestamp gaps. This controls GPUI dispatcher time only. It cannot
measure real presentation latency or control external clocks.

Without `--fps`, Metal readback adds latency. Use the recorded timestamps for comparisons
and avoid assuming a fixed frame rate. The gallery buffers up to 512 MiB
of raw images per request and encodes PNGs after settling. Shorten the
sequence or reduce the viewport if the buffer fills.

Each PNG has a sibling provenance JSON with the method, host, binary hash,
profile, git state, control transcript, pixel dimensions and device scale.
The hidden window has no CGWindow ID or title. Use the same logical content
size and device scale on each target before comparing pixels. Inspect the
result for the requested state. A frame acknowledgement cannot establish
asset readiness, animation completion or the effect of an input.

## Input and timing

```sh
python3 .shots/native_capture.py --page Button --section Usage \
    --preview component --window-size 1024x681 --motion full \
    --input 'move:512,340 down:512,340' --settle-ms 300
```

`--input` uses the gallery's `Window::dispatch_event` path, with coordinates
in logical points. Use `scroll:x,y,dy` for vertical wheel input and
`scroll-x:x,y,dx` for horizontal input. For example, `scroll-x:180,310,-1000`
reveals the trailing columns of Table Usage in a 360 × 640 window.
The pointer on the user's desktop stays put. See
`gallery/src/control.rs` for the step grammar. Each action receives time to
draw and `wait:<ms>` adds a pause. Increase `--ack-timeout-ms` for long
sequences. `--settle-ms` defaults to 500 and accepts zero. Intervals are
wall-clock delays, so separate runs do not sample precisely the same
animation phase. Use `--motion reduce` for resting geometry checks.

## Tests

`python3 .shots/test_native_capture.py` covers the protocol port
(publication atomicity, result retirement, ack and error matching including
case sensitivity, dead-process reporting), binary resolution from the
manifest, the CGWindow choice filter, the Windows `PrintWindow` backend
(BGRA crop, PNG writer round-trip, atomic destination preservation on blank
capture, provenance `baseline_key`/`comparable`, CLI option guards), and the
PNG verifier (filters, uniformity, truncated input). Nothing there launches
the gallery, Cargo, or any GUI, so CI runs it on every platform; the driver
supports macOS (`metal`, `window`) and Windows (`printwindow`) and fails
loudly on other platforms.

## Comparing the entire gallery

Use the same commit and font assets for both builds. For example, on a
Retina Mac with a local gallery artifact, run these commands from the root.

```sh
bash .shots/build-wasm.sh --no-opt
python3 .shots/native_capture.py --all-examples target/shots/native \
    --theme light --theme dark --window-size 1024x681 --settle-ms 500
node web/scripts/gallery-smoke.mjs --shots target/shots/web \
    --viewport 1024x681@2 --all-dark --metal
```

Both trees use `<component>/<section>-<theme>.png`. The native batch requests
a fresh root for each preview. The web smoke driver switches sections in a
live instance. Inspect stateful differences on a fresh load too. Use the
native sidecar's DPR in the browser viewport option. The web driver checks
the canvas backing dimensions to catch accidental scaling. `--metal` requests
Chrome's Metal ANGLE backend on macOS. Omit it for software rendering.

A nonblank screenshot proves neither pixel parity nor a particular interaction
outcome. Differences in date values, asynchronous content, active animations
and glyph rasterization need separate review. The HeroUI React fixtures in
`docs/parity/fixtures.md` have their own compositions and stage dimensions.
