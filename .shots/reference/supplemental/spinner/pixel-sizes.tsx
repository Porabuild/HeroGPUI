import React from "react";
import { Spinner } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Spinner style={{ width: 12, height: 12 }} />
      <Spinner style={{ width: 14, height: 14 }} />
      <Spinner style={{ width: 20, height: 20 }} />
    </div>
  );
}
