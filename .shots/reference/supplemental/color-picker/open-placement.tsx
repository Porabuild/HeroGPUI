import React from "react";
import { parseColor, ColorPicker, ColorSwatch, ColorArea, ColorSlider, Label } from "@heroui/react";

// The gallery holds this panel open and puts the hex value in both the
// trigger and the readout. The sliders have accessible names and no headers.
export default function Reference() {
  const [color, setColor] = React.useState(() => parseColor("#0085F5"));
  const value = color.toString("hex").toUpperCase();
  return (
    <div className="flex flex-col gap-2">
      <Label>Accent</Label>
      <ColorPicker value={color} onChange={setColor}>
        <ColorPicker.Trigger aria-label="Accent">
          <ColorSwatch size="sm" />
          {value}
        </ColorPicker.Trigger>
        <ColorPicker.Popover isOpen placement="bottom start">
          <ColorArea
            aria-label="Color area"
            colorSpace="hsb"
            xChannel="saturation"
            yChannel="brightness"
            className="w-60 max-w-none h-40"
          >
            <ColorArea.Thumb />
          </ColorArea>
          <ColorSlider aria-label="Hue" channel="hue" colorSpace="hsb" className="w-60">
            <ColorSlider.Track>
              <ColorSlider.Thumb />
            </ColorSlider.Track>
          </ColorSlider>
          <ColorSlider aria-label="Alpha" channel="alpha" colorSpace="hsb" className="w-60">
            <ColorSlider.Track>
              <ColorSlider.Thumb />
            </ColorSlider.Track>
          </ColorSlider>
          <span className="text-xs text-muted font-mono">{value}</span>
        </ColorPicker.Popover>
      </ColorPicker>
    </div>
  );
}
