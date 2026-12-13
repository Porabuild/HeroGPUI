import React from "react";

import { Tabs } from "@heroui/react";
export default function Reference() {
  return (
    <Tabs defaultSelectedKey="0" className="" orientation="horizontal">
      <Tabs.ListContainer>
        <Tabs.List aria-label="Account settings" className="">
          <Tabs.Tab id="0" className="text-xs" aria-label="Account">
            Account
            <Tabs.Indicator className="" />
          </Tabs.Tab>
          <Tabs.Tab id="1" className="text-xs" aria-label="Billing">
            Billing
            <Tabs.Indicator className="" />
          </Tabs.Tab>
        </Tabs.List>
      </Tabs.ListContainer>
      <Tabs.Panel id="0">12px labels.</Tabs.Panel>
      <Tabs.Panel id="1">12px labels.</Tabs.Panel>
    </Tabs>
  );
}
