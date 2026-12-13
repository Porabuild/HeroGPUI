import React from "react";
import { Label, NumberField } from "@heroui/react";
export default function Reference() {
  return (
    <NumberField className="w-64" minValue={0} maxValue={20} defaultValue={5}>
      <Label>Compact</Label>
      <NumberField.Group
        style={{ height: 28, paddingInline: 8, background: "transparent", boxShadow: "none" }}
      >
        <NumberField.DecrementButton />
        <NumberField.Input style={{ fontFamily: "monospace" }} />
        <NumberField.IncrementButton />
      </NumberField.Group>
    </NumberField>
  );
}
