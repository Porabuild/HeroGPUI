import React from "react";

import { Tabs } from "@heroui/react";
export default function Reference() {
  return (
    <Tabs defaultSelectedKey="0" className="" orientation="vertical">
      <Tabs.ListContainer>
        <Tabs.List aria-label="Pages" className="">
          <Tabs.Tab id="0" className="min-w-12" aria-label="A">
            A<Tabs.Indicator className="" />
          </Tabs.Tab>
          <Tabs.Tab id="1" className="min-w-12" aria-label="B">
            B<Tabs.Indicator className="" />
          </Tabs.Tab>
          <Tabs.Tab id="2" className="min-w-12" aria-label="C">
            C<Tabs.Indicator className="" />
          </Tabs.Tab>
        </Tabs.List>
      </Tabs.ListContainer>
      <Tabs.Panel id="0">A 48px rail.</Tabs.Panel>
      <Tabs.Panel id="1">Second pane.</Tabs.Panel>
      <Tabs.Panel id="2">Third pane.</Tabs.Panel>
    </Tabs>
  );
}
