import React from "react";

import { ColorSwatch } from "@heroui/react";
export default function Reference() {
  const palette = [
    "#0085F5",
    "#17C964",
    "#F5A524",
    "#F31260",
    "#7828C8",
    "#0E8AAA",
    "#71717A",
    "#18181B",
  ];
  return (
    <div className="flex items-center gap-3 flex-wrap">
      {palette.map((color) => (
        <ColorSwatch key={color} color={color} size="lg" />
      ))}
    </div>
  );
}
