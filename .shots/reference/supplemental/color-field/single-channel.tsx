import React from "react";

import { ColorField, Label } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex items-center gap-3 flex-wrap">
      <ColorField
        className="w-[200px]"
        defaultValue="#0085F5"
        channel="hue"
        colorSpace="hsb"
        isReadOnly
      >
        <Label>Hue</Label>
        <ColorField.Group>
          <ColorField.Input />
        </ColorField.Group>
      </ColorField>
      <ColorField
        className="w-[200px]"
        defaultValue="#0085F5"
        channel="red"
        colorSpace="rgb"
        isReadOnly
      >
        <Label>Red</Label>
        <ColorField.Group>
          <ColorField.Input />
        </ColorField.Group>
      </ColorField>
    </div>
  );
}
