import React from "react";

import { Label, Tag, TagGroup } from "@heroui/react";
export default function Reference() {
  return (
    <TagGroup>
      <Label>Skills</Label>
      <TagGroup.List>
        {["Design", "Engineering", "Product", "Research"].map((name) => (
          <Tag key={name} id={name.toLowerCase()} className="rounded-[2px]">
            {name}
          </Tag>
        ))}
      </TagGroup.List>
    </TagGroup>
  );
}
