import React from "react";
// Resting layout only. ResizablePanelGroup is a native extension.
import { Separator } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <div className="grid w-[560px] h-[240px] grid-cols-[30fr_8px_70fr] overflow-hidden rounded-xl border border-border">
        <div className="p-3 text-sm text-muted">Sidebar</div>
        <Separator orientation="vertical" className="justify-self-center" />
        <div className="grid grid-rows-[65fr_8px_35fr]">
          <div className="p-3 text-sm text-muted">Editor</div>
          <Separator className="self-center" />
          <div className="p-3 text-sm text-muted">Terminal</div>
        </div>
      </div>
      <p className="max-w-[720px] text-[14.5px] leading-6">Sidebar and main, in percent: 30, 70</p>
    </div>
  );
}
