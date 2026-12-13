import React from "react";
import { ScrollShadow } from "@heroui/react";
export default function Reference() {
  return (
    <ScrollShadow isEnabled={false} style={{ maxHeight: 140, fontSize: 14, lineHeight: "20px" }}>
      <div className="py-1">Row 1</div>
      <div className="py-1">Row 2</div>
      <div className="py-1">Row 3</div>
      <div className="py-1">Row 4</div>
      <div className="py-1">Row 5</div>
      <div className="py-1">Row 6</div>
      <div className="py-1">Row 7</div>
      <div className="py-1">Row 8</div>
      <div className="py-1">Row 9</div>
      <div className="py-1">Row 10</div>
    </ScrollShadow>
  );
}
