import React from "react";

import { ColorField, Label, Description } from "@heroui/react";
export default function Reference() {
  return (
    <ColorField className="w-64" defaultValue="#0085F5" isReadOnly>
      <Label>Current value</Label>
      <ColorField.Group className="w-[200px]">
        <ColorField.Input />
      </ColorField.Group>
      <Description>Without a text state the field is a display.</Description>
    </ColorField>
  );
}
