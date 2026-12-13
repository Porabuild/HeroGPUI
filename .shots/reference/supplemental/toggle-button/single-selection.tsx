import type { Key } from "@heroui/react";
import React from "react";
import { ToggleButton, ToggleButtonGroup } from "@heroui/react";
export default function Reference() {
  const [keys, setKeys] = React.useState(new Set<Key>(["center"]));
  return (
    <ToggleButtonGroup selectedKeys={keys} onSelectionChange={setKeys} selectionMode="single">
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
  );
}
