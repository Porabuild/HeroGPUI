import React from "react";

import { Select, Label, ListBox } from "@heroui/react";
export default function Reference() {
  const items = [
    { id: "long", name: "A project name that is intentionally long enough to wrap" },
    { id: "short", name: "Short option" },
  ];
  return (
    <Select className="w-[260px]" defaultValue="long" placeholder="Choose one">
      <Label>Project</Label>
      <Select.Trigger>
        <Select.Value />
        <Select.Indicator />
      </Select.Trigger>
      <Select.Popover>
        <ListBox items={items}>
          {(item) => (
            <ListBox.Item id={item.id} textValue={item.name}>
              {item.name}
              <ListBox.ItemIndicator />
            </ListBox.Item>
          )}
        </ListBox>
      </Select.Popover>
    </Select>
  );
}
