import React from "react";

import { Chip } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex items-center gap-3 flex-wrap">
      <Chip size="sm">Small</Chip>
      <Chip size="md">Medium</Chip>
      <Chip size="lg">Large</Chip>
    </div>
  );
}
