import React from "react";

import { ColorPicker, ColorSwatch, ColorArea, ColorSlider, Label } from "@heroui/react";
export default function Reference() {
  return (
    <ColorPicker defaultValue="#0085F5">
      <ColorPicker.Trigger>
        <ColorSwatch size="lg" />
        <Label>Accent</Label>
      </ColorPicker.Trigger>
      <ColorPicker.Popover isOpen placement="bottom start" className="font-mono">
        <ColorArea
          colorSpace="hsb"
          xChannel="saturation"
          yChannel="brightness"
          className="w-60 h-40"
        >
          <ColorArea.Thumb />
        </ColorArea>
        <ColorSlider channel="hue" colorSpace="hsb" className="w-60">
          <Label>Hue</Label>
          <ColorSlider.Output />
          <ColorSlider.Track>
            <ColorSlider.Thumb />
          </ColorSlider.Track>
        </ColorSlider>
        <ColorSlider channel="alpha" colorSpace="hsb" className="w-60">
          <Label>Alpha</Label>
          <ColorSlider.Output />
          <ColorSlider.Track>
            <ColorSlider.Thumb />
          </ColorSlider.Track>
        </ColorSlider>
      </ColorPicker.Popover>
    </ColorPicker>
  );
}
