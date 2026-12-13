import React from "react";
// The browser has no separate native window presenter.
import { Button, Tooltip } from "@heroui/react";
export default function Reference() {
  return (
    <Tooltip>
      <Button variant="secondary">Separate window</Button>
      <Tooltip.Content>Shown in a separate non-focusing GPUI popup window</Tooltip.Content>
    </Tooltip>
  );
}
