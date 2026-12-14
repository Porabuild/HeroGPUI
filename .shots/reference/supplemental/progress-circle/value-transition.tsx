import React from "react";

import { Button, ProgressCircle } from "@heroui/react";
export default function Reference() {
  const [value, setValue] = React.useState(25);
  const next = value === 25 ? 85 : 25;
  return (
    <div className="flex items-center gap-3 flex-wrap">
      <ProgressCircle aria-label="Loading" value={value}>
        <ProgressCircle.Track>
          <ProgressCircle.TrackCircle />
          <ProgressCircle.FillCircle />
        </ProgressCircle.Track>
      </ProgressCircle>
      <Button size="sm" variant="secondary" onPress={() => setValue(next)}>
        Show {next}%
      </Button>
    </div>
  );
}
