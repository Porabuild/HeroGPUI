import React from "react";
import { Typography } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col gap-3 items-start">
      <Typography className="text-foreground">Default foreground</Typography>
      <Typography className="text-muted">Muted foreground</Typography>
      <Typography className="font-medium">Medium body</Typography>
      <Typography className="font-semibold">Semibold body</Typography>
      <Typography className="font-bold">Bold body</Typography>
    </div>
  );
}
