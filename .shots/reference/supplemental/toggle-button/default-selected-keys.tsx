import React from "react";
import { ToggleButtonGroup, ToggleButton } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col gap-3 items-start">
      <ToggleButtonGroup defaultSelectedKeys={["center"]} selectionMode="single">
        <ToggleButton id="left">Left</ToggleButton>
        <ToggleButton id="center">
          <ToggleButtonGroup.Separator />
          Center
        </ToggleButton>
        <ToggleButton id="right">
          <ToggleButtonGroup.Separator />
          Right
        </ToggleButton>
      </ToggleButtonGroup>
      <p>Multiple: any number of members can be selected.</p>
      <ToggleButtonGroup defaultSelectedKeys={["bold", "underline"]} selectionMode="multiple">
        <ToggleButton id="bold">Bold</ToggleButton>
        <ToggleButton id="italic">
          <ToggleButtonGroup.Separator />
          Italic
        </ToggleButton>
        <ToggleButton id="underline">
          <ToggleButtonGroup.Separator />
          Underline
        </ToggleButton>
      </ToggleButtonGroup>
    </div>
  );
}
