import React from "react";

import { ColorSwatch } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex items-center gap-3 flex-wrap">
      {[1, 0.5, 0.15].map((alpha) => (
        <ColorSwatch key={alpha} color={"rgba(0,133,245," + alpha + ")"} size="lg" />
      ))}
    </div>
  );
}
