import React from "react";
import { ListBox } from "@heroui/react";
export default function Reference() {
  return (
    <ListBox
      aria-label="Mail"
      className="w-[280px]"
      selectionMode="single"
      defaultSelectedKeys={["inbox"]}
      escapeKeyBehavior="none"
    >
      <ListBox.Item id="inbox">
        Inbox
        <ListBox.ItemIndicator />
      </ListBox.Item>
      <ListBox.Item id="sent">
        Sent
        <ListBox.ItemIndicator />
      </ListBox.Item>
    </ListBox>
  );
}
