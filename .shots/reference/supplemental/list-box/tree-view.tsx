import React from "react";
import { ChevronRight } from "lucide-react";
// The native TreeView has no tagged HeroUI demo. Use the pinned React Aria tree.
import { Tree, TreeItem, TreeItemContent, Collection } from "react-aria-components";
type Node = { name: string; id: string; children?: Node[] };
function item(node: Node): React.ReactElement {
  return (
    <TreeItem
      id={node.id}
      key={node.id}
      textValue={node.name}
      className="list-box-item h-8 data-[disabled]:opacity-50"
    >
      <TreeItemContent>
        {({ level, isExpanded }) => (
          <div className="flex items-center text-sm" style={{ paddingLeft: (level - 1) * 16 }}>
            {node.children ? (
              <Button
                slot="chevron"
                aria-label="Expand or collapse"
                isIconOnly
                variant="ghost"
                className="size-5 min-w-5"
              >
                <ChevronRight size={14} className={isExpanded ? "rotate-90" : ""} />
              </Button>
            ) : (
              <span className="size-5" />
            )}
            {node.name}
          </div>
        )}
      </TreeItemContent>
      {node.children && <Collection items={node.children}>{item}</Collection>}
    </TreeItem>
  );
}
import { Button } from "@heroui/react";
export default function Reference() {
  const nodes: Node[] = [
    {
      id: "src",
      name: "src",
      children: [
        {
          id: "components",
          name: "components",
          children: [
            { id: "button", name: "button.rs" },
            { id: "tree-view", name: "tree_view.rs" },
          ],
        },
        { id: "lib", name: "lib.rs" },
      ],
    },
    { id: "docs", name: "docs", children: [{ id: "guide", name: "guide.md" }] },
    { id: "secrets", name: "secrets" },
    { id: "readme", name: "README.md" },
  ];
  const [selected, setSelected] = React.useState("nothing");
  return (
    <div className="flex flex-col items-start gap-3">
      <Tree
        aria-label="Files"
        className="list-box w-[280px] max-h-[260px] overflow-y-auto p-1"
        selectionMode="single"
        defaultExpandedKeys={["src"]}
        disabledKeys={["secrets"]}
        onSelectionChange={(keys) =>
          setSelected(keys === "all" ? "all" : [...keys].join(", ") || "nothing")
        }
        items={nodes}
      >
        {item}
      </Tree>
      <p className="max-w-[720px] text-[14.5px] leading-6">Selected: {selected}</p>
    </div>
  );
}
