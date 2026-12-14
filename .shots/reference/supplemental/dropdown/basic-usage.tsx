import React from "react";

import { Dropdown, Button, Label } from "@heroui/react";
export default function Reference() {
  const [last, setLast] = React.useState("none yet");
  return (
    <div className="flex flex-col items-start gap-3">
      <Dropdown>
        <Button variant="secondary">Actions</Button>
        <Dropdown.Popover>
          <Dropdown.Menu onAction={(key) => setLast(String(key))}>
            <Dropdown.Item id="new-file" textValue="New file">
              <Label>New file</Label>
            </Dropdown.Item>
            <Dropdown.Item id="open-file" textValue="Open file">
              <Label>Open file</Label>
            </Dropdown.Item>
            <Dropdown.Item id="delete-file" textValue="Delete file" variant="danger">
              <Label>Delete file</Label>
            </Dropdown.Item>
          </Dropdown.Menu>
        </Dropdown.Popover>
      </Dropdown>
      <p className="max-w-[720px] text-[14.5px] leading-6">Last action: {last}</p>
    </div>
  );
}
