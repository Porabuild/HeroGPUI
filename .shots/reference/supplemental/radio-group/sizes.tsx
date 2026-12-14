import React from "react";

import { Radio, RadioGroup, Description } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col items-start gap-3">
      <RadioGroup
        aria-label="Small plan options"
        defaultValue="Free"
        className="[&_[data-slot=radio-control]]:size-4 text-xs"
      >
        {["Free", "Pro", "Enterprise"].map((plan, index) => (
          <Radio key={plan} value={plan}>
            <Radio.Content>
              <Radio.Control>
                <Radio.Indicator />
              </Radio.Control>
              {plan}
            </Radio.Content>
            {index < 2 && <Description>{100 * (index + 1)} messages</Description>}
          </Radio>
        ))}
      </RadioGroup>
      <RadioGroup aria-label="Medium plan options" defaultValue="Free">
        {["Free", "Pro", "Enterprise"].map((plan, index) => (
          <Radio key={plan} value={plan}>
            <Radio.Content>
              <Radio.Control>
                <Radio.Indicator />
              </Radio.Control>
              {plan}
            </Radio.Content>
            {index < 2 && <Description>{100 * (index + 1)} messages</Description>}
          </Radio>
        ))}
      </RadioGroup>
    </div>
  );
}
