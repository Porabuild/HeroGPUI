import React from "react";

import { Button, toast } from "@heroui/react";
export default function Reference() {
  return (
    <Button
      variant="secondary"
      onPress={() =>
        toast("Item archived", {
          description: "Undo restores the item.",
          timeout: 0,
          actionProps: {
            children: "Undo",
            onPress: () =>
              toast.success("Restored", { description: "The action ran.", timeout: 0 }),
          },
        })
      }
    >
      Show actionable toast
    </Button>
  );
}
