import React from "react";

import { Alert } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-full max-w-xl gap-4">
      <Alert status="default" className="rounded-lg">
        <Alert.Indicator />
        <Alert.Content>
          <Alert.Title>New features available</Alert.Title>
          <Alert.Description>
            Check out our latest updates including dark mode support and improved accessibility
            features.
          </Alert.Description>
        </Alert.Content>
      </Alert>
    </div>
  );
}
