import React from "react";

import { Button, ButtonGroup } from "@heroui/react";
export default function Reference() {
  return (
    <ButtonGroup variant="secondary">
      <Button>Day</Button>
      <Button>
        <ButtonGroup.Separator />
        Week
      </Button>
      <Button>
        <ButtonGroup.Separator />
        Month
      </Button>
    </ButtonGroup>
  );
}
