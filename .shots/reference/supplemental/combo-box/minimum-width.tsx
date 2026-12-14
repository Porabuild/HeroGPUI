import React from "react";
import { ComboBox, Input, Label, ListBox } from "@heroui/react";
export default function Reference() {
  return (
    <ComboBox className="min-w-[120px]">
      <Label>Filter</Label>
      <ComboBox.InputGroup>
        <Input placeholder="" />
        <ComboBox.Trigger />
      </ComboBox.InputGroup>
      <ComboBox.Popover>
        <ListBox>
          {["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin"].map((name) => (
            <ListBox.Item key={name} id={name.toLowerCase()} textValue={name}>
              {name}
              <ListBox.ItemIndicator />
            </ListBox.Item>
          ))}
        </ListBox>
      </ComboBox.Popover>
    </ComboBox>
  );
}
