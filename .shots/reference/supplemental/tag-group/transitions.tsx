import React from "react";

import { Label, Tag, TagGroup } from "@heroui/react";
export default function Reference() {
  return (
    <TagGroup selectionMode="single" defaultSelectedKeys={["design"]}>
      <Label>Hover or select a skill</Label>
      <TagGroup.List>
        {["Design", "Engineering", "Product", "Research"].map((name) => (
          <Tag key={name} id={name.toLowerCase()} className="">
            {name}
          </Tag>
        ))}
      </TagGroup.List>
    </TagGroup>
  );
}
