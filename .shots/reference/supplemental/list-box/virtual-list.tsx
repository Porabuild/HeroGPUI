import React from "react";
// Variable-height layout proxy. The jump uses an estimated row height.
import { Virtualizer, ListLayout, ListBox, Button } from "@heroui/react";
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
  const list = React.useRef<HTMLDivElement>(null);
  function jump(index: number) {
    list.current?.scrollTo({ top: index * 40 });
  }
  return (
    <div className="flex flex-col items-start gap-3">
      <div className="flex items-center gap-3 flex-wrap">
        <Button variant="secondary" onPress={() => jump(500)}>
          Row 500 to top
        </Button>
        <Button variant="secondary" onPress={() => jump(0)}>
          Back to first
        </Button>
      </div>
      <div className="w-80 overflow-hidden rounded-xl border border-border">
        <Virtualizer layout={ListLayout} layoutOptions={{ estimatedRowHeight: 40 }}>
          <ListBox
            ref={list}
            aria-label="Users"
            className="h-[260px] overflow-y-auto p-0"
            items={users}
          >
            {(user) => (
              <ListBox.Item id={user.id} textValue={user.name} className="p-0">
                <div className={user.index % 5 === 0 ? "px-3 py-3.5" : "px-3 py-1.5"}>
                  {user.index}. {user.name}
                  {user.index % 5 === 0 && <div className="text-muted">{user.email}</div>}
                </div>
              </ListBox.Item>
            )}
          </ListBox>
        </Virtualizer>
      </div>
    </div>
  );
}
