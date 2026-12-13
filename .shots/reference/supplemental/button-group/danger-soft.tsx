import React from "react";

import { Button, ButtonGroup } from "@heroui/react";
export default function Reference() {
  return (
    <ButtonGroup variant="danger-soft">
      <Button>First</Button>
      <Button>
        <ButtonGroup.Separator />
        Second
      </Button>
      <Button>
        <ButtonGroup.Separator />
        Third
      </Button>
    </ButtonGroup>
  );
}
