import React from "react";
import { FieldError, TextField } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <TextField isInvalid>
        <FieldError>This field is required.</FieldError>
      </TextField>
    </div>
  );
}
