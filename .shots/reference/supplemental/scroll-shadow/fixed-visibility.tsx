import React from "react";
import {ScrollShadow} from "@heroui/react";

export default function Reference() {
  return (
    <div className="flex w-full max-w-sm flex-col gap-4">
      {(["both", "top"] as const).map((visibility) => (
        <div key={visibility} className="flex flex-col gap-2">
          <span className="text-xs text-muted">{visibility === "both" ? "Both edges, always" : "Top only"}</span>
          <ScrollShadow className="max-h-[120px] p-4" visibility={visibility}>
            <div className="space-y-4">
              {Array.from({length: 10}, (_, i) => (
                <p key={i}>
                  Lorem ipsum dolor sit amet, consectetur adipiscing elit. Nullam pulvinar risus non
                  risus hendrerit venenatis. Pellentesque sit amet hendrerit risus, sed porttitor quam.
                  Morbi accumsan cursus enim, sed ultricies sapien.
                </p>
              ))}
            </div>
          </ScrollShadow>
        </div>
      ))}
    </div>
  );
}
