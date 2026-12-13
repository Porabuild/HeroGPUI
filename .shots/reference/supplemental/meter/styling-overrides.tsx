import React from "react";
import { Label, Meter } from "@heroui/react";
export default function Reference() {
  return (
    <Meter className="w-64" value={60}>
      <Label>Disk usage</Label>
      <Meter.Output />
      <Meter.Track style={{ borderRadius: 4 }}>
        <Meter.Fill />
      </Meter.Track>
    </Meter>
  );
}
