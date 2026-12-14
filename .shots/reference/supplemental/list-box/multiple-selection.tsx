import type { Selection } from "@heroui/react";
import React from "react";
import { Description, Header, Label, ListBox, Separator } from "@heroui/react";
export default function Reference() {
  const [keys, setKeys] = React.useState<Selection>(new Set(["inbox"]));
  return (
    <ListBox
      aria-label="Mail"
      className="w-[280px]"
      selectionMode="multiple"
      selectedKeys={keys}
      onSelectionChange={setKeys}
    >
      <ListBox.Section>
        <Header>Mail</Header>
        <ListBox.Item id="inbox" textValue="Inbox">
          <div className="flex flex-col">
            <Label>Inbox</Label>
            <Description>24 unread</Description>
          </div>
          <ListBox.ItemIndicator />
        </ListBox.Item>
        <ListBox.Item id="sent">
          Sent
          <ListBox.ItemIndicator />
        </ListBox.Item>
        <ListBox.Item id="drafts" isDisabled>
          Drafts
          <ListBox.ItemIndicator />
        </ListBox.Item>
      </ListBox.Section>
      <Separator />
      <ListBox.Item id="trash" variant="danger">
        Move to trash
        <ListBox.ItemIndicator />
      </ListBox.Item>
    </ListBox>
  );
}
