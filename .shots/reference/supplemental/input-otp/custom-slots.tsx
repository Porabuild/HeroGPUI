import React from "react";

import { InputOTP } from "@heroui/react";
export default function Reference() {
  const [code, setCode] = React.useState("");
  return (
    <InputOTP aria-label="Verification code" maxLength={4} value={code} onChange={setCode}>
      <InputOTP.Group className="gap-2">
        {[0, 1, 2, 3].map((index) => (
          <div key={index} className="relative">
            <InputOTP.Slot index={index} className="text-transparent" />
            <div className="absolute inset-0 flex flex-col items-center justify-center text-[11px]">
              <span>{code[index] ?? "·"}</span>
              <span>#{index}</span>
            </div>
          </div>
        ))}
      </InputOTP.Group>
    </InputOTP>
  );
}
