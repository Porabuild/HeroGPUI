import React from "react";
import { Button } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Button>Tinted hover</Button>
      <Button variant="secondary">Variant resting fill</Button>
    </div>
  );
}
