import React from "react";

import { Dropdown, Button, Label } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <div className="flex items-center">
        <Dropdown>
          <Button variant="ghost" className="h-7 px-2">
            File
          </Button>
          <Dropdown.Popover>
            <Dropdown.Menu>
              <Dropdown.Item id="new" textValue="New">
                <Label>New</Label>
              </Dropdown.Item>
              <Dropdown.Item id="open" textValue="Open">
                <Label>Open</Label>
              </Dropdown.Item>
              <Dropdown.Item id="quit" textValue="Quit">
                <Label>Quit</Label>
              </Dropdown.Item>
            </Dropdown.Menu>
          </Dropdown.Popover>
        </Dropdown>
        <Dropdown>
          <Button variant="ghost" className="h-7 px-2">
            Edit
          </Button>
          <Dropdown.Popover>
            <Dropdown.Menu>
              <Dropdown.Item id="undo" textValue="Undo">
                <Label>Undo</Label>
              </Dropdown.Item>
              <Dropdown.Item id="redo" textValue="Redo">
                <Label>Redo</Label>
              </Dropdown.Item>
            </Dropdown.Menu>
          </Dropdown.Popover>
        </Dropdown>
        <Dropdown>
          <Button variant="ghost" className="h-7 px-2">
            View
          </Button>
          <Dropdown.Popover>
            <Dropdown.Menu>
              <Dropdown.Item id="zoom-in" textValue="Zoom In">
                <Label>Zoom In</Label>
              </Dropdown.Item>
              <Dropdown.Item id="zoom-out" textValue="Zoom Out">
                <Label>Zoom Out</Label>
              </Dropdown.Item>
            </Dropdown.Menu>
          </Dropdown.Popover>
        </Dropdown>
        <Dropdown>
          <Button variant="ghost" className="h-7 px-2">
            Help
          </Button>
          <Dropdown.Popover>
            <Dropdown.Menu>
              <Dropdown.Item id="about" textValue="About">
                <Label>About</Label>
              </Dropdown.Item>
            </Dropdown.Menu>
          </Dropdown.Popover>
        </Dropdown>
      </div>
      <p className="max-w-[720px] text-[14.5px] leading-6">Last action: none yet</p>
    </div>
  );
}
