import React from "react";

import { ComboBox, Label, ListBox, Input } from "@heroui/react";
export default function Reference() {
  const items = [
    { id: "long", name: "A project name that is intentionally long enough to wrap" },
    { id: "short", name: "Short option" },
  ];
  return (
    <ComboBox className="w-[260px]" defaultSelectedKey="long">
      <Label>Project</Label>
      <ComboBox.InputGroup>
        <Input placeholder="Choose one" />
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
