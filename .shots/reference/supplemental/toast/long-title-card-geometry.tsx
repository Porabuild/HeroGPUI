import React from "react";

import { Button, toast } from "@heroui/react";
export default function Reference() {
  return (
    <Button
      variant="secondary"
      size="sm"
      onPress={() =>
        toast(
          "A notification title that intentionally spans multiple lines so the Toast card keeps all content readable",
          { description: "The close button stays anchored to the card corner.", timeout: 8000 },
        )
      }
    >
      Push a long title
    </Button>
  );
}
