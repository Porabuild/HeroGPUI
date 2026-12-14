import React from "react";

import { TextField, InputGroup, Label, Description } from "@heroui/react";
export default function Reference() {
  return (
    <TextField className="w-64">
      <Label>Amount</Label>
      <InputGroup>
        <InputGroup.Prefix>$</InputGroup.Prefix>
        <InputGroup.Input placeholder="0.00" />
        <InputGroup.Suffix>USD</InputGroup.Suffix>
      </InputGroup>
      <Description>Billed in US dollars.</Description>
    </TextField>
  );
}
