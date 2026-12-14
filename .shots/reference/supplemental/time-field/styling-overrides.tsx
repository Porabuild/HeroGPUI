import { Time } from "@internationalized/date";
import React from "react";
import { Label, TimeField } from "@heroui/react";
export default function Reference() {
  return (
    <TimeField className="w-[256px]" defaultValue={new Time(9, 30)}>
      <Label>Time</Label>
      <TimeField.Group className="rounded-[4px]">
        <TimeField.Input>{(segment) => <TimeField.Segment segment={segment} />}</TimeField.Input>
      </TimeField.Group>
    </TimeField>
  );
}
