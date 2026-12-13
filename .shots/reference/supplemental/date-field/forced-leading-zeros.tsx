import React from "react";
import { parseDateTime } from "@internationalized/date";
import { DateField, Label } from "@heroui/react";
export default function Reference() {
  const value = parseDateTime("2025-02-03T08:05:07");
  return (
    <div className="flex flex-col w-80 gap-3">
      <DateField className="w-full" defaultValue={value} hourCycle={12} granularity="second">
        <Label>System locale</Label>
        <DateField.Group>
          <DateField.Input>{(segment) => <DateField.Segment segment={segment} />}</DateField.Input>
        </DateField.Group>
      </DateField>
      <DateField
        className="w-full"
        defaultValue={value}
        hourCycle={12}
        granularity="second"
        shouldForceLeadingZeros
      >
        <Label>Forced two-digit fields</Label>
        <DateField.Group>
          <DateField.Input>{(segment) => <DateField.Segment segment={segment} />}</DateField.Input>
        </DateField.Group>
      </DateField>
    </div>
  );
}
