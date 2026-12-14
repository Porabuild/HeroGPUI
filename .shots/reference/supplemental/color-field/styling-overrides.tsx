import React from "react";

import { ColorField, Label } from "@heroui/react";
export default function Reference() {
  return (
    <ColorField className="w-64" defaultValue="#0085F5">
      <Label>Color</Label>
      <ColorField.Group className="rounded">
        <ColorField.Input />
      </ColorField.Group>
    </ColorField>
  );
}
