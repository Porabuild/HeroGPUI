import React from "react";
import { Button, Tooltip } from "@heroui/react";
export default function Reference() {
  return (
    <Tooltip delay={0}>
      <Button variant="secondary">Naming tokens</Button>
      <Tooltip.Content>
        name — the identifier, kind — the token class, scope — where it resolves
      </Tooltip.Content>
    </Tooltip>
  );
}
