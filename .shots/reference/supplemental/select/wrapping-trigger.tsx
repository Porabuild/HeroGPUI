import React from "react";

import { Select, Label, ListBox } from "@heroui/react";
export default function Reference() {
  const items = [
    { id: "side", name: "Side by side with the preview pane" },
    { id: "stack", name: "Stacked above the preview pane" },
  ];
  return (
    <Select className="w-[180px]" defaultValue="side" placeholder="Choose one">
      <Label>Layout</Label>
      <Select.Trigger className="h-auto py-2">
        <Select.Value className="whitespace-normal" />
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
