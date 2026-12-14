import React from "react";

import { Tabs } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Tabs defaultSelectedKey="0" className="w-[320px]" orientation="horizontal">
        <Tabs.ListContainer>
          <Tabs.List aria-label="Account settings" className="w-full">
            <Tabs.Tab
              id="0"
              className="h-[52px] px-2 flex-1 whitespace-normal"
              aria-label="Account security"
            >
              Account security
              <Tabs.Indicator className="" />
            </Tabs.Tab>
            <Tabs.Tab
              id="1"
              className="h-[52px] px-2 flex-1 whitespace-normal"
              aria-label="Email settings"
            >
              Email settings
              <Tabs.Indicator className="" />
            </Tabs.Tab>
            <Tabs.Tab
              id="2"
              className="h-[52px] px-2 flex-1 whitespace-normal"
              aria-label="Billing history"
            >
              Billing history
              <Tabs.Indicator className="" />
            </Tabs.Tab>
          </Tabs.List>
        </Tabs.ListContainer>
        <Tabs.Panel id="0">Security settings.</Tabs.Panel>
        <Tabs.Panel id="1">Notification settings.</Tabs.Panel>
        <Tabs.Panel id="2">Billing settings.</Tabs.Panel>
      </Tabs>
      <Tabs defaultSelectedKey="0" className="w-[320px]" orientation="vertical">
        <Tabs.ListContainer>
          <Tabs.List aria-label="Vertical account settings" className="">
            <Tabs.Tab
              id="0"
              className="w-[136px] h-[68px] whitespace-normal"
              aria-label="Account security settings"
            >
              Account security settings
              <Tabs.Indicator className="" />
            </Tabs.Tab>
            <Tabs.Tab
              id="1"
              className="w-[136px] h-[68px] whitespace-normal"
              aria-label="Billing history"
            >
              Billing history
              <Tabs.Indicator className="" />
            </Tabs.Tab>
          </Tabs.List>
        </Tabs.ListContainer>
        <Tabs.Panel id="0">Security settings.</Tabs.Panel>
        <Tabs.Panel id="1">Billing settings.</Tabs.Panel>
      </Tabs>
    </div>
  );
}
