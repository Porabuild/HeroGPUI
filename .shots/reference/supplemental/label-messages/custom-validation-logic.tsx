import React from "react";
import { Description, Input, Label, TextField } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <TextField>
        <Label>Username</Label>
        <Input />
        <Description>Letters, digits and dashes only</Description>
      </TextField>
    </div>
  );
}
