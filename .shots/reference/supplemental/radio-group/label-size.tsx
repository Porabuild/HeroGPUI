import React from "react";
import { Radio, RadioGroup } from "@heroui/react";
export default function Reference() {
  return (
    <RadioGroup aria-label="Plan" defaultValue="Free">
      <Radio value="Free">
        <Radio.Content style={{ fontSize: 16 }}>
          <Radio.Control>
            <Radio.Indicator />
          </Radio.Control>
          Free
        </Radio.Content>
      </Radio>
      <Radio value="Pro">
        <Radio.Content style={{ fontSize: 16 }}>
          <Radio.Control>
            <Radio.Indicator />
          </Radio.Control>
          Pro
        </Radio.Content>
      </Radio>
      <Radio value="Enterprise">
        <Radio.Content style={{ fontSize: 16 }}>
          <Radio.Control>
            <Radio.Indicator />
          </Radio.Control>
          Enterprise
        </Radio.Content>
      </Radio>
    </RadioGroup>
  );
}
