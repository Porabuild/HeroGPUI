import React from "react";

import { TextField, Input, Label, FieldError, InputGroup, CloseButton } from "@heroui/react";
export default function Reference() {
  const [name, setName] = React.useState("Ada");
  return (
    <div className="flex flex-col w-64 gap-3">
      <TextField isRequired>
        <Label>Required</Label>
        <Input placeholder="Enter a value" />
      </TextField>
      <TextField isInvalid>
        <Label>Invalid</Label>
        <Input placeholder="Taken name" />
        <FieldError>That name is taken.</FieldError>
      </TextField>
      <TextField isDisabled>
        <Label>Disabled</Label>
        <Input placeholder="Unavailable" />
      </TextField>
      <TextField value={name} onChange={setName}>
        <Label>Clearable</Label>
        <InputGroup>
          <InputGroup.Input placeholder="Ada Lovelace" />
          {name && (
            <InputGroup.Suffix>
              <CloseButton
                aria-label="Clear input"
                className="hover:bg-accent-soft"
                onPress={() => setName("")}
              />
            </InputGroup.Suffix>
          )}
        </InputGroup>
      </TextField>
    </div>
  );
}
