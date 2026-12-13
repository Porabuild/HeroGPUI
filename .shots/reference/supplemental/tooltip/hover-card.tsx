import React from "react";
// Resting trigger comparison only. Tooltip does not implement the native HoverCard scope.
import { Button, Tooltip, Avatar, Link } from "@heroui/react";
export default function Reference() {
  return (
    <Tooltip>
      <Button variant="tertiary">@jane</Button>
      <Tooltip.Content aria-label="Jane Doe’s profile">
        <div className="flex w-72 items-start gap-3">
          <Avatar>
            <Avatar.Fallback>JD</Avatar.Fallback>
          </Avatar>
          <div className="flex flex-col items-start gap-1">
            <b>Jane Doe</b>
            <p>Design engineer. Builds the component library and its docs.</p>
            <Link href="#">View profile</Link>
          </div>
        </div>
      </Tooltip.Content>
    </Tooltip>
  );
}
