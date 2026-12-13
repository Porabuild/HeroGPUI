import React from "react";
import { CircleX, X } from "lucide-react";
import { CloseButton } from "@heroui/react";
export default function Reference() {
  return (
    <CloseButton>
      {({ isPressed, isHovered, isFocused }) =>
        isPressed ? (
          <CircleX size={16} />
        ) : (
          <X className={isHovered || isFocused ? "text-foreground" : "text-muted"} size={16} />
        )
      }
    </CloseButton>
  );
}
