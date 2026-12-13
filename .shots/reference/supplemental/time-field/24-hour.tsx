import { Time } from "@internationalized/date";
import React from "react";
import { Description, Label, TimeField } from "@heroui/react";
export default function Reference() {
  return (
    <TimeField className="w-[256px]" defaultValue={new Time(9, 30)} hourCycle={24}>
      <Label>Start time</Label>
      <TimeField.Group className="">
        <TimeField.Input>{(segment) => <TimeField.Segment segment={segment} />}</TimeField.Input>
      </TimeField.Group>
      <Description>Click a segment, then use the steppers.</Description>
    </TimeField>
  );
}
