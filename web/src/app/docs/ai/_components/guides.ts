import { readFileSync, readdirSync } from "node:fs";
import path from "node:path";

const root = path.resolve(process.cwd(), "..");
const directory = path.join(root, "docs", "agents");
export const ROOT_AGENTS_MD = readFileSync(path.join(root, "AGENTS.md"), "utf8");

export function guideSource(file: string): string {
  return readFileSync(path.join(directory, file), "utf8");
}

// Both AI pages use the root guide's order and summaries. Reject dropped or
// duplicated rows, including a new guide that has no entry in AGENTS.md.
const section = ROOT_AGENTS_MD.split(/^## Task guides\s*$/m)[1]?.split(/^## /m)[0] ?? "";
const files = new Set(readdirSync(directory).filter((file) => file.endsWith(".md")));
const entries = /^- \[(.+?)\]\(docs\/agents\/([\w-]+\.md)\) — (.+(?:\r?\n  .+)*)/gm;

export const GUIDES = Array.from(section.matchAll(entries), ([, name, file, summary]) => {
  if (!files.delete(file)) throw new Error(`Unknown or duplicate guide: ${file}`);
  const source = guideSource(file).replace(/\s+/g, " ");
  const when = source.match(/Read this guide .*?\.(?= |$)/)?.[0];
  if (!when) throw new Error(`Missing guide introduction: ${file}`);
  return { name, file, when, owns: summary.replace(/\s+/g, " ") };
});

if (!GUIDES.length || files.size) {
  throw new Error(`Incomplete AGENTS.md task guide list: ${[...files].join(", ")}`);
}
