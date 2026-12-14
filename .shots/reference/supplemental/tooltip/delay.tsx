import React from "react";
import { Button, Tooltip } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Tooltip delay={0}>
        <Button variant="primary">No delay</Button>
        <Tooltip.Content>Opens at once</Tooltip.Content>
      </Tooltip>
      <Tooltip delay={500}>
        <Button variant="primary">500ms</Button>
        <Tooltip.Content>Waits half a second</Tooltip.Content>
      </Tooltip>
    </div>
  );
}
