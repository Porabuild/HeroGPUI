import React from "react";
import { Label } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Label>Email</Label>
      <Label isRequired>Email</Label>
      <Label isInvalid>Email</Label>
      <Label isDisabled>Email</Label>
    </div>
  );
}
