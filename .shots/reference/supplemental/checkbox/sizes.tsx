import React from "react";

import { Checkbox, Description } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Checkbox>
        <Checkbox.Content className="text-xs">
          <Checkbox.Control className="size-4">
            <Checkbox.Indicator />
          </Checkbox.Control>
          Small
        </Checkbox.Content>
        <Description>Supporting text aligns with this label</Description>
      </Checkbox>
      <Checkbox>
        <Checkbox.Content>
          <Checkbox.Control>
            <Checkbox.Indicator />
          </Checkbox.Control>
          Medium
        </Checkbox.Content>
        <Description>Supporting text aligns with this label</Description>
      </Checkbox>
    </div>
  );
}
