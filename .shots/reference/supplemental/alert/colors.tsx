import React from "react";

import { Alert } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-full max-w-xl gap-4">
      <Alert status="default">
        <Alert.Indicator />
        <Alert.Content>
          <Alert.Title>Default alert</Alert.Title>
          <Alert.Description>Something worth reading happened.</Alert.Description>
        </Alert.Content>
      </Alert>
      <Alert status="accent">
        <Alert.Indicator />
        <Alert.Content>
          <Alert.Title>Accent alert</Alert.Title>
          <Alert.Description>Something worth reading happened.</Alert.Description>
        </Alert.Content>
      </Alert>
      <Alert status="success">
        <Alert.Indicator />
        <Alert.Content>
          <Alert.Title>Success alert</Alert.Title>
          <Alert.Description>Something worth reading happened.</Alert.Description>
        </Alert.Content>
      </Alert>
      <Alert status="warning">
        <Alert.Indicator />
        <Alert.Content>
          <Alert.Title>Warning alert</Alert.Title>
          <Alert.Description>Something worth reading happened.</Alert.Description>
        </Alert.Content>
      </Alert>
      <Alert status="danger">
        <Alert.Indicator />
        <Alert.Content>
          <Alert.Title>Danger alert</Alert.Title>
          <Alert.Description>Something worth reading happened.</Alert.Description>
        </Alert.Content>
      </Alert>
    </div>
  );
}
