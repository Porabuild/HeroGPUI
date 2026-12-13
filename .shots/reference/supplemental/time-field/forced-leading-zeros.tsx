import { Time } from "@internationalized/date";
import React from "react";
import { Label, TimeField } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col gap-3">
      <TimeField
        className="w-[256px]"
        defaultValue={new Time(9, 30)}
        hourCycle={12}
        granularity="second"
      >
        <Label>Locale default</Label>
        <TimeField.Group className="">
          <TimeField.Input>{(segment) => <TimeField.Segment segment={segment} />}</TimeField.Input>
        </TimeField.Group>
      </TimeField>
      <TimeField
        className="w-[256px]"
        defaultValue={new Time(9, 30)}
        hourCycle={12}
        granularity="second"
        shouldForceLeadingZeros
      >
        <Label>Forced two-digit hour</Label>
        <TimeField.Group className="">
          <TimeField.Input>{(segment) => <TimeField.Segment segment={segment} />}</TimeField.Input>
        </TimeField.Group>
      </TimeField>
    </div>
  );
}
