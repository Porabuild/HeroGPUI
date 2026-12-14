// Run from the checkout with Node 24. Refuse to blend stale and fresh images.
import { createHash } from "node:crypto";
import { mkdir, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { stop } from "esbuild";
import {
  evaluate,
  launchChrome,
  nextFrames,
  resolveChrome,
  screenshot,
  serveGallery,
} from "../../web/scripts/gallery-smoke.mjs";
import { compile } from "./build.mjs";

const [destination, size, ...groups] = process.argv.slice(2);
const supplemental = groups[0] === "--supplemental";
if (supplemental) groups.shift();
const match = /^(\d+)x(\d+)@([12])$/.exec(size);
if (!destination || !match || !+match[1] || !+match[2])
  throw Error(
    "usage: node .shots/reference/capture.mjs OUTPUT WIDTHxHEIGHT@DPR [--supplemental] [groups...]",
  );
const viewport = {
  width: +match[1],
  height: +match[2],
  deviceScaleFactor: +match[3],
  mobile: false,
};
const dir = resolve(destination);
await mkdir(dir);
const manifest = await compile(dir, groups.length ? groups : null, { supplemental });
await stop();
// Pin civil time for today() and now() without stopping the browser's frame clock.
manifest.utc = new Date(process.env.REFERENCE_UTC || "2026-12-13T12:00:00Z").toISOString();
const { server, port } = await serveGallery(join(dir, "site"));
const results = [];
const demos = Object.entries(manifest.demos).filter(([, demo]) => !demo.clientAlias);

async function worker(entries) {
  const { cdp, proc, profile } = await launchChrome(resolveChrome(), undefined, {
    viewport,
    metal: process.platform === "darwin",
  });
  const errors = [];
  try {
    cdp.on("Runtime.exceptionThrown", ({ exceptionDetails }) =>
      errors.push(exceptionDetails.exception?.description ?? exceptionDetails.text),
    );
    await cdp.send("Runtime.enable");
    await cdp.send("Page.enable");
    await cdp.send("Emulation.setDeviceMetricsOverride", viewport);
    await cdp.send("Emulation.setTimezoneOverride", { timezoneId: "UTC" });
    await cdp.send("Emulation.setLocaleOverride", { locale: "en_US" });
    await cdp.send("Emulation.setEmulatedMedia", {
      features: [{ name: "prefers-reduced-motion", value: "reduce" }],
    });
    await cdp.send("Page.addScriptToEvaluateOnNewDocument", {
      source: `{
        // An Avatar can remove its failed image from the DOM before the still.
        window.failedImages = [];
        window.blockedImages = 0;
        // A detached Image used to preload an avatar never bubbles an
        // error through the document. The policy also covers CSS images.
        document.addEventListener('securitypolicyviolation', event => {
          if (event.effectiveDirective === 'img-src') window.blockedImages++;
        });
        document.addEventListener('error', ({target}) => {
          if (target instanceof HTMLImageElement) window.failedImages.push(target.alt);
        }, true);
        const RealDate = Date;
        const time = ${Date.parse(manifest.utc)};
        window.Date = new Proxy(RealDate, {
          get: (target, key) => key === 'now' ? () => time : Reflect.get(target, key),
          apply: () => new RealDate(time).toString(),
          construct: (target, args, ctor) => Reflect.construct(target, args.length ? args : [time], ctor)
        });
      }`,
    });
    await cdp.send("Page.navigate", { url: "http://127.0.0.1:" + port + "/" });
    for (let i = 0; i < 200; i++) {
      if (await evaluate(cdp, "typeof window.showDemo === 'function'")) break;
      if (errors.length || i === 199)
        throw Error(errors[0] || "Reference renderer failed to start");
      await sleep(100);
    }
    for (const [id] of entries) {
      for (const theme of ["light", "dark"]) {
        const row = { id, theme };
        results.push(row);
        try {
          await evaluate(cdp, "window.failedImages.length = window.blockedImages = 0");
          await evaluate(
            cdp,
            "window.showDemo(" + JSON.stringify(id) + ", " + JSON.stringify(theme) + ")",
          );
          await nextFrames(cdp);
          // These tagged demos mount their text fallback after a 600ms timer.
          if (id === "avatar/fallback" || id === "dropdown/custom-trigger") {
            await sleep(700);
            await nextFrames(cdp);
          }
          // Reduced motion alone does not stop custom keyframes or transitions.
          // Keep the phase and the native timings in the still record.
          row.animations = await evaluate(
            cdp,
            `(()=>{
            return document.getAnimations().map(a=>{
              // Scroll timelines use percentages. Leave them at the actual scroll offset.
              if (a.timeline !== document.timeline) return {name:a.animationName || a.id, timeline:a.timeline?.constructor.name};
              const end=a.effect.getComputedTiming().endTime;
              const phase=Number.isFinite(end) ? end : 0;
              a.pause();
              a.currentTime=phase;
              return {name:a.animationName || a.transitionProperty || a.id,loop:!Number.isFinite(end),timeMs:phase};
            });
          })()`,
          );
          await nextFrames(cdp);
          const info = await evaluate(
            cdp,
            `(()=>{
            const stage=document.querySelector("#stage");
            const boxes=[...stage.children].map(el=>{
              const {x,y,width,height}=el.getBoundingClientRect();
              return {x,y,width,height};
            });
            const images=[...stage.querySelectorAll("img")].map(img=>({
              alt:img.alt, state:!img.complete?"pending":img.naturalWidth?"loaded":"failed"
            }));
            return {text:stage.innerText,boxes,images,failedImages:window.failedImages,blockedImages:window.blockedImages,
              background:getComputedStyle(document.body).backgroundColor,
              scrollWidth:stage.scrollWidth,scrollHeight:stage.scrollHeight};
          })()`,
          );
          if (!info.boxes.some((b) => b.width && b.height) && !info.text) throw Error("Empty demo");
          if (info.background === "rgba(0, 0, 0, 0)") throw Error("Missing theme");
          Object.assign(row, info);
          const first = await screenshot(cdp);
          await nextFrames(cdp);
          const png = await screenshot(cdp);
          if (errors.length) throw Error(errors.join("\n"));
          row.stable = png.equals(first);
          row.sha256 = createHash("sha256").update(png).digest("hex");
          await mkdir(join(dir, id.split("/")[0]), { recursive: true });
          await writeFile(join(dir, id + "-" + theme + ".png"), png);
        } catch (e) {
          row.error = [e.message, ...errors].join("\n");
          console.error(id, theme, row.error.slice(0, 160));
        } finally {
          errors.length = 0;
        }
      }
    }
  } finally {
    cdp.close();
    proc.kill();
    proc.stderr.destroy();
    await Promise.race([new Promise((resolve) => proc.once("exit", resolve)), sleep(3000)]);
    await rm(profile, { recursive: true, force: true, maxRetries: 3 }).catch(() => {});
  }
}

try {
  const workers = Math.min(2, demos.length);
  const jobs = await Promise.allSettled(
    Array.from({ length: workers }, (_, i) => worker(demos.filter((_, j) => j % workers === i))),
  );
  for (const job of jobs) if (job.status === "rejected") throw job.reason;
} finally {
  server.close();
  server.closeAllConnections();
  results.sort((a, b) => a.id.localeCompare(b.id) || a.theme.localeCompare(b.theme));
  await writeFile(
    join(dir, "manifest.json"),
    JSON.stringify({ ...manifest, viewport, results }, null, 2) + "\n",
  );
}
const failed = results.filter((row) => row.error).length;
console.log({
  frames: results.length,
  failed,
  unstable: results.filter((r) => r.stable === false).length,
});
if (failed || results.some((r) => !r.stable) || results.length !== 2 * demos.length)
  process.exitCode = 1;
