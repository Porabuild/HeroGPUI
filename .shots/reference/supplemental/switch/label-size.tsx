import React from "react";
import { Switch } from "@heroui/react";
export default function Reference() {
  return (
    <Switch defaultSelected>
      <Switch.Content style={{ fontSize: 16 }}>
        <Switch.Control>
          <Switch.Thumb />
        </Switch.Control>
        Larger label
      </Switch.Content>
    </Switch>
  );
}
