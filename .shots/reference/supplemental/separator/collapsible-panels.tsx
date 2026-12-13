import React from "react";
// Resting layout only. ResizablePanelGroup is a native extension.
import { Separator } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <div className="grid w-[560px] h-[200px] grid-cols-[25fr_8px_75fr] overflow-hidden rounded-xl border border-border">
        <div className="p-3 text-sm text-muted">Sidebar</div>
        <Separator orientation="vertical" className="justify-self-center" />
        <div className="p-3 text-sm text-muted">Main</div>
      </div>
      <p className="max-w-[720px] text-[14.5px] leading-6">
        Last settled layout, in percent: 25, 75
      </p>
    </div>
  );
}
