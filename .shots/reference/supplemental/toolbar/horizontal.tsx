import React from "react";

import {
  Toolbar,
  ToggleButtonGroup,
  ToggleButton,
  ButtonGroup,
  Button,
  Separator,
} from "@heroui/react";
export default function Reference() {
  return (
    <Toolbar aria-label="Text formatting">
      <ToggleButtonGroup selectionMode="multiple" aria-label="Text style">
        <ToggleButton id="bold">B</ToggleButton>
        <ToggleButton id="italic">
          <ToggleButtonGroup.Separator />I
        </ToggleButton>
      </ToggleButtonGroup>
      <Separator orientation="vertical" />
      <ButtonGroup variant="tertiary" size="sm">
        <Button>Copy</Button>
        <Button>
          <ButtonGroup.Separator />
          Cut
        </Button>
      </ButtonGroup>
    </Toolbar>
  );
}
