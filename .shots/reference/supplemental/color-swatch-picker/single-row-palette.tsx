import React from "react";

import { ColorSwatchPicker } from "@heroui/react";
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
    <ColorSwatchPicker
      aria-label="Colors"
      defaultValue="#0085F5"
      size="xs"
      variant="square"
      className="w-[230px] gap-1 flex-nowrap justify-between"
    >
      {palette.map((color) => (
        <ColorSwatchPicker.Item key={color} color={color}>
          <ColorSwatchPicker.Swatch />
          <ColorSwatchPicker.Indicator />
        </ColorSwatchPicker.Item>
      ))}
    </ColorSwatchPicker>
  );
}
