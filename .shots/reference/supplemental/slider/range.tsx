import React from "react";
import { Label, Slider } from "@heroui/react";
export default function Reference() {
  return (
    <Slider className="w-[320px]" defaultValue={[20, 70]}>
      <Label>Price range</Label>
      <Slider.Track>
        <Slider.Fill />
        <Slider.Thumb index={0} />
        <Slider.Thumb index={1} />
      </Slider.Track>
    </Slider>
  );
}
