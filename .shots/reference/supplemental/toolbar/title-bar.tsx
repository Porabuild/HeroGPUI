import React from "react";
import { Minus, Square, X } from "lucide-react";
// Native window controls are represented at rest only.
import { Toolbar, Button } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <div className="w-[560px] overflow-hidden rounded-xl border border-border">
        <Toolbar className="h-9 gap-0 border-b border-border" aria-label="Untitled — HeroGPUI">
          <span className="flex-1 px-3 text-sm">Untitled — HeroGPUI</span>
          <Button variant="tertiary" size="sm">
            Share
          </Button>
          {[
            ["Minimize", Minus],
            ["Maximize", Square],
            ["Close", X],
          ].map(([label, Icon]) => (
            <Button
              variant="ghost"
              key={String(label)}
              aria-label={String(label)}
              isIconOnly
              className="w-[46px] rounded-none"
            >
              <Icon size={14} />
            </Button>
          ))}
        </Toolbar>
        <div className="h-24 bg-background" />
      </div>
      <p className="max-w-[720px] text-[14.5px] leading-6">Last window action: none yet</p>
    </div>
  );
}
