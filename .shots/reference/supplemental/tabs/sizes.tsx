import React from "react";

import { Tabs } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Tabs defaultSelectedKey="0" className="" orientation="horizontal">
        <Tabs.ListContainer>
          <Tabs.List aria-label="Small account tabs" className="">
            <Tabs.Tab id="0" className="h-7 px-3 text-xs" aria-label="Account">
              Account
              <Tabs.Indicator className="" />
            </Tabs.Tab>
            <Tabs.Tab id="1" className="h-7 px-3 text-xs" aria-label="Billing">
              Billing
              <Tabs.Indicator className="" />
            </Tabs.Tab>
          </Tabs.List>
        </Tabs.ListContainer>
        <Tabs.Panel id="0">Small step.</Tabs.Panel>
        <Tabs.Panel id="1">Small step.</Tabs.Panel>
      </Tabs>
      <Tabs defaultSelectedKey="0" className="" orientation="horizontal">
        <Tabs.ListContainer>
          <Tabs.List aria-label="Medium account tabs" className="">
            <Tabs.Tab id="0" className="" aria-label="Account">
              Account
              <Tabs.Indicator className="" />
            </Tabs.Tab>
            <Tabs.Tab id="1" className="" aria-label="Billing">
              Billing
              <Tabs.Indicator className="" />
            </Tabs.Tab>
          </Tabs.List>
        </Tabs.ListContainer>
        <Tabs.Panel id="0">Medium step.</Tabs.Panel>
        <Tabs.Panel id="1">Medium step.</Tabs.Panel>
      </Tabs>
    </div>
  );
}
