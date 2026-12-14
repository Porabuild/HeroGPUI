import React from "react";

import { DateField, Label } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-64">
      <DateField className="w-full">
        <Label>Date</Label>
        <DateField.Group className="rounded">
          <DateField.Input>{(segment) => <DateField.Segment segment={segment} />}</DateField.Input>
        </DateField.Group>
      </DateField>
    </div>
  );
}
