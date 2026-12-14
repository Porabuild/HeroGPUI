import type { Selection } from "@heroui/react";
import React from "react";
import { Tag, TagGroup } from "@heroui/react";
export default function Reference() {
  const [keys, setKeys] = React.useState<Selection>(new Set());
  return (
    <TagGroup
      aria-label="Team"
      selectionMode="multiple"
      selectedKeys={keys}
      onSelectionChange={setKeys}
    >
      <TagGroup.List>
        {["Design", "Engineering", "Product", "Research"].map((name) => (
          <Tag id={name.toLowerCase()} key={name}>
            {name}
          </Tag>
        ))}
      </TagGroup.List>
    </TagGroup>
  );
}
