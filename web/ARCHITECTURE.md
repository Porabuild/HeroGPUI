# HeroGPUI website — architecture contract

Every agent working in `web/` follows this document. It is the shared contract:
directory ownership, data shapes, and the verified toolchain recipe. Update it
when the website structure or contracts change.

## What this site is

Public documentation and marketing site for **HeroGPUI**, a native Rust/GPUI
port of **HeroUI v3.2.7**. Modelled on <https://heroui.com> (structure, docs
experience) and <https://longbridge.github.io/gpui-component/> (a Rust UI
library presenting itself on the web).

Deployed to Vercel under the Porabuild team and mounted at
`https://porabuild.com/herogpui` via a Next.js multi-zone rewrite, so every
route lives under `basePath: "/herogpui"`.

## How components are shown (the central design decision)

Each component page embeds HeroGPUI itself, compiled to WebAssembly and
running live — one iframe per page, not per example (`GalleryFrame` in
`src/components/preview/gallery-frame.tsx`, artifact in `public/gallery/`).
The frame boots lazily when it nears the viewport, so the multi-megabyte
module is never fetched on page load, and the browser caches it immutably
across navigations (`?v=<artifact hash>`, headers in `next.config.ts`). The
landing page boots its instance only when the reader asks for it. Page order
follows `web/AGENTS.md`:

1. **Header** — the component title, description, and Rust import line.
2. **Usage** — one live WASM instance, then every example rendered
   statically as its own anchored `h3` (`#rust-<example>`) with its
   description and compiled Rust code. "Show live", or opening a
   `#rust-<example>` link, points the one instance at that example over the
   `herogpui:preview-section` message bridge. The `story` query parameter
   selects the component and `section` its first example. Preview mode
   constructs only the requested example and omits the gallery shell.
3. **Anatomy** — compact required-parts list.
4. **Customization** — the styling table.
5. **Reference** — API tables (props, parts and slots, then states) when the
   extracted reference data exists.
6. **Related components** — siblings in the same catalog category.

Never substitute a checked-in screenshot for the live frame, and never embed
the full gallery shell on a component page. `public/gallery/herogpui_web*`
is not committed: the build installs CI's artifact for the checkout
(`scripts/gallery-artifact.mjs`, `DEPLOYMENT.md` section 6). After a Rust
change, regenerate `src/data/wasm-sections.json` and
`src/data/wasm-parity.json` from the native gallery source
(`gallery/src/pages/components/`) with `pnpm run wasm:manifest`.

## Verified toolchain recipe (do not re-derive)

- Next.js **16.4.5** (App Router, Turbopack), React **19.3.1**,
  `@heroui/react` **3.2.7**, Tailwind CSS **4.3.3**, TypeScript 7.
- Package manager is **pnpm** (`pnpm install`, `pnpm run build`). Never npm.
- `src/app/globals.css` must keep these lines. `@heroui/styles` already
  imports `tailwindcss` and `tw-animate-css`; do not import `tailwindcss`
  again. The `@source` lines are required because Tailwind 4 does not scan
  `node_modules` by default, and pnpm nests real packages under `.pnpm/`:

  ```css
  @import "@heroui/styles";
  @source "../../node_modules/.pnpm/@heroui+react@*/node_modules/@heroui/react/dist";
  @source "../../node_modules/.pnpm/@heroui+styles@*/node_modules/@heroui/styles/dist";
  ```

- Lint/format is **oxlint** and **oxfmt** (`pnpm run check`), matching the
  Porabuild website. There is no ESLint.
- Next.js 16 ships its own docs at `node_modules/next/dist/docs/`. Read them
  before using an API you are unsure about; your training data predates this
  release.

## HeroUI v3 is compound-only — read the types before using the package

v3 bears no resemblance to v2. Every component is a compound namespace, and
guessing the shape will produce code that type-checks against nothing. For
example a switch is **not** `<Switch>Label</Switch>`:

```tsx
<Switch>
  <Switch.Control><Switch.Thumb /></Switch.Control>
  <Label>Wi-Fi</Label>
</Switch>
```

Before writing any usage of a component, read its real typings:

```
node_modules/.pnpm/@heroui+react@3.2.7_*/node_modules/@heroui/react/dist/components/<name>/*.d.ts
```

v3 also removed v2's `color`/`variant` matrix. Colors are
`default | accent | success | warning | danger` — there is no `primary` or
`secondary` color. Button variants are
`primary | secondary | tertiary | outline | ghost | danger | dangerSoft`.

## Directory ownership

Each agent writes **only** inside its own paths. Never edit another agent's
files, `package.json`, `pnpm-lock.yaml`, or this file.

| Owner | Paths |
|---|---|
| Data pipeline | `scripts/**`, `src/data/**`, `public/shots/**` |
| Shell & design system | `src/app/layout.tsx`, `src/app/globals.css`, `src/components/site/**`, `src/components/ui/**`, `src/lib/**`, `next.config.ts` |
| Landing | `src/app/page.tsx`, `src/components/landing/**` |
| Getting started | `src/app/docs/getting-started/**` |
| AI docs | `src/app/docs/ai/**`, `src/app/llms.txt/**` |
| Components index | `src/app/docs/components/page.tsx` |
| Component detail | `src/app/docs/components/[slug]/**`, `src/components/preview/**` |
| Releases | `src/app/docs/releases/**` |

## Routes

```
/                                  landing / presentation
/docs                              → redirect to /docs/getting-started
/docs/getting-started              introduction
/docs/getting-started/installation quick start
/docs/getting-started/quick-start  hello world walkthrough
/docs/getting-started/theming      themes, roles, ThemeBuilder
/docs/getting-started/dark-mode    appearance & toggling
/docs/getting-started/customization ComponentThemes, recipes & ThemeDocument
/docs/getting-started/styling      sx & extend helpers
/docs/getting-started/composition  slots, triggers & controlled state
/docs/getting-started/design-principles design-system conventions
/docs/getting-started/animation    HeroGPUI motion primitives
/docs/getting-started/state        controlled vs uncontrolled state
/docs/getting-started/keyboard     focus & keyboard navigation
/docs/getting-started/icons        embedded Chrome & Lucide icons
/docs/getting-started/gallery      running & configuring the gallery app
/docs/extensions                   desktop-only extensions (from llms.txt)
/docs/ai/llms-txt                  what llms.txt is, and ours
/docs/ai/agent-skills              the skills this repo ships
/docs/ai/agents-md                 AGENTS.md / CLAUDE.md guidance
/docs/ai/task-guides               docs/agents/ workflow guides
/docs/components                   all components, grouped by category
/docs/components/[slug]            one component
/docs/migration                    upgrade guides index
/docs/migration/[version]          per-minor upgrade guide (docs/migration-*.md)
/docs/releases                     release notes (src/data/releases.json from CHANGELOG.md)
/fixtures                          dev-only parity fixture runner (not linked)
/llms.txt                          route handler serving the repo's llms.txt
```

## Data contract

The data pipeline generates these files. Every other agent **reads** them and
must not hand-maintain the same information.

### `src/data/catalog.json`

`version` is `[workspace.package].version` from `Cargo.toml` and
`gpuiVersion` the `gpui` version in `Cargo.lock`; the navbar, install
snippets and GPUI mentions read them from here (`SITE` in `src/lib/nav.ts`).
`extract-catalog.mjs --check` also verifies `web/package.json`'s version.

```jsonc
{
  "version": "0.15.5",
  "gpuiVersion": "0.3.0",
  "categories": [
    { "name": "Buttons", "slug": "buttons",
      "components": ["button", "button-group", "close-button", "toggle-button"] }
  ],
  "components": {
    "button": {
      "slug": "button",
      "title": "Button",
      "description": "A pressable button with variants and states.",
      "category": "Buttons",
      "importLine": "use herogpui::prelude::{Button, Size, Variant};",
      "tile": "/shots/button-tile-v3.png",
      "tileDark": "/shots/button-tile-dark-v3.png",
      "demos": [],
      "hasReference": true
    }
  }
}
```

`tile`, `tileDark` and `hasReference` may be `null` / `false`. `demos` is kept
as an empty compatibility field. Consumers must handle all three.

### `src/data/reference.json`

Extracted from `../gallery/src/pages/reference_metadata/`. Keyed by component
slug:

```jsonc
{
  "button": {
    "page": "Button",
    "importLine": "...",
    "version": "3.2.7",
    "docsSource": "https://github.com/heroui-inc/heroui/blob/v3.2.7/...",
    "apiSource": "...",
    "styleSource": "...",
    "requiredParts": ["Button", "Button.Label"],
    "api":   [{ "owner": "Button", "prop": "variant", "type": "...", "default": "...",
                "description": "...", "rustOwner": "Button", "rust": "variant(Variant)",
                "status": "implemented" }],
    "parts": [{ "name": "...", "slot": "...", "description": "...",
                "rustOwner": "...", "status": "implemented" }],
    "states":  [{ "state": "...", "selector": "...", "description": "...",
                  "rust": "...", "status": "implemented" }],
    "styling": [{ "token": "...", "description": "...", "rust": "...",
                  "status": "implemented" }]
  }
}
```

`status` is one of `"implemented" | "partial" | "unavailable"`. Render
`unavailable` as "Not ported" — it is a deliberate omission with a documented
reason, not a bug, and the site must not present it as a failure. Component
pages mark `partial` rows with a "Partial" chip and list `unavailable` rows in
a collapsed "not ported" table under each API table, with the reason.

### `src/data/rust-examples.json`

Rust snippets per component, extracted from `../gallery/src/pages/components/`:

```jsonc
{ "button": [ {
  "heading": "Variants", "description": "...",
  "imports": "use herogpui::prelude::{Button, Variant};\nuse herogpui::gpui::prelude::*;",
  "context": "app",            // "app" | "view" | "statements"
  "code": "gpui::div()\n    .flex()\n    ...",
  "helpers": "fn language_items() -> ... { ... }"   // optional
} ] }
```

`code` is public-API Rust only: gallery wrappers are removed, layout helpers
expanded, gallery paths rewritten, and the page `let`s it reads lifted above
it. `helpers` holds the verbatim definitions of gallery helper functions it
calls. `context` says where it runs: `app` is an element expression with
`window` and `cx: &mut App` in scope; `view` reads view state through `self`
inside a `Render` impl (`cx: &mut Context<Self>`); `statements` is setup code.
`gallery/build.rs` compiles every entry in exactly that context under
`cargo test -p herogpui-gallery`.

### `src/data/releases.json`

Generated from `CHANGELOG.md` by `scripts/extract-releases.mjs`: one entry
per dated `## [X.Y.Z] - YYYY-MM-DD` section, newest first. No network.

### `src/data/wasm-sections.json` and `src/data/wasm-parity.json`

The live selector's contract with the artifact. `wasm-sections.json` maps
each catalog slug to the example headings compiled into
`public/gallery/herogpui_web_bg.wasm`; component pages only offer those.
`wasm-parity.json` records `inputsSha256` over every wasm build input — the
key CI publishes the artifact under and the build downloads it by — and every
example body's hash. The artifact's own hash (the embed's `?v=` cache key)
comes from `public/gallery/build-info.json`, which the build writes when it
installs the artifact. Both JSON files are regenerated with
`pnpm run wasm:manifest`; `extract-wasm-sections.mjs --check` (part of
`extract:check`) fails when either is stale. Do not hand-edit them.

## Attribution

**HeroUI v3.2.7 is Apache-2.0**, Copyright 2025 NextUI Inc. Verify this against
`https://raw.githubusercontent.com/heroui-inc/heroui/v3.2.7/LICENSE` rather
than the `@heroui/react` npm manifest, whose `license` field says "MIT" while
the tarball ships the Apache-2.0 text. The repository's root
`NOTICE` already states Apache-2.0; match its wording.

HeroGPUI itself is Apache-2.0 and derives from HeroUI, Copyright 2025 NextUI
Inc., also Apache-2.0. The site footer credits HeroUI and links to
<https://heroui.com>; `web/NOTICE` carries the derivation attribution.

## Quality bar

- Server Components by default. `"use client"` only where interactivity
  demands it — copy controls, theme toggle, and nav state.
- No `any`. `pnpm run check` must pass (typecheck + oxlint + oxfmt).
- Dark mode is a real toggle, class-based, persisted, with no flash on load.
- Accessible: real landmarks, focus-visible rings, keyboard-operable nav.
- Every claim about HeroGPUI must be traceable to the repo (`llms.txt`,
  `README.md`, the audits). Do not invent benchmarks, stars, or adoption
  numbers.
