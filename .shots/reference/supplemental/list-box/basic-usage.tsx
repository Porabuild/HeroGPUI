import React from "react";
import { Label, Description, ListBox } from "@heroui/react";
export default function Reference() {
  return (
    <ListBox className="w-[280px]" aria-label="Users" selectionMode="single">
      {["Bob", "Alice"].map((name) => (
        <ListBox.Item key={name} id={name.toLowerCase()} textValue={name}>
          <div className="flex flex-col">
            <Label>{name}</Label>
            <Description>{name.toLowerCase()}@example.com</Description>
          </div>
          <ListBox.ItemIndicator />
        </ListBox.Item>
      ))}
    </ListBox>
  );
}
