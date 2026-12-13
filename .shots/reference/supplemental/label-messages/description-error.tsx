import React from "react";
import { Description, ErrorMessage } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Description>We will never share your address.</Description>
      <ErrorMessage>Enter a valid email address.</ErrorMessage>
    </div>
  );
}
