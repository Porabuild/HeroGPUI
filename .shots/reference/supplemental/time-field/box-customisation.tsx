import React from "react";
import { Time } from "@internationalized/date";
import { TimeField, Label } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-64">
      <TimeField className="w-full" defaultValue={new Time(9, 30)}>
        <Label>Compact</Label>
        <TimeField.Group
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
          <TimeField.Input>{(segment) => <TimeField.Segment segment={segment} />}</TimeField.Input>
        </TimeField.Group>
      </TimeField>
    </div>
  );
}
