import React from "react";

import { Tabs } from "@heroui/react";
export default function Reference() {
  return (
    <Tabs defaultSelectedKey="1" className="" orientation="horizontal">
      <Tabs.ListContainer>
        <Tabs.List aria-label="Media" className="">
          <Tabs.Tab id="0" className="" aria-label="Home">
            Home
            <Tabs.Indicator className="" />
          </Tabs.Tab>
          <Tabs.Tab id="1" className="" aria-label="Music">
            Music
            <Tabs.Indicator className="" />
          </Tabs.Tab>
          <Tabs.Tab id="2" className="" aria-label="Videos">
            Videos
            <Tabs.Indicator className="" />
          </Tabs.Tab>
        </Tabs.List>
      </Tabs.ListContainer>
      <Tabs.Panel id="0">The home panel.</Tabs.Panel>
      <Tabs.Panel id="1">The music panel.</Tabs.Panel>
      <Tabs.Panel id="2">The videos panel.</Tabs.Panel>
    </Tabs>
  );
}
