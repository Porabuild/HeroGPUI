import React from "react";
import { Typography } from "@heroui/react";
export default function Reference() {
  return (
    <div className="w-full max-w-xl flex flex-col gap-4">
      <Typography className="text-center">Centered against the measure</Typography>
      <Typography className="text-end">Aligned to the end</Typography>
      <Typography className="text-justify">
        Justify falls back to start alignment: gpui has no text-justify.
      </Typography>
      <Typography className="truncate w-[220px]">
        A long line that truncates to a single ellipsis at the edge of its 220px box instead of
        wrapping.
      </Typography>
    </div>
  );
}
