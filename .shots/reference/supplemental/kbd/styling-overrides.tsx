import React from "react";
import { Kbd } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Kbd style={{ borderRadius: 3 }}>
        <Kbd.Abbr keyValue="left" />
      </Kbd>
      <Kbd style={{ borderRadius: 3 }}>
        <Kbd.Abbr keyValue="right" />
      </Kbd>
      <Kbd style={{ borderRadius: 3 }}>
        <Kbd.Abbr keyValue="up" />
      </Kbd>
      <Kbd style={{ borderRadius: 3 }}>
        <Kbd.Abbr keyValue="down" />
      </Kbd>
      <Kbd style={{ borderRadius: 3 }}>
        <Kbd.Abbr keyValue="home" />
      </Kbd>
      <Kbd style={{ borderRadius: 3 }}>
        <Kbd.Abbr keyValue="end" />
      </Kbd>
    </div>
  );
}
