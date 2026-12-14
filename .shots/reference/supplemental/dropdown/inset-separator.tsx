import React from "react";

import { Button, Menu, Separator } from "@heroui/react";
export default function Reference() {
  const [open, setOpen] = React.useState(false);
  return (
    <div className="flex flex-col items-start gap-3">
      <Button onPress={() => setOpen(!open)}>Show menu</Button>
      {open && (
        <Menu aria-label="Actions" className="w-[200px]">
          <Menu.Item>Cut</Menu.Item>
          <Menu.Item>Copy</Menu.Item>
          <Separator className="mx-[15px]" />
          <Menu.Item>Paste</Menu.Item>
        </Menu>
      )}
    </div>
  );
}
