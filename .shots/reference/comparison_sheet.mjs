// Present raw gallery PNGs with visible labels. This never changes the inputs
// or supplies images to the pixel comparator. See docs/parity/fixtures.md.
import { readFile, rm, writeFile } from "node:fs/promises";
import { setTimeout as sleep } from "node:timers/promises";
import {
  evaluate, launchChrome, nextFrames, resolveChrome, screenshot,
} from "../../web/scripts/gallery-smoke.mjs";

const [title, details, crop, output, ...paths] = process.argv.slice(2);
if (!title || !details || paths.length !== 5 || !output.endsWith(".png"))
  throw Error("Expected title, details, x,y,width,height, output.png, reference, Mac before/after, WASM before/after");
const [x, y, width, height] = crop.split(",").map(Number);
if (!/^\d+,\d+,\d+,\d+$/.test(crop) || width < 1 || height < 1)
  throw Error("Use a positive crop size and nonnegative physical pixel coordinates");
const sources = await Promise.all(paths.map(async (path) => {
  const data = await readFile(path);
  if (data.subarray(0, 8).toString("hex") !== "89504e470d0a1a0a")
    throw Error(`Expected PNG input at ${path}`);
  return { width: data.readUInt32BE(16), height: data.readUInt32BE(20), png: data.toString("base64") };
}));
const [ref] = sources;
if (sources.some((s) => s.width !== ref.width || s.height !== ref.height))
  throw Error("Screenshots must have identical dimensions");
if (x + width > ref.width || y + height > ref.height)
  throw Error("Crop extends outside a screenshot");

const column = Math.max(width, 580);
const viewport = { width: column * 3 + 80, height: 144 + 2 * (height + 78), deviceScaleFactor: 1, mobile: false };
const { cdp, proc, profile } = await launchChrome(resolveChrome(), undefined, { viewport });
try {
  await cdp.send("Emulation.setDeviceMetricsOverride", viewport);
  const html = `<style>
    * {box-sizing:border-box}
    body {margin:0;background:#101624;color:white;font:26px system-ui;padding:24px}
    header,figcaption {display:flex;align-items:center;justify-content:space-between}
    header {height:80px;font-size:38px;white-space:nowrap;gap:24px}
    small {font-size:25px;color:#b9c3d5}
    main {display:grid;grid-template-columns:repeat(3,1fr);gap:16px}
    figure {margin:0;background:#202a3c}
    figcaption {height:78px;padding:0 24px;font-weight:600;font-size:27px}
    b {color:#b2cdff}
    figure:nth-child(3n+2) b {color:#ffd395}
    figure:nth-child(3n) b {color:#7de0ba}
    section {margin:auto;height:${height}px;width:${width}px;overflow:hidden}
    img {display:block;position:relative;left:-${x}px;top:-${y}px}
  </style><header><strong></strong><small></small></header><main>`;
  const panels = [0, 1, 2, 0, 3, 4].map((i) => {
    const brand = i ? "HeroGPUI · " + (i < 3 ? "macOS" : "Web (WASM)") : "HeroUI v3.2.7";
    const label = i ? (i % 2 ? "Before" : "After") : "Reference";
    return `<figure><figcaption>${brand}<b>${label}</b></figcaption>
      <section><img src="data:image/png;base64,${sources[i].png}"></section></figure>`;
  });
  await evaluate(cdp, `document.body.innerHTML=${JSON.stringify(html + panels.join("") + "</main>")};
    document.querySelector("strong").textContent=${JSON.stringify(title)};
    document.querySelector("small").textContent=${JSON.stringify(details)};
    Promise.all(Array.from(document.images, img => img.decode())).then(() => true)`);
  await nextFrames(cdp);
  if (await evaluate(cdp, "document.body.scrollWidth > innerWidth || document.body.scrollHeight > innerHeight"))
    throw Error("Comparison labels do not fit. Shorten the title or details.");
  await writeFile(output, await screenshot(cdp), { flag: "wx" });
} finally {
  cdp.close();
  const closed = new Promise((resolve) => proc.once("exit", resolve));
  proc.kill();
  await Promise.race([closed, sleep(3000, undefined, { ref: false })]);
  await rm(profile, { recursive: true, force: true, maxRetries: 3 });
}
