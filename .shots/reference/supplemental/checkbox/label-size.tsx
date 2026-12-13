import React from "react";
import { Checkbox, Description } from "@heroui/react";
export default function Reference() {
  return (
    <Checkbox>
      <Checkbox.Content>
        <Checkbox.Control>
          <Checkbox.Indicator />
        </Checkbox.Control>
        <span style={{ fontSize: 16 }}>Larger label</span>
      </Checkbox.Content>
      <Description>The 16px control is unchanged</Description>
    </Checkbox>
  );
}
