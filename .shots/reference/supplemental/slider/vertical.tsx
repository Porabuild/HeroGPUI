import React from "react";
import { Slider } from "@heroui/react";
export default function Reference() {
  return (
    <Slider orientation="vertical" aria-label="Volume" className="h-40" defaultValue={40}>
      <Slider.Track>
        <Slider.Fill />
        <Slider.Thumb />
      </Slider.Track>
    </Slider>
  );
}
