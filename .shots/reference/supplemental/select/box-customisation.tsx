import React from "react";

import { Select, Label, ListBox } from "@heroui/react";
export default function Reference() {
  const items = ["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin"].map((name) => ({
    id: name.toLowerCase(),
    name,
  }));
  return (
    <Select className="w-[256px]" placeholder="Choose one">
      <Label>Compact</Label>
      <Select.Trigger
        style={{
          fontSize: 12,
          height: 28,
          minHeight: 28,
          paddingInline: 4,
          background: "transparent",
          border: 0,
          boxShadow: "none",
          fontFamily: "monospace",
        }}
      >
        <Select.Value />
        <Select.Indicator />
      </Select.Trigger>
      <Select.Popover>
        <ListBox items={items}>
          {(item) => (
            <ListBox.Item
              id={item.id}
              textValue={item.name}
              className="font-mono py-0.5 px-4 hover:bg-accent-soft"
            >
              {item.name}
              <ListBox.ItemIndicator />
            </ListBox.Item>
          )}
        </ListBox>
      </Select.Popover>
    </Select>
  );
}
