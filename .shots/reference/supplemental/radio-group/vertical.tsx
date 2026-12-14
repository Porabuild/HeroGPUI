import React from "react";

import { Radio, RadioGroup } from "@heroui/react";
export default function Reference() {
  return (
    <RadioGroup aria-label="Subscription plan" defaultValue="Free">
      {["Free", "Pro", "Enterprise"].map((plan, index) => (
        <Radio key={plan} value={plan}>
          <Radio.Content>
            <Radio.Control>
              <Radio.Indicator />
            </Radio.Control>
            {plan}
          </Radio.Content>
        </Radio>
      ))}
    </RadioGroup>
  );
}
