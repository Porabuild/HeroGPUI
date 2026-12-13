import React from "react";
import { FieldError, Input, Label, TextField } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <TextField className="w-64" isRequired type="password">
        <Label>Password</Label>
        <Input placeholder="••••••••" />
        <FieldError>Use at least 8 characters</FieldError>
      </TextField>
    </div>
  );
}
