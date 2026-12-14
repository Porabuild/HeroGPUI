import React from "react";
import type { Selection } from "@heroui/react";
import { Dropdown, Button, Label } from "@heroui/react";
export default function Reference() {
  const [selected, setSelected] = React.useState<Selection>(new Set(["bold"]));
  return (
    <div className="flex flex-col items-start gap-3">
      <Dropdown>
        <Button variant="secondary">Formatting</Button>
        <Dropdown.Popover>
          <Dropdown.Menu
            selectionMode="multiple"
            selectedKeys={selected}
            onSelectionChange={setSelected}
          >
            <Dropdown.Item id="bold" textValue="Bold">
              <Label>Bold</Label>
            </Dropdown.Item>
            <Dropdown.Item id="italic" textValue="Italic">
              <Label>Italic</Label>
            </Dropdown.Item>
          </Dropdown.Menu>
        </Dropdown.Popover>
      </Dropdown>
      <p className="max-w-[720px] text-[14.5px] leading-6">
        Active: {selected === "all" ? "all" : [...selected].join(", ") || "none"}
      </p>
    </div>
  );
}
