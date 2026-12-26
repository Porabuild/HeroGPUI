import type { Metadata } from "next";
import { GUIDES, guideSource } from "@/app/docs/ai/_components/guides";
import Link from "next/link";
import { PageHeader } from "@/components/ui/page-header";
import { C, H2, Md, P, Td, Th } from "@/app/docs/ai/_components/docs";
import { pageMetadata } from "@/lib/seo";

export const metadata: Metadata = pageMetadata({
  path: "/docs/ai/task-guides",
  title: "Task guides",
  description:
    "When to load each agent guide in docs/agents and how to verify the changes you make.",
});

/** The change-to-verification table under "Verification by change type". */
function verificationRows(source: string): Array<[string, string, string]> {
  const lines = source.split(/\r?\n/);
  const start = lines.findIndex((line) => line.startsWith("## Verification by change type"));
  const rows: Array<[string, string, string]> = [];
  for (const line of lines.slice(start + 1)) {
    if (line.startsWith("## ")) break;
    const match = /^\|(.+)\|$/.exec(line.trim());
    if (!match) continue;
    const cells = match[1].split("|").map((cell) => cell.trim());
    if (cells.length !== 3 || cells[0] === "Change" || cells[0].startsWith("---")) continue;
    rows.push([cells[0], cells[1], cells[2]]);
  }
  return rows;
}

const VERIFICATION_ROWS = verificationRows(guideSource("workflow.md"));
if (!VERIFICATION_ROWS.length) throw new Error("Missing workflow verification matrix");

export default function TaskGuidesPage() {
  return (
    <>
      <PageHeader
        title="Task guides"
        description="Choose the guides that apply to your task and check the verification steps for each change."
      />

      <P>
        The root <C>AGENTS.md</C> names the rules every task shares. The guides hold the detail that
        only some tasks need, so each task reads the root file plus the guide for its kind of work.
        Scoped <C>AGENTS.md</C> files under <C>.shots/</C>, <C>crates/herogpui-components/</C>,{" "}
        <C>gallery/</C>, and <C>web/</C> add local rules.
      </P>

      <H2 id="the-four-guides">Guides by task</H2>
      <div className="mt-6 overflow-x-auto">
        <table className="w-full border-collapse text-sm leading-6">
          <thead>
            <tr>
              <Th>Guide</Th>
              <Th>File</Th>
              <Th>When to load</Th>
              <Th>Owns</Th>
            </tr>
          </thead>
          <tbody>
            {GUIDES.map((guide) => (
              <tr key={guide.file}>
                <Td className="whitespace-nowrap font-medium text-foreground">{guide.name}</Td>
                <Td className="whitespace-nowrap">
                  <C>docs/agents/{guide.file}</C>
                </Td>
                <Td className="text-muted">
                  <Md text={guide.when} />
                </Td>
                <Td className="text-muted">
                  <Md text={guide.owns} />
                </Td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <H2 id="verification-matches-the-change">Verification matches the change</H2>
      <P>
        The workflow guide maps each change type to the command to iterate with and the gate
        required before broad handoff:
      </P>
      <div className="mt-6 overflow-x-auto">
        <table className="w-full border-collapse text-sm leading-6">
          <thead>
            <tr>
              <Th>Change</Th>
              <Th>Iterate with</Th>
              <Th>Before broad handoff</Th>
            </tr>
          </thead>
          <tbody>
            {VERIFICATION_ROWS.map(([change, iterate, gate]) => (
              <tr key={change}>
                <Td className="whitespace-nowrap font-medium text-foreground">{change}</Td>
                <Td className="text-muted">
                  <Md text={iterate} />
                </Td>
                <Td className="text-muted">
                  <Md text={gate} />
                </Td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>
        Normal tests run once. Do not claim the full gate passed after a focused test, and finish
        with evidence: report which checks ran, which did not, and why. A screenshot proves pixels,
        a headless behavior test proves the exercised event path, and an audit proves only its
        mapped surface.
      </P>
      <P>
        <Link href="/docs/ai/llms-txt">llms.txt</Link> carries the component API reference and
        supplements these guides. How the layers fit together is described on the{" "}
        <Link href="/docs/ai/agents-md">repository guide</Link> page.
      </P>
    </>
  );
}
