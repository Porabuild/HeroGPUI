import React from "react";
import { FieldError, Input, Label, TextField } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <TextField isInvalid>
        <Label>Password</Label>
        <Input />
        <FieldError>
          Use at least 8 characters Include an uppercase letter Include a digit
        </FieldError>
      </TextField>
    </div>
  );
}
