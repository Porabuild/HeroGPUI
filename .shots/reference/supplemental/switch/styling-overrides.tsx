import React from "react";

import { Switch } from "@heroui/react";
export default function Reference() {
  return (
    <Switch>
      <Switch.Content>
        <Switch.Control className="scale-75 hover:bg-accent-soft-hover">
          <Switch.Thumb />
        </Switch.Control>
        Enable notifications
      </Switch.Content>
    </Switch>
  );
}
