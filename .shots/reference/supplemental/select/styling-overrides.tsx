import React from "react";
import { Label, ListBox, ListBoxItem, Select } from "@heroui/react";
export default function Reference() {
  return (
    <Select className="w-64" placeholder="Choose one">
      <Label>Language</Label>
      <Select.Trigger style={{ borderRadius: 8 }}>
        <Select.Value />
        <Select.Indicator />
      </Select.Trigger>
      <Select.Popover>
        <ListBox>
          <ListBoxItem id="rust">Rust</ListBoxItem>
          <ListBoxItem id="typescript">TypeScript</ListBoxItem>
          <ListBoxItem id="python">Python</ListBoxItem>
          <ListBoxItem id="go">Go</ListBoxItem>
          <ListBoxItem id="swift">Swift</ListBoxItem>
          <ListBoxItem id="kotlin">Kotlin</ListBoxItem>
        </ListBox>
      </Select.Popover>
    </Select>
  );
}
