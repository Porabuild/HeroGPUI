import React from "react";
import { Checkbox } from "@heroui/react";
export default function Reference() {
  return (
    <Checkbox>
      <Checkbox.Content>
        <Checkbox.Control>
          <Checkbox.Indicator />
        </Checkbox.Control>
        Accept the terms
      </Checkbox.Content>
    </Checkbox>
  );
}
