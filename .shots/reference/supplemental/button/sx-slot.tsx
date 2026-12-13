import React from "react";
import { Button } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Button style={{ width: 200, height: 56 }}>200x56</Button>
      <Button style={{ background: "orange", color: "black" }}>Orange</Button>
      <Button style={{ background: "#7828c8", borderRadius: 12, color: "white" }}>
        Direct Styled
      </Button>
    </div>
  );
}
