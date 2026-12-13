import React from "react";

import { Label, Slider } from "@heroui/react";
export default function Reference() {
  return (
    <Slider className="w-80" defaultValue={[25, 75]}>
      <Label>Price range</Label>
      <Slider.Output />
      <Slider.Track>
        <Slider.Fill />
        {[0, 1].map((index) => (
          <Slider.Thumb
            key={index}
            index={index}
            className="size-[18px] rounded-full border-2 border-white bg-accent"
          >
            {({ state }) => (
              <span className="absolute -top-5 text-[11px]">{state.values[index]}</span>
            )}
          </Slider.Thumb>
        ))}
      </Slider.Track>
    </Slider>
  );
}
