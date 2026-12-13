// Called by replay.py after the native sequence and WASM hashes are checked.
import {
  launchChrome,
  serveGallery,
  resolveChrome,
  evaluate,
  nextFrames,
  screenshot,
} from "../../web/scripts/gallery-smoke.mjs";
import { mkdir, writeFile, rm, readFile } from "node:fs/promises";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { stop } from "esbuild";
import { compile } from "./build.mjs";
import { installReplayTimers } from "./replay-timers.mjs";

const output = process.argv[2];
const {
  story: slug,
  stage,
  section,
  demo,
  theme,
  motion,
  actions,
  keyboard = {},
  syncLoop = false,
  frames: rows,
  viewport,
} = JSON.parse(await readFile(join(output, "plan.json")));
// This process builds one demo group. Release the compiler before recording
// so a lingering service cannot hold a completed replay open.
const manifest = await compile(output, [demo.split("/")[0]]).finally(stop);
const source = manifest.demos[demo];
if (!source || source.clientAlias) throw Error("Expected an executable tagged demo");
const dark = theme === "dark",
  reduced = motion === "reduce";

// Keep the compositor running while stepping application time. Otherwise
// saving a screenshot can take longer than a stepper's auto-repeat delay.
function inject(installTimers) {
  const advance = installTimers(window, (time) => (t = time));
  let timerCallbacks = 0;
  const now = performance.now.bind(performance),
    raf = window.requestAnimationFrame.bind(window),
    caf = window.cancelAnimationFrame.bind(window);
  const queue = new Map(),
    start = new WeakMap();
  let locked = false,
    t0,
    t = 0,
    id = 1;
  window.requestAnimationFrame = (fn) => {
    const k = id++;
    const q = { fn };
    queue.set(k, q);
    if (!locked)
      q.raf = raf((ts) => {
        if (!locked && queue.delete(k)) fn(ts);
      });
    return k;
  };
  window.cancelAnimationFrame = (k) => {
    const q = queue.get(k);
    if (q?.raf) caf(q.raf);
    queue.delete(k);
  };
  performance.now = () => (locked ? t0 + t : now());
  const events = [];
  for (const type of ["keydown", "keyup"]) {
    document.addEventListener(type, (e) => {
      // The gallery forwards keys to its IME textarea. Count only the
      // original browser event, even when the focused control changes.
      if (e.isTrusted) events.push([type, e.code, e.shiftKey, e.target.tagName]);
    }, true);
  }
  for (const type of [
    "pointermove",
    "pointerleave",
    "pointerenter",
    "pointerout",
    "pointerdown",
    "pointerup",
  ])
    document.addEventListener(
      type,
      (e) => events.push([type, e.target.tagName, e.clientX, e.clientY, e.pointerType]),
      true,
    );
  document.addEventListener(
    "input",
    (e) => events.push(["input", e.target.tagName, e.data]),
    true,
  );
  window.lock = async () => {
    t0 = now();
    locked = true;
    await advance(0);
    return t0;
  };
  window.beforeFrame = async (ms) => {
    timerCallbacks = await advance(ms);
    for (const a of document.getAnimations()) {
      if (a.timeline !== document.timeline) continue;
      if (!start.has(a)) start.set(a, t);
      a.currentTime = t - start.get(a);
    }
  };
  window.draw = async () => {
    const keys = [...queue.keys()];
    let callbacks = 0;
    for (const k of keys) {
      const q = queue.get(k);
      if (q && queue.delete(k)) {
        callbacks++;
        q.fn(t0 + t);
      }
    }
    await new Promise((r) => raf(() => raf(r)));
    // A scroll timeline uses percentages. Preserve the browser's actual
    // position and report it separately from time-based transitions.
    const scroll = [];
    const animations = document
      .getAnimations()
      .filter((a) => {
        if (a.timeline === document.timeline) return true;
        scroll.push({
          timeline: a.timeline?.constructor.name,
          name: a.animationName || a.id,
          position: a.currentTime?.toString(),
        });
        return false;
      })
      .map((a) => {
        if (!start.has(a)) {
          start.set(a, t);
          a.currentTime = 0;
        }
        return [
          a.transitionProperty ?? a.animationName ?? a.id,
          a.currentTime,
          a.effect.getTiming().duration,
          a.effect.getTiming().delay,
        ];
      });
    const b = document.querySelector("#stage [data-slot], #stage button"),
      s = b && getComputedStyle(b);
    return {
      t,
      events: events.splice(0),
      timerCallbacks,
      callbacks,
      focus: document.activeElement?.getAttribute("aria-label") || document.activeElement?.tagName,
      // Record state on the same clock as the pixels. A dispatched key
      // alone cannot prove that the intended panel or tab changed.
      controls: Array.from(
        document.querySelectorAll('button[aria-expanded], [role="button"][aria-expanded], [role="tab"]'),
        (el) => ({
          name: el.getAttribute("aria-label") || el.textContent.trim().replace(/\s+/g, " "),
          expanded: el.getAttribute("aria-expanded"),
          selected: el.getAttribute("aria-selected"),
          disabled: el.matches(":disabled") || el.getAttribute("aria-disabled") === "true",
          focused: el === document.activeElement,
        }),
      ),
      checked: Array.from(document.querySelectorAll("input[type=checkbox], [role=checkbox]"),
        (el) => el.getAttribute("aria-checked") ?? String(el.checked)),
      animations,
      scroll,
      pressed: b?.hasAttribute("data-pressed"),
      hover: b?.hasAttribute("data-hovered"),
      transform: s?.transform,
      bg: s?.backgroundColor,
      rect: b?.getBoundingClientRect().toJSON(),
    };
  };
}
async function record(kind) {
  const hero = kind === "hero",
    dir = join(output, kind);
  await mkdir(dir);
  const { server, port } = await serveGallery(
    hero ? join(output, "site") : join(process.cwd(), "web/public/gallery"),
  );
  let chrome;
  try {
    chrome = await launchChrome(resolveChrome(), undefined, {
      viewport,
      metal: process.platform === "darwin",
    });
    const { cdp } = chrome;
    // Chrome can stop delivering RAF callbacks to a background page.
    // Bound each evaluation so even a stalled page runs the cleanup path.
    const ev = async (s) => {
      let timer;
      try {
        return await Promise.race([
          evaluate(cdp, s),
          new Promise((_, reject) => {
            timer = setTimeout(() => reject(Error("Replay evaluation timed out: " + s)), 15000);
          }),
        ]);
      } finally {
        clearTimeout(timer);
      }
    };
    const errors = [];
    cdp.on("Runtime.exceptionThrown", ({ exceptionDetails: d }) =>
      errors.push(d.exception?.description ?? d.text),
    );
    await cdp.send("Runtime.enable");
    await cdp.send("Page.enable");
    await cdp.send("Emulation.setDeviceMetricsOverride", viewport);
    await cdp.send("Emulation.setTimezoneOverride", { timezoneId: "UTC" });
    await cdp.send("Emulation.setLocaleOverride", { locale: "en_US" });
    await cdp.send("Emulation.setEmulatedMedia", {
      features: [{ name: "prefers-reduced-motion", value: reduced ? "reduce" : "no-preference" }],
    });
    await cdp.send("Page.addScriptToEvaluateOnNewDocument", {
      source: "(" + inject.toString() + ")(" + installReplayTimers.toString() + ")",
    });
    await cdp.send("Page.navigate", {
      url:
        "http://127.0.0.1:" +
        port +
        (hero
          ? "/"
          : "/index.html?preview=component&story=" +
            (syncLoop ? "button" : slug) +
            "&section=" +
            encodeURIComponent(syncLoop ? "Usage" : section) +
            (stage === "plain" ? "&stage=plain" : "") +
            (dark ? "&theme=dark" : "")),
    });
    for (let i = 0; ; i++) {
      if (
        await ev(
          hero
            ? "typeof window.showDemo==='function'"
            : "!!document.querySelector('canvas') && !document.getElementById('loading') && !document.querySelector('.error')",
        )
      )
        break;
      if (i > 200) throw Error("missing stage");
      await new Promise((r) => setTimeout(r, 100));
    }
    if (hero)
      await ev("window.showDemo(" + JSON.stringify(demo) + ',"' + (dark ? "dark" : "light") + '")');
    await nextFrames(cdp);
    await ev("document.fonts.ready.then(()=>true)");
    await new Promise((r) => setTimeout(r, 460));
    if (hero && !(await ev('document.querySelector("#stage").childElementCount > 0')))
      throw Error("Empty reference");
    await cdp.send("Animation.enable");
    await cdp.send("Animation.setPlaybackRate", { playbackRate: 0 });
    await ev("lock()");
    if (syncLoop) {
      if (hero) {
        // The compositor can still present a boot frame at playback rate zero.
        await ev("document.getAnimations().forEach(a => { a.pause(); a.currentTime = 0; })");
      } else {
        // Mount the requested preview only after freezing the WASM clock.
        const message = JSON.stringify({ type: "herogpui:preview-section", story: slug, section });
        await ev(`new Promise(resolve => {
          window.addEventListener("message", function receive(event) {
            if (event.source !== window || event.data?.type !== "herogpui:preview-section") return;
            window.removeEventListener("message", receive);
            resolve(true);
          });
          window.postMessage(${message}, location.origin);
        })`);
      }
      // Flush the preview change, layout and paint without advancing time.
      for (let i = 0; i < 3; i++) {
        await ev("beforeFrame(0)");
        await ev("draw()");
      }
    }
    let prev = 0;
    const report = [];
    for (const [file, step, us] of rows) {
      await ev("beforeFrame(" + us / 1000 + ")");
      let typed, key;
      if (+step !== prev) {
        prev = +step;
        const [op, xy] = actions[prev - 1].split(":");
        if (op === "key") {
          key = keyboard[prev];
          if (!key) throw Error("Missing key mapping at step " + step);
          for (const type of ["keyDown", "keyUp"]) {
            await cdp.send("Input.dispatchKeyEvent", { type, ...key });
          }
        } else if (op === "type") {
          // Native Step::Type dispatches each character in the same step.
          typed = xy.replaceAll("_", " ");
          for (const text of typed) await cdp.send("Input.insertText", { text });
        } else if (op !== "wait" && op !== "exit") {
          const [x, y] = xy.split(",").map(Number);
          for (const event of op === "click" ? ["move", "down", "up"] : [op]) {
            const move = event === "move" || event === "drag";
            await cdp.send("Input.dispatchMouseEvent", {
              type: move ? "mouseMoved" : event === "down" ? "mousePressed" : "mouseReleased",
              x,
              y,
              // Blink's native textarea resizer checks button as well as
              // buttons during mouseMoved. Only an unpressed move uses none.
              button: event === "move" ? "none" : "left",
              buttons: event === "down" || event === "drag" ? 1 : 0,
              clickCount: move ? 0 : 1,
            });
            // GPUI web uses window.open even for a local "#" link. Keep the
            // replay target visible in this isolated headless instance.
            if (event === "up") await cdp.send("Page.bringToFront");
          }
        }
      }
      const meta = await ev("draw()");
      if (key) {
        const keys = meta.events.filter(([kind]) => kind === "keydown" || kind === "keyup");
        if (keys.length !== 2 || keys[0][0] !== "keydown" || keys[1][0] !== "keyup" ||
            keys.some(([, code, shift]) => code !== key.code || shift !== Boolean(key.modifiers & 8))) {
          throw Error("Incomplete keyboard dispatch at step " + step);
        }
      }
      if (typed !== undefined) {
        const inserted = meta.events.filter(([kind]) => kind === "input").map((e) => e[2]).join("");
        if (inserted !== typed) throw Error("Text insertion missed the editor at step " + step);
      }
      const png = await screenshot(cdp);
      if (errors.length) throw Error(errors.join("\n"));
      if (Math.abs(meta.t - us / 1000) > 0.0001) throw Error("Unexpected application clock");
      report.push({ ...meta, sha256: createHash("sha256").update(png).digest("hex") });
      await writeFile(join(dir, file), png);
    }
    return report;
  } finally {
    server.close();
    server.closeAllConnections();
    if (chrome) {
      chrome.cdp.close();
      chrome.proc.kill();
      await new Promise((r) => setTimeout(r, 220));
      await rm(chrome.profile, { force: true, recursive: true, maxRetries: 3 }).catch(() => {});
    }
  }
}
const hero = await record("hero");
const web = await record("web");
await writeFile(
  join(output, "browser.json"),
  JSON.stringify({ pins: manifest.pins, source, hero, web }, null, 2) + "\n",
);
