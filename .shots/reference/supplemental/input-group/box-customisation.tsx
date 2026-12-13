import React from "react";
import { InputGroup, Label, TextField } from "@heroui/react";
export default function Reference() {
  return (
    <TextField className="w-64">
      <Label>Compact</Label>
      <InputGroup
        style={{ height: 28, paddingInline: 8, background: "transparent", boxShadow: "none" }}
      >
        <InputGroup.Prefix>$</InputGroup.Prefix>
        <InputGroup.Input placeholder="0.00" />
      </InputGroup>
    </TextField>
  );
}
