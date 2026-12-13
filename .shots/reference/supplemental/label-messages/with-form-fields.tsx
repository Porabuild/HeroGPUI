import React from "react";
import { Description, Input, Label, TextField } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <TextField className="w-64" type="email">
        <Label>Email</Label>
        <Input placeholder="Enter your email" />
        <Description>We will never share your email</Description>
      </TextField>
    </div>
  );
}
