import React from "react";

import { ColorSlider, Label, parseColor } from "@heroui/react";
export default function Reference() {
  const [value, setValue] = React.useState(parseColor("#0085F5").toFormat("hsb"));
  return (
    <div className="flex flex-col items-start gap-3">
      <ColorSlider
        channel="hue"
        colorSpace="hsb"
        className="w-60"
        value={value}
        onChange={setValue}
      >
        <Label>Hue</Label>
        <ColorSlider.Output>
          {({ defaultChildren }) => (
            <span className="flex gap-1.5 items-center">
              <span
                className="rounded-full size-2.5"
                style={{ backgroundColor: value.toString("css") }}
              />
              {defaultChildren}
            </span>
          )}
        </ColorSlider.Output>
        <ColorSlider.Track>
          <ColorSlider.Thumb />
        </ColorSlider.Track>
      </ColorSlider>
      <ColorSlider
        channel="saturation"
        colorSpace="hsb"
        className="w-60"
        value={value}
        onChange={setValue}
      >
        <Label>Saturation</Label>
        <ColorSlider.Output>
          {({ defaultChildren }) => (
            <span className="flex gap-1.5 items-center">
              <span
                className="rounded-full size-2.5"
                style={{ backgroundColor: value.toString("css") }}
              />
              {defaultChildren}
            </span>
          )}
        </ColorSlider.Output>
        <ColorSlider.Track>
          <ColorSlider.Thumb />
        </ColorSlider.Track>
      </ColorSlider>
      <ColorSlider
        channel="brightness"
        colorSpace="hsb"
        className="w-60"
        value={value}
        onChange={setValue}
      >
        <Label>Brightness</Label>
        <ColorSlider.Output>
          {({ defaultChildren }) => (
            <span className="flex gap-1.5 items-center">
              <span
                className="rounded-full size-2.5"
                style={{ backgroundColor: value.toString("css") }}
              />
              {defaultChildren}
            </span>
          )}
        </ColorSlider.Output>
        <ColorSlider.Track>
          <ColorSlider.Thumb />
        </ColorSlider.Track>
      </ColorSlider>
      <ColorSlider
        channel="alpha"
        colorSpace="hsb"
        className="w-60"
        value={value}
        onChange={setValue}
      >
        <Label>Alpha</Label>
        <ColorSlider.Output>
          {({ defaultChildren }) => (
            <span className="flex gap-1.5 items-center">
              <span
                className="rounded-full size-2.5"
                style={{ backgroundColor: value.toString("css") }}
              />
              {defaultChildren}
            </span>
          )}
        </ColorSlider.Output>
        <ColorSlider.Track>
          <ColorSlider.Thumb />
        </ColorSlider.Track>
      </ColorSlider>
    </div>
  );
}
