import React from "react";
import { Label, Slider } from "@heroui/react";
export default function Reference() {
  return (
    <Slider className="w-[320px]" defaultValue={100} minValue={0} maxValue={200}>
      <Label>Storage</Label>
      <Slider.Output />
      <Slider.Track>
        <Slider.Fill />
        <Slider.Thumb />
      </Slider.Track>
    </Slider>
  );
}
