import React from "react";

import { Chip } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex items-center gap-3 flex-wrap">
      <Chip color="default">Default</Chip>
      <Chip color="accent">Accent</Chip>
      <Chip color="success">Success</Chip>
      <Chip color="warning">Warning</Chip>
      <Chip color="danger">Danger</Chip>
    </div>
  );
}
