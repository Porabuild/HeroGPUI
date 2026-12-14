import React from "react";
import { Heart } from "lucide-react";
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
    <ColorSwatchPicker aria-label="Colors" defaultValue="#0085F5" size="xl">
      {palette.map((color) => (
        <ColorSwatchPicker.Item key={color} color={color}>
          {({ isSelected, isPressed }) => (
            <div
              className="size-full rounded-lg"
              style={{ backgroundColor: color, opacity: isPressed ? 0.65 : 1 }}
            >
              {isSelected && <Heart size={12} fill="white" color="white" />}
            </div>
          )}
        </ColorSwatchPicker.Item>
      ))}
    </ColorSwatchPicker>
  );
}
