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
import { Button, Virtualizer, ListLayout } from "@heroui/react";
export default function Reference() {
  const nodes: Node[] = Array.from({ length: 50 }, (_, group) => ({
    id: "group-" + group,
    name: "Folder " + group,
    children: Array.from({ length: 40 }, (_, index) => ({
      id: "file-" + group + "-" + index,
      name: "file-" + index + ".rs",
    })),
  }));
  return (
    <Virtualizer layout={ListLayout} layoutOptions={{ rowHeight: 32 }}>
      <Tree
        aria-label="Files"
        className="list-box w-[280px] max-h-[260px] overflow-y-auto p-1"
        selectionMode="multiple"
        defaultExpandedKeys={nodes.map((node) => node.id)}
        items={nodes}
      >
        {item}
      </Tree>
    </Virtualizer>
  );
}
