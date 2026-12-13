import React from "react";

import { Alert, CloseButton, Button } from "@heroui/react";
export default function Reference() {
  const [visible, setVisible] = React.useState(true);
  return (
    <div className="flex flex-col w-full max-w-xl gap-4">
      {visible ? (
        <Alert status="success">
          <Alert.Indicator />
          <Alert.Content>
            <Alert.Title>Saved</Alert.Title>
            <Alert.Description>Your changes are live.</Alert.Description>
          </Alert.Content>
          <CloseButton onPress={() => setVisible(false)} />
        </Alert>
      ) : (
        <Button size="sm" variant="tertiary" onPress={() => setVisible(true)}>
          Bring it back
        </Button>
      )}
    </div>
  );
}
