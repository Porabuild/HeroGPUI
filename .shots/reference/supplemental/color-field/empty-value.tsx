import React from "react";

import { ColorField, Label } from "@heroui/react";
export default function Reference() {
  return (
    <ColorField className="w-64" isRequired>
      <Label>Brand color</Label>
      <ColorField.Group>
        <ColorField.Input placeholder="#000000" />
      </ColorField.Group>
    </ColorField>
  );
}
