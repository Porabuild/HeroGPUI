import React from "react";
import { ComboBox, Input, Label, ListBox } from "@heroui/react";
export default function Reference() {
  return (
    <ComboBox className="w-64">
      <Label>Favorite Animal</Label>
      <ComboBox.InputGroup>
        <Input placeholder="Search animals..." />
        <ComboBox.Trigger />
      </ComboBox.InputGroup>
      <ComboBox.Popover>
        <ListBox>
          {["Cat", "Dog"].map((name) => (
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
