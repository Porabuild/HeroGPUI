import React from "react";
import { ToggleButton } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <ToggleButton style={{ borderRadius: "0 8px 8px 8px" }}>Bold</ToggleButton>
    </div>
  );
}
