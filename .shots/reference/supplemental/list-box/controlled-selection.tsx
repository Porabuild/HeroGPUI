import type { Selection } from "@heroui/react";
import React from "react";
import { ListBox } from "@heroui/react";
export default function Reference() {
  const [keys, setKeys] = React.useState<Selection>(new Set(["opt-1"]));
  return (
    <div className="flex flex-col items-start gap-3">
      <ListBox
        aria-label="Options"
        className="w-[280px]"
        selectionMode="multiple"
        selectedKeys={keys}
        onSelectionChange={setKeys}
      >
        {[1, 2, 3].map((i) => (
          <ListBox.Item key={i} id={"opt-" + i} textValue={"Option " + i}>
            Option {i}
            <ListBox.ItemIndicator />
          </ListBox.Item>
        ))}
      </ListBox>
      <p>{keys === "all" ? 3 : keys.size} selected</p>
    </div>
  );
}
