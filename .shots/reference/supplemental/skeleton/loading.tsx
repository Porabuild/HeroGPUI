import React from "react";

import { Skeleton } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <Skeleton className="w-[320px] h-4" />
      <Skeleton className="w-[260px] h-4" />
      <Skeleton className="w-[180px] h-4" />
    </div>
  );
}
