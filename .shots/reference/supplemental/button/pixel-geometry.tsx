import React from "react";
import { Button } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Button style={{ width: 200, height: 56 }}>200 x 56</Button>
      <Button style={{ paddingInline: 32 }}>Roomy</Button>
      <Button style={{ minWidth: 160 }}>Min 160</Button>
    </div>
  );
}
