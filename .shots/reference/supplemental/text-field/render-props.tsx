import React from "react";

import { Label, TextField, Input } from "@heroui/react";
export default function Reference() {
  const [focus, setFocus] = React.useState(false);
  return (
    <TextField className="w-64" defaultValue="Ada" isRequired onFocusChange={setFocus}>
      {({ isRequired, isInvalid }) => (
        <>
          <Label>
            {isRequired ? "required" : "optional"} · {isInvalid ? "invalid" : "valid"} ·{" "}
            {focus ? "focused" : "unfocused"}
          </Label>
          <Input placeholder="Enter your email" />
        </>
      )}
    </TextField>
  );
}
