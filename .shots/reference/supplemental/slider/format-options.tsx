import React from "react";

import { Label, Slider } from "@heroui/react";
export default function Reference() {
  return (
    <Slider
      className="w-80"
      defaultValue={40}
      formatOptions={{ style: "currency", currency: "EUR" }}
    >
      <Label>Budget</Label>
      <Slider.Output />
      <Slider.Track>
        <Slider.Fill />
        <Slider.Thumb />
      </Slider.Track>
    </Slider>
  );
}
