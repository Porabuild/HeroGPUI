import React from "react";

import { Button, toast } from "@heroui/react";
export default function Reference() {
  const notify = {
    Default: toast,
    Accent: toast.info,
    Success: toast.success,
    Warning: toast.warning,
    Danger: toast.danger,
  };
  return (
    <div className="flex flex-wrap gap-3 items-center justify-center">
      {(["Default", "Accent", "Success", "Warning", "Danger"] as const).map((name) => (
        <Button
          key={name}
          size="sm"
          variant="secondary"
          onPress={() =>
            notify[name](name + " toast", {
              description: "Pushed from the gallery.",
              timeout: 4000,
            })
          }
        >
          {name}
        </Button>
      ))}
    </div>
  );
}
