import React from "react";
import { ListBox } from "@heroui/react";
export default function Reference() {
  return (
    <ListBox className="w-[220px]" aria-label="Options" selectionMode="none">
      <ListBox.Item id="a" className="px-4 py-0.5 hover:bg-accent-soft">
        Alpha
      </ListBox.Item>
      <ListBox.Item id="b" className="px-4 py-0.5 hover:bg-accent-soft">
        Beta
      </ListBox.Item>
    </ListBox>
  );
}
