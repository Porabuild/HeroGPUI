import React from "react";
import { Eye, Copy, Trash } from "lucide-react";
import { Tabs } from "@heroui/react";
export default function Reference() {
  return (
    <Tabs defaultSelectedKey="0" className="" orientation="horizontal">
      <Tabs.ListContainer>
        <Tabs.List aria-label="Document actions" className="p-0">
          <Tabs.Tab id="0" className="size-8 px-0" aria-label="Preview">
            <Eye size={16} />
            <Tabs.Indicator className="" />
          </Tabs.Tab>
          <Tabs.Tab id="1" className="size-8 px-0" aria-label="Duplicate">
            <Copy size={16} />
            <Tabs.Indicator className="" />
          </Tabs.Tab>
          <Tabs.Tab id="2" className="size-8 px-0" aria-label="Discard">
            <Trash size={16} />
            <Tabs.Indicator className="" />
          </Tabs.Tab>
        </Tabs.List>
      </Tabs.ListContainer>
    </Tabs>
  );
}
