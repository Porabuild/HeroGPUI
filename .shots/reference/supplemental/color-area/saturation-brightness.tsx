import React from "react";

import { ColorArea, parseColor } from "@heroui/react";
export default function Reference() {
  const [value, setValue] = React.useState(parseColor("#0085F5"));
  return (
    <div className="flex flex-col items-start gap-3">
      <ColorArea
        colorSpace="hsb"
        xChannel="saturation"
        yChannel="brightness"
        className="size-56"
        value={value}
        onChange={setValue}
      >
        <ColorArea.Thumb />
      </ColorArea>
      <p className="max-w-[720px] text-[14.5px] leading-6">
        Value: {value.toString("hex").toUpperCase()}
      </p>
    </div>
  );
}
