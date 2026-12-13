import React from "react";

import { Label, Slider } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Slider className="w-80" defaultValue={40}>
        <Label>Md</Label>
        <Slider.Output />
        <Slider.Track>
          <Slider.Fill />
          <Slider.Thumb />
        </Slider.Track>
      </Slider>
      <Slider className="w-80" defaultValue={40}>
        <Label>Sm</Label>
        <Slider.Output />
        <Slider.Track>
          <Slider.Fill />
          <Slider.Thumb className="size-3.5" />
        </Slider.Track>
      </Slider>
    </div>
  );
}
