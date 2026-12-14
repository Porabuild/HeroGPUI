import React from "react";

import { Button, Menu } from "@heroui/react";
export default function Reference() {
  const [open, setOpen] = React.useState(false);
  return (
    <div className="flex flex-col items-start gap-3">
      <Button onPress={() => setOpen(!open)}>Show menu</Button>
      {open && (
        <Menu aria-label="Actions" className="w-[180px]">
          <Menu.Item className="h-7 px-2 py-0.5 text-xs">Tools</Menu.Item>
        </Menu>
      )}
    </div>
  );
}
