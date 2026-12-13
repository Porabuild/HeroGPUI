import React from "react";

import { Badge, Avatar } from "@heroui/react";
export default function Reference() {
  return (
    <Badge.Anchor>
      <Avatar>
        <Avatar.Fallback>JD</Avatar.Fallback>
      </Avatar>
      <Badge color="danger" size="sm" className="text-sm rounded">
        5
      </Badge>
    </Badge.Anchor>
  );
}
