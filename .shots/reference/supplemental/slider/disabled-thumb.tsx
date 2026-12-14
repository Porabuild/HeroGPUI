import React from "react";

import { Label, Slider } from "@heroui/react";
export default function Reference() {
  return (
    <Slider className="w-80" defaultValue={[20, 70]}>
      <Label>Price range</Label>
      <Slider.Track>
        <Slider.Fill />
        <Slider.Thumb index={0} isDisabled />
        <Slider.Thumb index={1} />
      </Slider.Track>
    </Slider>
  );
}
