import React from "react";
// Supplemental gallery composition with a heading every 100 entries.
import { Virtualizer, ListLayout, ListBox, Description, Header, Label } from "@heroui/react";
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
    return {
      index: i,
      id: "user-" + i,
      name,
      email: name.toLowerCase().replace(" ", ".") + "@acme.com",
    };
  });
  return (
    <Virtualizer layout={ListLayout} layoutOptions={{ estimatedRowHeight: 44, headingHeight: 28 }}>
      <ListBox aria-label="Users with descriptions" className="h-[400px] w-[300px] overflow-y-auto">
        {Array.from({ length: 10 }, (_, batch) => (
          <ListBox.Section key={batch}>
            <Header>Batch {batch + 1}</Header>
            {users.slice(batch * 100, (batch + 1) * 100).map((user) => (
              <ListBox.Item key={user.id} id={user.id} textValue={user.name}>
                <div className="flex flex-col">
                  <Label>{user.name}</Label>
                  {user.index % 3 === 0 && <Description>{user.email}</Description>}
                </div>
              </ListBox.Item>
            ))}
          </ListBox.Section>
        ))}
      </ListBox>
    </Virtualizer>
  );
}
