import type { Key } from "@heroui/react";
import React from "react";
import { ToggleButton, ToggleButtonGroup } from "@heroui/react";
export default function Reference() {
  const [keys, setKeys] = React.useState(new Set<Key>(["bold", "underline"]));
  return (
    <ToggleButtonGroup selectedKeys={keys} onSelectionChange={setKeys} selectionMode="multiple">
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
  );
}
