import React from "react";
import { Description, EmptyState, Label, Tag, TagGroup } from "@heroui/react";
export default function Reference() {
  const [names, setNames] = React.useState(["Design", "Engineering", "Product", "Research"]);
  return (
    <TagGroup onRemove={(keys) => setNames(names.filter((n) => !keys.has(n.toLowerCase())))}>
      <Label>Team</Label>
      <TagGroup.List renderEmptyState={() => <EmptyState>All tags removed</EmptyState>}>
        {names.map((name) => (
          <Tag id={name.toLowerCase()} key={name} textValue={name}>
            {name}
          </Tag>
        ))}
      </TagGroup.List>
      <Description>Remove a tag to see the group update.</Description>
    </TagGroup>
  );
}
