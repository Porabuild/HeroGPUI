import React from "react";
import { Button, Tooltip } from "@heroui/react";
export default function Reference() {
  return (
    <Tooltip delay={0}>
      <Button variant="secondary">Long token</Button>
      <Tooltip.Content>
        https://example.com/a-really-long-unbroken-token-that-must-wrap-inside-the-tooltip
      </Tooltip.Content>
    </Tooltip>
  );
}
