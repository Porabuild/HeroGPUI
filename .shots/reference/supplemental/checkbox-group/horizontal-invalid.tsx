import React from "react";

import { CheckboxGroup, Checkbox, Label, Description, FieldError } from "@heroui/react";
export default function Reference() {
  return (
    <CheckboxGroup defaultValue={["email"]} className="w-[320px] flex-row flex-wrap" isInvalid>
      <Label>Channels</Label>
      <Checkbox value="email">
        <Checkbox.Content>
          <Checkbox.Control>
            <Checkbox.Indicator />
          </Checkbox.Control>
          Email
        </Checkbox.Content>
        <Description>Product news and offers</Description>
      </Checkbox>
      <Checkbox value="sms">
        <Checkbox.Content>
          <Checkbox.Control>
            <Checkbox.Indicator />
          </Checkbox.Control>
          SMS
        </Checkbox.Content>
      </Checkbox>
      <Checkbox value="push" isDisabled>
        <Checkbox.Content>
          <Checkbox.Control>
            <Checkbox.Indicator />
          </Checkbox.Control>
          Push
        </Checkbox.Content>
      </Checkbox>
      <FieldError>Choose at least two channels.</FieldError>
    </CheckboxGroup>
  );
}
