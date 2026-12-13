import React from "react";

import { TextField, InputGroup, Label, Description } from "@heroui/react";
export default function Reference() {
  return (
    <TextField className="w-64">
      <Label>Changelog</Label>
      <InputGroup>
        <InputGroup.TextArea placeholder="Share a quick project update..." rows={4} />
      </InputGroup>
      <Description>Markdown is supported.</Description>
    </TextField>
  );
}
