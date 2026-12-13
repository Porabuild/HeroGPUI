import React from "react";

import { Dropdown, Button, Label } from "@heroui/react";
export default function Reference() {
  return (
    <Dropdown>
      <Button variant="secondary">Render state</Button>
      <Dropdown.Popover>
        <Dropdown.Menu selectionMode="multiple" defaultSelectedKeys={["name"]}>
          <Dropdown.Item id="name" textValue="Name">
            <Label>Name</Label>
          </Dropdown.Item>
          <Dropdown.Item id="date" textValue="Date">
            <Label>Date</Label>
          </Dropdown.Item>
          <Dropdown.Item id="size" textValue="Size">
            <Label>Size</Label>
          </Dropdown.Item>
        </Dropdown.Menu>
      </Dropdown.Popover>
    </Dropdown>
  );
}
