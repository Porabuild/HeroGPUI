import React from "react";
import { Button } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <div className="flex gap-2 w-[400px]">
        <Button className="grow">Fill</Button>
        <Button className="grow">Shares too</Button>
        <Button>Fixed</Button>
      </div>
    </div>
  );
}
