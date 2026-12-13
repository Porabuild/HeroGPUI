import React from "react";

import { ComboBox, Label, ListBox, Input } from "@heroui/react";
export default function Reference() {
  const items = ["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin"].map((name) => ({
    id: name.toLowerCase(),
    name,
  }));
  return (
    <ComboBox className="w-[256px]">
      <Label>Language</Label>
      <ComboBox.InputGroup style={{ borderRadius: 8 }}>
        <Input placeholder="Pick or type" />
        <ComboBox.Trigger />
      </ComboBox.InputGroup>
      <ComboBox.Popover>
        <ListBox items={items}>
          {(item) => (
            <ListBox.Item id={item.id} textValue={item.name}>
              {item.name}
              <ListBox.ItemIndicator />
            </ListBox.Item>
          )}
        </ListBox>
      </ComboBox.Popover>
    </ComboBox>
  );
}
