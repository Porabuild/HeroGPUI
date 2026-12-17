// Boot the real wasm gallery in headless Chrome over the DevTools protocol and
// exercise it the way a browser does: render every generated example in light
// (and each page's first example in dark), type into the text fields through
// the IME path, and scroll horizontally with Shift+wheel. It needs no npm
// dependencies — it speaks CDP over the global WebSocket — so CI can run it on
// the artifact the `wasm` job just built, and a developer can run it against a
// local `bash .shots/build-wasm.sh` output or a fetched release.
//
//   node scripts/gallery-smoke.mjs [--dir <gallery dir>] [--chrome <path>]
//                                  [--record <run.json>] [--shots <dir>]
//                                  [--only <slug>[,<slug>...]] [--skip-dark | --all-dark] [--viewport WxH@DPR] [--metal]
//                                  [--workers <n>]
//
// `--dir` defaults to public/gallery and must hold index.html,
// herogpui_web.js and herogpui_web_bg.wasm (`pnpm run gallery:fetch` or
// `bash .shots/build-wasm.sh` produce them). `--record` writes the run record
// (schema_version 1, kind "wasm-smoke"); `--shots` writes one PNG per example
// for review. Exit status is 1 when any check fails, 2 on usage errors.
//
// The example list comes from src/data/rust-examples.json, not the served
// page, so a section the gallery fails to construct shows up as a blank stage
// rather than silently passing. Examples that legitimately render nothing at
// rest are listed in EXPECTED_BLANK with the reason they were verified.

import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { existsSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, extname, join, posix, resolve, win32 } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const webRoot = resolve(scriptDir, "..");
const examplesPath = resolve(scriptDir, "../src/data/rust-examples.json");
const defaultDir = resolve(webRoot, "public/gallery");

const REQUIRED_FILES = ["index.html", "herogpui_web.js", "herogpui_web_bg.wasm"];
const MIME = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".wasm": "application/wasm",
  ".json": "application/json; charset=utf-8",
  ".woff2": "font/woff2",
  ".ttf": "font/ttf",
  ".png": "image/png",
  ".svg": "image/svg+xml",
};

// The fields the IME-path check types into, by story slug, opened on each
// page's "Usage" example, which centres a single field in the preview stage.
const TEXT_INPUT_STORIES = ["input", "text-field", "text-area", "search-field"];
const TEXT_INPUT_VALUE = "Hello wörld";

// Examples verified to render identical to the blank stage at rest, keyed by
// section id (`gallery/<slug>/<section-slug>`). Empty until a run proves one.
const EXPECTED_BLANK = {};

const EXPECTED_ERRORS = {
  "gallery/avatar/fallback-content": {
    pattern: /Failed to load asset: .*images\/avatar-broken\.png/,
    reason: "v3's Fallback Content example loads a broken image on purpose",
  },
};

/**
 * The page errors one example step raised, minus the ones `EXPECTED_ERRORS`
 * lists for it. A listed example whose expected error never appeared fails as
 * a stale entry.
 */
export function exampleErrors(id, texts, expected = EXPECTED_ERRORS) {
  const entry = Object.prototype.hasOwnProperty.call(expected, id) ? expected[id] : null;
  const unexpected = entry ? texts.filter((text) => !entry.pattern.test(text)) : texts;
  if (unexpected.length) return unexpected.join("; ");
  if (entry && texts.length === unexpected.length) {
    return `stale expected-error entry: no page error matched ${entry.pattern}`;
  }
  return null;
}

/** The inventory's section-id rule (`interaction_inventory.py` `gallery_specimen`). */
export function sectionId(slug, heading) {
  return `gallery/${slug}/${sectionSlug(heading)}`;
}

/** The slugified section alone, for shot filenames under `<shots>/<slug>/`. */
export function sectionSlug(heading) {
  return (
    heading
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-+|-+$/g, "") || "section"
  );
}

const FLAGS = {
  "--dir": "dir",
  "--chrome": "chrome",
  "--record": "record",
  "--shots": "shots",
  "--only": "only",
  "--workers": "workers",
  "--viewport": "viewport",
};

/** Parse the CLI into options; throws on an unknown or valueless flag. */
export function parseArgs(argv) {
  const opts = {
    dir: defaultDir,
    chrome: null,
    record: null,
    shots: null,
    only: null,
    skipDark: false,
    allDark: false,
    plainStage: false,
    metal: false,
    viewport: null,
    workers: 1,
  };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--skip-dark") {
      opts.skipDark = true;
      continue;
    }
    if (arg === "--metal") {
      opts.metal = true;
      continue;
    }
    if (arg === "--plain-stage") {
      opts.plainStage = true;
      continue;
    }
    if (arg === "--all-dark") {
      opts.allDark = true;
      continue;
    }
    const key = FLAGS[arg];
    if (!key) throw new Error(`unknown argument: ${arg}`);
    const value = argv[i + 1];
    if (value === undefined || value.startsWith("--")) {
      throw new Error(`${arg} requires a value`);
    }
    i++;
    if (key === "only") {
      opts.only = value.split(",").filter(Boolean);
    } else if (key === "viewport") {
      const match = /^([1-9]\d*)x([1-9]\d*)@([12])$/.exec(value);
      if (
        !match ||
        Number(match[1]) * Number(match[3]) > 8192 ||
        Number(match[2]) * Number(match[3]) > 8192
      ) {
        throw new Error("--viewport requires WxH@1 or WxH@2, up to 8192 device pixels per axis");
      }
      opts.viewport = {
        width: Number(match[1]),
        height: Number(match[2]),
        deviceScaleFactor: Number(match[3]),
      };
    } else if (key === "workers") {
      if (!/^[1-9]\d*$/.test(value)) {
        throw new Error("--workers must be a positive integer");
      }
      opts.workers = Number(value);
    } else {
      opts[key] = value;
    }
  }
  if (opts.skipDark && opts.allDark) throw new Error("--skip-dark conflicts with --all-dark");
  return opts;
}

const MAC_CHROMES = [
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/Applications/Chromium.app/Contents/MacOS/Chromium",
];
const PATH_CHROMES = ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"];
const WIN_PATH_CHROMES = ["chrome.exe", "chromium.exe"];
// Per-user and machine-wide install locations, as (environment variable, subpath).
const WIN_INSTALL_CHROMES = [
  ["PROGRAMFILES", "Google\\Chrome\\Application\\chrome.exe"],
  ["PROGRAMFILES(X86)", "Google\\Chrome\\Application\\chrome.exe"],
  ["LOCALAPPDATA", "Google\\Chrome\\Application\\chrome.exe"],
];

/**
 * Ordered Chrome candidates: `--chrome`, `$CHROME`, the macOS app bundles,
 * then the PATH names resolved through `$PATH`. `exists` and the environment
 * are injectable so the order is unit-testable.
 */
export function chromeCandidates({
  flag = null,
  env = process.env,
  platform = process.platform,
  pathEnv = env.PATH ?? env.Path ?? "",
  exists = existsSync,
} = {}) {
  const candidates = [];
  if (flag) candidates.push(flag);
  if (env.CHROME) candidates.push(env.CHROME);
  if (platform === "darwin") candidates.push(...MAC_CHROMES);
  // Join with the target platform's rules, not the host's, so the result (and
  // its unit test) does not depend on which OS runs the script.
  const win = platform === "win32";
  const { join: joinPath } = win ? win32 : posix;
  const separator = win ? ";" : ":";
  const names = win ? WIN_PATH_CHROMES : PATH_CHROMES;
  for (const name of names) {
    const hit = pathEnv
      .split(separator)
      .filter(Boolean)
      .map((dir) => joinPath(dir, name))
      .find(exists);
    if (hit) candidates.push(hit);
  }
  if (win) {
    for (const [variable, subpath] of WIN_INSTALL_CHROMES) {
      if (env[variable]) candidates.push(joinPath(env[variable], subpath));
    }
  }
  return candidates;
}

/** First Chrome candidate that exists, or null. */
export function resolveChrome(options = {}) {
  const exists = options.exists ?? existsSync;
  return chromeCandidates({ ...options, exists }).find(exists) ?? null;
}

/**
 * Partition examples across up to `workers` buckets while keeping all sections
 * of a story slug together (so dark-mode first-section checks and `--shots`
 * directory writes remain disjoint per worker).
 */
export function partitionExamples(examples, workers = 1) {
  if (examples.length === 0) return [];
  const normalized = Number.isFinite(workers) ? Math.max(1, Math.trunc(workers)) : 1;
  if (normalized === 1) return [examples];

  const bySlug = new Map();
  for (const example of examples) {
    let list = bySlug.get(example.slug);
    if (!list) {
      list = [];
      bySlug.set(example.slug, list);
    }
    list.push(example);
  }
  const groups = [...bySlug.values()];
  const count = Math.min(normalized, groups.length);
  if (count === 1) return [examples];

  groups.sort((a, b) => b.length - a.length);
  const buckets = Array.from({ length: count }, () => []);
  for (const group of groups) {
    let target = buckets[0];
    for (let i = 1; i < buckets.length; i++) {
      if (buckets[i].length < target.length) target = buckets[i];
    }
    target.push(...group);
  }
  return buckets;
}

/**
 * The blank-stage verdict for one rendered example. `isBlank` is whether the
 * settled PNG equals the blank baseline. An unexpected blank and a stale
 * allowlist entry both fail; an expected blank passes.
 */
export function blankResult(id, isBlank, allowlist = EXPECTED_BLANK) {
  const listed = Object.prototype.hasOwnProperty.call(allowlist, id);
  if (isBlank && !listed) {
    return { result: "fail", detail: "rendered identical to the blank stage" };
  }
  if (!isBlank && listed) {
    return { result: "fail", detail: "stale allowlist entry: renders non-blank" };
  }
  return { result: "pass", detail: isBlank ? "expected blank" : null };
}

/** The artifact record for `--record`, from build-info.json or the binaries. */
async function artifactInfo(dir) {
  const infoPath = join(dir, "build-info.json");
  try {
    const info = JSON.parse(await readFile(infoPath, "utf8"));
    return {
      inputsSha256: info.inputsSha256 ?? null,
      artifactSha256: info.artifactSha256 ?? null,
      glueSha256: info.glueSha256 ?? null,
      commit: info.commit ?? null,
      source: info.source ?? null,
    };
  } catch {
    const sha256 = async (name) =>
      createHash("sha256")
        .update(await readFile(join(dir, name)))
        .digest("hex");
    return {
      inputsSha256: null,
      artifactSha256: await sha256("herogpui_web_bg.wasm"),
      glueSha256: await sha256("herogpui_web.js"),
      commit: null,
      source: null,
    };
  }
}

// Shared by the offline HeroUI reference capture.
export { serveGallery, launchChrome, evaluate, nextFrames, screenshot };

/** Serve `dir` at `/` on an ephemeral loopback port. */
async function serveGallery(dir) {
  const server = createServer(async (req, res) => {
    try {
      const pathname = decodeURIComponent(new URL(req.url, "http://x").pathname);
      if (pathname === "/favicon.ico") {
        res.writeHead(204);
        res.end();
        return;
      }
      const file = join(dir, pathname === "/" ? "index.html" : pathname);
      const body = await readFile(file);
      res.writeHead(200, {
        "content-type": MIME[extname(file)] ?? "application/octet-stream",
        "cache-control": "no-store",
      });
      res.end(body);
    } catch {
      res.writeHead(404);
      res.end();
    }
  });
  await new Promise((ready, fail) => {
    server.once("error", fail);
    server.listen(0, "127.0.0.1", ready);
  });
  return { server, port: server.address().port };
}

function abortError(signal) {
  return signal?.reason instanceof Error
    ? signal.reason
    : new Error(String(signal?.reason ?? "smoke worker aborted"));
}

/** Launch headless Chrome and connect to its page target over CDP. */
async function launchChrome(chromePath, signal, { viewport, metal, emulateFocus = true }) {
  if (signal?.aborted) throw abortError(signal);
  const profile = await mkdtemp(join(tmpdir(), "herogpui-smoke-"));
  const args = [
    "--headless=new",
    "--remote-debugging-port=0",
    `--user-data-dir=${profile}`,
    ...(metal ? ["--use-angle=metal"] : ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]),
    "--window-size=1024,768",
    // GPUI sizes the backing store from devicePixelContentBoxSize. A CDP
    // override alone can change devicePixelRatio without changing that box.
    `--force-device-scale-factor=${viewport?.deviceScaleFactor ?? 1}`,
    "--hide-scrollbars",
    "--disable-background-timer-throttling",
    "--disable-renderer-backgrounding",
    "--disable-backgrounding-occluded-windows",
    "--no-first-run",
    "--no-default-browser-check",
    "--disable-extensions",
    "--disable-component-extensions-with-background-pages",
  ];
  // Ubuntu 24.04 runners restrict user namespaces; only CI needs the bypass.
  if (process.env.CI) args.push("--no-sandbox");
  args.push("about:blank");
  const proc = spawn(chromePath, args, { stdio: ["ignore", "ignore", "pipe"] });
  let stderr = "";
  const onAbort = () => proc.kill();
  signal?.addEventListener("abort", onAbort, { once: true });
  try {
    const wsUrl = await new Promise((ready, fail) => {
      const cleanup = () => {
        clearTimeout(timer);
        proc.stderr.off("data", onData);
        proc.off("exit", onExit);
        proc.off("error", onError);
        signal?.removeEventListener("abort", onAbortReject);
      };
      const onAbortReject = () => {
        cleanup();
        fail(abortError(signal));
      };
      const onError = (error) => {
        cleanup();
        fail(error);
      };
      const onExit = (code, sig) => {
        cleanup();
        fail(new Error(`Chrome exited before exposing DevTools (${code ?? sig}):\n${stderr}`));
      };
      const onData = (chunk) => {
        stderr += chunk;
        const match = stderr.match(/DevTools listening on (ws:\/\/\S+)/);
        if (match) {
          cleanup();
          ready(match[1]);
        }
      };
      const timer = setTimeout(() => {
        cleanup();
        fail(new Error(`Chrome did not expose DevTools:\n${stderr}`));
      }, 60000);
      proc.stderr.on("data", onData);
      proc.once("exit", onExit);
      proc.once("error", onError);
      signal?.addEventListener("abort", onAbortReject, { once: true });
    });
    const httpBase = wsUrl.replace("ws://", "http://").replace(/\/devtools\/browser\/.*/, "");
    const targets = await (await fetch(`${httpBase}/json`, { signal })).json();
    const page = targets.find((target) => target.type === "page");
    if (!page) throw new Error("Chrome opened no page target");
    const cdp = await Cdp.connect(page.webSocketDebuggerUrl);
    // Headless macOS tabs can become hidden mid-run. Timers keep firing
    // but requestAnimationFrame stops, leaving WASM and its AX tree stale.
    // This affects only the test page. Window-blur tests must opt out.
    if (emulateFocus) await cdp.send("Emulation.setFocusEmulationEnabled", { enabled: true });
    signal?.removeEventListener("abort", onAbort);
    return { proc, cdp, profile };
  } catch (error) {
    signal?.removeEventListener("abort", onAbort);
    proc.kill();
    await Promise.race([new Promise((resolve) => proc.once("exit", resolve)), sleep(3000)]);
    await rm(profile, { recursive: true, force: true, maxRetries: 3 }).catch(() => {});
    throw error;
  }
}

/** A minimal CDP client over one page WebSocket. */
export class Cdp {
  #ws;
  #id = 0;
  #pending = new Map();
  #listeners = new Map();

  static async connect(wsUrl) {
    const ws = new WebSocket(wsUrl);
    await new Promise((ready, fail) => {
      ws.addEventListener("open", ready, { once: true });
      ws.addEventListener("error", fail, { once: true });
    });
    return new Cdp(ws);
  }

  constructor(ws) {
    this.#ws = ws;
    const rejectAll = (reason) => {
      const error = reason instanceof Error ? reason : new Error(String(reason));
      for (const { reject } of this.#pending.values()) reject(error);
      this.#pending.clear();
    };
    ws.addEventListener("close", () => rejectAll("CDP WebSocket closed"));
    ws.addEventListener("error", (event) => rejectAll(event?.error ?? "CDP WebSocket error"));
    ws.addEventListener("message", (event) => {
      const message = JSON.parse(event.data);
      if (message.id && this.#pending.has(message.id)) {
        const { resolve, reject } = this.#pending.get(message.id);
        this.#pending.delete(message.id);
        if (message.error) reject(new Error(message.error.message));
        else resolve(message.result);
        return;
      }
      const listeners = this.#listeners.get(message.method);
      if (listeners) for (const listener of listeners) listener(message.params);
    });
  }

  send(method, params = {}) {
    if (this.#ws.readyState !== 1) {
      return Promise.reject(new Error(`CDP WebSocket is not open (${method})`));
    }
    const id = ++this.#id;
    return new Promise((resolve, reject) => {
      this.#pending.set(id, { resolve, reject });
      this.#ws.send(JSON.stringify({ id, method, params }));
    });
  }

  on(method, listener) {
    if (!this.#listeners.has(method)) this.#listeners.set(method, new Set());
    this.#listeners.get(method).add(listener);
  }

  close() {
    this.#ws.close();
  }
}

/** Two animation frames, awaited inside the page. */
async function nextFrames(cdp) {
  const { exceptionDetails } = await cdp.send("Runtime.evaluate", {
    expression: `new Promise((resolve, reject) => {
      if (document.hidden) return reject(new Error("hidden gallery page"));
      const timer = setTimeout(() => reject(new Error("gallery frames stalled")), 5000);
      requestAnimationFrame(() => requestAnimationFrame(() => {
        clearTimeout(timer);
        resolve();
      }));
    })`,
    awaitPromise: true,
  });
  if (exceptionDetails) {
    throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
  }
}

/** A PNG screenshot as a Buffer. */
async function screenshot(cdp) {
  const shot = await cdp.send("Page.captureScreenshot", { format: "png" });
  return Buffer.from(shot.data, "base64");
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Poll screenshots every 50 ms until two consecutive PNGs are byte-equal (cap 1500 ms). */
async function settleStable(cdp, previous) {
  const deadline = Date.now() + 1500;
  while (Date.now() < deadline) {
    await sleep(50);
    const current = await screenshot(cdp);
    if (current.equals(previous)) return current;
    previous = current;
  }
  return previous;
}

/**
 * Settle after an action: two animation frames, then poll screenshots until
 * two consecutive PNGs are byte-equal (capped at 1500 ms, so an animated
 * example just yields its latest frame). Returns the stable PNG.
 */
async function settleShot(cdp) {
  await nextFrames(cdp);
  return settleStable(cdp, await screenshot(cdp));
}

/**
 * Settle after a `preview-section` switch. Wait two animation frames so the
 * newly requested example paints before capturing, then wait until the frame
 * differs from the blank baseline (cap 3000 ms; a still-blank result is
 * returned for the caller's blank check to fail), then until two consecutive
 * frames are byte-equal (cap 1500 ms).
 */
async function settleSwitch(cdp, blank) {
  await nextFrames(cdp);
  let png = await screenshot(cdp);
  const diffDeadline = Date.now() + 3000;
  while (png.equals(blank) && Date.now() < diffDeadline) {
    await sleep(50);
    png = await screenshot(cdp);
  }
  return settleStable(cdp, png);
}

async function mouseMove(cdp, x, y) {
  await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
}

async function wheel(cdp, x, y, deltaX, deltaY, modifiers = 0) {
  await cdp.send("Input.dispatchMouseEvent", {
    type: "mouseWheel",
    x,
    y,
    deltaX,
    deltaY,
    modifiers,
  });
}

/** Press the platform select-all chord (Meta on macOS, Control elsewhere). */
async function chordSelectAll(cdp, modifier) {
  const mod =
    modifier === 4
      ? { key: "Meta", code: "MetaLeft", windowsVirtualKeyCode: 91 }
      : { key: "Control", code: "ControlLeft", windowsVirtualKeyCode: 17 };
  await cdp.send("Input.dispatchKeyEvent", {
    type: "rawKeyDown",
    ...mod,
    modifiers: modifier,
  });
  await sleep(50);
  await cdp.send("Input.dispatchKeyEvent", {
    type: "rawKeyDown",
    key: "a",
    code: "KeyA",
    windowsVirtualKeyCode: 65,
    modifiers: modifier,
    commands: modifier === 4 ? ["selectAll"] : [],
  });
  await sleep(50);
  await cdp.send("Input.dispatchKeyEvent", {
    type: "keyUp",
    key: "a",
    code: "KeyA",
    windowsVirtualKeyCode: 65,
    modifiers: modifier,
  });
  await cdp.send("Input.dispatchKeyEvent", {
    type: "keyUp",
    ...mod,
    modifiers: 0,
  });
  await sleep(50);
}

/** Evaluate an expression in the page and return its value. */
async function evaluate(cdp, expression) {
  const result = await cdp.send("Runtime.evaluate", {
    expression,
    returnByValue: true,
    awaitPromise: true,
  });
  if (result.exceptionDetails) {
    throw new Error(`page evaluation failed: ${result.exceptionDetails.text}`);
  }
  return result.result?.value;
}

/** Post a gallery-bridge message to the page itself (top-level is its parent). */
async function postGallery(cdp, message) {
  await evaluate(cdp, `window.postMessage(${JSON.stringify(message)}, location.origin)`);
}

// The canvas only exists once the wasm has mounted a frame, so requiring it
// keeps the probe from answering true on the blank document between
// navigations. `#loading` gone and no `.error` node mean a clean boot.
const READY_PROBE =
  "!!document.querySelector('canvas') && !document.getElementById('loading') && !document.querySelector('.error')";

/** Wait for the wasm boot to finish within `timeoutMs`. */
async function waitReady(cdp, timeoutMs = 60000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (await evaluate(cdp, READY_PROBE)) return true;
    await sleep(250);
  }
  return false;
}

/** Read the focused editable element's value (the hidden IME textarea). */
async function focusedValue(cdp) {
  return evaluate(
    cdp,
    `(() => {
      const el = document.activeElement;
      if (el && (el.tagName === 'TEXTAREA' || el.tagName === 'INPUT')) return el.value;
      const editable = document.querySelector('textarea:focus, input:focus');
      return editable ? editable.value : null;
    })()`,
  );
}

async function clickAt(cdp, x, y) {
  for (const type of ["mousePressed", "mouseReleased"]) {
    await cdp.send("Input.dispatchMouseEvent", {
      type,
      x,
      y,
      button: "left",
      clickCount: 1,
    });
  }
}

async function pressKey(cdp, key, code, windowsVirtualKeyCode, modifiers = 0) {
  for (const type of ["keyDown", "keyUp"]) {
    await cdp.send("Input.dispatchKeyEvent", {
      type,
      key,
      code,
      windowsVirtualKeyCode,
      modifiers,
    });
  }
}

const sha256 = (buffer) => createHash("sha256").update(buffer).digest("hex");

function loadExamples(only) {
  const data = JSON.parse(readFileSync(examplesPath, "utf8"));
  const rows = [];
  for (const [slug, sections] of Object.entries(data)) {
    if (only && !only.includes(slug)) continue;
    for (const section of sections) {
      rows.push({ slug, heading: section.heading });
    }
  }
  return rows;
}

function firstSectionBySlug(examples) {
  const first = new Map();
  for (const example of examples) {
    if (!first.has(example.slug)) first.set(example.slug, example.heading);
  }
  return first;
}

async function browserVersion(cdp) {
  try {
    const version = await cdp.send("Browser.getVersion");
    return version.product ?? null;
  } catch {
    return null;
  }
}

/** Run one Chrome worker over its assigned `examples` and optional checks. */
async function runWorker({
  chrome,
  launch = () => launchChrome(chrome, signal, opts),
  base,
  examples,
  opts,
  signal,
  runBootCheck,
  runInputCheck,
  runWheelCheck,
}) {
  const checks = [];
  const rendered = [];
  let browser = null;
  let bootMs = null;

  const errors = [];
  let step = "boot";
  const setStep = (name) => {
    step = name;
  };
  const failIfErrors = (mark) =>
    errors
      .slice(mark)
      .map((entry) => entry.text)
      .join("; ") || null;
  const ctx = { errors, setStep, failIfErrors };

  const chromeHandle = await launch();
  const { cdp, proc, profile } = chromeHandle;
  const onAbort = () => {
    cdp.close();
    proc.kill();
  };
  signal?.addEventListener("abort", onAbort, { once: true });
  try {
    browser = await browserVersion(cdp);
    const pageContexts = new Set();
    cdp.on("Runtime.executionContextCreated", ({ context }) => {
      if (context.auxData?.isDefault) pageContexts.add(context.id);
    });
    cdp.on("Runtime.executionContextsCleared", () => pageContexts.clear());
    cdp.on("Runtime.consoleAPICalled", (params) => {
      if (!pageContexts.has(params.executionContextId)) return;
      const text = params.args.map((arg) => arg.value ?? arg.description ?? "").join(" ");
      const panicked = /panicked at|RuntimeError|unreachable executed/.test(text);
      if (params.type === "error" || panicked) errors.push({ step, text });
    });
    cdp.on("Runtime.exceptionThrown", (params) => {
      const detail = params.exceptionDetails;
      if (detail.executionContextId && !pageContexts.has(detail.executionContextId)) return;
      errors.push({
        step,
        text: detail.exception?.description ?? detail.text,
      });
    });
    cdp.on("Log.entryAdded", (params) => {
      // Network resource failures (a 404 build-info.json, a missing favicon)
      // are covered by the render assertions; app errors arrive through the
      // console and exception channels instead.
      if (params.entry.level === "error" && params.entry.source !== "network") {
        errors.push({ step, text: params.entry.text });
      }
    });
    await cdp.send("Runtime.enable");
    await cdp.send("Page.enable");
    await cdp.send("Log.enable");
    await emulateMotion(cdp, true);
    if (opts.viewport) {
      await cdp.send("Emulation.setDeviceMetricsOverride", { ...opts.viewport, mobile: false });
    }

    // Phase 1: the gallery shell boots.
    if (runBootCheck) {
      if (signal?.aborted) throw abortError(signal);
      const bootStart = Date.now();
      const mark = errors.length;
      setStep("boot");
      await cdp.send("Page.navigate", { url: `${base}/index.html` });
      const booted = await waitReady(cdp);
      bootMs = Date.now() - bootStart;
      const bootErrors = failIfErrors(mark);
      checks.push({
        name: "boot",
        result: booted && !bootErrors ? "pass" : "fail",
        detail: booted ? (bootErrors ?? `${bootMs} ms`) : "never reached a ready state",
      });
    }

    // Phase 2: blank baselines in single-example preview mode.
    if (signal?.aborted) throw abortError(signal);
    setStep("blank");
    const blankMark = errors.length;
    await cdp.send("Page.navigate", {
      url: `${base}/index.html?preview=component&referenceTime=1&story=button&section=__smoke_blank__${opts.plainStage ? "&stage=plain" : ""}`,
    });
    const blankReady = await waitReady(cdp);
    const blankErrors = failIfErrors(blankMark);
    if (runBootCheck) {
      checks.push({
        name: "blank-baseline",
        result: blankReady && !blankErrors ? "pass" : "fail",
        detail: blankErrors ?? (blankReady ? null : "blank stage never became ready"),
      });
    }
    const blankLight = await settleShot(cdp);
    if (runBootCheck) {
      const label = await evaluate(
        cdp,
        `document.querySelector('body > textarea')?.getAttribute('aria-label')`,
      );
      checks.push({
        name: "accessibility:empty-preview-input",
        result: label === "Gallery keyboard input" ? "pass" : "fail",
        detail: label ?? "missing keyboard input label on first render",
      });
    }
    if (opts.viewport) {
      const { width, height, deviceScaleFactor } = opts.viewport;
      const size = await evaluate(
        cdp,
        "[innerWidth, innerHeight, devicePixelRatio, document.querySelector('canvas')?.width, document.querySelector('canvas')?.height]",
      );
      const expected = [
        width,
        height,
        deviceScaleFactor,
        width * deviceScaleFactor,
        height * deviceScaleFactor,
      ];
      if (size.some((value, i) => value !== expected[i])) {
        throw new Error(`unexpected viewport or canvas size: ${size} (expected ${expected})`);
      }
    }
    let blankDark = null;
    if (!opts.skipDark && examples.length > 0) {
      await postGallery(cdp, { type: "herogpui:set-theme", dark: true });
      blankDark = await settleShot(cdp);
      await postGallery(cdp, { type: "herogpui:set-theme", dark: false });
      await settleShot(cdp);
    }

    // Phase 3: every assigned example, light.
    const shotLight = new Map();
    for (const example of examples) {
      if (signal?.aborted) throw abortError(signal);
      const id = sectionId(example.slug, example.heading);
      setStep(`light:${id}`);
      const exampleMark = errors.length;
      await postGallery(cdp, {
        type: "herogpui:preview-section",
        story: example.slug,
        section: example.heading,
      });
      const png = await settleSwitch(cdp, blankLight);
      shotLight.set(id, png);
      const verdict = blankResult(id, png.equals(blankLight), EXPECTED_BLANK);
      const stepError = exampleErrors(
        id,
        errors.slice(exampleMark).map((entry) => entry.text),
      );
      rendered.push({
        id,
        story: example.slug,
        section: example.heading,
        light: stepError ? "fail" : verdict.result,
        dark: null,
        screenshot_sha256: sha256(png),
        detail: stepError ?? verdict.detail,
      });
      if (opts.shots) {
        const dir = join(opts.shots, example.slug);
        await mkdir(dir, { recursive: true });
        await writeFile(join(dir, `${sectionSlug(example.heading)}-light.png`), png);
      }
    }

    // Phase 4: dark, first example per page or every example for visual comparisons.
    if (!opts.skipDark && examples.length > 0) {
      if (signal?.aborted) throw abortError(signal);
      setStep("dark");
      await postGallery(cdp, { type: "herogpui:set-theme", dark: true });
      await settleShot(cdp);
      const darkExamples = opts.allDark
        ? examples.map(({ slug, heading }) => [slug, heading])
        : firstSectionBySlug(examples);
      for (const [slug, heading] of darkExamples) {
        if (signal?.aborted) throw abortError(signal);
        const id = sectionId(slug, heading);
        setStep(`dark:${id}`);
        const darkMark = errors.length;
        await postGallery(cdp, {
          type: "herogpui:preview-section",
          story: slug,
          section: heading,
        });
        const png = await settleSwitch(cdp, blankDark);
        const light = shotLight.get(id);
        const blank = png.equals(blankDark);
        const sameAsLight = light ? png.equals(light) : false;
        const stepError = exampleErrors(
          id,
          errors.slice(darkMark).map((entry) => entry.text),
          {},
        );
        const dark = stepError || blank || sameAsLight ? "fail" : "pass";
        const detail =
          stepError ??
          (blank
            ? "rendered identical to the dark blank stage"
            : sameAsLight
              ? "identical to the light render"
              : null);
        const row = rendered.find((entry) => entry.id === id);
        if (row) {
          row.dark = dark;
          if (dark === "fail" && !row.detail) row.detail = detail;
        }
        if (opts.shots) {
          const dir = join(opts.shots, slug);
          await mkdir(dir, { recursive: true });
          await writeFile(join(dir, `${sectionSlug(heading)}-dark.png`), png);
        }
      }
      if (runInputCheck || runWheelCheck) {
        await postGallery(cdp, { type: "herogpui:set-theme", dark: false });
        await settleShot(cdp);
      }
    }

    // Phase 5: the browser IME text-input path.
    if (runInputCheck) {
      if (signal?.aborted) throw abortError(signal);
      await checkMotion(cdp, checks, ctx, blankLight);
      await checkPointerExit(cdp, checks, ctx, blankLight);
      await checkAccessibility(cdp, checks, ctx, blankLight, opts.viewport);
      await runTextInput(cdp, checks, ctx, blankLight);
    }
    // Phase 6: wheel delivery — page vertical, table horizontal, the two
    // real web bug candidates (scroll-shadow horizontal, shift+wheel).
    if (runWheelCheck) {
      if (signal?.aborted) throw abortError(signal);
      await runWheelScroll(cdp, checks, ctx, blankLight);
    }
    // This navigates away from the preview, so run it after the wheel checks.
    if (runInputCheck) {
      if (signal?.aborted) throw abortError(signal);
      const name = "modal:open-url";
      ctx.setStep(name);
      const mark = ctx.errors.length;
      try {
        await checkModalLink(cdp, base);
        const detail = ctx.failIfErrors(mark);
        checks.push({ name, result: detail ? "fail" : "pass", detail: detail ?? null });
      } catch (error) {
        checks.push({ name, result: "fail", detail: error.message });
      }
    }
  } finally {
    signal?.removeEventListener("abort", onAbort);
    cdp.close();
    proc.kill();
    // Chrome keeps writing to its profile briefly after SIGTERM; wait for
    // the exit before removing it, and never let cleanup mask the result.
    await Promise.race([new Promise((resolve) => proc.once("exit", resolve)), sleep(3000)]);
    await rm(profile, { recursive: true, force: true, maxRetries: 3 }).catch(() => {});
  }

  return { browser, bootMs, checks, examples: rendered };
}

/**
 * Run the whole smoke pass. Returns the run record; throws only on setup
 * failures (no Chrome, bad dir). Per-step failures land in the record.
 */
async function run(opts) {
  const missing = REQUIRED_FILES.filter((file) => !existsSync(join(opts.dir, file)));
  if (missing.length) {
    const error = new Error(
      `${opts.dir} is missing ${missing.join(", ")}. ` +
        "Fetch or build the artifact first: `pnpm run gallery:fetch` or `bash .shots/build-wasm.sh`.",
    );
    error.exitCode = 2;
    throw error;
  }
  const chrome = resolveChrome({ flag: opts.chrome });
  if (!chrome) {
    const error = new Error(
      "no Chrome found; pass --chrome <path> or set CHROME, or install Chrome/Chromium",
    );
    error.exitCode = 2;
    throw error;
  }
  const examples = loadExamples(opts.only);
  const { server, port } = await serveGallery(opts.dir);
  const base = `http://127.0.0.1:${port}`;
  const record = {
    schema_version: 1,
    kind: "wasm-smoke",
    recorded_on: new Date().toISOString().slice(0, 10),
    artifact: await artifactInfo(opts.dir),
    browser: null,
    ...(opts.metal ? { requestedAngleBackend: "metal" } : {}),
    platform: `${process.platform}-${process.arch}`,
    stillMotion: "reduce",
    stage: opts.plainStage ? "plain" : "dotted",
    timeFieldLocalTime: "12:00:00",
    viewport: opts.viewport
      ? `${opts.viewport.width}x${opts.viewport.height}@${opts.viewport.deviceScaleFactor}`
      : "1024x768@1",
    boot_ms: 0,
    checks: [],
    examples: [],
    allowlist: EXPECTED_BLANK,
    summary: { examples: examples.length, passed: 0, failed: 0, checks_failed: 0 },
  };

  const controller = new AbortController();
  let firstError = null;
  // Serialize cold browser startup across workers so multiple headless Chrome
  // launches do not contend for CPU/fontconfig/DevTools startup on CI runners.
  let launchGate = Promise.resolve();
  const acquireLaunch = (fn) => {
    const next = launchGate.then(fn, fn);
    launchGate = next.catch(() => {});
    return next;
  };
  try {
    const buckets = partitionExamples(examples, opts.workers);
    const effectiveBuckets = buckets.length ? buckets : [[]];
    const bootWorkerIdx = effectiveBuckets.length > 2 ? 2 : 0;
    const settled = await Promise.allSettled(
      effectiveBuckets.map((bucket, idx) =>
        runWorker({
          chrome,
          launch: () => acquireLaunch(() => launchChrome(chrome, controller.signal, opts)),
          base,
          examples: bucket,
          opts,
          signal: controller.signal,
          runBootCheck: idx === bootWorkerIdx,
          runInputCheck: idx === 0,
          runWheelCheck: effectiveBuckets.length > 1 ? idx === 1 : idx === 0,
        }).catch((error) => {
          if (!firstError) firstError = error;
          controller.abort(error);
          throw error;
        }),
      ),
    );
    if (firstError) throw firstError;
    const results = settled.map((entry) => entry.value);
    record.browser = results.find((res) => res.browser)?.browser ?? null;
    record.boot_ms = results.find((res) => res.bootMs !== null)?.bootMs ?? 0;
    const byId = new Map();
    const orderedResults =
      bootWorkerIdx === 0
        ? results
        : [results[bootWorkerIdx], ...results.filter((_, idx) => idx !== bootWorkerIdx)];
    for (const res of orderedResults) {
      record.checks.push(...res.checks);
      for (const row of res.examples) byId.set(row.id, row);
    }
    record.examples = examples.map((example) => byId.get(sectionId(example.slug, example.heading)));
  } finally {
    server.close();
  }
  summarize(record);
  return record;
}

async function emulateMotion(cdp, reduce) {
  await cdp.send("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-reduced-motion", value: reduce ? "reduce" : "no-preference" }],
  });
}

// Loading keeps the same pending state until unmounted. A spinner that
// never starts must fail just as a spinner that ignores reduced motion does.
async function checkMotion(cdp, checks, ctx, blank) {
  const name = "motion:button/Loading";
  ctx.setStep(name);
  const mark = ctx.errors.length;
  await postGallery(cdp, { type: "herogpui:preview-section", story: "button", section: "Loading" });
  await settleSwitch(cdp, blank);
  const changes = async () => {
    await nextFrames(cdp);
    await sleep(200);
    const first = await screenshot(cdp);
    if (first.equals(blank)) throw Error("loading button missing");
    for (const ms of [86, 147, 213]) {
      await sleep(ms);
      if (!(await screenshot(cdp)).equals(first)) return true;
    }
    return false;
  };
  const initiallyMoving = await changes();
  await emulateMotion(cdp, false);
  const running = await changes();
  await emulateMotion(cdp, true);
  const stillMoving = await changes();
  const detail =
    ctx.errors[mark]?.text ??
    (initiallyMoving
      ? "ignored reduced motion on startup"
      : !running
        ? "spinner did not start after enabling motion"
        : stillMoving
          ? "spinner did not stop after reducing motion"
          : null);
  checks.push({ name, result: detail ? "fail" : "pass", detail });
}

// A direct exit from the button through the canvas boundary sends a
// pointerleave without a final pointermove. Moving to a corner first would
// hide a stale GPUI hit test. Verify the hover actually started, too.
async function checkPointerExit(cdp, checks, ctx, blank) {
  const name = "pointer-exit:button/Usage";
  ctx.setStep(name);
  const mark = ctx.errors.length;
  await postGallery(cdp, { type: "herogpui:preview-section", story: "button", section: "Usage" });
  await mouseMove(cdp, 8, 8);
  const rest = await settleSwitch(cdp, blank);
  const [width, height] = await evaluate(cdp, "[innerWidth, innerHeight]");
  await mouseMove(cdp, Math.round(width / 2), Math.round(height / 2));
  await sleep(250);
  const hover = await settleShot(cdp);
  await mouseMove(cdp, -1, -1);
  await sleep(250);
  const exit = await settleShot(cdp);
  const detail =
    ctx.errors[mark]?.text ??
    (rest.equals(blank)
      ? "missing button"
      : rest.equals(hover)
        ? "button did not enter hover"
        : !rest.equals(exit)
          ? "button did not return to rest after leaving canvas"
          : null);
  checks.push({ name, result: detail ? "fail" : "pass", detail });
}

async function expectAccessibleNode(cdp, role, label, expected = {}) {
  const deadline = Date.now() + 3000;
  let actual;
  do {
    await nextFrames(cdp);
    const { nodes } = await cdp.send("Accessibility.getFullAXTree");
    const node = nodes.find(
      (item) => !item.ignored && item.role?.value === role && item.name?.value === label,
    );
    actual =
      node && Object.fromEntries(node.properties.map(({ name, value }) => [name, value.value]));
    if (actual && Object.entries(expected).every(([key, value]) => actual[key] === value)) return;
    await sleep(50);
  } while (Date.now() < deadline);
  throw Error(
    `${role} "${label}" expected ${JSON.stringify(expected)}, received ${JSON.stringify(actual)}`,
  );
}

/** Exercise focus and selection separately, including recycled options. */
export async function checkListBoxNavigation(cdp, show) {
  await show("list-box", "Multi Select");
  await expectAccessibleNode(cdp, "listbox", "Users", { multiselectable: true });
  await pressKey(cdp, "Tab", "Tab", 9);
  await expectAccessibleNode(cdp, "option", "Bob", { focused: true, selected: false });
  await pressKey(cdp, " ", "Space", 32);
  await expectAccessibleNode(cdp, "option", "Bob", { selected: true });
  await pressKey(cdp, "ArrowDown", "ArrowDown", 40);
  await expectAccessibleNode(cdp, "option", "Fred", { focused: true, selected: false });
  await pressKey(cdp, " ", "Space", 32);
  await expectAccessibleNode(cdp, "option", "Fred", { focused: true, selected: true });
  await expectAccessibleNode(cdp, "option", "Bob", { selected: true });
  await expectAccessibleNode(cdp, "option", "Martha", { selected: false });

  await show("list-box", "Virtualization");
  await expectAccessibleNode(cdp, "listbox", "Virtualized list with 1000 items");
  for (const [key, code, label, position] of [
    ["Tab", 9, "Emma Smith", 1],
    ["End", 35, "Benjamin Martinez", 1000],
    ["Home", 36, "Emma Smith", 1],
  ]) {
    await pressKey(cdp, key, key, code);
    await expectAccessibleNode(cdp, "option", label, { focused: true });
    const actual = await evaluate(
      cdp,
      `[document.activeElement.ariaPosInSet, document.activeElement.ariaSetSize]`,
    );
    if (actual[0] !== String(position) || actual[1] !== "1000") {
      throw Error(`List Box ${key} expected ${position} of 1000, received ${actual.join(" of ")}`);
    }
  }
}

/** Match the tagged initial states and exercise the live controls. */
export async function checkNavigationExamples(cdp, show) {
  await show("accordion", "Controlled");
  await expectAccessibleNode(cdp, "button", "Previous item", { disabled: true });
  await expectAccessibleNode(cdp, "button", "Getting Started", { expanded: true });
  for (const [button, panel] of [
    ["Next item", "Core Concepts"],
    ["Next item", "Advanced Usage"],
    ["Previous item", "Core Concepts"],
  ]) {
    await evaluate(cdp, `document.querySelector('[role=button][aria-label="${button}"]').click()`);
    await expectAccessibleNode(cdp, "button", panel, { expanded: true });
    await expectAccessibleNode(cdp, "button", "Getting Started", { expanded: false });
    if (panel === "Advanced Usage")
      await expectAccessibleNode(cdp, "button", "Next item", { disabled: true });
  }

  await show("tabs", "Disabled Tab");
  await expectAccessibleNode(cdp, "tab", "Active", { selected: true });
  await expectAccessibleNode(cdp, "tab", "Disabled", { disabled: true });
  await pressKey(cdp, "Tab", "Tab", 9);
  await pressKey(cdp, "ArrowRight", "ArrowRight", 39);
  await expectAccessibleNode(cdp, "tab", "Available", { selected: true });

  await show("card", "With Form");
  await expectAccessibleNode(cdp, "textbox", "Email");
  await expectAccessibleNode(cdp, "textbox", "Password");
  await expectAccessibleNode(cdp, "link", "Forgot password?");
  await pressKey(cdp, "Tab", "Tab", 9);
  await pressKey(cdp, "Tab", "Tab", 9);
  await expectAccessibleNode(cdp, "textbox", "Password", { focused: true });
  await cdp.send("Input.insertText", { text: "sample123" });
  await settleShot(cdp);
  const masked = await evaluate(cdp, 'document.querySelector("textarea").value');
  if (masked !== "•".repeat(9)) throw Error("Card password must expose only masked characters");
  await pressKey(cdp, "Enter", "Enter", 13);
  await expectAccessibleNode(cdp, "alertdialog", "Form submitted successfully!");
}

/** Exercise the two independent dismissal settings, including the opposite action. */
export async function checkDismissalExamples(cdp, show) {
  await show("modal", "Dismiss Behavior");
  for (const [index, title] of [
    "isDismissable = false",
    "isKeyboardDismissDisabled = true",
  ].entries()) {
    await evaluate(
      cdp,
      `document.querySelectorAll('[role=button][aria-label="Open Modal"]')[${index}].click()`,
    );
    await expectAccessibleNode(cdp, "dialog", title);
    const escape = () => pressKey(cdp, "Escape", "Escape", 27);
    const backdrop = () => clickAt(cdp, 4, 4);
    await (index === 0 ? backdrop() : escape());
    await settleShot(cdp);
    await expectAccessibleNode(cdp, "dialog", title);
    await (index === 0 ? escape() : backdrop());
    await settleShot(cdp);
    if (await evaluate(cdp, '!!document.querySelector("[role=dialog]")'))
      throw Error(`Modal stayed open after allowed dismissal for ${title}`);
  }
  await show("modal", "Close Methods");
  for (const [index, label] of ["Cancel", "Confirm"].entries()) {
    await evaluate(
      cdp,
      `document.querySelectorAll('[role=button][aria-label="Open Modal"]')[${index}].click()`,
    );
    await expectAccessibleNode(
      cdp,
      "dialog",
      index ? "Using Dialog render props" : 'Using slot="close"',
    );
    await evaluate(cdp, `document.querySelector('[role=button][aria-label="${label}"]').click()`);
    await settleShot(cdp);
    if (await evaluate(cdp, '!!document.querySelector("[role=dialog]")'))
      throw Error(`Modal stayed open after ${label}`);
  }
}

export async function checkModalLink(cdp, base) {
  const url = new URL("/index.html", base);
  url.search = new URLSearchParams({
    preview: "component",
    story: "modal",
    section: "Sizes",
    specimen: "md-size-md",
    overlays: "1",
  });
  await cdp.send("Page.navigate", { url: url.href });
  if (!(await waitReady(cdp))) throw Error("Modal preview failed to load");
  const dialog = () => expectAccessibleNode(cdp, "dialog", "Size: Md", { focused: true });
  const dismiss = async () => {
    await pressKey(cdp, "Escape", "Escape", 27);
    await settleShot(cdp);
    if (await evaluate(cdp, '!!document.querySelector("[role=dialog]")'))
      throw Error("Modal stayed open after Escape");
  };
  await dialog();
  await dismiss();
  // The initial URL has no opener. Reopen from the keyboard to test restoration.
  await pressKey(cdp, "Tab", "Tab", 9);
  await expectAccessibleNode(cdp, "button", "Md", { focused: true });
  await pressKey(cdp, "Enter", "Enter", 13);
  await dialog();
  await dismiss();
  await expectAccessibleNode(cdp, "button", "Md", { focused: true });
}

export async function checkToggleExamples(cdp, show) {
  await show("toggle-button", "Icon Only");
  for (const label of ["Like", "Bookmark"]) {
    await expectAccessibleNode(cdp, "button", label, { pressed: "false" });
  }
  await show("toggle-button", "Controlled");
  await pressKey(cdp, "Tab", "Tab", 9);
  await expectAccessibleNode(cdp, "button", "Like", { pressed: "false", focused: true });
  await pressKey(cdp, " ", "Space", 32);
  await expectAccessibleNode(cdp, "button", "Liked", { pressed: "true", focused: true });
  await pressKey(cdp, "Enter", "Enter", 13);
  await expectAccessibleNode(cdp, "button", "Like", { pressed: "false", focused: true });
  await show("toggle-button", "Disabled");
  await expectAccessibleNode(cdp, "button", "Like", { disabled: true });
  const { nodes } = await cdp.send("Accessibility.getFullAXTree");
  const states = nodes
    .filter(
      (node) =>
        !node.ignored &&
        node.role?.value === "button" &&
        node.name?.value === "Like" &&
        node.properties.some((p) => p.name === "disabled" && p.value.value),
    )
    .map((node) => node.properties.find((p) => p.name === "pressed")?.value.value);
  if (states.join(",") !== "false,true")
    throw Error(`Expected an unpressed and a pressed disabled Like, received ${states}`);
}

export async function checkDateExamples(cdp, show) {
  for (const [story, action, count] of [
    ["date-picker", "Set today", 1],
    ["date-range-picker", "Set week", 2],
  ]) {
    await show(story, "Disabled");
    await expectAccessibleNode(cdp, "button", "Calendar", { disabled: true, expanded: false });
    await show(story, "Controlled");
    for (const label of ["Clear", action]) {
      await evaluate(cdp, `document.querySelector('[role=button][aria-label="${label}"]').click()`);
      await settleShot(cdp);
      const months = await evaluate(
        cdp,
        `Array.from(document.querySelectorAll('[role=textbox][aria-label="month"]'), el => el.textContent)`,
      );
      const expected = label === "Clear" ? /^mm$/ : /^\d{1,2}$/;
      if (months.length !== count || !months.every((month) => expected.test(month)))
        throw Error(
          `${story} after ${label} expected ${count} months matching ${expected}, got ${months}`,
        );
    }
    await show(story, "Form Example");
    await expectAccessibleNode(cdp, "button", "Submit", { disabled: true });
  }
}

/** Read Chrome's accessibility tree, including focused and mixed states. */
async function checkAccessibility(cdp, checks, ctx, blank, viewport) {
  const name = "accessibility:live-controls";
  ctx.setStep(name);
  const mark = ctx.errors.length;
  const show = async (story, section = "Usage") => {
    await postGallery(cdp, { type: "herogpui:preview-section", story, section });
    await settleSwitch(cdp, blank);
  };
  const expectNode = (role, label, expected) => expectAccessibleNode(cdp, role, label, expected);
  try {
    await cdp.send("Accessibility.enable");
    await show("button");
    await expectNode("button", "Click me");
    await show("checkbox");
    const label = "Accept terms and conditions";
    await expectNode("checkbox", label, { checked: "false" });
    await evaluate(cdp, 'document.querySelector("[role=checkbox]").focus()');
    await expectNode("checkbox", label, { focused: true });
    await pressKey(cdp, " ", "Space", 32);
    await expectNode("checkbox", label, { checked: "true", focused: true });
    await evaluate(cdp, 'document.querySelector("[role=checkbox]").click()');
    await expectNode("checkbox", label, { checked: "false" });
    await show("checkbox", "Indeterminate");
    await expectNode("checkbox", "Select all", { checked: "mixed" });
    await show("checkbox", "Disabled");
    const disabled = { checked: "false", disabled: true };
    await expectNode("checkbox", "Premium Feature", disabled);
    await evaluate(cdp, 'document.querySelector("[role=checkbox]").click()');
    await expectNode("checkbox", "Premium Feature", disabled);
    await checkDismissalExamples(cdp, show);
    await checkDateExamples(cdp, show);
    await checkToggleExamples(cdp, show);
    await checkNavigationExamples(cdp, show);
    await checkListBoxNavigation(cdp, show);
    await show("select");
    await expectNode("button", "State", { expanded: false });
    await evaluate(cdp, 'document.querySelector("[role=button]").focus()');
    await pressKey(cdp, " ", "Space", 32);
    await expectNode("button", "State", { expanded: true });
    await expectNode("listbox", "State");
    await evaluate(cdp, 'document.querySelector("[role=button]").click()');
    await expectNode("button", "State", { expanded: false });
    for (const [section, expected] of [
      ["Usage", ["horizontal", "vertical", "vertical"]],
      ["Vertical", ["vertical", "vertical"]],
      ["With Surface", Array(4).fill("horizontal")],
      ["Decorative", []],
    ]) {
      await show("separator", section);
      const { nodes } = await cdp.send("Accessibility.getFullAXTree");
      const axes = nodes
        .filter((n) => !n.ignored && n.role?.value === "separator")
        .map((n) => n.properties.find((p) => p.name === "orientation")?.value.value)
        .sort();
      if (JSON.stringify(axes) !== JSON.stringify(expected))
        throw Error(`Separator ${section} orientations ${JSON.stringify(axes)}`);
    }
    await show("table");
    await expectNode("grid", "Team members");
    await expectNode("rowheader", "Kate Moore");
    await expectNode("gridcell", "kate@acme.com");
    await show("table", "Narrow Width");
    // The last track starts beyond this example's 320px viewport.
    await expectNode("columnheader", "Department");
    await expectNode("gridcell", "Engineering");
    await show("table", "Virtualization");
    await expectNode("grid", "Virtualized table with 1000 rows");
    const hasPositions = await evaluate(
      cdp,
      `(() => {
        const grid = document.querySelector('[role="grid"][aria-rowcount="1001"][aria-colcount="3"]');
        const heading = grid?.querySelector('[role="row"][aria-rowindex="1"]');
        const first = grid?.querySelector('[role="row"][aria-rowindex="2"]');
        return heading?.querySelectorAll('[role="columnheader"]').length === 3
          && first?.querySelector('[role="rowheader"][aria-colindex="1"]')?.ariaLabel === 'Emma Smith'
          && first.querySelector('[role="gridcell"][aria-colindex="2"]')?.ariaLabel === 'Software Engineer'
          && first.querySelector('[role="gridcell"][aria-colindex="3"]')?.ariaLabel === 'emma.smith@acme.com';
      })()`,
    );
    if (!hasPositions) throw Error("Virtual table lost its collection size or cell positions");
    // Measure before sending any input. A wheel event also repaints the
    // table and would conceal a missing frame after the viewport changes.
    try {
      for (const [width, expected] of [
        [1024, 339],
        [360, 230],
        [1024, 339],
      ]) {
        await cdp.send("Emulation.setDeviceMetricsOverride", {
          width,
          height: 681,
          // Match the backing store scale selected when Chrome launched.
          deviceScaleFactor: viewport?.deviceScaleFactor ?? 1,
          mobile: false,
        });
        await settleShot(cdp);
        const actual = await evaluate(
          cdp,
          'document.querySelector("[role=columnheader]").getBoundingClientRect().width',
        );
        if (actual !== expected)
          throw Error(
            `Virtual table at ${width}px expected a ${expected}px first track, got ${actual}px`,
          );
      }
    } finally {
      if (viewport) {
        await cdp.send("Emulation.setDeviceMetricsOverride", { ...viewport, mobile: false });
      } else {
        await cdp.send("Emulation.clearDeviceMetricsOverride");
      }
      await settleShot(cdp);
    }
    await show("table", "Variable Row Heights");
    await expectNode("grid", "Users");
    await expectNode("rowheader", "Emma Smith, Signed up this week");
    const [measuredX, measuredY] = await evaluate(
      cdp,
      `(() => {
        const grid = document.querySelector('[role="grid"][aria-rowcount="1001"][aria-colcount="2"]');
        const rect = grid.getBoundingClientRect();
        return [rect.left + rect.width / 2, rect.top + rect.height / 2];
      })()`,
    );
    await wheel(cdp, measuredX, measuredY, 0, 100000);
    await expectNode("rowheader", "Benjamin Martinez, Signed up this week");
    await wheel(cdp, measuredX, measuredY, 0, -100000);
    await expectNode("rowheader", "Emma Smith, Signed up this week");
    await show("table", "Async Loading");
    await expectNode("grid", "Async loading table");
    const loadedRows = () =>
      evaluate(cdp, 'document.querySelectorAll("[role=grid] [role=rowheader]").length');
    if ((await loadedRows()) !== 6) throw Error("Async table must start with six rows");
    const [bodyX, bodyY] = await evaluate(
      cdp,
      `(() => {
        const rect = document.querySelector('[role=grid]').getBoundingClientRect();
        return [rect.left + rect.width / 2, rect.top + rect.height / 2];
      })()`,
    );
    for (const [count, last] of [
      [12, "Emma Johnson"],
      [18, "William Wilson"],
    ]) {
      await wheel(cdp, bodyX, bodyY, 0, 700);
      await expectNode("rowheader", last);
      await expectNode("rowheader", "Kate Moore");
      if ((await loadedRows()) !== count) throw Error(`Expected ${count} loaded table rows`);
    }
    await show("table", "Sorting");
    const sortState = () =>
      evaluate(
        cdp,
        `Array.from(document.querySelectorAll('[role="columnheader"]'),el=>el.getAttribute("aria-sort")).join(",")`,
      );
    if ((await sortState()) !== "ascending,none,none,none")
      throw Error("Sortable headers lost their initial directions");
    await evaluate(cdp, 'document.querySelector("[role=columnheader]").focus()');
    await expectNode("columnheader", "Name", { focused: true });
    await pressKey(cdp, "Enter", "Enter", 13);
    await nextFrames(cdp);
    if ((await sortState()) !== "descending,none,none,none")
      throw Error("Enter did not update the accessible sort direction");
    await pressKey(cdp, "ArrowDown", "ArrowDown", 40);
    await expectNode("row", "Sara Johnson", { focused: true });
    await pressKey(cdp, "PageUp", "PageUp", 33);
    await expectNode("columnheader", "Name", { focused: true });
    await show("table", "Selection");
    const member = "Select Kate Moore";
    const widths = () =>
      evaluate(
        cdp,
        `[...document.querySelectorAll('[role="columnheader"]')].map(el=>el.getBoundingClientRect().width)`,
      );
    await expectNode("checkbox", member, { checked: "false" });
    const before = await widths();
    for (const checked of ["true", "false"]) {
      await evaluate(
        cdp,
        `document.querySelector('[role="checkbox"][aria-label="${member}"]').click()`,
      );
      await expectNode("checkbox", member, { checked });
      await expectNode("checkbox", "Select All", {
        checked: checked === "true" ? "mixed" : "false",
      });
      if (JSON.stringify(await widths()) !== JSON.stringify(before))
        throw Error("Selecting a row changed the table column widths");
    }
    await show("disclosure");
    const disclosure = "Preview HeroUI Native";
    const expectTriggerFirst = async () => {
      const buttons = await evaluate(
        cdp,
        `[...document.querySelectorAll('[id^="control-"][role="button"]')].map(el=>el.ariaLabel)`,
      );
      if (buttons[0] !== disclosure || buttons[1] !== "Download on App Store") {
        throw Error("Disclosure trigger must precede the panel action");
      }
    };
    await expectNode("button", disclosure, { expanded: true });
    await expectTriggerFirst();
    await evaluate(cdp, 'document.querySelector("[role=button]").focus()');
    await expectNode("button", disclosure, { focused: true });
    await pressKey(cdp, "Enter", "Enter", 13);
    await expectNode("button", disclosure, { expanded: false, focused: true });
    await pressKey(cdp, "Enter", "Enter", 13);
    await expectNode("button", disclosure, { expanded: true, focused: true });
    await expectTriggerFirst();
    await show("skeleton", "Animation Types");
    for (const caption of ["Shimmer", "Pulse", "None"]) {
      await expectNode("StaticText", caption);
    }
    await show("progress-circle");
    await expectNode("progressbar", "Loading");
    for (const [section, expected] of [
      ["Usage", [60]],
      ["Sizes", [40, 60, 80]],
      ["Indeterminate", [null]],
    ]) {
      await show("progress-circle", section);
      const { nodes } = await cdp.send("Accessibility.getFullAXTree");
      const values = nodes
        .filter((n) => !n.ignored && n.role?.value === "progressbar" && n.name?.value === "Loading")
        .map((n) => n.value?.value ?? null);
      if (JSON.stringify(values) !== JSON.stringify(expected))
        throw Error(`ProgressCircle ${section} values ${JSON.stringify(values)}`);
    }
    await show("progress-circle", "Custom SVG Props");
    for (const label of ["Thin circle", "Default circle", "Thick circle"]) {
      await expectNode("progressbar", label);
    }
    const openTrigger = async (story, section, label) => {
      await show(story, section);
      await expectNode("button", label);
      await evaluate(cdp, 'document.querySelector("[role=button]").focus()');
      await expectNode("button", label, { focused: true });
      await pressKey(cdp, "Enter", "Enter", 13);
    };
    for (const [story, label, role, title] of [
      [
        "alert-dialog",
        "Delete Item Permanently remove this item",
        "alertdialog",
        "Delete this item?",
      ],
      ["modal", "Settings Manage your preferences", "dialog", "Settings"],
      ["popover", "User profile", "dialog", "Sarah Johnson"],
      ["dropdown", "Jane Doe", "menu", ""],
    ]) {
      await openTrigger(
        story,
        story === "popover" ? "Interactive Content" : "Custom Trigger",
        label,
      );
      await expectNode(role, title, { focused: true });
      await pressKey(cdp, "Escape", "Escape", 27);
      if (story === "alert-dialog") {
        // The tagged alert dialog disables keyboard dismissal by default.
        await settleShot(cdp);
        await expectNode(role, title, { focused: true });
        await evaluate(
          cdp,
          `document.querySelector('[role="button"][aria-label="Cancel"]').click()`,
        );
      }
      await expectNode("button", label, { focused: true });
    }
    await openTrigger("dropdown", "With Multiple Selection", "Columns");
    await expectNode("menuitemcheckbox", "Status", { disabled: true, checked: "false" });
    await expectNode("menuitemcheckbox", "Name", { checked: "false" });
    await pressKey(cdp, " ", "Space", 32);
    await expectNode("menuitemcheckbox", "Name", { checked: "true" });
    await pressKey(cdp, "Escape", "Escape", 27);
    await expectNode("button", "Columns", { focused: true });
    await openTrigger("dropdown", "With Single Selection", "Sort by");
    await expectNode("menuitemradio", "Date", { checked: "true" });
    await pressKey(cdp, "ArrowDown", "ArrowDown", 40);
    await pressKey(cdp, " ", "Space", 32);
    await expectNode("menuitemradio", "Size", { checked: "true" });
    await pressKey(cdp, "Enter", "Enter", 13);
    await expectNode("button", "Sort by", { focused: true });
    await show("search-field");
    await expectNode("searchbox", "Search");
    await evaluate(cdp, 'document.querySelector("[role=searchbox]").click()');
    await settleShot(cdp);
    // The typing probe revisits this same stateful preview. Clear twice to
    // check that the next edit starts empty and leave it empty for that probe.
    for (const text of ["Find me", "New"]) {
      await cdp.send("Input.insertText", { text });
      await expectNode("button", "Clear search");
      if ((await focusedValue(cdp)) !== text) throw Error("Stale search input");
      await evaluate(
        cdp,
        `document.querySelector('[role="button"][aria-label="Clear search"]').click()`,
      );
      await settleShot(cdp);
      if ((await focusedValue(cdp)) !== "")
        throw Error("Clear search must empty and refocus the field");
      const cleared = await cdp.send("Accessibility.getFullAXTree");
      if (cleared.nodes.some((n) => !n.ignored && n.name?.value === "Clear search")) {
        throw Error("Clear search remained accessible in an empty field");
      }
    }
    await show("label-messages", "Basic Validation");
    await evaluate(cdp, 'document.querySelector("[role=textbox]").click()');
    await expectNode("textbox", "Password", { focused: true });
    await cdp.send("Input.insertText", { text: "AxTest12" });
    await settleShot(cdp);
    const mirror = await evaluate(cdp, 'document.querySelector("textarea").value');
    if (mirror !== "•".repeat(8)) throw Error("password IME mirror was not masked");
    const { nodes } = await cdp.send("Accessibility.getFullAXTree");
    if (JSON.stringify(nodes).includes("AxTest12"))
      throw Error("plaintext in browser accessibility tree");
    if (nodes.some((node) => !node.ignored && node.role?.value === "listbox"))
      throw Error("stale Select popup");
    const detail = ctx.errors[mark]?.text ?? null;
    checks.push({ name, result: detail ? "fail" : "pass", detail });
  } catch (error) {
    checks.push({ name, result: "fail", detail: error.message });
  } finally {
    await cdp.send("Accessibility.disable");
  }
}

/** Type into each text field through insertText, Backspace and IME compose. */
async function runTextInput(cdp, checks, ctx, blank) {
  const modifier = process.platform === "darwin" ? 4 : 2; // Meta on macOS, Ctrl else
  const stories = [...TEXT_INPUT_STORIES, "number-field"];
  for (const slug of stories) {
    const name = `text-input:${slug}/Usage`;
    ctx.setStep(name);
    const mark = ctx.errors.length;
    try {
      await postGallery(cdp, {
        type: "herogpui:preview-section",
        story: slug,
        section: "Usage",
      });
      await settleSwitch(cdp, blank);
      // The preview stage centres every Usage field; the click lands on it.
      const [width, height] = await evaluate(cdp, "[innerWidth, innerHeight]");
      await clickAt(cdp, Math.round(width / 2), Math.round(height / 2));
      const focused = await settleShot(cdp);

      const isNumber = slug === "number-field";
      const expected = isNumber ? "42" : TEXT_INPUT_VALUE;
      const focusProbe = await evaluate(
        cdp,
        `(() => { const el = document.activeElement; return el ? el.tagName + ':' + (el.value ?? '') : 'none'; })()`,
      );
      if (isNumber) await chordSelectAll(cdp, modifier);
      await cdp.send("Input.insertText", { text: expected });
      const typed = await settleShot(cdp);
      let value = await focusedValue(cdp);
      let ok = value === expected && !typed.equals(focused);
      let detail = ok
        ? null
        : value === expected
          ? "the field did not paint the typed text"
          : `value was ${JSON.stringify(value)} (focused ${focusProbe})`;

      if (!isNumber) {
        // Two Backspace key events delete two code points ("d" then "l").
        for (let i = 0; i < 2; i++) await pressKey(cdp, "Backspace", "Backspace", 8);
        await settleShot(cdp);
        value = await focusedValue(cdp);
        if (value !== "Hello wör") {
          ok = false;
          detail = `after Backspace value was ${JSON.stringify(value)}`;
        }
        await cdp.send("Input.imeSetComposition", {
          text: "e",
          selectionStart: 1,
          selectionEnd: 1,
        });
        await sleep(300);
        await cdp.send("Input.insertText", { text: "é" });
        await settleShot(cdp);
        value = await focusedValue(cdp);
        if (value !== "Hello wöré") {
          ok = false;
          detail = `after an IME commit value was ${JSON.stringify(value)}`;
        }
        // Select-all through GPUI's own chord, then delete. The chord must
        // paint a selection (the frame changes) and Backspace must empty the
        // mirror — this exercises GPUI select-all, not a DOM selection.
        const beforeSelect = await settleShot(cdp);
        await chordSelectAll(cdp, modifier);
        const afterSelect = await settleShot(cdp);
        if (afterSelect.equals(beforeSelect)) {
          ok = false;
          detail = "select-all chord did not paint a selection";
        }
        await pressKey(cdp, "Backspace", "Backspace", 8);
        await settleShot(cdp);
        value = await focusedValue(cdp);
        if (value !== "") {
          ok = false;
          detail = `after select-all+Backspace value was ${JSON.stringify(value)}`;
        }
      }
      await clickAt(cdp, 8, 8);
      await settleShot(cdp);
      const stepError = ctx.failIfErrors(mark);
      checks.push({
        name,
        result: ok && !stepError ? "pass" : "fail",
        detail: stepError ?? detail,
      });
    } catch (error) {
      checks.push({ name, result: "fail", detail: error.message });
    }
  }
}

// The gallery shell has a 232px navigation rail. Keep the wheel inside
// the content pane even when the viewport is narrower than the old probe.
export function pageWheelPoint(width, height) {
  const contentLeft = Math.min(232, width - 1);
  return [Math.floor((width + contentLeft) / 2), Math.floor(height * 0.65)];
}

/**
 * Wheel delivery checks. `wheel:page-vertical` and `wheel:table-horizontal`
 * pass today; `wheel:scroll-shadow-horizontal` and `wheel:table-shift` are
 * real web bug candidates (native scrolls the same components) and are kept
 * as failing assertions, not allowlisted.
 */
async function runWheelScroll(cdp, checks, ctx, blank) {
  const cases = [
    // Plain horizontal wheel over Table "Narrow Width" — works.
    {
      name: "wheel:table-horizontal",
      story: "table",
      section: "Narrow Width",
      x: 160,
      deltaX: 100,
      deltaY: 0,
      modifiers: 0,
    },
    // Plain horizontal wheel over ScrollShadow "Horizontal" — real bug: the
    // frame does not change even though the component overflows horizontally.
    {
      name: "wheel:scroll-shadow-horizontal",
      story: "scroll-shadow",
      section: "Horizontal",
      deltaX: 100,
      deltaY: 0,
      modifiers: 0,
    },
    // Shift+wheel over Table "Narrow Width" — real bug: `shift_wheel_scroll_x`
    // exists for exactly this path but the frame does not change.
    {
      name: "wheel:scroll-shadow-shift",
      story: "scroll-shadow",
      section: "Horizontal",
      deltaX: 0,
      deltaY: 100,
      modifiers: 8,
    },
    {
      name: "wheel:table-shift",
      story: "table",
      section: "Narrow Width",
      x: 160,
      deltaX: 0,
      deltaY: 100,
      modifiers: 8,
    },
  ];
  for (const c of cases) {
    ctx.setStep(c.name);
    const mark = ctx.errors.length;
    try {
      await postGallery(cdp, {
        type: "herogpui:preview-section",
        story: c.story,
        section: c.section,
      });
      const before = await settleSwitch(cdp, blank);
      const [width, height] = await evaluate(cdp, "[innerWidth, innerHeight]");
      const x = c.x ?? Math.round(width / 2);
      const y = Math.round(height / 2);
      await mouseMove(cdp, x, y);
      // Three wheel events 100 ms apart total the 300 px the checks assert on.
      for (let i = 0; i < 3; i++) {
        await wheel(cdp, x, y, c.deltaX, c.deltaY, c.modifiers);
        await sleep(100);
      }
      const after = await settleShot(cdp);
      const changed = !before.equals(after);
      const stepError = ctx.failIfErrors(mark);
      checks.push({
        name: c.name,
        result: changed && !stepError ? "pass" : "fail",
        detail: stepError ?? (changed ? null : "wheel did not scroll"),
      });
    } catch (error) {
      checks.push({ name: c.name, result: "fail", detail: error.message });
    }
  }

  // Vertical wheel over the gallery shell scrolls the page. A single preview
  // example is too short to scroll, so this one loads the full `?story=button`
  // page (all of its sections) rather than preview-component mode.
  const name = "wheel:page-vertical";
  ctx.setStep(name);
  const mark = ctx.errors.length;
  try {
    const origin = await evaluate(cdp, "location.origin");
    await cdp.send("Page.navigate", { url: `${origin}/index.html?story=button` });
    await waitReady(cdp);
    const [x, y] = pageWheelPoint(...(await evaluate(cdp, "[innerWidth, innerHeight]")));
    await mouseMove(cdp, x, y);
    const before = await settleShot(cdp);
    for (let i = 0; i < 3; i++) {
      await wheel(cdp, x, y, 0, 100, 0);
      await sleep(100);
    }
    const after = await settleShot(cdp);
    const changed = !before.equals(after);
    const stepError = ctx.failIfErrors(mark);
    checks.push({
      name,
      result: changed && !stepError ? "pass" : "fail",
      detail: stepError ?? (changed ? null : "wheel did not scroll the page"),
    });
  } catch (error) {
    checks.push({ name, result: "fail", detail: error.message });
  }
}

function summarize(record) {
  let failedExamples = 0;
  for (const example of record.examples) {
    if (example.light === "fail" || example.dark === "fail") failedExamples++;
  }
  const failedChecks = record.checks.filter((check) => check.result === "fail").length;
  record.summary = {
    examples: record.examples.length,
    passed: record.examples.length - failedExamples,
    failed: failedExamples,
    checks_failed: failedChecks,
  };
  const failing = record.examples
    .filter((entry) => entry.light === "fail" || entry.dark === "fail")
    .map((entry) => entry.id);
  const failingChecks = record.checks
    .filter((check) => check.result === "fail")
    .map((check) => check.name);
  console.log(
    `wasm-smoke: ${record.summary.passed}/${record.summary.examples} examples passed, ` +
      `${failedChecks} check(s) failed`,
  );
  for (const id of failing) console.log(`  FAIL ${id}`);
  for (const name of failingChecks) console.log(`  FAIL ${name}`);
}

async function main() {
  let opts;
  try {
    opts = parseArgs(process.argv.slice(2));
  } catch (error) {
    console.error(error.message);
    console.error(
      "usage: gallery-smoke.mjs [--dir <dir>] [--chrome <path>] [--record <run.json>] [--shots <dir>] [--only <slug>[,<slug>...]] [--skip-dark | --all-dark] [--viewport WxH@DPR] [--metal] [--workers <n>]",
    );
    process.exitCode = 2;
    return;
  }
  let record;
  try {
    record = await run(opts);
  } catch (error) {
    console.error(`gallery-smoke: ${error.message}`);
    process.exitCode = error.exitCode ?? 1;
    return;
  }
  if (opts.record) {
    const path = resolve(opts.record);
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, `${JSON.stringify(record, null, 2)}\n`);
  }
  const failed = record.examples.some((entry) => entry.light === "fail" || entry.dark === "fail");
  process.exitCode = failed || record.checks.some((check) => check.result === "fail") ? 1 : 0;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  main().catch((error) => {
    console.error(error);
    process.exitCode = 1;
  });
}
