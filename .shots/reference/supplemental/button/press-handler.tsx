import React from "react";
import { Button } from "@heroui/react";
export default function Reference() {
  const [count, setCount] = React.useState(0);
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Button onPress={() => setCount((n) => n + 1)}>Pressed {count} times</Button>
    </div>
  );
}
