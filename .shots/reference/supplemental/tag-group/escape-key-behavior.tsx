import React from "react";
import { Label, Tag, TagGroup } from "@heroui/react";
export default function Reference() {
  return (
    <TagGroup selectionMode="single" defaultSelectedKeys={["design"]} escapeKeyBehavior="none">
      <Label>Skills</Label>
      <TagGroup.List>
        <Tag id="design">Design</Tag>
        <Tag id="code">Code</Tag>
      </TagGroup.List>
    </TagGroup>
  );
}
