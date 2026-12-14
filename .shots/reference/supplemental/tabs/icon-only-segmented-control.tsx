import React from "react";
import { Sun, Moon, Settings } from "lucide-react";
import { Tabs } from "@heroui/react";
export default function Reference() {
  return (
    <Tabs defaultSelectedKey="0" className="" orientation="horizontal">
      <Tabs.ListContainer>
        <Tabs.List aria-label="Appearance" className="rounded-[24px] bg-muted/10">
          <Tabs.Tab id="0" className="" aria-label="Light">
            <Sun size={16} />
            <Tabs.Indicator className="bg-muted/25 shadow-none" />
          </Tabs.Tab>
          <Tabs.Tab id="1" className="" aria-label="Dark">
            <Moon size={16} />
            <Tabs.Indicator className="bg-muted/25 shadow-none" />
          </Tabs.Tab>
          <Tabs.Tab id="2" className="" aria-label="System">
            <Settings size={16} />
            <Tabs.Indicator className="bg-muted/25 shadow-none" />
          </Tabs.Tab>
        </Tabs.List>
      </Tabs.ListContainer>
    </Tabs>
  );
}
