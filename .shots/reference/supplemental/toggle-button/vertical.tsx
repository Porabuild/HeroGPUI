import React from "react";
import { ToggleButton, ToggleButtonGroup } from "@heroui/react";
export default function Reference() {
  return (
    <ToggleButtonGroup orientation="vertical">
      <ToggleButton id="top">Top</ToggleButton>
      <ToggleButton id="bottom">
        <ToggleButtonGroup.Separator />
        Bottom
      </ToggleButton>
    </ToggleButtonGroup>
  );
}
