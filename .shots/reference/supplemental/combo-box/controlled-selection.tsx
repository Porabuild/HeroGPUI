import type { Key } from "@heroui/react";
import React from "react";
import { ComboBox, Input, Label, ListBox } from "@heroui/react";
export default function Reference() {
  const [values, setValues] = React.useState<Key[]>([]);
  return (
    <ComboBox className="w-64" selectionMode="multiple" value={values} onChange={setValues}>
      <Label>Languages</Label>
      <ComboBox.InputGroup>
        <Input placeholder="Select languages" />
        <ComboBox.Trigger />
      </ComboBox.InputGroup>
      <ComboBox.Popover>
        <ListBox selectionMode="multiple">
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
