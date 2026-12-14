import React from "react";

import { Label, Slider } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Slider className="w-80" defaultValue={40} step={10}>
        <Label>Step 10</Label>
        <Slider.Output />
        <Slider.Track>
          <Slider.Fill />
          <Slider.Thumb />
        </Slider.Track>
      </Slider>
      <Slider className="w-80" defaultValue={40} isDisabled>
        <Label>Disabled</Label>
        <Slider.Track>
          <Slider.Fill />
          <Slider.Thumb />
        </Slider.Track>
      </Slider>
    </div>
  );
}
