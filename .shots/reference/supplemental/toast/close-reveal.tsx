import React from "react";

import { Button, toast } from "@heroui/react";
export default function Reference() {
  return (
    <Button
      variant="secondary"
      size="sm"
      onPress={() =>
        toast("Hover or tab to reveal close", {
          description: "The close control fades in at the card corner.",
          timeout: 0,
        })
      }
    >
      Push persistent toast
    </Button>
  );
}
