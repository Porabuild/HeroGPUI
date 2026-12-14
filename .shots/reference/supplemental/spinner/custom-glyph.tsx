import React from "react";
import { LoaderCircle } from "lucide-react";
import { Spinner } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex items-center gap-3 flex-wrap">
      <Spinner
        className="size-5 [&>svg]:size-4"
        render={(props) => (
          <span {...props}>
            <LoaderCircle aria-hidden />
          </span>
        )}
      />
      <Spinner
        size="lg"
        render={(props) => (
          <span {...props}>
            <LoaderCircle aria-hidden />
          </span>
        )}
      />
    </div>
  );
}
