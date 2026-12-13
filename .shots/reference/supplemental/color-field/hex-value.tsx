import React from "react";

import { ColorField, Label, Description } from "@heroui/react";
export default function Reference() {
  return (
    <ColorField className="w-64" defaultValue="#0085F5">
      <Label>Brand color</Label>
      <ColorField.Group>
        <ColorField.Input placeholder="#0085F5" />
      </ColorField.Group>
      <Description>Type a hex value such as #0085F5.</Description>
    </ColorField>
  );
}
