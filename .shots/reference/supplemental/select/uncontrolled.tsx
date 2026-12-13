import React from "react";
import { Label, ListBox, Select } from "@heroui/react";
export default function Reference() {
  return (
    <Select className="w-64" placeholder="Choose one" defaultValue="rust">
      <Label>Language</Label>
      <Select.Trigger>
        <Select.Value />
        <Select.Indicator />
      </Select.Trigger>
      <Select.Popover>
        <ListBox>
          {["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin"].map((name) => (
            <ListBox.Item key={name} id={name.toLowerCase()} textValue={name}>
              {name}
              <ListBox.ItemIndicator />
            </ListBox.Item>
          ))}
        </ListBox>
      </Select.Popover>
    </Select>
  );
}
