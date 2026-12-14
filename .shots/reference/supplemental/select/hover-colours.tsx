import React from "react";

import { Select, Label, ListBox } from "@heroui/react";
export default function Reference() {
  const items = ["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin"].map((name) => ({
    id: name.toLowerCase(),
    name,
  }));
  return (
    <Select className="w-[256px]" placeholder="Choose one">
      <Label>Language</Label>
      <Select.Trigger className="hover:bg-accent-soft">
        <Select.Value />
        <Select.Indicator />
      </Select.Trigger>
      <Select.Popover>
        <ListBox items={items}>
          {(item) => (
            <ListBox.Item id={item.id} textValue={item.name} className="hover:bg-accent-soft">
              {item.name}
              <ListBox.ItemIndicator />
            </ListBox.Item>
          )}
        </ListBox>
      </Select.Popover>
    </Select>
  );
}
