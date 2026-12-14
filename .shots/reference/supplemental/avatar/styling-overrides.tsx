import React from "react";
import { Avatar } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Avatar style={{ borderRadius: "0 8px 8px 8px" }}>
        <Avatar.Fallback>JD</Avatar.Fallback>
      </Avatar>
    </div>
  );
}
