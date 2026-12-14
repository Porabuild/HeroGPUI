import React from "react";

import { ComboBox, Label, ListBox, Input } from "@heroui/react";
export default function Reference() {
  const items = ["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin"].map((name) => ({
    id: name.toLowerCase(),
    name,
  }));
  return (
    <ComboBox className="w-[256px]">
      <Label>Compact</Label>
      <ComboBox.InputGroup
        style={{
          height: 28,
          minHeight: 28,
          paddingInline: 4,
          background: "transparent",
          border: 0,
          boxShadow: "none",
          fontFamily: "monospace",
        }}
      >
        <Input placeholder="Pick one" className="font-mono px-0" />
        <ComboBox.Trigger />
      </ComboBox.InputGroup>
      <ComboBox.Popover>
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
      </ComboBox.Popover>
    </ComboBox>
  );
}
