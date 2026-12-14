import React from "react";

import { ListBox } from "@heroui/react";
export default function Reference() {
  return (
    <ListBox
      className="w-[280px]"
      aria-label="Message actions"
      selectionMode="multiple"
      defaultSelectedKeys={["archive"]}
    >
      <ListBox.Item id="archive" textValue="Archive">
        Archive
        <ListBox.ItemIndicator />
      </ListBox.Item>
      <ListBox.Item id="discard" textValue="Discard" variant="danger">
        Discard
        <ListBox.ItemIndicator />
      </ListBox.Item>
    </ListBox>
  );
}
