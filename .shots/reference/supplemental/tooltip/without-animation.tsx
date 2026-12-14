import React from "react";
import { Button, Tooltip } from "@heroui/react";
export default function Reference() {
  return (
    <Tooltip delay={0}>
      <Button variant="secondary">Instant</Button>
      <Tooltip.Content>No transition</Tooltip.Content>
    </Tooltip>
  );
}
