import React from "react";

import { NumberField, Label } from "@heroui/react";
export default function Reference() {
  return (
    <NumberField className="w-[220px]" defaultValue={5} minValue={0} maxValue={20}>
      <Label>Quantity</Label>
      <NumberField.Group>
        <NumberField.Input className="w-full" />
      </NumberField.Group>
    </NumberField>
  );
}
