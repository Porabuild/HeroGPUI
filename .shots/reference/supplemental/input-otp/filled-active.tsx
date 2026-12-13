import React from "react";

import { InputOTP } from "@heroui/react";
export default function Reference() {
  return (
    <InputOTP aria-label="Verification code" maxLength={6} defaultValue="123" autoFocus>
      <InputOTP.Group className="gap-2">
        {[0, 1, 2, 3, 4, 5].map((index) => (
          <InputOTP.Slot index={index} key={index} />
        ))}
      </InputOTP.Group>
    </InputOTP>
  );
}
