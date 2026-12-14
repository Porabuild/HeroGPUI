import React from "react";
import { Label, NumberField } from "@heroui/react";
export default function Reference() {
  return (
    <NumberField className="w-64" minValue={0} maxValue={20} defaultValue={5}>
      <Label>Quantity</Label>
      <NumberField.Group>
        <NumberField.DecrementButton />
        <NumberField.Input />
        <NumberField.IncrementButton />
      </NumberField.Group>
    </NumberField>
  );
}
