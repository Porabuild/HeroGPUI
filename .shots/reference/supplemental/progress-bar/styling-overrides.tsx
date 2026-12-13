import React from "react";
import { Label, ProgressBar } from "@heroui/react";
export default function Reference() {
  return (
    <ProgressBar className="w-64" value={65}>
      <Label>Uploading</Label>
      <ProgressBar.Output />
      <ProgressBar.Track style={{ borderRadius: 4 }}>
        <ProgressBar.Fill />
      </ProgressBar.Track>
    </ProgressBar>
  );
}
