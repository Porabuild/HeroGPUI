import React from "react";

import { TextField, Input, Label } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-64 gap-3">
      <TextField>
        <Label>Default focus ring</Label>
        <Input placeholder="Focus me" />
      </TextField>
      <TextField>
        <Label>Focus ring hidden</Label>
        <Input
          className="focus-visible:outline-none focus-visible:ring-0"
          placeholder="Still editable"
        />
      </TextField>
    </div>
  );
}
