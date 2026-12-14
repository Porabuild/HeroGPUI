import React from "react";

import { Label, Slider } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Slider className="w-80" defaultValue={0.5} maxValue={1} step={0.01}>
        <Label>Preview playing</Label>
        <Slider.Output />
        <Slider.Track>
          <Slider.Fill />
          <Slider.Thumb />
        </Slider.Track>
      </Slider>
      <Slider
        className="w-80"
        defaultValue={1}
        aria-label="Zoom"
        minValue={0.25}
        maxValue={2}
        step={0.25}
      >
        <Slider.Output />
        <Slider.Track>
          <Slider.Fill />
          <Slider.Thumb />
        </Slider.Track>
      </Slider>
    </div>
  );
}
