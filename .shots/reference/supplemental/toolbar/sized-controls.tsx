import React from "react";

import { Toolbar, Button, ToggleButton, Separator } from "@heroui/react";
export default function Reference() {
  return (
    <Toolbar aria-label="Formatting">
      <Button variant="tertiary" size="sm">
        Undo
      </Button>
      <Button variant="tertiary" size="sm">
        Redo
      </Button>
      <Separator orientation="vertical" />
      <ToggleButton size="sm">Bold</ToggleButton>
    </Toolbar>
  );
}
