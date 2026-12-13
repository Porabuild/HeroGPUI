import React from "react";
import { Search } from "lucide-react";
import { TextField, InputGroup } from "@heroui/react";
export default function Reference() {
  return (
    <TextField aria-label="Filter rows" className="w-64">
      <InputGroup
        style={{
          height: 28,
          minHeight: 28,
          paddingInline: 8,
          background: "transparent",
          border: 0,
          boxShadow: "none",
        }}
      >
        <InputGroup.Prefix>
          <Search size={16} />
        </InputGroup.Prefix>
        <InputGroup.Input placeholder="Filter rows" />
      </InputGroup>
    </TextField>
  );
}
