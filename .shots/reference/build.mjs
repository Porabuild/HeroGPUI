// Offline compilation. Keep local compositions out of the pinned reference bundle.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { build } from "esbuild";

const root = resolve(import.meta.dirname, "../..");
const web = join(root, "web");
const modules = join(web, "node_modules");
const webRequire = createRequire(join(web, "package.json"));
const postcss = createRequire(webRequire.resolve("@tailwindcss/postcss"))("postcss");
const digest = (path) => createHash("sha256").update(readFileSync(path)).digest("hex");

export async function compile(dir, groups, { supplemental = false } = {}) {
  // Resolve Stately from React Aria Components. The demo-only async list
  // adapter has a loose transitive range, which can install a different copy.
  const aria = createRequire(webRequire.resolve("react-aria-components"));
  const pins = {
    "@heroui/react": "3.2.7",
    "@heroui/styles": "3.2.7",
    "react-aria": "3.53.1",
    "react-aria-components": "1.22.1",
    "react-stately": "3.51.0",
  };
  const stately = dirname(aria.resolve("react-stately/package.json"));
  for (const [name, version] of Object.entries(pins)) {
    const dir = name === "react-stately" ? stately : join(modules, name);
    if (JSON.parse(readFileSync(join(dir, "package.json"))).version !== version)
      throw Error("Unexpected version of " + name);
  }
  const args = [join(import.meta.dirname, "sources.py")];
  if (supplemental) args.push("--supplemental");
  const all = JSON.parse(
    execFileSync(process.env.PYTHON || "python3", args, {
      maxBuffer: 32 << 20,
    }),
  );
  const entries = Object.entries(all);
  if (groups)
    for (const group of groups) {
      if (!entries.some(([id]) => id === group || id.startsWith(group + "/")))
        throw Error("Unknown demo group " + group);
    }
  const out = join(dir, "site");
  const src = join(dir, "demos");
  mkdirSync(out);
  mkdirSync(src);
  const manifest = {
    corpus: supplemental ? "supplemental" : "tagged",
    version: "3.2.7",
    pins,
    lock: digest(join(web, "pnpm-lock.yaml")),
    tools: digest(join(import.meta.dirname, "package-lock.json")),
    demos: {},
  };
  const imports = [],
    registry = [];
  for (const [id, { source, ...record }] of entries) {
    if (groups && !groups.includes(id.split("/")[0]) && !groups.includes(id)) continue;
    manifest.demos[id] = record;
    if (record.clientAlias) continue;
    const index = imports.length;
    writeFileSync(join(src, index + ".tsx"), source);
    imports.push(`import * as d${index} from "./${index}.tsx";`);
    registry.push(`"${id}": d${index}`);
  }

  // safe center preserves the top of specimens taller than the viewport.
  const scan = relative(web, src).split("\\").join("/");
  let css = `@import "tailwindcss" source(none);
    @import "@heroui/styles";
    @source "${scan}";
    html,body{margin:0;background:var(--background);color:var(--foreground);font-family:Inter,sans-serif}
    #stage{height:100vh;display:flex;flex-direction:column;align-items:safe center;justify-content:safe center;overflow:auto}`;
  for (const [face, weight] of Object.entries({
    Regular: 400,
    Medium: 500,
    Semibold: 600,
    Bold: 700,
  })) {
    const name = "Inter-" + face + ".ttf";
    copyFileSync(join(root, "gallery/assets/fonts", name), join(out, name));
    css += `@font-face{font-family:Inter;src:url("${name}");font-weight:${weight}}`;
  }
  const styles = await postcss([
    webRequire("@tailwindcss/postcss")({ base: web, optimize: true }),
  ]).process(css, { from: join(web, "references.css") });
  writeFileSync(join(out, "style.css"), styles.css);
  const icons = ["gravity-ui", "tabler", "ion", "mdi", "devicon"].map(
    (name) => `addCollection(require("@iconify-json/${name}/icons.json"));`,
  );
  const contents = `${imports.join("\n")}
    import {createRoot as create} from 'react-dom/client';
    import {flushSync} from 'react-dom';
    import {addCollection} from '@iconify/react';
    ${icons.join("\n")}
    const demos = {${registry.join(",")}};
    const stage = document.querySelector('#stage');
    let root;
    window.showDemo = async (id, theme) => {
      root?.unmount();
      document.documentElement.className = theme;
      document.documentElement.dataset.theme = theme;
      const components = Object.values(demos[id]).filter(x => typeof x === 'function');
      if (components.length !== 1) throw Error('Ambiguous demo ' + id);
      const [Demo] = components;
      root = create(stage);
      flushSync(() => root.render(<Demo/>));
      stage.scrollTo(0, 0);
      await document.fonts.ready;
    };`;
  await build({
    stdin: { contents, loader: "tsx", resolveDir: src },
    outfile: join(out, "app.js"),
    bundle: true,
    jsx: "automatic",
    minify: true,
    define: { "process.env.NODE_ENV": '"production"', "process.env": "{}" },
    nodePaths: [modules, join(import.meta.dirname, "node_modules")],
    alias: {
      "react-stately": stately,
      react: join(modules, "react"),
      "react-dom": join(modules, "react-dom"),
    },
  });
  writeFileSync(
    join(out, "index.html"),
    `<!doctype html><html lang="en"><meta charset="utf-8">
    <meta http-equiv="Content-Security-Policy" content="default-src 'self'; style-src 'self' 'unsafe-inline'; img-src data: blob: 'self'; connect-src 'none'">
    <link rel="stylesheet" href="style.css"><body><div id="stage"></div><script src="app.js"></script></body></html>`,
  );
  return manifest;
}
