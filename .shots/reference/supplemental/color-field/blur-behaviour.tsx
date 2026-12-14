import React from "react";

import { ColorField, Label, Input } from "@heroui/react";
export default function Reference() {
  const [log, setLog] = React.useState("not blurred yet");
  return (
    <div className="flex flex-col w-64 gap-3">
      <ColorField
        className="w-64"
        defaultValue="#0085F5"
        onBlur={() => setLog("blur: focus left the field")}
      >
        <Label>Color</Label>
        <ColorField.Group>
          <ColorField.Input />
        </ColorField.Group>
      </ColorField>
      <Input aria-label="Blur log" readOnly value={log} />
    </div>
  );
}
