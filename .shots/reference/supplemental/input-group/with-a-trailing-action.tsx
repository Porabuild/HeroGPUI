import React from "react";

import { TextField, InputGroup, Button } from "@heroui/react";
export default function Reference() {
  return (
    <TextField aria-label="Email" className="w-64">
      <InputGroup variant="secondary">
        <InputGroup.Input placeholder="Email" />
        <InputGroup.Suffix className="ps-2 pe-1">
          <Button size="sm">Send</Button>
        </InputGroup.Suffix>
      </InputGroup>
    </TextField>
  );
}
