import React from "react";

import { Select, Label, ListBox, Virtualizer, ListLayout } from "@heroui/react";
export default function Reference() {
  const first = [
    "Emma",
    "Liam",
    "Olivia",
    "Noah",
    "Ava",
    "James",
    "Sophia",
    "Oliver",
    "Isabella",
    "Lucas",
    "Mia",
    "Ethan",
    "Charlotte",
    "Mason",
    "Amelia",
    "Logan",
    "Harper",
    "Alexander",
    "Ella",
    "Benjamin",
  ];
  const last = [
    "Smith",
    "Johnson",
    "Williams",
    "Brown",
    "Jones",
    "Garcia",
    "Miller",
    "Davis",
    "Rodriguez",
    "Martinez",
    "Anderson",
    "Taylor",
    "Thomas",
    "Jackson",
    "White",
    "Harris",
    "Clark",
    "Lewis",
    "Robinson",
    "Walker",
  ];
  const users = Array.from({ length: 1000 }, (_, i) => {
    const name = first[i % first.length] + " " + last[Math.floor(i / first.length) % last.length];
    return { id: "user-" + i, name, email: name.toLowerCase().replace(" ", ".") + "@acme.com" };
  });
  const items = users;
  return (
    <Select className="w-[256px]" placeholder="Choose one">
      <Label>User</Label>
      <Select.Trigger>
        <Select.Value />
        <Select.Indicator />
      </Select.Trigger>
      <Select.Popover>
        <Virtualizer layout={ListLayout} layoutOptions={{ rowHeight: 40 }}>
          <ListBox items={items}>
            {(item) => (
              <ListBox.Item id={item.id} textValue={item.name}>
                {item.name}
                <ListBox.ItemIndicator />
              </ListBox.Item>
            )}
          </ListBox>
        </Virtualizer>
      </Select.Popover>
    </Select>
  );
}
