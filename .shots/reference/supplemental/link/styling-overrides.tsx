import React from "react";
import { Link } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Link href="#" style={{ borderRadius: 4, background: "#22c55e33" }}>
        Hover to see the underline
      </Link>
    </div>
  );
}
