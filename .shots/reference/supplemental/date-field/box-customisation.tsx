import React from "react";

import { DateField, Label } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-64">
      <DateField className="w-full">
        <Label>Compact</Label>
        <DateField.Group
          style={{
            height: 28,
            minHeight: 28,
            paddingInline: 8,
            background: "transparent",
            border: 0,
            boxShadow: "none",
            fontFamily: "monospace",
          }}
        >
          <DateField.Input>{(segment) => <DateField.Segment segment={segment} />}</DateField.Input>
        </DateField.Group>
      </DateField>
    </div>
  );
}
