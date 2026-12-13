import React from "react";

import { Label, Tag, TagGroup } from "@heroui/react";
export default function Reference() {
  const [tags, setTags] = React.useState(["Design", "Engineering", "Product", "Research"]);
  return (
    <TagGroup
      selectionMode="single"
      onRemove={(keys) => setTags(tags.filter((t) => !keys.has(t.toLowerCase())))}
    >
      <Label>Skills</Label>
      <TagGroup.List>
        {tags.map((name) => (
          <Tag
            key={name}
            id={name.toLowerCase()}
            className="hover:bg-accent-soft [&_button:hover]:bg-accent-soft-hover"
          >
            {name}
          </Tag>
        ))}
      </TagGroup.List>
    </TagGroup>
  );
}
