import React from "react";
import { Button } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Button style={{ fontWeight: 600, fontSize: 18 }}>18px SemiBold</Button>
      <Button style={{ fontWeight: 500, fontSize: 12 }}>12px medium</Button>
    </div>
  );
}
