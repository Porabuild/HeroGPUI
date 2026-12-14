import React from "react";

import { Button, Kbd } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Button variant="secondary">
        Open command palette
        <div className="flex gap-0.5">
          <Kbd>⌘</Kbd>
          <Kbd>K</Kbd>
        </div>
      </Button>
      <p className="max-w-[720px] text-[14.5px] leading-6">Last command: none yet</p>
    </div>
  );
}
