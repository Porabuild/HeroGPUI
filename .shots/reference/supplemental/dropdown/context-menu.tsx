import React from "react";

import { Button } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <div className="flex flex-col w-[320px] h-[140px] items-center justify-center gap-3 rounded-xl border border-border text-muted">
        Right-click anywhere in this area<Button>Focus and press Shift+F10</Button>
      </div>
      <p className="max-w-[720px] text-[14.5px] leading-6">Last action: none yet</p>
    </div>
  );
}
