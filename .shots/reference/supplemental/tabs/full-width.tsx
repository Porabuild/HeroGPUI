import React from "react";

import { Tabs } from "@heroui/react";
export default function Reference() {
  return (
    <Tabs defaultSelectedKey="0" className="w-[420px]" orientation="horizontal">
      <Tabs.ListContainer>
        <Tabs.List aria-label="Messages" className="w-full">
          <Tabs.Tab id="0" className="flex-1" aria-label="All">
            All
            <Tabs.Indicator className="" />
          </Tabs.Tab>
          <Tabs.Tab id="1" className="flex-1" aria-label="Unread">
            Unread
            <Tabs.Indicator className="" />
          </Tabs.Tab>
          <Tabs.Tab id="2" className="flex-1" aria-label="Archived">
            Archived
            <Tabs.Indicator className="" />
          </Tabs.Tab>
        </Tabs.List>
      </Tabs.ListContainer>
      <Tabs.Panel id="0">Everything.</Tabs.Panel>
      <Tabs.Panel id="1">Only unread.</Tabs.Panel>
      <Tabs.Panel id="2">Put away.</Tabs.Panel>
    </Tabs>
  );
}
