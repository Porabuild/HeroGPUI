import React from "react";

import { Select, Label, ListBox } from "@heroui/react";
export default function Reference() {
  const items = [
    { id: "rose", name: "Rose", color: "oklch(.65 .2 15)" },
    { id: "amber", name: "Amber", color: "oklch(.8 .16 75)" },
    { id: "teal", name: "Teal", color: "oklch(.7 .12 190)" },
    { id: "violet", name: "Violet", color: "oklch(.6 .2 295)" },
  ];
  return (
    <Select className="w-[140px]" placeholder="Pick">
      <Label>Accent</Label>
      <Select.Trigger>
        <Select.Value />
        <Select.Indicator />
      </Select.Trigger>
      <Select.Popover className="w-fit">
        <ListBox items={items}>
          {(item) => (
            <ListBox.Item id={item.id} textValue={item.name}>
              <span className="rounded" style={{ background: item.color, width: 16, height: 16 }} />
              {item.name}
              <ListBox.ItemIndicator />
            </ListBox.Item>
          )}
        </ListBox>
      </Select.Popover>
    </Select>
  );
}
