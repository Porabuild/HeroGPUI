import React from "react";

import { ColorField, Label } from "@heroui/react";
export default function Reference() {
  return (
    <ColorField className="w-64" defaultValue="#0085F5">
      <Label>Compact editable</Label>
      <ColorField.Group
        style={{
          height: 28,
          minHeight: 28,
          paddingInline: 8,
          background: "transparent",
          border: 0,
          boxShadow: "none",
          fontFamily: "monospace",
        }}
      >
        <ColorField.Input />
      </ColorField.Group>
    </ColorField>
  );
}
