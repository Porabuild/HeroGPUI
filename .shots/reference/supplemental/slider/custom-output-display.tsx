import React from "react";

import { Label, Slider, Chip } from "@heroui/react";
export default function Reference() {
  return (
    <Slider className="w-80" defaultValue={40}>
      <Label>Brightness</Label>
      <Slider.Output>
        {({ state }) => (
          <Chip variant="soft" color="accent" className="rounded text-xs">
            {state.values[0]}% ({state.getThumbValueLabel(0)})
          </Chip>
        )}
      </Slider.Output>
      <Slider.Track>
        <Slider.Fill />
        <Slider.Thumb />
      </Slider.Track>
    </Slider>
  );
}
