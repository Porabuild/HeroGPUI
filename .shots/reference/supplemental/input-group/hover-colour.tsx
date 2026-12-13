import React from "react";
import { InputGroup, Label, TextField } from "@heroui/react";
export default function Reference() {
  return (
    <TextField className="w-64">
      <Label>Website</Label>
      <InputGroup>
        <InputGroup.Prefix>https://</InputGroup.Prefix>
        <InputGroup.Input placeholder="example.com" />
      </InputGroup>
    </TextField>
  );
}
