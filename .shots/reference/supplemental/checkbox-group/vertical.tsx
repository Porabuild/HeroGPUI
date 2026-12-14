import React from "react";

import { CheckboxGroup, Checkbox, Label, Description } from "@heroui/react";
export default function Reference() {
  return (
    <CheckboxGroup defaultValue={["email"]}>
      <Label>Notifications</Label>
      <Description>Pick how we reach you.</Description>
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
    </CheckboxGroup>
  );
}
