import React from "react";

import { ColorField, Label, Description } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-64 gap-3">
      <ColorField
        className="w-full p-2 rounded-xl bg-[hsla(209,90%,50%,0.08)]"
        defaultValue="#0085F5"
      >
        <Label>Editable</Label>
        <ColorField.Group>
          <ColorField.Input />
        </ColorField.Group>
        <Description>Padded, tinted column</Description>
      </ColorField>
      <ColorField
        className="w-full p-2 rounded-xl bg-[hsla(209,90%,50%,0.08)]"
        defaultValue="#0085F5"
        isReadOnly
      >
        <Label>Static</Label>
        <ColorField.Group className="w-[200px]">
          <ColorField.Input />
        </ColorField.Group>
        <Description>Same slot, display-only box</Description>
      </ColorField>
    </div>
  );
}
