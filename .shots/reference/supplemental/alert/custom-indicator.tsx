import React from "react";
import { Info } from "lucide-react";
import { Alert } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-full max-w-xl gap-4">
      <Alert status="warning">
        <Alert.Indicator>
          <Info size={16} className="text-foreground" />
        </Alert.Indicator>
        <Alert.Content>
          <Alert.Title>Review required</Alert.Title>
          <Alert.Description>
            A caller-owned warning mark stays inside the pinned indicator box.
          </Alert.Description>
        </Alert.Content>
      </Alert>
    </div>
  );
}
