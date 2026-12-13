import React from "react";

import { Button, Menu, Select, ListBox } from "@heroui/react";
export default function Reference() {
  const [open, setOpen] = React.useState(false);
  return (
    <div className="flex flex-col items-start gap-3">
      <Button onPress={() => setOpen(!open)}>Show menu</Button>
      {open && (
        <Menu aria-label="Actions" className="w-[260px]">
          <Menu.Item>Reload</Menu.Item>
          <Menu.Item textValue="Layout">
            Layout{" "}
            <Select defaultValue="side" aria-label="Layout">
              <Select.Trigger>
                <Select.Value />
                <Select.Indicator />
              </Select.Trigger>
              <Select.Popover>
                <ListBox>
                  <ListBox.Item id="side">Side by side</ListBox.Item>
                  <ListBox.Item id="stack">Stacked</ListBox.Item>
                </ListBox>
              </Select.Popover>
            </Select>
          </Menu.Item>
        </Menu>
      )}
    </div>
  );
}
