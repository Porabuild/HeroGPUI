import React from "react";

import { SearchField, Label } from "@heroui/react";
export default function Reference() {
  return (
    <SearchField className="w-64">
      <Label>Compact</Label>
      <SearchField.Group
        style={{
          height: 28,
          minHeight: 28,
          paddingInline: 8,
          background: "transparent",
          border: 0,
          boxShadow: "none",
          fontFamily: "monospace",
        }}
      >
        <SearchField.SearchIcon />
        <SearchField.Input className="w-full" placeholder="Search..." />
        <SearchField.ClearButton />
      </SearchField.Group>
    </SearchField>
  );
}
